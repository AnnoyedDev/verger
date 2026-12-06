use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

const IID_STATICS: Guid = Guid(0x5984c710, 0xdaf2, 0x43c8, [0x8b, 0xb4, 0xa4, 0xd3, 0xea, 0xcf, 0xd0, 0x3f]);
const IID_STORAGE_FILE: Guid = Guid(0xfa3f6186, 0x4214, 0x428c, [0xa6, 0x4c, 0x14, 0xc9, 0xac, 0x73, 0x15, 0xea]);
const IID_STORAGE_ITEM: Guid = Guid(0x4207a996, 0xca2f, 0x42f7, [0xbd, 0xe8, 0x8b, 0x10, 0x45, 0x7a, 0x7f, 0x30]);
const IID_STORAGE_FOLDER: Guid = Guid(0x72d1cb78, 0xb3ef, 0x4f75, [0xa8, 0x0b, 0x6f, 0xd9, 0xda, 0xe2, 0x94, 0x4b]);
const IID_URI: Guid = Guid(0x9e365e57, 0x48b2, 0x4160, [0x95, 0x6f, 0xc7, 0x38, 0x51, 0x20, 0xbb, 0xfc]);
const IID_OP_FILE: Guid = Guid(0x5e52f8ce, 0xaced, 0x5a42, [0x95, 0xb4, 0xf6, 0x74, 0xdd, 0x84, 0x88, 0x5e]);
const IID_OP_STRING: Guid = Guid(0x3e1fe603, 0xf897, 0x5263, [0xb3, 0x28, 0x08, 0x06, 0x42, 0x6b, 0x8a, 0x79]);
const IID_OP_FOLDER: Guid = Guid(0x6be9e7d7, 0xe83a, 0x5cbc, [0x80, 0x2c, 0x17, 0x68, 0x96, 0x0b, 0x52, 0xc3]);
const IID_OP_ITEM: Guid = Guid(0x5fc9c137, 0xebb7, 0x5e6c, [0x9c, 0xba, 0x68, 0x6f, 0x2e, 0xc2, 0xb0, 0xbb]);
const IID_OP_BUFFER: Guid = Guid(0x3bee8834, 0xb9a7, 0x5a80, [0xa7, 0x46, 0x5e, 0xf0, 0x97, 0x22, 0x78, 0x78]);
const IID_ACTION: Guid = Guid(0x5a648006, 0x843a, 0x4da9, [0x86, 0x5b, 0x9d, 0x26, 0xe5, 0xdf, 0xad, 0x7b]);
const IID_OP_BASIC_PROPS: Guid = Guid(0x5186131a, 0x4467, 0x504b, [0x97, 0x7a, 0x07, 0x85, 0xa8, 0x23, 0x04, 0x85]);
const IID_BASIC_PROPS: Guid = Guid(0xd05d55db, 0x785e, 0x4a66, [0xbe, 0x02, 0x9b, 0xee, 0xc5, 0x8a, 0xea, 0x81]);
const ALREADY_EXISTS: Hr = 0x8007_00B7u32 as i32;
const IID_FILEIO_STATICS: Guid = Guid(0x887411eb, 0x7f54, 0x4732, [0xa5, 0xf0, 0x5e, 0x43, 0xe3, 0xb8, 0xc2, 0xf5]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const IID_ASYNC_INFO: Guid = Guid(0x00000036, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const NOT_FOUND: Hr = 0x8007_0002u32 as i32;

fn trace_iid(what: &str, i: &Guid) {
    crate::diag::trace(&format!("{what}: no interface {:08x}-{:04x}-{:04x}-{:02x?}", i.0, i.1, i.2, i.3));
}

#[repr(C)]
struct AsyncOp { vtbl: *const *const (), info: *const *const (), refs: AtomicU32, iid: Guid, result: Ptr, hr: Hr, text: String }

unsafe fn new_op(iid: Guid, result: *mut Obj, hr: Hr) -> *mut Obj {
    Box::into_raw(Box::new(AsyncOp { vtbl: OP_VTBL.0.as_ptr(), info: INFO_VTBL.0.as_ptr(), refs: AtomicU32::new(1), iid, result: Ptr(result), hr, text: String::new() })) as *mut Obj
}
unsafe fn new_text_op(text: Result<String, Hr>) -> *mut Obj {
    let (text, hr) = match text { Ok(t) => (t, S_OK), Err(hr) => (String::new(), hr) };
    Box::into_raw(Box::new(AsyncOp { vtbl: OP_STR_VTBL.0.as_ptr(), info: INFO_VTBL.0.as_ptr(), refs: AtomicU32::new(1), iid: IID_OP_STRING, result: Ptr(std::ptr::null_mut()), hr, text })) as *mut Obj
}
unsafe extern "system" fn op_text_results(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let op = &*(o as *mut AsyncOp);
    *out = std::ptr::null_mut();
    if op.hr < 0 { return op.hr; }
    *out = std::mem::ManuallyDrop::new(HString::new(&op.text)).0;
    S_OK
}
static OP_STR_VTBL: Vtbl<9> = Vtbl([
    op_qi as *const (), op_addref as *const (), op_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    op_put_completed as *const (), op_get_completed as *const (), op_text_results as *const (),
]);
unsafe fn new_action(hr: Hr) -> *mut Obj {
    Box::into_raw(Box::new(AsyncOp { vtbl: ACTION_VTBL.0.as_ptr(), info: INFO_VTBL.0.as_ptr(), refs: AtomicU32::new(1), iid: IID_ACTION, result: Ptr(std::ptr::null_mut()), hr, text: String::new() })) as *mut Obj
}
unsafe extern "system" fn action_results(o: *mut Obj) -> Hr { (*(o as *mut AsyncOp)).hr.min(0) }
static ACTION_VTBL: Vtbl<9> = Vtbl([
    op_qi as *const (), op_addref as *const (), op_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    op_put_completed as *const (), op_get_completed as *const (), action_results as *const (),
]);
unsafe fn op_of_info(o: *mut Obj) -> *mut Obj { (o as *mut *const *const ()).sub(1) as *mut Obj }
unsafe extern "system" fn op_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let op = &*(o as *mut AsyncOp);
    let i = *iid;
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == op.iid || i == IID_AGILE { o }
        else if i == IID_ASYNC_INFO { &op.info as *const _ as *mut Obj }
        else { trace_iid("StorageFile async op", &i); return { *out = std::ptr::null_mut(); E_NOINTERFACE } };
    op.refs.fetch_add(1, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn op_addref(o: *mut Obj) -> u32 { (*(o as *mut AsyncOp)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn op_release(o: *mut Obj) -> u32 {
    let n = (*(o as *mut AsyncOp)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 {
        let op = Box::from_raw(o as *mut AsyncOp);
        if !op.result.0.is_null() { release(op.result.0); }
    }
    n
}
unsafe extern "system" fn op_put_completed(o: *mut Obj, handler: *mut Obj) -> Hr {
    if handler.is_null() { return E_INVALIDARG; }
    let status = if (*(o as *mut AsyncOp)).hr < 0 { 3 } else { 1 };
    slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, i32) -> Hr>(handler, 3)(handler, o, status);
    S_OK
}
unsafe extern "system" fn op_get_completed(_: *mut Obj, h: *mut *mut Obj) -> Hr { *h = std::ptr::null_mut(); S_OK }
unsafe extern "system" fn op_results(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let op = &*(o as *mut AsyncOp);
    if op.hr < 0 { *out = std::ptr::null_mut(); return op.hr; }
    if !op.result.0.is_null() { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(op.result.0, 1)(op.result.0); }
    *out = op.result.0;
    S_OK
}
static OP_VTBL: Vtbl<9> = Vtbl([
    op_qi as *const (), op_addref as *const (), op_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    op_put_completed as *const (), op_get_completed as *const (), op_results as *const (),
]);
unsafe extern "system" fn i_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { op_qi(op_of_info(o), iid, out) }
unsafe extern "system" fn i_addref(o: *mut Obj) -> u32 { op_addref(op_of_info(o)) }
unsafe extern "system" fn i_release(o: *mut Obj) -> u32 { op_release(op_of_info(o)) }
unsafe extern "system" fn i_id(_: *mut Obj, id: *mut u32) -> Hr { *id = 1; S_OK }
unsafe extern "system" fn i_status(o: *mut Obj, s: *mut i32) -> Hr { *s = if (*(op_of_info(o) as *mut AsyncOp)).hr < 0 { 3 } else { 1 }; S_OK }
unsafe extern "system" fn i_error(o: *mut Obj, e: *mut Hr) -> Hr { *e = (*(op_of_info(o) as *mut AsyncOp)).hr.min(0); S_OK }
unsafe extern "system" fn i_ok(_: *mut Obj) -> Hr { S_OK }
static INFO_VTBL: Vtbl<11> = Vtbl([
    i_qi as *const (), i_addref as *const (), i_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    i_id as *const (), i_status as *const (), i_error as *const (), i_ok as *const (), i_ok as *const (),
]);

#[repr(C)]
struct File { vtbl: *const *const (), item: *const *const (), refs: AtomicU32, path: String, folder: bool }

unsafe fn new_file(path: String) -> *mut Obj {
    Box::into_raw(Box::new(File { vtbl: FILE_VTBL.0.as_ptr(), item: ITEM_VTBL.0.as_ptr(), refs: AtomicU32::new(1), path, folder: false })) as *mut Obj
}
pub unsafe fn new_folder(path: String) -> *mut Obj {
    Box::into_raw(Box::new(File { vtbl: FOLDER_VTBL.0.as_ptr(), item: ITEM_VTBL.0.as_ptr(), refs: AtomicU32::new(1), path, folder: true })) as *mut Obj
}
unsafe fn file_of_item(o: *mut Obj) -> *mut Obj { (o as *mut *const *const ()).sub(1) as *mut Obj }
unsafe extern "system" fn f_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let f = &*(o as *mut File);
    let i = *iid;
    let own = if f.folder { IID_STORAGE_FOLDER } else { IID_STORAGE_FILE };
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == own || i == IID_AGILE { o }
        else if i == IID_STORAGE_ITEM { &f.item as *const _ as *mut Obj }
        else { trace_iid("StorageFile", &i); *out = std::ptr::null_mut(); return E_NOINTERFACE };
    f.refs.fetch_add(1, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn f_addref(o: *mut Obj) -> u32 { (*(o as *mut File)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn f_release(o: *mut Obj) -> u32 {
    let n = (*(o as *mut File)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut File)); }
    n
}
unsafe extern "system" fn f_name(o: *mut Obj, s: *mut *mut c_void) -> Hr {
    let p = &(*(o as *mut File)).path;
    *s = std::mem::ManuallyDrop::new(HString::new(p.rsplit('\\').next().unwrap_or(p))).0;
    S_OK
}
unsafe extern "system" fn f_path(o: *mut Obj, s: *mut *mut c_void) -> Hr { *s = std::mem::ManuallyDrop::new(HString::new(&(*(o as *mut File)).path)).0; S_OK }
unsafe extern "system" fn f_type(o: *mut Obj, s: *mut *mut c_void) -> Hr {
    let p = &(*(o as *mut File)).path;
    let ext = p.rsplit('\\').next().and_then(|n| n.rfind('.').map(|i| &n[i..])).unwrap_or("");
    *s = std::mem::ManuallyDrop::new(HString::new(ext)).0;
    S_OK
}
unsafe extern "system" fn f_attrs(o: *mut Obj, a: *mut u32) -> Hr { *a = if (*(o as *mut File)).folder { 0x10 } else { 0x80 }; S_OK }
unsafe extern "system" fn f_unimpl<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("StorageFile slot {S} not implemented"));
    E_NOTIMPL
}
unsafe extern "system" fn it_unimpl<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("StorageFile IStorageItem slot {S} not implemented"));
    E_NOTIMPL
}
unsafe extern "system" fn d_unimpl<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("StorageFolder slot {S} not implemented"));
    E_NOTIMPL
}
fn io_hr(e: std::io::Error) -> Hr {
    match e.kind() { std::io::ErrorKind::NotFound => NOT_FOUND, std::io::ErrorKind::AlreadyExists => ALREADY_EXISTS, _ => e.raw_os_error().map_or(E_FAIL, |c| (0x8007_0000u32 | c as u32 & 0xffff) as i32) }
}
unsafe fn create_child(o: *mut Obj, name: *mut c_void, options: i32, dir: bool, out: *mut *mut Obj) -> Hr {
    let base = (*(o as *mut File)).path.clone();
    let name = hstring_to_string(name);
    let exists = |n: &str| std::path::Path::new(&format!("{base}\\{n}")).exists();
    let name = if options == 0 { crate::uri::unique_name(&name, exists) } else { name };
    let path = format!("{base}\\{name}");
    let r = match (exists(&name), options) {
        (true, 2) => Err(ALREADY_EXISTS),
        (true, 3) => Ok(()),
        _ if dir => std::fs::create_dir_all(&path).map_err(io_hr),
        (true, 1) | (false, _) => std::fs::write(&path, b"").map_err(io_hr),
        _ => Ok(()),
    };
    crate::diag::trace(&format!("StorageFolder create {} {path}: {r:?}", if dir { "folder" } else { "file" }));
    *out = match r {
        Ok(()) if dir => new_op(IID_OP_FOLDER, new_folder(path), S_OK),
        Ok(()) => new_op(IID_OP_FILE, new_file(path), S_OK),
        Err(hr) => new_op(if dir { IID_OP_FOLDER } else { IID_OP_FILE }, std::ptr::null_mut(), hr),
    };
    S_OK
}
unsafe extern "system" fn d_create_file(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { create_child(o, n, 2, false, out) }
unsafe extern "system" fn d_create_file_opt(o: *mut Obj, n: *mut c_void, opt: i32, out: *mut *mut Obj) -> Hr { create_child(o, n, opt, false, out) }
unsafe extern "system" fn d_create_folder(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { create_child(o, n, 2, true, out) }
unsafe extern "system" fn d_create_folder_opt(o: *mut Obj, n: *mut c_void, opt: i32, out: *mut *mut Obj) -> Hr { create_child(o, n, opt, true, out) }
unsafe fn get_child(o: *mut Obj, name: *mut c_void, kind: u8, out: *mut *mut Obj) -> Hr {
    let path = format!("{}\\{}", (*(o as *mut File)).path, hstring_to_string(name));
    let md = std::fs::metadata(&path);
    let iid = [IID_OP_FILE, IID_OP_FOLDER, IID_OP_ITEM][kind as usize];
    *out = match md {
        Ok(m) if m.is_dir() && kind != 0 => {
            let f = new_folder(path);
            if kind == 2 { let it = qi(f, &IID_STORAGE_ITEM); release(f); new_op(iid, it, S_OK) } else { new_op(iid, f, S_OK) }
        }
        Ok(m) if !m.is_dir() && kind != 1 => {
            let f = new_file(path);
            if kind == 2 { let it = qi(f, &IID_STORAGE_ITEM); release(f); new_op(iid, it, S_OK) } else { new_op(iid, f, S_OK) }
        }
        _ => new_op(iid, std::ptr::null_mut(), NOT_FOUND),
    };
    S_OK
}
unsafe extern "system" fn d_get_file(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { get_child(o, n, 0, out) }
unsafe extern "system" fn d_get_folder(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { get_child(o, n, 1, out) }
unsafe extern "system" fn d_get_item(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { get_child(o, n, 2, out) }
static FOLDER_VTBL: Vtbl<16> = Vtbl([
    f_qi as *const (), f_addref as *const (), f_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    d_create_file as *const (), d_create_file_opt as *const (), d_create_folder as *const (), d_create_folder_opt as *const (),
    d_get_file as *const (), d_get_folder as *const (), d_get_item as *const (), d_unimpl::<13> as *const (), d_unimpl::<14> as *const (), d_unimpl::<15> as *const (),
]);
static FILE_VTBL: Vtbl<18> = Vtbl([
    f_qi as *const (), f_addref as *const (), f_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    f_type as *const (), f_unimpl::<7> as *const (), f_unimpl::<8> as *const (), f_unimpl::<9> as *const (), f_unimpl::<10> as *const (),
    f_unimpl::<11> as *const (), f_unimpl::<12> as *const (), f_unimpl::<13> as *const (), f_unimpl::<14> as *const (), f_unimpl::<15> as *const (),
    f_unimpl::<16> as *const (), f_unimpl::<17> as *const (),
]);
unsafe extern "system" fn it_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { f_qi(file_of_item(o), iid, out) }
unsafe extern "system" fn it_addref(o: *mut Obj) -> u32 { f_addref(file_of_item(o)) }
unsafe extern "system" fn it_release(o: *mut Obj) -> u32 { f_release(file_of_item(o)) }
unsafe extern "system" fn it_name(o: *mut Obj, s: *mut *mut c_void) -> Hr { f_name(file_of_item(o), s) }
unsafe extern "system" fn it_path(o: *mut Obj, s: *mut *mut c_void) -> Hr { f_path(file_of_item(o), s) }
