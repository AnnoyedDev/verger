use std::ffi::c_void;

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(k: isize, sub: *const u16, r: u32, class: *const u16, opt: u32, sam: u32,
                       sa: *const c_void, out: *mut isize, disp: *mut u32) -> i32;
}
const HKEY_CURRENT_USER: isize = 0x8000_0001u32 as i32 as isize;

unsafe fn wstr(p: *const u16) -> String {
    if (p as usize) < 0x10000 { return String::new(); }
    let n = (0..).take_while(|&i| *p.add(i) != 0).count();
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

#[no_mangle]
pub unsafe extern "system" fn GetAppContainerRegistryHandleFromName(
    family: *const u16, _token: *mut c_void, subkey: *const u16, sam: u32, out: *mut isize,
) -> i32 {
    if out.is_null() { return 0x8007_0057u32 as i32; }
    *out = 0;
    let mut path = format!(
        "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppContainer\\Storage\\{}",
        wstr(family)
    );
    let sub = wstr(subkey);
    if !sub.is_empty() { path = format!("{path}\\{sub}"); }
    let w: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let mut k = 0;
    let e = RegCreateKeyExW(HKEY_CURRENT_USER, w.as_ptr(), 0, std::ptr::null(), 0, sam, std::ptr::null(), &mut k, std::ptr::null_mut());
    if e != 0 { return (0x8007_0000u32 as i32) | e; }
    *out = k;
    0
}
