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
unsafe extern "system" fn it_attrs(o: *mut Obj, a: *mut u32) -> Hr { f_attrs(file_of_item(o), a) }
unsafe extern "system" fn it_is_type(o: *mut Obj, ty: i32, out: *mut u8) -> Hr {
    *out = (ty == if (*(file_of_item(o) as *mut File)).folder { 2 } else { 1 }) as u8;
    S_OK
}
#[repr(C)]
struct Props { vtbl: *const *const (), refs: AtomicU32, size: u64, modified: i64, created: i64 }
fn filetime(t: std::io::Result<std::time::SystemTime>) -> i64 {
    t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| (d.as_nanos() / 100) as i64 + 116_444_736_000_000_000)
}
unsafe extern "system" fn bp_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_BASIC_PROPS || i == IID_AGILE { (*(o as *mut Props)).refs.fetch_add(1, Ordering::Relaxed); *out = o; return S_OK; }
    trace_iid("BasicProperties", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn bp_addref(o: *mut Obj) -> u32 { (*(o as *mut Props)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn bp_release(o: *mut Obj) -> u32 {
    let n = (*(o as *mut Props)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut Props)); }
    n
}
unsafe extern "system" fn bp_size(o: *mut Obj, v: *mut u64) -> Hr { *v = (*(o as *mut Props)).size; S_OK }
unsafe extern "system" fn bp_modified(o: *mut Obj, v: *mut i64) -> Hr { *v = (*(o as *mut Props)).modified; S_OK }
unsafe extern "system" fn bp_created(o: *mut Obj, v: *mut i64) -> Hr { *v = (*(o as *mut Props)).created; S_OK }
static BP_VTBL: Vtbl<9> = Vtbl([
    bp_qi as *const (), bp_addref as *const (), bp_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    bp_size as *const (), bp_modified as *const (), bp_created as *const (),
]);
unsafe extern "system" fn it_basic_props(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let f = &*(file_of_item(o) as *mut File);
    *out = match std::fs::metadata(&f.path) {
        Ok(m) => {
            let p = Box::into_raw(Box::new(Props { vtbl: BP_VTBL.0.as_ptr(), refs: AtomicU32::new(1), size: if m.is_dir() { 0 } else { m.len() }, modified: filetime(m.modified()), created: filetime(m.created()) }));
            new_op(IID_OP_BASIC_PROPS, p as *mut Obj, S_OK)
        }
        Err(e) => new_op(IID_OP_BASIC_PROPS, std::ptr::null_mut(), io_hr(e)),
    };
    S_OK
}
unsafe fn rename(o: *mut Obj, name: *mut c_void, option: i32, out: *mut *mut Obj) -> Hr {
    let f = &mut *(file_of_item(o) as *mut File);
    let dir = f.path.rsplit_once('\\').map_or(String::new(), |p| p.0.to_string());
    let name = hstring_to_string(name);
    let taken = |n: &str| std::path::Path::new(&format!("{dir}\\{n}")).exists();
    let name = if option == 0 { crate::uri::unique_name(&name, taken) } else { name };
    let to = format!("{dir}\\{name}");
    let r = if to.eq_ignore_ascii_case(&f.path) { Ok(()) }
        else if option == 2 && taken(&name) { Err(ALREADY_EXISTS) }
        else { std::fs::rename(&f.path, &to).map_err(io_hr) };
    crate::diag::trace(&format!("StorageItem rename {} -> {to}: {r:?}", f.path));
    if r.is_ok() { f.path = to; }
    *out = new_action(r.err().unwrap_or(S_OK));
    S_OK
}
unsafe extern "system" fn it_rename(o: *mut Obj, n: *mut c_void, out: *mut *mut Obj) -> Hr { rename(o, n, 2, out) }
unsafe extern "system" fn it_rename_opt(o: *mut Obj, n: *mut c_void, opt: i32, out: *mut *mut Obj) -> Hr { rename(o, n, opt, out) }
unsafe extern "system" fn it_delete(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let f = &*(file_of_item(o) as *mut File);
    let r = if f.folder { std::fs::remove_dir_all(&f.path) } else { std::fs::remove_file(&f.path) };
    *out = new_action(r.map_or_else(io_hr, |_| S_OK));
    S_OK
}
unsafe extern "system" fn it_delete_opt(o: *mut Obj, _opt: i32, out: *mut *mut Obj) -> Hr { it_delete(o, out) }
static ITEM_VTBL: Vtbl<16> = Vtbl([
    it_qi as *const (), it_addref as *const (), it_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    it_rename as *const (), it_rename_opt as *const (), it_delete as *const (), it_delete_opt as *const (), it_basic_props as *const (),
    it_name as *const (), it_path as *const (), it_attrs as *const (), it_unimpl::<14> as *const (), it_is_type as *const (),
]);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleFileNameW(m: *mut c_void, buf: *mut u16, n: u32) -> u32;
    fn GetFileAttributesW(p: *const u16) -> u32;
    fn GetUserDefaultLocaleName(buf: *mut u16, n: i32) -> i32;
}

