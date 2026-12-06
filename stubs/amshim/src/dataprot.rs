use crate::com::*;

const IID_STATICS: Guid = Guid(0x977780e8, 0x6dce, 0x4fae, [0xaf, 0x85, 0x78, 0x2a, 0xc2, 0xcf, 0x45, 0x72]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);

unsafe extern "system" fn qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_IACTIVATIONFACTORY || i == IID_STATICS || i == IID_AGILE { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn none(_: *mut Obj, out: *mut *mut Obj) -> Hr { if !out.is_null() { *out = std::ptr::null_mut(); } S_OK }
unsafe extern "system" fn none_for_user(_: *mut Obj, _user: *mut Obj, out: *mut *mut Obj) -> Hr { none(std::ptr::null_mut(), out) }
static VTBL: Vtbl<8> = Vtbl([
    qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    none as *const (), none_for_user as *const (),
]);
static FACTORY: Obj = Obj { vtbl: VTBL.0.as_ptr() };
pub fn factory() -> *mut Obj { &FACTORY as *const Obj as *mut Obj }
