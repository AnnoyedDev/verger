use crate::com::*;
use std::ffi::c_void;

const IID_STATICS: Guid = Guid(0x9d11e77f, 0x9ea6, 0x47af, [0xa6, 0xec, 0x46, 0x78, 0x4c, 0x5b, 0xa2, 0x54]);
const IID_ACTIVATED: Guid = Guid(0xcf651713, 0xcd08, 0x4fd8, [0xb6, 0x97, 0xa2, 0x81, 0xb6, 0x54, 0x4e, 0x2e]);
const IID_LAUNCH: Guid = Guid(0xfbc93e26, 0xa14a, 0x4b4f, [0x82, 0xb0, 0x33, 0xbe, 0xd9, 0x20, 0xaf, 0x52]);
const IID_PRELAUNCH: Guid = Guid(0x0c44717b, 0x19f7, 0x48d6, [0xb0, 0x46, 0xcf, 0x22, 0x82, 0x6e, 0xaa, 0x74]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);

#[repr(C)]
struct Args { launch: *const *const (), activated: *const *const (), prelaunch: *const *const () }
unsafe impl Sync for Args {}
static ARGS: Args = Args { launch: LAUNCH_VTBL.0.as_ptr(), activated: ACTIVATED_VTBL.0.as_ptr(), prelaunch: PRELAUNCH_VTBL.0.as_ptr() };

unsafe fn face(i: &Guid) -> *mut Obj {
    let a = &ARGS as *const Args as *const *const *const ();
    if *i == IID_IUNKNOWN || *i == IID_IINSPECTABLE || *i == IID_LAUNCH || *i == IID_AGILE { a as *mut Obj }
    else if *i == IID_ACTIVATED { a.add(1) as *mut Obj }
    else if *i == IID_PRELAUNCH { a.add(2) as *mut Obj }
    else { std::ptr::null_mut() }
}
unsafe extern "system" fn a_qi(_: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    *out = face(&*iid);
    if (*out).is_null() { crate::diag::trace(&format!("LaunchActivatedEventArgs: no interface {:08x}", (*iid).0)); E_NOINTERFACE } else { S_OK }
}
fn hs(s: &str) -> *mut c_void { std::mem::ManuallyDrop::new(HString::new(s)).0 }
unsafe extern "system" fn l_arguments(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&std::env::args().skip(1).collect::<Vec<_>>().join(" ")); S_OK }
unsafe extern "system" fn l_tile(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs("App"); S_OK }
unsafe extern "system" fn zero(_: *mut Obj, out: *mut i32) -> Hr { *out = 0; S_OK }
unsafe extern "system" fn null(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); S_OK }
unsafe extern "system" fn no(_: *mut Obj, out: *mut u8) -> Hr { *out = 0; S_OK }

static LAUNCH_VTBL: Vtbl<8> = Vtbl([
    a_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    l_arguments as *const (), l_tile as *const (),
]);
static ACTIVATED_VTBL: Vtbl<9> = Vtbl([
    a_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    zero as *const (), zero as *const (), null as *const (),
]);
static PRELAUNCH_VTBL: Vtbl<7> = Vtbl([
    a_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    no as *const (),
]);

unsafe extern "system" fn get_activated_args(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = face(&IID_ACTIVATED);
    S_OK
}

pub unsafe fn app_instance_factory(class: *mut c_void) -> *mut Obj {
    let f = wine_factory("winrtstubs.dll", class);
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !f.is_null() {
        ONCE.call_once(|| {
            let s = qi(f, &IID_STATICS);
            if !s.is_null() { patch_vtbl(s, 7, get_activated_args as *const ()); release(s); }
        });
    }
    f
}
