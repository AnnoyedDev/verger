use crate::com::*;
use crate::extend::{add_interface, t_addref, t_qi, t_release};
use std::ffi::c_void;

const IID_IUISETTINGS6: Guid = Guid(0xaef19bd7, 0xfe31, 0x5a04, [0xad, 0xa4, 0x46, 0x9a, 0xae, 0xc6, 0xdf, 0xa9]);
const IID_IUISETTINGS: [Guid; 5] = [
    Guid(0x85361600, 0x1c63, 0x4627, [0xbc, 0xb1, 0x3a, 0x89, 0xe0, 0xbc, 0x9c, 0x55]),
    Guid(0xbad82401, 0x2721, 0x44f9, [0xbb, 0x91, 0x2b, 0xb2, 0x28, 0xbe, 0x44, 0x2f]),
    Guid(0x03021be4, 0x5254, 0x4781, [0x81, 0x94, 0x51, 0x68, 0xf7, 0xd0, 0x6d, 0x7b]),
    Guid(0x52bb3002, 0x919b, 0x4d6b, [0x9b, 0x78, 0x8d, 0xd6, 0x6f, 0xf4, 0xb9, 0x3b]),
    Guid(0x5349d588, 0x0cb5, 0x5f05, [0xbd, 0x34, 0x70, 0x6b, 0x32, 0x31, 0xf0, 0xbd]),
];

unsafe extern "system" fn s6_add(_: *mut Obj, _handler: *mut c_void, token: *mut i64) -> Hr {
    if !token.is_null() { *token = 1; }
    S_OK
}
unsafe extern "system" fn s6_remove(_: *mut Obj, _token: i64) -> Hr { S_OK }

static S6_VTBL: Vtbl<10> = Vtbl([
    t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    s6_add as *const (), s6_remove as *const (), s6_add as *const (), s6_remove as *const (),
]);

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let fac = wine_factory("windows.ui.dll", class);
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut s = std::ptr::null_mut();
        if fac.is_null() || slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(fac, 6)(fac, &mut s) < 0 || s.is_null() { return; }
        add_interface(s, &IID_IUISETTINGS, IID_IUISETTINGS6, &S6_VTBL.0);
        release(s);
    });
    fac
}

#[link(name = "advapi32")]
extern "system" { fn RegGetValueW(k: isize, sub: *const u16, v: *const u16, f: u32, t: *mut u32, d: *mut c_void, n: *mut u32) -> i32; }

pub fn apps_dark() -> bool {
    static DARK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DARK.get_or_init(|| {
        let sub: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0".encode_utf16().collect();
        let val: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
        let (mut v, mut n) = (1u32, 4u32);
        unsafe { RegGetValueW(-0x7fffffff, sub.as_ptr(), val.as_ptr(), 0x10, std::ptr::null_mut(), &mut v as *mut u32 as *mut c_void, &mut n) == 0 && v == 0 }
    })
}
