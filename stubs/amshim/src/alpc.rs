use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

type Ntstatus = i32;
pub const OK: Ntstatus = 0;
pub const TIMEOUT: Ntstatus = 0x102;
pub const BUFFER_TOO_SMALL: Ntstatus = 0xC000_0023u32 as i32;
pub const INVALID_HANDLE: Ntstatus = 0xC000_0008u32 as i32;
pub const INVALID_PARAMETER: Ntstatus = 0xC000_000Du32 as i32;
pub const NAME_NOT_FOUND: Ntstatus = 0xC000_0034u32 as i32;
pub const PORT_DISCONNECTED: Ntstatus = 0xC000_0037u32 as i32;
pub const CONNECTION_REFUSED: Ntstatus = 0xC000_0041u32 as i32;

pub const LPC_REQUEST: u16 = 1;
pub const LPC_REPLY: u16 = 2;
pub const LPC_DATAGRAM: u16 = 3;
pub const LPC_PORT_CLOSED: u16 = 5;
pub const LPC_CONNECTION_REQUEST: u16 = 10;
pub const LPC_CONNECTION_REPLY: u16 = 11;
pub const LPC_CONNECTION_REFUSED: u16 = 12;
pub const LPC_CONTINUATION_REQUIRED: u16 = 0x2000;

const MSGFLG_SYNC_REQUEST: u32 = 0x20000;
const SYNC_CONNECTION: u32 = 0x20000;
pub const HDR: usize = 40;

pub const ATTR_CONTEXT: u32 = 0x2000_0000;
const ATTR_SIZES: [(u32, usize); 7] = [
    (0x8000_0000, 24),
    (0x4000_0000, 32),
    (0x2000_0000, 32),
    (0x1000_0000, 24),
    (0x0800_0000, 24),
    (0x0400_0000, 8),
    (0x0200_0000, 8),
];

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct PortMessage {
    pub data_len: u16,
    pub total_len: u16,
    pub ty: u16,
    pub data_info_off: u16,
    pub pid: usize,
    pub tid: usize,
    pub msg_id: u32,
    pub pad: u32,
    pub callback: usize,
}
const _: () = assert!(std::mem::size_of::<PortMessage>() == HDR);

#[repr(C)]
pub struct ContextAttr {
    pub port_context: usize,
    pub message_context: usize,
    pub sequence: u32,
    pub message_id: u32,
    pub callback_id: u32,
}

#[repr(C)]
pub struct UnicodeString {
    len: u16,
    max: u16,
    buf: *const u16,
}

#[repr(C)]
pub struct ObjectAttributes {
    length: u32,
    root: *mut c_void,
    name: *const UnicodeString,
}

#[cfg(windows)]
fn trace(s: &str) { crate::diag::trace(s) }
#[cfg(not(windows))]
fn trace(_: &str) {}

#[cfg(windows)]
mod ev {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateEventW(a: *mut c_void, manual: i32, initial: i32, name: *const u16) -> *mut c_void;
        fn SetEvent(h: *mut c_void) -> i32;
        fn ResetEvent(h: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn DuplicateHandle(sp: *mut c_void, h: *mut c_void, tp: *mut c_void, out: *mut *mut c_void, access: u32, inherit: i32, opts: u32) -> i32;
        fn GetCurrentProcessId() -> u32;
        fn GetCurrentThreadId() -> u32;
    }
    #[link(name = "advapi32")]
    extern "system" {
        fn ImpersonateSelf(level: u32) -> i32;
    }
    pub fn create() -> usize { unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) as usize } }
    pub fn dup(h: usize) -> usize {
        let mut out = std::ptr::null_mut();
        unsafe { DuplicateHandle(GetCurrentProcess(), h as _, GetCurrentProcess(), &mut out, 0, 0, 2) };
        if out.is_null() { h } else { out as usize }
    }
    pub fn set(h: usize, on: bool) { unsafe { if on { SetEvent(h as _) } else { ResetEvent(h as _) }; } }
    pub fn impersonate_self() { unsafe { ImpersonateSelf(2) }; }
    pub fn ids() -> (usize, usize) { unsafe { (GetCurrentProcessId() as usize, GetCurrentThreadId() as usize) } }
}

#[cfg(not(windows))]
mod ev {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0x1000);
    pub fn create() -> usize { NEXT.fetch_add(4, Ordering::Relaxed) }
    pub fn dup(h: usize) -> usize { h + 2 }
    thread_local! { pub static LAST_SET: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
    pub fn set(h: usize, _: bool) { LAST_SET.with(|c| c.set(h)); }
    pub fn impersonate_self() {}
    pub fn ids() -> (usize, usize) { (1, 2) }
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Kind { Connection, ServerComm, Client }

struct Msg {
    bytes: Vec<u8>,
    ctx: usize,
}

struct Port {
    h: usize,
    own: usize,
    kind: Kind,
    name: Vec<u16>,
    ctx: usize,
    q: Mutex<VecDeque<Msg>>,
    cv: Condvar,
    peer: Mutex<Weak<Port>>,
    conn: Mutex<Weak<Port>>,
}

#[derive(Default)]
struct Slot { v: Mutex<Option<Vec<u8>>>, cv: Condvar }

