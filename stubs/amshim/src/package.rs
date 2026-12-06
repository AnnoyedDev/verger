use crate::com::*;
use crate::extend::{add_interface, t_addref, t_qi, t_release};
use std::ffi::c_void;

const IID_IPACKAGE: Guid = Guid(0x163c792f, 0xbd75, 0x413c, [0xbf, 0x23, 0xb1, 0xfe, 0x7b, 0x95, 0xd8, 0x25]);
const IID_IPACKAGE2: Guid = Guid(0xa6612fb6, 0x7688, 0x4ace, [0x95, 0xfb, 0x35, 0x95, 0x38, 0xe7, 0xaa, 0x01]);
const IID_IPACKAGE_STATICS: Guid = Guid(0x4e534bdf, 0x2960, 0x4878, [0x97, 0xa4, 0x96, 0x24, 0xde, 0xb7, 0x2f, 0x2d]);

unsafe fn give(out: *mut *mut c_void, s: &str) -> Hr {
    *out = std::mem::ManuallyDrop::new(HString::new(s)).0;
    S_OK
}
unsafe extern "system" fn display_name(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "Apple Music") }
unsafe extern "system" fn publisher(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "Apple Inc.") }
unsafe extern "system" fn description(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "Apple Music") }
unsafe extern "system" fn logo(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    #[link(name = "runtimeobject")]
    extern "system" { fn RoGetActivationFactory(c: *mut c_void, iid: *const Guid, out: *mut *mut Obj) -> Hr; }
    #[link(name = "kernel32")]
    extern "system" { fn GetModuleFileNameW(m: *mut c_void, b: *mut u16, n: u32) -> u32; }
    const IID_URI_FACTORY: Guid = Guid(0x44a9796f, 0x723e, 0x4fdf, [0xa2, 0x18, 0x03, 0x3e, 0x75, 0xb0, 0xc0, 0x84]);
    *out = std::ptr::null_mut();
    let mut b = [0u16; 520];
    let n = GetModuleFileNameW(std::ptr::null_mut(), b.as_mut_ptr(), 520) as usize;
    let exe = String::from_utf16_lossy(&b[..n]);
    let dir = exe.rsplit_once('\\').map_or("", |p| p.0).replace('\\', "/");
    let mut f = std::ptr::null_mut();
    let hr = RoGetActivationFactory(HString::new("Windows.Foundation.Uri").0, &IID_URI_FACTORY, &mut f);
    if hr < 0 { return hr; }
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut *mut Obj) -> Hr>(f, 6)(f, HString::new(&format!("file:///{dir}/Images/StoreLogo.scale-100.png")).0, out);
    release(f);
    hr
}
unsafe extern "system" fn no(_: *mut Obj, out: *mut u8) -> Hr { *out = 0; S_OK }

static P2_VTBL: Vtbl<13> = Vtbl([
    t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    display_name as *const (), publisher as *const (), description as *const (), logo as *const (),
    no as *const (), no as *const (), no as *const (),
]);

const IID_PACKAGE_ID: Guid = Guid(0x1adb665e, 0x37c7, 0x4790, [0x99, 0x80, 0xdd, 0x7a, 0xe7, 0x4e, 0x8b, 0xb2]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
unsafe extern "system" fn id_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_PACKAGE_ID || i == IID_AGILE { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn id_name(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "AppleInc.AppleMusicWin") }
unsafe extern "system" fn id_version(_: *mut Obj, v: *mut [u16; 4]) -> Hr { *v = [1, 1540, 23041, 0]; S_OK }
unsafe extern "system" fn id_arch(_: *mut Obj, a: *mut i32) -> Hr { *a = 9; S_OK }
unsafe extern "system" fn id_resource(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "") }
unsafe extern "system" fn id_publisher(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "CN=5BD5593D-A41B-4F89-884E-B4F3E0FBAA75") }
unsafe extern "system" fn id_publisher_id(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "nzyj5cx40ttqa") }
unsafe extern "system" fn id_full(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "AppleInc.AppleMusicWin_1.1540.23041.0_x64__nzyj5cx40ttqa") }
unsafe extern "system" fn id_family(_: *mut Obj, out: *mut *mut c_void) -> Hr { give(out, "AppleInc.AppleMusicWin_nzyj5cx40ttqa") }
static ID_VTBL: Vtbl<14> = Vtbl([
    id_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    id_name as *const (), id_version as *const (), id_arch as *const (), id_resource as *const (),
    id_publisher as *const (), id_publisher_id as *const (), id_full as *const (), id_family as *const (),
]);
static PACKAGE_ID: Obj = Obj { vtbl: ID_VTBL.0.as_ptr() };
unsafe extern "system" fn get_id(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = &PACKAGE_ID as *const Obj as *mut Obj; S_OK }

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let fac = wine_factory("windows.applicationmodel.dll", class);
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let st = if fac.is_null() { std::ptr::null_mut() } else { qi(fac, &IID_IPACKAGE_STATICS) };
        if st.is_null() { crate::diag::trace("Package statics unavailable"); return; }
        let mut p = std::ptr::null_mut();
        if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(st, 6)(st, &mut p) >= 0 && !p.is_null() {
            add_interface(p, &[IID_IPACKAGE], IID_IPACKAGE2, &P2_VTBL.0);
            let ip = qi(p, &IID_IPACKAGE);
            if !ip.is_null() { patch_vtbl(ip, 6, get_id as *const ()); release(ip); }
            release(p);
        }
        release(st);
    });
    fac
}
