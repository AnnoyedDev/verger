pub fn mui_form(list: &str, delim: char) -> Vec<u16> {
    let mut out = Vec::new();
    for l in list.split(delim).map(str::trim).filter(|l| !l.is_empty()) {
        out.extend(l.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

#[cfg(windows)]
mod imp {
    use crate::com::*;
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserPreferredUILanguages(flags: u32, n: *mut u32, buf: *mut u16, len: *mut u32) -> i32;
    }
    #[link(name = "runtimeobject")]
    extern "system" {
        fn WindowsCreateString(s: *const u16, n: u32, out: *mut *mut c_void) -> Hr;
    }

    fn user_languages(delim: char) -> String {
        let (mut n, mut len) = (0u32, 0u32);
        let mut buf = vec![0u16; 512];
        len = buf.len() as u32;
        let ok = unsafe { GetUserPreferredUILanguages(8, &mut n, buf.as_mut_ptr(), &mut len) } != 0;
        let langs: Vec<String> = if ok {
            buf[..len as usize].split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
        } else { vec![] };
        if langs.is_empty() { "en-US".into() } else { langs.join(&delim.to_string()) }
    }

    unsafe fn put(out: *mut *mut c_void, w: &[u16]) -> Hr {
        if out.is_null() { return 0x8000_4003u32 as i32; }
        WindowsCreateString(w.as_ptr(), w.len() as u32, out)
    }

    #[no_mangle]
    pub unsafe extern "system" fn GetApplicationLanguages(_app: *mut c_void, delim: u16, out: *mut *mut c_void) -> Hr {
        let d = char::from_u32(delim as u32).unwrap_or(';');
        put(out, &user_languages(d).encode_utf16().collect::<Vec<_>>())
    }

    #[no_mangle]
    pub unsafe extern "system" fn LanguageListAsMuiForm(delim: u16, list: *mut c_void, _flags: u32, out: *mut *mut c_void) -> Hr {
        let d = char::from_u32(delim as u32).unwrap_or(';');
        put(out, &super::mui_form(&hstring_to_string(list), d))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn mui() {
        let w: Vec<u16> = "fr-FR\0en-US\0\0".encode_utf16().collect();
        assert_eq!(super::mui_form("fr-FR;en-US", ';'), w);
        assert_eq!(super::mui_form("", ';'), vec![0]);
    }
}
