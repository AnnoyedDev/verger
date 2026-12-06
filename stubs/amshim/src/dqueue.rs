use crate::com::*;
use std::ffi::c_void;
use std::sync::Mutex;

const IID_STATICS: Guid = Guid(0x0a6c98e0, 0x5198, 0x49a2, [0xa3, 0x13, 0x3f, 0x70, 0xd1, 0xf1, 0x3c, 0x27]);
const IID_CONTROLLER: Guid = Guid(0x22f34e66, 0x50db, 0x4e36, [0xa9, 0x8d, 0x61, 0xc0, 0x1b, 0x38, 0x4d, 0x20]);
const IID_QUEUE: Guid = Guid(0x603e88e4, 0xa338, 0x4ffe, [0xa4, 0x57, 0xa5, 0xcf, 0xb9, 0xce, 0xb8, 0x99]);
const IID_QUEUE2: Guid = Guid(0xc822c647, 0x30ef, 0x506e, [0xbd, 0x1e, 0xa6, 0x47, 0xae, 0x66, 0x75, 0xff]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const WM_RUN: u32 = 0x8000 + 0x3a2;

#[repr(C)]
struct Msg { hwnd: usize, message: u32, wparam: usize, lparam: isize, time: u32, pt: [i32; 2] }
#[link(name = "user32")]
extern "system" {
    fn GetMessageW(m: *mut Msg, h: usize, a: u32, b: u32) -> i32;
    fn PeekMessageW(m: *mut Msg, h: usize, a: u32, b: u32, remove: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostThreadMessageW(tid: u32, msg: u32, w: usize, l: isize) -> i32;
    fn PostMessageW(h: usize, msg: u32, w: usize, l: isize) -> i32;
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: usize, inst: usize, param: usize) -> usize;
    fn DefWindowProcW(h: usize, m: u32, w: usize, l: isize) -> isize;
}
#[link(name = "kernel32")]
extern "system" { fn GetCurrentThreadId() -> u32; fn GetLastError() -> u32; }

#[repr(C)]
struct Queue { vtbl: *const *const (), controller: *const *const (), queue2: *const *const (), tid: u32, hwnd: usize }
static QUEUES: Mutex<Vec<usize>> = Mutex::new(Vec::new());

pub fn for_current_thread() -> *mut Obj {
    let tid = unsafe { GetCurrentThreadId() };
    QUEUES.lock().unwrap().iter().find(|&&q| unsafe { (*(q as *mut Queue)).tid } == tid).map_or(std::ptr::null_mut(), |&q| q as *mut Obj)
}

unsafe fn queue_of(o: *mut Obj, face: usize) -> *mut Queue { (o as *mut *const *const ()).sub(face) as *mut Queue }
unsafe fn qi_face(q: *mut Queue, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_QUEUE || i == IID_AGILE { q as *mut Obj }
        else if i == IID_CONTROLLER { std::ptr::addr_of_mut!((*q).controller) as *mut Obj }
        else if i == IID_QUEUE2 { std::ptr::addr_of_mut!((*q).queue2) as *mut Obj }
        else { crate::diag::trace(&format!("DispatcherQueue: no interface {:08x}", i.0)); std::ptr::null_mut() };
    if (*out).is_null() { E_NOINTERFACE } else { S_OK }
}

unsafe extern "system" fn q_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { qi_face(queue_of(o, 0), iid, out) }
unsafe extern "system" fn q_enqueue(o: *mut Obj, handler: *mut Obj, ok: *mut u8) -> Hr {
    if handler.is_null() { return E_INVALIDARG; }
    slot::<unsafe extern "system" fn(*mut Obj) -> u32>(handler, 1)(handler);
    let q = queue_of(o, 0);
    let posted = if (*q).hwnd != 0 { PostMessageW((*q).hwnd, WM_RUN, handler as usize, 0) } else { PostThreadMessageW((*q).tid, WM_RUN, handler as usize, 0) } != 0;
    if !posted { crate::diag::trace(&format!("DispatcherQueue: post to thread {:#x} failed, error {}", (*queue_of(o, 0)).tid, GetLastError())); release(handler); }
    if !ok.is_null() { *ok = posted as u8; }
    S_OK
}
unsafe extern "system" fn q_enqueue_prio(o: *mut Obj, _prio: i32, handler: *mut Obj, ok: *mut u8) -> Hr { q_enqueue(o, handler, ok) }
unsafe extern "system" fn q_timer(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    crate::diag::trace("DispatcherQueue.CreateTimer not implemented");
    *out = std::ptr::null_mut();
    E_NOTIMPL
}
unsafe extern "system" fn q_add_event(_: *mut Obj, _h: *mut Obj, token: *mut i64) -> Hr { *token = 1; S_OK }
unsafe extern "system" fn q_remove_event(_: *mut Obj, _token: i64) -> Hr { S_OK }
static QUEUE_VTBL: Vtbl<13> = Vtbl([
    q_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    q_timer as *const (), q_enqueue as *const (), q_enqueue_prio as *const (),
    q_add_event as *const (), q_remove_event as *const (), q_add_event as *const (), q_remove_event as *const (),
]);

unsafe extern "system" fn q2_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { qi_face(queue_of(o, 2), iid, out) }
unsafe extern "system" fn q2_has_access(o: *mut Obj, out: *mut u8) -> Hr { *out = ((*queue_of(o, 2)).tid == GetCurrentThreadId()) as u8; S_OK }
static QUEUE2_VTBL: Vtbl<7> = Vtbl([
    q2_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    q2_has_access as *const (),
]);

unsafe extern "system" fn c_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { qi_face(queue_of(o, 1), iid, out) }
unsafe extern "system" fn c_queue(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = queue_of(o, 1) as *mut Obj; S_OK }
unsafe extern "system" fn c_shutdown(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    PostThreadMessageW((*queue_of(o, 1)).tid, 0x12, 0, 0);
    crate::diag::trace("DispatcherQueueController.ShutdownQueueAsync: no IAsyncAction returned");
    *out = std::ptr::null_mut();
    E_NOTIMPL
}
static CONTROLLER_VTBL: Vtbl<8> = Vtbl([
    c_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    c_queue as *const (), c_shutdown as *const (),
]);

unsafe fn run(h: *mut Obj) {
    let hr = slot::<unsafe extern "system" fn(*mut Obj) -> Hr>(h, 3)(h);
    if hr < 0 { crate::diag::trace(&format!("DispatcherQueue handler failed {hr:#x}")); }
    release(h);
}

#[repr(C)]
struct WndClass { style: u32, proc_: unsafe extern "system" fn(usize, u32, usize, isize) -> isize, cls: i32, wnd: i32, inst: usize, icon: usize, cursor: usize, brush: usize, menu: *const u16, name: *const u16 }
unsafe extern "system" fn wndproc(h: usize, m: u32, w: usize, l: isize) -> isize {
    if m == WM_RUN { run(w as *mut Obj); return 0; }
    DefWindowProcW(h, m, w, l)
}

unsafe fn current_thread_queue() -> *mut Queue {
    let q = for_current_thread();
    if !q.is_null() { return q as *mut Queue; }
    let name: Vec<u16> = "AmshimDispatcherQueue\0".encode_utf16().collect();
    static CLASS: std::sync::Once = std::sync::Once::new();
    CLASS.call_once(|| { RegisterClassW(&WndClass { style: 0, proc_: wndproc, cls: 0, wnd: 0, inst: 0, icon: 0, cursor: 0, brush: 0, menu: std::ptr::null(), name: name.as_ptr() }); });
    let hwnd = CreateWindowExW(0, name.as_ptr(), name.as_ptr(), 0, 0, 0, 0, 0, -3  , 0, 0, 0);
    if hwnd == 0 { return std::ptr::null_mut(); }
    let q = Box::into_raw(Box::new(Queue {
        vtbl: QUEUE_VTBL.0.as_ptr(), controller: CONTROLLER_VTBL.0.as_ptr(), queue2: QUEUE2_VTBL.0.as_ptr(), tid: GetCurrentThreadId(), hwnd,
    }));
    QUEUES.lock().unwrap().push(q as usize);
    q
}

#[no_mangle]
pub unsafe extern "system" fn CreateDispatcherQueueController(options: *const [u32; 3], out: *mut *mut Obj) -> Hr {
    if options.is_null() || out.is_null() { return E_INVALIDARG; }
    match (*options)[1] {
        1 => create_dedicated(std::ptr::null_mut(), out),
        2 => {
            let q = current_thread_queue();
            *out = if q.is_null() { std::ptr::null_mut() } else { std::ptr::addr_of_mut!((*q).controller) as *mut Obj };
            if q.is_null() { E_FAIL } else { S_OK }
        }
        _ => { *out = std::ptr::null_mut(); E_INVALIDARG }
    }
}

mod statics {
    use crate::com::*;
    use crate::http::{c_addref, c_qi, c_release, fvt, static_factory, vt, Factory};
    const IID_QUEUE_STATICS: Guid = Guid(0xa96d83d7, 0x9371, 0x4517, [0x92, 0x45, 0xd0, 0x82, 0x4a, 0xc1, 0x2c, 0x74]);
    unsafe extern "system" fn get_for_current_thread(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = super::for_current_thread(); S_OK }
    unsafe extern "system" fn act_none(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); E_NOTIMPL }
    static F0: Vtbl<7> = fvt!(7, 0; act_none);
    static F1: Vtbl<7> = fvt!(7, 1; get_for_current_thread);
    pub unsafe fn factory() -> *mut Obj {
        static IIDS: [(Guid, usize); 2] = [(IID_IACTIVATIONFACTORY, 0), (IID_QUEUE_STATICS, 1)];
        static CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        static_factory(&CELL, &[F0.0.as_ptr(), F1.0.as_ptr()], &IIDS)
    }
}
pub use statics::factory as queue_statics_factory;

