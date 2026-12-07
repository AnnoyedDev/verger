use crate::com::*;
use std::ffi::c_void;

const IID_INTEROP: Guid = Guid(0xddb0472d, 0xc911, 0x4a1f, [0x86, 0xd9, 0xdc, 0x3d, 0x71, 0xa9, 0x5f, 0x5a]);
const IID_SMTC: Guid = Guid(0x99fa3ff4, 0x1742, 0x42a6, [0x90, 0x2e, 0x08, 0x7d, 0x41, 0xf9, 0x65, 0xec]);
const IID_SMTC2: Guid = Guid(0xea98d2f6, 0x7f3c, 0x4af2, [0xa5, 0x86, 0x72, 0x88, 0x98, 0x08, 0xef, 0xb1]);
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
static REPEAT: AtomicI32 = AtomicI32::new(0);
static SHUFFLE: AtomicI32 = AtomicI32::new(0);
static RATE: AtomicU64 = AtomicU64::new(0x3ff0_0000_0000_0000);
unsafe extern "system" fn get_repeat(_: *mut Obj, v: *mut i32) -> Hr { *v = REPEAT.load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn put_repeat(_: *mut Obj, v: i32) -> Hr { REPEAT.store(v, Ordering::Relaxed); S_OK }
unsafe extern "system" fn get_shuffle(_: *mut Obj, v: *mut u8) -> Hr { *v = SHUFFLE.load(Ordering::Relaxed) as u8; S_OK }
unsafe extern "system" fn put_shuffle(_: *mut Obj, v: u8) -> Hr { SHUFFLE.store(v as i32, Ordering::Relaxed); S_OK }
unsafe extern "system" fn get_rate(_: *mut Obj, v: *mut f64) -> Hr { *v = f64::from_bits(RATE.load(Ordering::Relaxed)); S_OK }
unsafe extern "system" fn put_rate(_: *mut Obj, v: f64) -> Hr { RATE.store(v.to_bits(), Ordering::Relaxed); S_OK }
unsafe extern "system" fn timeline(_: *mut Obj, _t: *mut Obj) -> Hr { S_OK }
unsafe extern "system" fn add_event(_: *mut Obj, _h: *mut Obj, token: *mut i64) -> Hr { *token = 1; S_OK }
unsafe extern "system" fn remove_event(_: *mut Obj, _token: i64) -> Hr { S_OK }
use crate::extend::{t_addref, t_qi, t_release};
static SMTC2_VTBL: Vtbl<21> = Vtbl([
    t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    get_repeat as *const (), put_repeat as *const (), get_shuffle as *const (), put_shuffle as *const (), get_rate as *const (), put_rate as *const (),
    timeline as *const (),
    add_event as *const (), remove_event as *const (), add_event as *const (), remove_event as *const (),
    add_event as *const (), remove_event as *const (), add_event as *const (), remove_event as *const (),
]);

static TYPE: AtomicI32 = AtomicI32::new(0);
static APP_ID: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
static THUMB: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
unsafe extern "system" fn du_get_type(_: *mut Obj, v: *mut i32) -> Hr { *v = TYPE.load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn du_put_type(_: *mut Obj, v: i32) -> Hr { TYPE.store(v, Ordering::Relaxed); S_OK }
unsafe extern "system" fn du_get_id(_: *mut Obj, v: *mut *mut c_void) -> Hr { *v = std::mem::ManuallyDrop::new(HString::new(&APP_ID.lock().unwrap())).0; S_OK }
unsafe extern "system" fn du_put_id(_: *mut Obj, v: *mut c_void) -> Hr { *APP_ID.lock().unwrap() = hstring_to_string(v); S_OK }
unsafe extern "system" fn du_get_thumb(_: *mut Obj, v: *mut *mut Obj) -> Hr {
    let t = THUMB.load(Ordering::Acquire) as *mut Obj;
    if !t.is_null() { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(t, 1)(t); }
    *v = t;
    S_OK
}
unsafe extern "system" fn du_put_thumb(_: *mut Obj, v: *mut Obj) -> Hr {
    if !v.is_null() { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(v, 1)(v); }
    let old = THUMB.swap(v as usize, Ordering::AcqRel) as *mut Obj;
    if !old.is_null() { release(old); }
    S_OK
}
unsafe extern "system" fn du_ok(_: *mut Obj) -> Hr { S_OK }
const IID_MUSIC2: Guid = Guid(0x00368462, 0x97d3, 0x44b9, [0xb0, 0x0f, 0x00, 0x8a, 0xfc, 0xef, 0xaf, 0x18]);
static MUSIC: std::sync::Mutex<[String; 4]> = std::sync::Mutex::new([String::new(), String::new(), String::new(), String::new()]);
static TRACK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
unsafe extern "system" fn mp_get_track(_: *mut Obj, v: *mut u32) -> Hr { *v = TRACK.load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn du_clear(_: *mut Obj) -> Hr {
    *MUSIC.lock().unwrap() = Default::default();
    TRACK.store(0, Ordering::Relaxed);
    TRACK_COUNT.store(0, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn mp_put_track(_: *mut Obj, v: u32) -> Hr { TRACK.store(v, Ordering::Relaxed); S_OK }
const IID_MUSIC3: Guid = Guid(0x4db51ac1, 0x0681, 0x4e8c, [0x94, 0x01, 0xb8, 0x15, 0x9d, 0x9e, 0xef, 0xc7]);
static TRACK_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
unsafe extern "system" fn mp_get_count(_: *mut Obj, v: *mut u32) -> Hr { *v = TRACK_COUNT.load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn mp_put_count(_: *mut Obj, v: u32) -> Hr { TRACK_COUNT.store(v, Ordering::Relaxed); S_OK }
static MUSIC3_VTBL: Vtbl<8> = Vtbl([
    t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    mp_get_count as *const (), mp_put_count as *const (),
]);
unsafe extern "system" fn mp_get<const I: usize>(_: *mut Obj, v: *mut *mut c_void) -> Hr { *v = std::mem::ManuallyDrop::new(HString::new(&MUSIC.lock().unwrap()[I])).0; S_OK }
unsafe extern "system" fn mp_put<const I: usize>(_: *mut Obj, v: *mut c_void) -> Hr { MUSIC.lock().unwrap()[I] = hstring_to_string(v); S_OK }

static ORIG: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

unsafe extern "system" fn get_for_window(o: *mut Obj, hwnd: *mut c_void, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    type F = unsafe extern "system" fn(*mut Obj, *mut c_void, *const Guid, *mut *mut Obj) -> Hr;
    let hr = std::mem::transmute::<usize, F>(*ORIG.get().unwrap())(o, hwnd, iid, out);
    if hr >= 0 && !(*out).is_null() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        let p = *out;
        ONCE.call_once(|| {
            crate::extend::add_weak_source(p, &[IID_SMTC]);
            crate::extend::add_interface(p, &[IID_SMTC], IID_SMTC2, &SMTC2_VTBL.0);
            let c = qi(p, &IID_SMTC);
            let mut du = std::ptr::null_mut();
            if !c.is_null() && slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(c, 8)(c, &mut du) >= 0 && !du.is_null() {
                for (i, f) in [(6, du_get_type as *const ()), (7, du_put_type as *const ()), (8, du_get_id as *const ()), (9, du_put_id as *const ()),
                    (10, du_get_thumb as *const ()), (11, du_put_thumb as *const ()), (16, du_clear as *const ()), (17, du_ok as *const ())] {
                    patch_vtbl(du, i, f);
                }
                let mut mp = std::ptr::null_mut();
                if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(du, 12)(du, &mut mp) >= 0 && !mp.is_null() {
                    for (i, f) in [(6, mp_get::<0> as *const ()), (7, mp_put::<0> as *const ()), (8, mp_get::<1> as *const ()), (9, mp_put::<1> as *const ()),
                        (10, mp_get::<2> as *const ()), (11, mp_put::<2> as *const ())] {
                        patch_vtbl(mp, i, f);
                    }
                    let m3 = qi(mp, &IID_MUSIC3);
                    if m3.is_null() { crate::extend::add_interface(mp, &[IID_MUSIC2], IID_MUSIC3, &MUSIC3_VTBL.0); } else { release(m3); }
                    let m2 = qi(mp, &IID_MUSIC2);
                    if !m2.is_null() {
                        for (i, f) in [(6, mp_get::<3> as *const ()), (7, mp_put::<3> as *const ()), (8, mp_get_track as *const ()), (9, mp_put_track as *const ())] { patch_vtbl(m2, i, f); }
                        release(m2);
                    }
                    release(mp);
                }
                release(du);
            }
            if !c.is_null() { release(c); }
        });
    }
    hr
}

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let f = wine_factory("windows.media.mediacontrol.dll", class);
    if f.is_null() { return f; }
    let i = qi(f, &IID_INTEROP);
    if !i.is_null() {
        ORIG.get_or_init(|| { let o = slot::<usize>(i, 6); patch_vtbl(i, 6, get_for_window as *const ()); o });
        release(i);
    }
    f
}
