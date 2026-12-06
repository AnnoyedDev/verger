use crate::com::*;
use std::ffi::c_void;

const IID_STATICS: Guid = Guid(0x2c3893cc, 0xf81a, 0x4e7a, [0xb8, 0x57, 0x76, 0xa8, 0x08, 0x87, 0xe1, 0x85]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);

static WINE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
unsafe extern "system" fn qi(_: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    if *iid == IID_STATICS || *iid == IID_AGILE || *iid == IID_IUNKNOWN || *iid == IID_IINSPECTABLE { *out = &STATICS as *const Obj as *mut Obj; return S_OK; }
    let w = *WINE.get().unwrap_or(&0) as *mut Obj;
    if w.is_null() { *out = std::ptr::null_mut(); return E_NOINTERFACE; }
    slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(w, 0)(w, iid, out)
}
unsafe extern "system" fn enabled(_: *mut Obj, v: *mut u8) -> Hr { *v = 0; S_OK }
static VTBL: Vtbl<7> = Vtbl([
    qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    enabled as *const (),
]);
static STATICS: Obj = Obj { vtbl: VTBL.0.as_ptr() };

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    WINE.get_or_init(|| wine_factory("windows.applicationmodel.dll", class) as usize);
    &STATICS as *const Obj as *mut Obj
}
