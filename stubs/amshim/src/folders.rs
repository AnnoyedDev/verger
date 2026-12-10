use std::ffi::c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(n: *const u16) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, n: *const u8) -> *mut c_void;
}

const REDIRECTION_FLAGS: u32 = 0x10000 | 0x20000 | 0x40000 | 0x80000;

#[export_name = "SHGetKnownFolderPath"]
pub unsafe extern "system" fn sh_get_known_folder_path(id: *const c_void, flags: u32, token: *mut c_void, out: *mut *mut u16) -> i32 {
    type F = unsafe extern "system" fn(*const c_void, u32, *mut c_void, *mut *mut u16) -> i32;
    let n: Vec<u16> = "shell32.dll\0".encode_utf16().collect();
    let f = GetProcAddress(LoadLibraryW(n.as_ptr()), b"SHGetKnownFolderPath\0".as_ptr());
    if f.is_null() { return 0x8000_4005u32 as i32; }
    std::mem::transmute::<*mut c_void, F>(f)(id, flags & !REDIRECTION_FLAGS, token, out)
}

#[export_name = "CreateWindowExW"]
pub unsafe extern "system" fn create_window_ex_w(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
    parent: *mut c_void, menu: *mut c_void, inst: *mut c_void, param: *mut c_void) -> *mut c_void {
    type F = unsafe extern "system" fn(u32, *const u16, *const u16, u32, i32, i32, i32, i32, *mut c_void, *mut c_void, *mut c_void, *mut c_void) -> *mut c_void;
    static REAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let real = *REAL.get_or_init(|| { let n: Vec<u16> = "user32.dll\0".encode_utf16().collect(); GetProcAddress(LoadLibraryW(n.as_ptr()), b"CreateWindowExW\0".as_ptr()) as usize });
    let name_of = |c: *const u16| if c as usize > 0xffff {
        let n = (0..).take_while(|&i| *c.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(c, n))
    } else { String::new() };
    let cls = name_of(class);
    let is_caption = cls == "ReunionWindowingCaptionControls";
    let h = std::mem::transmute::<usize, F>(real)(if is_caption { ex | 0x4 } else { ex }, class, name, style, x, y, w, h, parent, menu, inst, param);
    if !h.is_null() && cls == "InputSiteWindowClass" {
        #[link(name = "user32")]
        extern "system" {
            fn GetWindowLongW(h: *mut c_void, i: i32) -> i32;
            fn SetWindowLongW(h: *mut c_void, i: i32, v: i32) -> i32;
            fn SetWindowPos(h: *mut c_void, after: *mut c_void, x: i32, y: i32, cx: i32, cy: i32, f: u32) -> i32;
        }
        SetWindowLongW(h, -16, GetWindowLongW(h, -16) & !0x00C0_0000);
        SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, 0x37);
        crate::pointer::site_created(h as usize);
    }
    if !h.is_null() && cls == "WinUIDesktopWin32WindowClass" { hook_minimize(); }
    h
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(id: i32, f: unsafe extern "system" fn(i32, usize, isize) -> isize, m: *mut c_void, tid: u32) -> *mut c_void;
    fn CallNextHookEx(h: *mut c_void, code: i32, w: usize, l: isize) -> isize;
    fn IsIconic(h: usize) -> i32;
    fn PostMessageW(h: usize, msg: u32, w: usize, l: isize) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetCurrentThreadId() -> u32; }

static MINIMIZED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WOKEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const WOKEN_MARK: isize = -1;

unsafe fn hook_minimize() {
    static THREADS: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
    let tid = GetCurrentThreadId();
    let mut t = THREADS.lock().unwrap();
    if t.contains(&tid) { return; }
    SetWindowsHookExW(5, minimize_cbt, std::ptr::null_mut(), tid);
    SetWindowsHookExW(3, minimize_wake, std::ptr::null_mut(), tid);
    t.push(tid);
}

unsafe extern "system" fn minimize_cbt(code: i32, w: usize, l: isize) -> isize {
    use std::sync::atomic::Ordering::Relaxed;
    match code {
        1 if matches!(l, 2 | 6 | 7 | 11) => MINIMIZED.store(w, Relaxed),
        8 if w & 0xfff0 == 0xf120 && l == 0 => {
            let h = MINIMIZED.load(Relaxed);
            if h != 0 && IsIconic(h) != 0 { return 1; }
        }
        8 if w & 0xfff0 == 0xf120 && l == WOKEN_MARK && IsIconic(WOKEN.swap(0, Relaxed)) == 0 => return 1,
        _ => {}
    }
    CallNextHookEx(std::ptr::null_mut(), code, w, l)
}

unsafe extern "system" fn minimize_wake(code: i32, w: usize, l: isize) -> isize {
    use std::sync::atomic::Ordering::Relaxed;
    if code == 0 && w == 1 {
        let m = &*(l as *const [usize; 2]);
        if m[1] as u32 == 0x50 && m[0] != 0 && MINIMIZED.compare_exchange(m[0], 0, Relaxed, Relaxed).is_ok() && IsIconic(m[0]) != 0 {
            WOKEN.store(m[0], Relaxed);
            PostMessageW(m[0], 0x112, 0xf120, WOKEN_MARK);
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, w, l)
}

#[export_name = "OpenThemeData"]
pub unsafe extern "system" fn open_theme_data(hwnd: *mut c_void, classes: *const u16) -> *mut c_void {
    type F = unsafe extern "system" fn(*mut c_void, *const u16) -> *mut c_void;
    static REAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let real: F = std::mem::transmute(*REAL.get_or_init(|| { let n: Vec<u16> = "uxtheme.dll\0".encode_utf16().collect(); GetProcAddress(LoadLibraryW(n.as_ptr()), b"OpenThemeData\0".as_ptr()) as usize }));
    let t = real(hwnd, classes);
    if !t.is_null() || classes.is_null() { return t; }
    let n = (0..).take_while(|&i| *classes.add(i) != 0).count();
    if !String::from_utf16_lossy(std::slice::from_raw_parts(classes, n)).split(';').any(|c| c.eq_ignore_ascii_case("DWMWINDOW")) { return t; }
    let w: Vec<u16> = "WINDOW\0".encode_utf16().collect();
    real(hwnd, w.as_ptr())
}
