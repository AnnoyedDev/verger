use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

#[repr(C)]
struct CallData { dispid: u32, reserved: u32, user: *mut c_void }
type Pfn = unsafe extern "system" fn(*mut CallData) -> Hr;
struct Ctx { pfn: Pfn, param: *mut CallData, ran: AtomicBool, hr: AtomicI32 }

unsafe extern "system" fn tramp(d: *mut CallData) -> Hr {
    let c = &*((*d).user as *const Ctx);
    let hr = (c.pfn)(c.param);
    c.hr.store(hr, Ordering::SeqCst);
    c.ran.store(true, Ordering::SeqCst);
    hr
}
type CtxCb = unsafe extern "system" fn(*mut Obj, Pfn, *mut CallData, *const Guid, i32, *mut Obj) -> Hr;
static ORIG: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
unsafe extern "system" fn context_callback(o: *mut Obj, pfn: Pfn, param: *mut CallData, riid: *const Guid, method: i32, unk: *mut Obj) -> Hr {
    let orig: CtxCb = std::mem::transmute(*ORIG.get().unwrap());
    let ctx = Ctx { pfn, param, ran: AtomicBool::new(false), hr: AtomicI32::new(0) };
    let mut d = CallData { dispid: if param.is_null() { 0 } else { (*param).dispid }, reserved: 0, user: &ctx as *const Ctx as *mut c_void };
    let hr = orig(o, tramp, &mut d, riid, method, unk);
    if hr < 0 && ctx.ran.load(Ordering::SeqCst) {
        crate::diag::trace(&format!("ContextCallback returned {hr:#x} after running the callback; reporting its result"));
        return ctx.hr.load(Ordering::SeqCst);
    }
    hr
}

const IID_CONTEXT_CALLBACK: Guid = Guid(0x000001da, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
#[link(name = "ole32")]
extern "system" { fn CoGetObjectContext(iid: *const Guid, out: *mut *mut Obj) -> Hr; }

pub fn install() {
    static DONE: std::sync::Once = std::sync::Once::new();
    unsafe {
        let mut cb = std::ptr::null_mut();
        if CoGetObjectContext(&IID_CONTEXT_CALLBACK, &mut cb) < 0 || cb.is_null() { return; }
        DONE.call_once(|| {
            ORIG.get_or_init(|| *(*cb).vtbl.add(3) as usize);
            patch_vtbl(cb, 3, context_callback as *const ());
        });
        release(cb);
    }
}