unsafe fn resolve_qualified(path: String) -> String {
    let w: Vec<u16> = path.encode_utf16().chain([0]).collect();
    if GetFileAttributesW(w.as_ptr()) != u32::MAX { return path; }
    let Some((dir, name)) = path.rsplit_once('\\') else { return path };
    let Ok(rd) = std::fs::read_dir(dir) else { return path };
    let files: Vec<String> = rd.filter_map(|e| e.ok()?.file_name().into_string().ok()).collect();
    let mut buf = [0u16; 85];
    let n = GetUserDefaultLocaleName(buf.as_mut_ptr(), 85).max(1) as usize - 1;
    let lang = String::from_utf16_lossy(&buf[..n]);
    crate::uri::pick_language_variant(name, &files, &lang).map_or(path.clone(), |f| format!("{dir}\\{f}"))
}

unsafe fn file_op(path: Option<String>, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    let path = path.map(|p| resolve_qualified(p));
    let exists = path.as_ref().is_some_and(|p| {
        let w: Vec<u16> = p.encode_utf16().chain([0]).collect();
        let a = GetFileAttributesW(w.as_ptr());
        a != u32::MAX && a & 0x10 == 0
    });
    crate::diag::trace(&format!("StorageFile for {path:?}: {}", if exists { "found" } else { "not found" }));
    *out = match path {
        Some(p) if exists => new_op(IID_OP_FILE, new_file(p), S_OK),
        _ => new_op(IID_OP_FILE, std::ptr::null_mut(), NOT_FOUND),
    };
    S_OK
}
unsafe extern "system" fn s_from_path(_: *mut Obj, path: *mut c_void, out: *mut *mut Obj) -> Hr {
    let p = hstring_to_string(path);
    file_op((!p.is_empty()).then_some(p), out)
}
unsafe extern "system" fn s_from_uri(_: *mut Obj, uri: *mut Obj, out: *mut *mut Obj) -> Hr {
    if uri.is_null() { return E_INVALIDARG; }
    let u = qi(uri, &IID_URI);
    if u.is_null() { return E_INVALIDARG; }
    let mut h = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut c_void) -> Hr>(u, 6)(u, &mut h);
    release(u);
    let s = hstring_to_string(h);
    if !h.is_null() { WindowsDeleteString(h); }
    let mut buf = [0u16; 520];
    let n = GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), 520) as usize;
    let exe = String::from_utf16_lossy(&buf[..n]);
    let root = exe.rsplit_once('\\').map_or("", |x| x.0);
    file_op(crate::uri::app_uri_path(&s, root), out)
}
unsafe extern "system" fn s_unimpl<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("IStorageFileStatics slot {S} not implemented"));
    E_NOTIMPL
}
static STATICS_VTBL: Vtbl<10> = Vtbl([
    fac_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    s_from_path as *const (), s_from_uri as *const (), s_unimpl::<8> as *const (), s_unimpl::<9> as *const (),
]);
static STATICS: Obj = Obj { vtbl: STATICS_VTBL.0.as_ptr() };

static WINE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
unsafe extern "system" fn fac_qi(_: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    if *iid == IID_STATICS || *iid == IID_AGILE { *out = &STATICS as *const Obj as *mut Obj; return S_OK; }
    let w = *WINE.get().unwrap_or(&0) as *mut Obj;
    if w.is_null() { *out = std::ptr::null_mut(); return E_NOINTERFACE; }
    slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(w, 0)(w, iid, out)
}

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    WINE.get_or_init(|| wine_factory("windows.storage.dll", class) as usize);
    &STATICS as *const Obj as *mut Obj
}

