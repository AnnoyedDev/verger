use crate::com::*;
use std::ffi::c_void;
use std::sync::Mutex;

const IID_IAPPLICATIONDATA: Guid = Guid(0xc3da6fb7, 0xb744, 0x4b45, [0xb0, 0xb8, 0x22, 0x3a, 0x09, 0x38, 0xd0, 0xdc]);
const IID_KIDS_VIEW: Guid = Guid(0x216aafb1, 0x73d5, 0x56b4, [0x87, 0x20, 0x84, 0xba, 0xbe, 0x38, 0x19, 0x99]);
const IID_IAPPLICATIONDATA2: Guid = Guid(0x9e65cd69, 0x0ba3, 0x4e32, [0xbe, 0x29, 0xb0, 0x2d, 0xe6, 0x60, 0x76, 0x38]);
const IID_STATICS: Guid = Guid(0x5612147b, 0xe843, 0x45e3, [0x94, 0xd8, 0x06, 0x16, 0x9e, 0x3c, 0x8e, 0x17]);
const IID_CONTAINER: Guid = Guid(0xc5aefd1e, 0xf467, 0x40ba, [0x85, 0x66, 0xab, 0x64, 0x0a, 0x44, 0x1e, 0x1d]);
const IID_ICLOSABLE: Guid = Guid(0x30d5a829, 0x7fa4, 0x4026, [0x83, 0xbb, 0xd7, 0x5b, 0xae, 0x4e, 0xa9, 0x9e]);
const IID_IPROPERTYSET: Guid = Guid(0x8a43ed9f, 0xf4e6, 0x4421, [0xac, 0xf9, 0x1d, 0xab, 0x29, 0x86, 0x82, 0x0c]);
const NOT_FOUND: Hr = 0x8007_0490u32 as i32;

fn trace_iid(what: &str, i: &Guid) {
    crate::diag::trace(&format!("{what}: no interface {:08x}-{:04x}-{:04x}-{:02x?}", i.0, i.1, i.2, i.3));
}

#[repr(C)]
struct Container { vtbl: *const *const (), closable: *const *const (), path: String, name: String, locality: i32, values: Ptr, children: Mutex<Vec<(String, usize)>> }

unsafe fn new_container(path: String, name: &str, locality: i32) -> *mut Container {
    let mut ps = std::ptr::null_mut();
    if RoActivateInstance(HString::new("Windows.Foundation.Collections.PropertySet").0, &mut ps) < 0 { ps = std::ptr::null_mut(); }
    let values = if ps.is_null() { ps } else { let v = qi(ps, &IID_IPROPERTYSET); release(ps); v };
    if !values.is_null() { persist::attach(&path, values); }
    Box::into_raw(Box::new(Container {
        vtbl: CONTAINER_VTBL.0.as_ptr(), closable: CLOSABLE_VTBL.0.as_ptr(), path,
        name: name.into(), locality, values: Ptr(values), children: Mutex::new(Vec::new()),
    }))
}

unsafe extern "system" fn c_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let c = o as *mut Container;
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_CONTAINER { *out = o; return S_OK; }
    if i == IID_ICLOSABLE { *out = &mut (*c).closable as *mut _ as *mut Obj; return S_OK; }
    trace_iid("ApplicationDataContainer", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn c_name(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    *out = std::mem::ManuallyDrop::new(HString::new(&(*(o as *mut Container)).name)).0;
    S_OK
}
unsafe extern "system" fn c_locality(o: *mut Obj, out: *mut i32) -> Hr { *out = (*(o as *mut Container)).locality; S_OK }
unsafe extern "system" fn c_values(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let v = (*(o as *mut Container)).values.0;
    if v.is_null() { *out = std::ptr::null_mut(); return E_NOTIMPL; }
    slot::<unsafe extern "system" fn(*mut Obj) -> u32>(v, 1)(v);
    *out = v;
    S_OK
}
unsafe fn ensure_saved_children(c: &Container, kids: &mut Vec<(String, usize)>) {
    for name in persist::saved_children(&c.path) {
        if !kids.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
            let p = new_container(format!("{}/{name}", c.path), &name, c.locality);
            kids.push((name, p as usize));
        }
    }
}
unsafe extern "system" fn c_containers(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let c = &*(o as *mut Container);
    let mut kids = c.children.lock().unwrap();
    ensure_saved_children(c, &mut kids);
    *out = Box::into_raw(Box::new(Kids { vtbl: KIDS_VTBL.0.as_ptr(), refs: std::sync::atomic::AtomicU32::new(1), kids: kids.clone() })) as *mut Obj;
    S_OK
}
#[repr(C)]
struct Kids { vtbl: *const *const (), refs: std::sync::atomic::AtomicU32, kids: Vec<(String, usize)> }
unsafe fn kid(o: *mut Obj, key: *mut c_void) -> Option<usize> {
    let k = hstring_to_string(key);
    (*(o as *mut Kids)).kids.iter().find(|(n, _)| n.eq_ignore_ascii_case(&k)).map(|e| e.1)
}
unsafe extern "system" fn k_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_KIDS_VIEW { k_addref(o); *out = o; return S_OK; }
    trace_iid("Containers view", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn k_addref(o: *mut Obj) -> u32 { (&(*(o as *mut Kids))).refs.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 }
unsafe extern "system" fn k_release(o: *mut Obj) -> u32 {
    let n = (&(*(o as *mut Kids))).refs.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut Kids)); }
    n
}
unsafe extern "system" fn k_lookup(o: *mut Obj, key: *mut c_void, out: *mut *mut Obj) -> Hr {
    match kid(o, key) { Some(p) => { *out = p as *mut Obj; S_OK } None => { *out = std::ptr::null_mut(); 0x8000_000Bu32 as i32 } }
}
unsafe extern "system" fn k_size(o: *mut Obj, n: *mut u32) -> Hr { *n = (&(*(o as *mut Kids))).kids.len() as u32; S_OK }
unsafe extern "system" fn k_haskey(o: *mut Obj, key: *mut c_void, out: *mut u8) -> Hr { *out = kid(o, key).is_some() as u8; S_OK }
unsafe extern "system" fn k_split(_: *mut Obj, a: *mut *mut Obj, b: *mut *mut Obj) -> Hr { *a = std::ptr::null_mut(); *b = std::ptr::null_mut(); S_OK }
static KIDS_VTBL: Vtbl<10> = Vtbl([
    k_qi as *const (), k_addref as *const (), k_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
