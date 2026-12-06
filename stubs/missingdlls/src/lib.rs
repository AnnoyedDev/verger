use std::ffi::c_void;

const NTE_NOT_SUPPORTED: i32 = 0x8009_0029u32 as i32;

#[no_mangle]
pub extern "system" fn WebAuthNAuthenticatorGetAssertion(
    _hwnd: *mut c_void, _rp: *const u16, _data: *const c_void, _opts: *const c_void, out: *mut *mut c_void,
) -> i32 {
    if !out.is_null() { unsafe { *out = std::ptr::null_mut() }; }
    NTE_NOT_SUPPORTED
}

#[no_mangle]
pub extern "system" fn WebAuthNFreeAssertion(_a: *mut c_void) {}

#[no_mangle]
pub extern "system" fn WebAuthNGetApiVersionNumber() -> u32 { 1 }

#[no_mangle]
pub extern "system" fn WebAuthNIsUserVerifyingPlatformAuthenticatorAvailable(out: *mut i32) -> i32 {
    if !out.is_null() { unsafe { *out = 0 }; }
    0
}

const HRESULT_ELEMENT_NOT_FOUND: i32 = 0x8007_0490u32 as i32;

#[no_mangle]
pub extern "system" fn MappingGetServices(_opts: *const c_void, services: *mut *mut c_void, count: *mut u32) -> i32 {
    unsafe {
        if !services.is_null() { *services = std::ptr::null_mut(); }
        if !count.is_null() { *count = 0; }
    }
    HRESULT_ELEMENT_NOT_FOUND
}

#[no_mangle]
pub extern "system" fn MappingFreeServices(_services: *mut c_void) -> i32 { 0 }

#[no_mangle]
pub extern "system" fn MappingRecognizeText(
    _svc: *mut c_void, _text: *const u16, _len: u32, _index: u32, _opts: *const c_void, _bag: *mut c_void,
) -> i32 { HRESULT_ELEMENT_NOT_FOUND }

#[no_mangle]
pub extern "system" fn MappingFreePropertyBag(_bag: *mut c_void) -> i32 { 0 }

pub fn well_formed(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let Some(first) = parts.next() else { return false };
    let first_ok = first.chars().all(|c| c.is_ascii_alphabetic())
        && ((2..=8).contains(&first.len()) || first.eq_ignore_ascii_case("x") || first.eq_ignore_ascii_case("i"));
    first_ok && parts.all(|p| (1..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[no_mangle]
pub unsafe extern "system" fn IsWellFormedTag(tag: *const u16) -> i32 {
    if tag.is_null() { return 0; }
    let n = (0..).take_while(|&i| *tag.add(i) != 0).count();
    well_formed(&String::from_utf16_lossy(std::slice::from_raw_parts(tag, n))) as i32
}

#[cfg(test)]
mod tests {
    #[test]
    fn tags() {
        for t in ["en", "en-US", "zh-Hant-TW", "sr-Latn-RS", "x-private", "de-CH-1996", "fil-PH"] { assert!(super::well_formed(t), "{t}"); }
        for t in ["", "e", "en-", "en--US", "en_US", "toolongtag", "en-abcdefghi", "1a-US"] { assert!(!super::well_formed(t), "{t}"); }
    }
}