unsafe fn item_path(file: *mut Obj) -> Option<String> {
    if file.is_null() { return None; }
    let it = qi(file, &IID_STORAGE_ITEM);
    if it.is_null() { return None; }
    let mut h = std::ptr::null_mut();
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut *mut c_void) -> Hr>(it, 12)(it, &mut h);
    release(it);
    let p = hstring_to_string(h);
    if !h.is_null() { WindowsDeleteString(h); }
    (hr >= 0 && !p.is_empty()).then_some(p)
}
unsafe fn read_text(file: *mut Obj, encoding: i32, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    let text = match item_path(file) {
        None => Err(E_INVALIDARG),
        Some(p) => std::fs::read(&p).map(|b| crate::uri::decode_text(&b, encoding)).map_err(|_| NOT_FOUND),
    };
    *out = new_text_op(text);
    S_OK
}
unsafe extern "system" fn io_read(_: *mut Obj, file: *mut Obj, out: *mut *mut Obj) -> Hr { read_text(file, 0, out) }
unsafe extern "system" fn io_read_enc(_: *mut Obj, file: *mut Obj, enc: i32, out: *mut *mut Obj) -> Hr { read_text(file, enc, out) }
unsafe fn write_file(file: *mut Obj, bytes: &[u8], append: bool, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    let r = match item_path(file) {
        None => Err(E_INVALIDARG),
        Some(p) => {
            use std::io::Write;
            std::fs::OpenOptions::new().write(true).create(true).append(append).truncate(!append).open(&p).and_then(|mut f| f.write_all(bytes)).map_err(io_hr)
        }
    };
    *out = new_action(r.err().unwrap_or(S_OK));
    S_OK
}
unsafe extern "system" fn io_write(_: *mut Obj, file: *mut Obj, text: *mut c_void, out: *mut *mut Obj) -> Hr { write_file(file, &crate::codec::string_to_binary(&hstring_to_string(text), 0), false, out) }
unsafe extern "system" fn io_write_enc(_: *mut Obj, file: *mut Obj, text: *mut c_void, enc: i32, out: *mut *mut Obj) -> Hr { write_file(file, &crate::codec::string_to_binary(&hstring_to_string(text), enc), false, out) }
unsafe extern "system" fn io_append(_: *mut Obj, file: *mut Obj, text: *mut c_void, out: *mut *mut Obj) -> Hr { write_file(file, &crate::codec::string_to_binary(&hstring_to_string(text), 0), true, out) }
unsafe extern "system" fn io_append_enc(_: *mut Obj, file: *mut Obj, text: *mut c_void, enc: i32, out: *mut *mut Obj) -> Hr { write_file(file, &crate::codec::string_to_binary(&hstring_to_string(text), enc), true, out) }
unsafe extern "system" fn io_read_buffer(_: *mut Obj, file: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = match item_path(file).map(|p| std::fs::read(&p)) {
        Some(Ok(b)) => new_op(IID_OP_BUFFER, crate::crypto::new_buffer(&b), S_OK),
        Some(Err(e)) => new_op(IID_OP_BUFFER, std::ptr::null_mut(), io_hr(e)),
        None => new_op(IID_OP_BUFFER, std::ptr::null_mut(), E_INVALIDARG),
    };
    S_OK
}
unsafe extern "system" fn io_write_buffer(_: *mut Obj, file: *mut Obj, buf: *mut Obj, out: *mut *mut Obj) -> Hr {
    write_file(file, &crate::crypto::read_buffer(buf).unwrap_or_default(), false, out)
}
unsafe extern "system" fn io_write_bytes(_: *mut Obj, file: *mut Obj, n: u32, bytes: *const u8, out: *mut *mut Obj) -> Hr {
    let b = if bytes.is_null() { &[][..] } else { std::slice::from_raw_parts(bytes, n as usize) };
    write_file(file, b, false, out)
}
unsafe extern "system" fn io_unimpl<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("IFileIOStatics slot {S} not implemented"));
    E_NOTIMPL
}
unsafe extern "system" fn io_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_FILEIO_STATICS || i == IID_AGILE { *out = o; return S_OK; }
    trace_iid("FileIO factory", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
static FILEIO_VTBL: Vtbl<21> = Vtbl([
    io_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    io_read as *const (), io_read_enc as *const (), io_write as *const (), io_write_enc as *const (), io_append as *const (),
    io_append_enc as *const (), io_unimpl::<12> as *const (), io_unimpl::<13> as *const (), io_unimpl::<14> as *const (), io_unimpl::<15> as *const (),
    io_unimpl::<16> as *const (), io_unimpl::<17> as *const (), io_read_buffer as *const (), io_write_buffer as *const (), io_write_bytes as *const (),
]);
static FILEIO: Obj = Obj { vtbl: FILEIO_VTBL.0.as_ptr() };
pub fn fileio_factory() -> *mut Obj { &FILEIO as *const Obj as *mut Obj }
