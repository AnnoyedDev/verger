use crate::com::*;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[link(name = "user32")]
extern "system" {
    fn SetTimer(h: usize, id: usize, ms: u32, f: unsafe extern "system" fn(usize, u32, usize, u32)) -> usize;
    fn KillTimer(h: usize, id: usize) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetTickCount() -> u32; }

const DURATION_MS: u32 = 250;
const VTBL_SLOTS: [usize; 2] = [0xa9b480, 0xa9ccb0];
const CHANGE_VIEW: usize = 0x523d50;
type ChangeView = unsafe extern "system" fn(*mut Obj, *mut Obj, *mut Obj, *mut Obj, *mut u8) -> Hr;
static ORIG: AtomicUsize = AtomicUsize::new(0);

struct Anim { sv: *mut Obj, from: [f64; 2], to: [f64; 2], start: u32 }
thread_local! {
    static ANIMS: RefCell<Vec<Anim>> = const { RefCell::new(Vec::new()) };
    static TIMER: Cell<usize> = const { Cell::new(0) };
}

pub unsafe fn hook(m: *mut u8) {
    for rva in VTBL_SLOTS {
        let e = m.add(rva) as *mut usize;
        if *e != m.add(CHANGE_VIEW) as usize { crate::diag::trace("change view: vtable not found, carousel scrolling left unanimated"); continue; }
        ORIG.store(*e, Relaxed);
        crate::diag::patch(e as *mut u8, &(change_view as *const () as usize).to_le_bytes());
    }
}

unsafe fn get_f64(o: *mut Obj, i: usize) -> Option<f64> {
    let mut v = 0.0;
    (slot::<unsafe extern "system" fn(*mut Obj, *mut f64) -> Hr>(o, i)(o, &mut v) >= 0).then_some(v)
}

unsafe extern "system" fn change_view(sv: *mut Obj, h: *mut Obj, v: *mut Obj, zoom: *mut Obj, result: *mut u8) -> Hr {
    let orig = std::mem::transmute::<usize, ChangeView>(ORIG.load(Relaxed));
    let from = match (get_f64(sv, 40), get_f64(sv, 45)) { (Some(x), Some(y)) if zoom.is_null() => [x, y], _ => return orig(sv, h, v, zoom, result) };
    let target = |r: *mut Obj, cur: f64| if r.is_null() { Some(cur) } else { get_f64(r, 6) };
    let Some(to) = target(h, from[0]).zip(target(v, from[1])).map(|(x, y)| [x, y]) else { return orig(sv, h, v, zoom, result) };
    slot::<unsafe extern "system" fn(*mut Obj) -> u32>(sv, 1)(sv);
    let old = ANIMS.with(|a| { let mut a = a.borrow_mut(); let old = a.iter().position(|e| e.sv == sv).map(|i| a.remove(i)); a.push(Anim { sv, from, to, start: GetTickCount() }); old });
    if let Some(o) = old { release(o.sv); }
    if TIMER.get() == 0 { TIMER.set(SetTimer(0, 0, 10, tick)); }
    if !result.is_null() { *result = 1; }
    S_OK
}

unsafe extern "system" fn tick(_: usize, _: u32, _: usize, _: u32) {
    let now = GetTickCount();
    let list = ANIMS.with(|a| std::mem::take(&mut *a.borrow_mut()));
    let mut kept = Vec::new();
    for a in list {
        let elapsed = now.wrapping_sub(a.start);
        for (k, s) in [(0, 80), (1, 81)] {
            if a.from[k] != a.to[k] { slot::<unsafe extern "system" fn(*mut Obj, f64) -> Hr>(a.sv, s)(a.sv, crate::geom::ease_out(a.from[k], a.to[k], elapsed, DURATION_MS)); }
        }
        if elapsed < DURATION_MS { kept.push(a) } else { release(a.sv) }
    }
    ANIMS.with(|a| {
        let mut a = a.borrow_mut();
        for k in kept { if a.iter().any(|e| e.sv == k.sv) { release(k.sv) } else { a.push(k) } }
        if a.is_empty() { KillTimer(0, TIMER.replace(0)); }
    });
}
