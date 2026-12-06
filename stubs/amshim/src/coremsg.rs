use std::ffi::c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
}

type CreateSession = unsafe extern "system" fn(flags: u32, out: *mut *mut c_void) -> i32;

#[no_mangle]
pub unsafe extern "system" fn CoreUICreate(out: *mut *mut c_void) -> i32 {
    let name: Vec<u16> = "CoreMessagingXP.dll\0".encode_utf16().collect();
    let m = LoadLibraryW(name.as_ptr());
    let f = if m.is_null() { std::ptr::null_mut() } else { GetProcAddress(m, b"CoreMsgCreateSession\0".as_ptr()) };
    if f.is_null() { return 0x8007_007Eu32 as i32; }
    std::mem::transmute::<*mut c_void, CreateSession>(f)(0, out)
}

#[no_mangle]
pub extern "system" fn VisualDiagnosticsPort_Register(_name: *const u16, _cb: *mut c_void, _ctx: *mut c_void) -> i32 { 0 }

#[no_mangle]
pub extern "system" fn VisualDiagnosticsPort_Unregister(_name: *const u16) -> i32 { 0 }

#[no_mangle]
pub extern "system" fn IsShellManagedWindow(_hwnd: *mut c_void) -> i32 { 0 }

#[no_mangle]
pub unsafe extern "system" fn GetWindowBand(_hwnd: *mut c_void, band: *mut u32) -> i32 {
    if band.is_null() { return 0; }
    *band = 1;
    1
}

#[no_mangle]
pub unsafe extern "system" fn GetDispatcherQueueForCurrentThread(out: *mut *mut c_void) -> i32 {
    if out.is_null() { return 0x8000_4003u32 as i32; }
    *out = crate::dqueue::for_current_thread() as *mut c_void;
    0
}

#[no_mangle]
pub extern "system" fn SetWindowCompositionAttribute(_hwnd: *mut c_void, _data: *mut c_void) -> i32 { 1 }

#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(h: *mut c_void) -> i32;
}

#[no_mangle]
pub unsafe extern "system" fn NtCreateCompositionInputSink(params: *const c_void, out: *mut *mut c_void) -> i32 {
    if out.is_null() || params.is_null() { return 0xC000_000Du32 as i32; }
    *out = crate::pointer::new_sink(*(params as *const usize).add(2));
    0
}

#[no_mangle]
pub unsafe extern "system" fn NtCloseCompositionInputSink(h: *mut c_void) -> i32 {
    if !h.is_null() { CloseHandle(h); }
    0
}
