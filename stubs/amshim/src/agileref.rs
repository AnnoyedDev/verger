use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const IID_MARSHAL: Guid = Guid(0x00000003, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_CLIENT_SECURITY: Guid = Guid(0x0000013d, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_AGILE_REFERENCE: Guid = Guid(0xc03f6a43, 0x65a4, 0x9818, [0x98, 0x7e, 0xe0, 0xb8, 0x10, 0xd2, 0xa6, 0xf2]);

#[repr(C)]
struct AgileRef { vtbl: *const *const (), refs: AtomicU32, obj: *mut Obj }

unsafe extern "system" fn a_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_AGILE_REFERENCE || i == IID_AGILE { a_addref(o); *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn a_addref(o: *mut Obj) -> u32 { (*(o as *mut AgileRef)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn a_release(o: *mut Obj) -> u32 {
    let a = o as *mut AgileRef;
    let n = (*a).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { release((*a).obj); drop(Box::from_raw(a)); }
    n
}
unsafe extern "system" fn a_resolve(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let obj = (*(o as *mut AgileRef)).obj;
    slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(obj, 0)(obj, iid, out)
}
static VTBL: Vtbl<4> = Vtbl([a_qi as *const (), a_addref as *const (), a_release as *const (), a_resolve as *const ()]);

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(n: *const u16) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, n: *const u8) -> *mut c_void;
    fn GetModuleHandleExW(flags: u32, addr: *const c_void, out: *mut *mut c_void) -> i32;
}
#[link(name = "ole32")]
extern "system" { fn CoGetApartmentType(ty: *mut i32, qualifier: *mut i32) -> Hr; }
unsafe fn is_mta_proxy(o: *mut Obj) -> bool {
    let cs = qi(o, &IID_CLIENT_SECURITY);
    if cs.is_null() { return false; }
    release(cs);
    let (mut ty, mut q) = (-1, 0);
    CoGetApartmentType(&mut ty, &mut q) >= 0 && ty == 1
}
unsafe fn module_of(addr: *const c_void) -> *mut c_void { let mut m = std::ptr::null_mut(); GetModuleHandleExW(6, addr, &mut m); m }
unsafe fn is_ours(o: *mut Obj) -> bool { module_of(*(*o).vtbl as *const c_void) == module_of(ro_get_agile_reference as *const c_void) }

#[export_name = "RoGetAgileReference"]
pub unsafe extern "system" fn ro_get_agile_reference(options: u32, iid: *const Guid, obj: *mut Obj, out: *mut *mut Obj) -> Hr {
    if obj.is_null() || out.is_null() || iid.is_null() { return E_INVALIDARG; }
    let mut p = std::ptr::null_mut();
    if slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(obj, 0)(obj, iid, &mut p) >= 0 && !p.is_null() {
        let (agile, marshal) = (qi(obj, &IID_AGILE), qi(obj, &IID_MARSHAL));
        if !agile.is_null() { release(agile); }
        if !marshal.is_null() { release(marshal); }
        if (!agile.is_null() && marshal.is_null() && is_ours(obj)) || is_mta_proxy(obj) {
            *out = Box::into_raw(Box::new(AgileRef { vtbl: VTBL.0.as_ptr(), refs: AtomicU32::new(1), obj: p })) as *mut Obj;
            return S_OK;
        }
        release(p);
    }
    let name: Vec<u16> = "combase.dll\0".encode_utf16().collect();
    type F = unsafe extern "system" fn(u32, *const Guid, *mut Obj, *mut *mut Obj) -> Hr;
    let real: F = std::mem::transmute(GetProcAddress(GetModuleHandleW(name.as_ptr()), b"RoGetAgileReference\0".as_ptr()));
    real(options, iid, obj, out)
}
