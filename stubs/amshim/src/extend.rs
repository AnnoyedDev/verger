use crate::com::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

const IID_IWEAKREFERENCESOURCE: Guid = Guid(0x00000038, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_IWEAKREFERENCE: Guid = Guid(0x00000037, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
type QiFn = unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr;

struct Hook { vt: usize, orig: usize, iid: Guid, ext: usize }
static HOOKS: Mutex<Vec<Hook>> = Mutex::new(Vec::new());

unsafe extern "system" fn hooked_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let vt = (*o).vtbl as usize;
    let mut orig = 0;
    let mut ext = 0;
    for h in HOOKS.lock().unwrap().iter().filter(|h| h.vt == vt) {
        orig = h.orig;
        if h.iid == *iid { ext = h.ext; }
    }
    if orig == 0 { *out = std::ptr::null_mut(); return E_NOINTERFACE; }
    let orig: QiFn = std::mem::transmute(orig);
    if ext == 0 { return orig(o, iid, out); }
    let mut outer = std::ptr::null_mut();
    if orig(o, &IID_IUNKNOWN, &mut outer) < 0 { *out = std::ptr::null_mut(); return E_NOINTERFACE; }
    let t = Box::into_raw(Box::new(TearOff { vt: [ext as *const *const (), WRS_VTBL.0.as_ptr()], refs: AtomicU32::new(1), outer, iid: *iid }));
    *out = &(*t).vt[0] as *const _ as *mut Obj;
    S_OK
}

pub unsafe fn add_interface(sample: *mut Obj, ifaces: &[Guid], iid: Guid, ext: &'static [*const ()]) {
    let mut ptrs: Vec<*mut Obj> = ifaces.iter().map(|i| qi(sample, i)).filter(|p| !p.is_null()).collect();
    let mut hooks = HOOKS.lock().unwrap();
    for &p in ptrs.iter().chain([sample].iter()) {
        let vt = (*p).vtbl as usize;
        if hooks.iter().any(|h| h.vt == vt && h.iid == iid) { continue; }
        let cur = *(*p).vtbl as usize;
        let orig = if cur == hooked_qi as *const () as usize { hooks.iter().find(|h| h.vt == vt).map_or(0, |h| h.orig) } else { cur };
        hooks.push(Hook { vt, orig, iid, ext: ext.as_ptr() as usize });
        if cur != hooked_qi as *const () as usize { patch_vtbl(p, 0, hooked_qi as *const ()); }
    }
    ptrs.drain(..).for_each(|p| release(p));
}

#[repr(C)]
struct TearOff { vt: [*const *const (); 2], refs: AtomicU32, outer: *mut Obj, iid: Guid }
unsafe fn tear<'a>(o: *mut Obj, k: usize) -> &'a TearOff { &*((o as *mut *const *const ()).sub(k) as *const TearOff) }

pub unsafe fn outer(o: *mut Obj) -> *mut Obj { tear(o, 0).outer }

pub unsafe extern "system" fn t_qi<const K: usize>(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let t = tear(o, K);
    let k = if *iid == t.iid { 0 } else if *iid == IID_IWEAKREFERENCESOURCE { 1 } else {
        return slot::<QiFn>(t.outer, 0)(t.outer, iid, out);
    };
    t.refs.fetch_add(1, Ordering::Relaxed);
    *out = &t.vt[k] as *const _ as *mut Obj;
    S_OK
}
pub unsafe extern "system" fn t_addref<const K: usize>(o: *mut Obj) -> u32 { tear(o, K).refs.fetch_add(1, Ordering::Relaxed) + 1 }
pub unsafe extern "system" fn t_release<const K: usize>(o: *mut Obj) -> u32 {
    let t = tear(o, K);
    let n = t.refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { release(t.outer); drop(Box::from_raw(t as *const TearOff as *mut TearOff)); }
    n
}

#[repr(C)]
struct Weak { vt: *const *const (), refs: AtomicU32, outer: *mut Obj }
unsafe extern "system" fn w_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    if *iid == IID_IUNKNOWN || *iid == IID_IWEAKREFERENCE { w_addref(o); *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn w_addref(o: *mut Obj) -> u32 { (*(o as *mut Weak)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn w_release(o: *mut Obj) -> u32 {
    let w = o as *mut Weak;
    let n = (*w).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { release((*w).outer); drop(Box::from_raw(w)); }
    n
}
unsafe extern "system" fn w_resolve(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let outer = (*(o as *mut Weak)).outer;
    slot::<QiFn>(outer, 0)(outer, iid, out)
}
static WEAK_VTBL: Vtbl<4> = Vtbl([w_qi as *const (), w_addref as *const (), w_release as *const (), w_resolve as *const ()]);

unsafe extern "system" fn wrs_get<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let outer = tear(o, K).outer;
    slot::<unsafe extern "system" fn(*mut Obj) -> u32>(outer, 1)(outer);
    *out = Box::into_raw(Box::new(Weak { vt: WEAK_VTBL.0.as_ptr(), refs: AtomicU32::new(1), outer })) as *mut Obj;
    S_OK
}
static WRS_VTBL: Vtbl<4> = Vtbl([t_qi::<1> as *const (), t_addref::<1> as *const (), t_release::<1> as *const (), wrs_get::<1> as *const ()]);
static WRS_ONLY_VTBL: Vtbl<4> = Vtbl([t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), wrs_get::<0> as *const ()]);

pub unsafe fn add_weak_source(sample: *mut Obj, ifaces: &[Guid]) { add_interface(sample, ifaces, IID_IWEAKREFERENCESOURCE, &WRS_ONLY_VTBL.0); }
