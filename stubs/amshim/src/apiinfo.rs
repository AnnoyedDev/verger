pub fn type_present(ty: &str, registered: impl Fn(&str) -> bool, winmd: impl Fn(&str) -> Option<Vec<u8>>) -> bool {
    ty.starts_with("Microsoft.") || (ty.starts_with("AMP.") && in_winmd(ty, winmd)) || (ty.starts_with("Windows.") && registered(ty))
}

fn in_winmd(ty: &str, winmd: impl Fn(&str) -> Option<Vec<u8>>) -> bool {
    let Some((mut ns, name)) = ty.rsplit_once('.') else { return false };
    let needle = [&[0u8][..], name.as_bytes(), &[0]].concat();
    loop {
        if let Some(b) = winmd(ns) { return b.windows(needle.len()).any(|w| w == needle); }
        match ns.rsplit_once('.') { Some((p, _)) => ns = p, None => return true }
    }
}

#[cfg(windows)]
mod imp {
    use crate::com::*;
    use std::ffi::c_void;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(k: isize, sub: *const u16, opt: u32, sam: u32, out: *mut isize) -> i32;
        fn RegCloseKey(k: isize) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn OutputDebugStringA(s: *const u8);
    }

    fn registered(ty: &str) -> bool {
        let w: Vec<u16> = format!("Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\{ty}").encode_utf16().chain([0]).collect();
        let mut k = 0;
        let ok = unsafe { RegOpenKeyExW(0x8000_0002u32 as i32 as isize, w.as_ptr(), 0, 0x20019, &mut k) } == 0;
        if ok { unsafe { RegCloseKey(k) }; }
        ok
    }

    unsafe fn answer(what: &str, ty: *mut c_void, out: *mut u8) -> Hr {
        let name = hstring_to_string(ty);
        static SEEN: std::sync::Mutex<Vec<(String, bool)>> = std::sync::Mutex::new(Vec::new());
        let cached = SEEN.lock().unwrap().iter().find(|e| e.0 == name).map(|e| e.1);
        let yes = cached.unwrap_or_else(|| {
            let y = super::type_present(&name, registered, |ns| std::fs::read(std::env::current_exe().ok()?.with_file_name(format!("{ns}.winmd"))).ok());
            SEEN.lock().unwrap().push((name.clone(), y));
            y
        });
        if std::env::var_os("AMSHIM_TRACE").is_some() {
            OutputDebugStringA(format!("AMSHIM ApiInformation.{what}({name}) = {yes}\n\0").as_ptr());
        }
        if out.is_null() { return 0x8000_4003u32 as i32; }
        *out = yes as u8;
        S_OK
    }

    unsafe extern "system" fn is_type(_: *mut Obj, t: *mut c_void, out: *mut u8) -> Hr { answer("IsTypePresent", t, out) }
    unsafe extern "system" fn is_member(_: *mut Obj, t: *mut c_void, _m: *mut c_void, out: *mut u8) -> Hr { answer("Is*Present", t, out) }
    unsafe extern "system" fn is_method_arity(_: *mut Obj, t: *mut c_void, _m: *mut c_void, _n: u32, out: *mut u8) -> Hr {
        answer("IsMethodPresentWithArity", t, out)
    }

    const IID_STATICS: Guid = Guid(0x997439fe, 0xf681, 0x4a11, [0xb4, 0x16, 0xc1, 0x3a, 0x47, 0xe8, 0xba, 0x36]);

    pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
        let fac = wine_factory("wintypes.dll", class);
        static PATCH: std::sync::Once = std::sync::Once::new();
        PATCH.call_once(|| {
            let s = if fac.is_null() { std::ptr::null_mut() } else { qi(fac, &IID_STATICS) };
            if s.is_null() { return; }
            patch_vtbl(s, 6, is_type as *const ());
            patch_vtbl(s, 7, is_member as *const ());
            patch_vtbl(s, 8, is_method_arity as *const ());
            for i in 9..=13 { patch_vtbl(s, i, is_member as *const ()); }
            release(s);
        });
        fac
    }
}
#[cfg(windows)]
pub use imp::factory;

#[cfg(test)]
mod tests {
    #[test]
    fn presence() {
        let reg = |t: &str| t == "Windows.UI.ViewManagement.UISettings";
        let md = |ns: &str| (ns == "AMP.UI.Controls").then(|| b"\0AMP.UI.Controls\0Navigator\0CDPTemplate\0".to_vec());
        assert!(super::type_present("Microsoft.UI.Xaml.Controls.InfoBar", reg, md));
        assert!(super::type_present("Windows.UI.ViewManagement.UISettings", reg, md));
        assert!(!super::type_present("Windows.UI.Shell.TaskbarManager", reg, md));
        assert!(!super::type_present("Contoso.Thing", reg, md));
        assert!(super::type_present("AMP.UI.Controls.Navigator", reg, md));
        assert!(!super::type_present("AMP.UI.Controls.CDP", reg, md));
        assert!(super::type_present("AMP.Other.Thing", reg, md));
    }
}
