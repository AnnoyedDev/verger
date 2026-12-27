#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut u8;
    fn GetModuleFileNameW(m: *mut u8, buf: *mut u16, n: u32) -> u32;
}

const FIBER_UNLINK: usize = 0x267e98;
const EXPECTED: [u8; 13] = [0x48, 0x3b, 0x0a, 0x74, 0x50, 0x48, 0x8d, 0x05, 0xdc, 0xc7, 0xcc, 0x00, 0x48];
const FIX: [u8; 13] = [0x48, 0x3b, 0x0a, 0x74, 0x50, 0x48, 0x8b, 0x3a, 0x48, 0x85, 0xff, 0x75, 0x48];
const TAIL: [u8; 5] = [0xe9, 0x88, 0x00, 0x00, 0x00];

pub fn install() {
    unsafe {
        let mut buf = [0u16; 520];
        let n = GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), 520) as usize;
        if !String::from_utf16_lossy(&buf[..n]).to_ascii_lowercase().ends_with("amplibraryagent.exe") { return; }
        let site = GetModuleHandleW(std::ptr::null()).add(FIBER_UNLINK);
        if std::slice::from_raw_parts(site, 13) != EXPECTED {
            crate::diag::trace("agent fiber fix: unknown AMPLibraryAgent.exe build, left alone");
            return;
        }
        crate::diag::patch(site.add(13), &TAIL);
        crate::diag::patch(site, &FIX);
        crate::diag::trace("agent fiber fix installed");
    }
}