unsafe extern "system" fn create_dedicated(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    let (tx, rx) = std::sync::mpsc::channel::<usize>();
    std::thread::spawn(move || unsafe {
        let mut m = std::mem::zeroed::<Msg>();
        PeekMessageW(&mut m, 0, 0, 0, 0);
        let q = Box::into_raw(Box::new(Queue {
            vtbl: QUEUE_VTBL.0.as_ptr(), controller: CONTROLLER_VTBL.0.as_ptr(), queue2: QUEUE2_VTBL.0.as_ptr(), tid: GetCurrentThreadId(), hwnd: 0,
        })) as usize;
        QUEUES.lock().unwrap().push(q);
        let _ = tx.send(q);
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if m.hwnd == 0 && m.message == WM_RUN {
                run(m.wparam as *mut Obj);
                continue;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    });
    let Ok(q) = rx.recv() else { *out = std::ptr::null_mut(); return E_FAIL };
    *out = std::ptr::addr_of_mut!((*(q as *mut Queue)).controller) as *mut Obj;
    S_OK
}

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let f = wine_factory("coremessaging.dll", class);
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !f.is_null() {
        ONCE.call_once(|| {
            let s = qi(f, &IID_STATICS);
            if !s.is_null() { patch_vtbl(s, 6, create_dedicated as *const ()); release(s); }
        });
    }
    f
}
