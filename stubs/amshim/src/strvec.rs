use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

const IID_VIEW: Guid = Guid(0x2f13c006, 0xa03a, 0x5f69, [0xb0, 0x90, 0x75, 0xa4, 0x3e, 0x33, 0x42, 0x3e]);
const IID_ITERABLE: Guid = Guid(0xe2fcc7c1, 0x3bfc, 0x5a0b, [0xb2, 0xb0, 0x72, 0xe7, 0x69, 0xd1, 0xcb, 0x7e]);
const IID_ITERATOR: Guid = Guid(0x8c304ebb, 0x6615, 0x50a4, [0x88, 0x29, 0x87, 0x9e, 0xcd, 0x44, 0x32, 0x36]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const E_BOUNDS: Hr = 0x8000_000Bu32 as i32;

#[repr(C)]
struct View { vtbl: *const *const (), iterable: *const *const (), refs: AtomicU32, items: Vec<String> }
#[repr(C)]
struct Iter { vtbl: *const *const (), refs: AtomicU32, view: *mut View, pos: AtomicU32 }

pub unsafe fn new(items: &[String]) -> *mut Obj {
    Box::into_raw(Box::new(View { vtbl: VIEW_VTBL.0.as_ptr(), iterable: ITERABLE_VTBL.0.as_ptr(), refs: AtomicU32::new(1), items: items.to_vec() })) as *mut Obj
}
fn hs(s: &str) -> *mut c_void { std::mem::ManuallyDrop::new(HString::new(s)).0 }

unsafe extern "system" fn v_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let v = o as *mut View;
    let i = *iid;
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_VIEW || i == IID_AGILE { o }
        else if i == IID_ITERABLE { std::ptr::addr_of_mut!((*v).iterable) as *mut Obj }
        else { *out = std::ptr::null_mut(); return E_NOINTERFACE };
    (&(*v)).refs.fetch_add(1, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn v_addref(o: *mut Obj) -> u32 { (*(o as *mut View)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn v_release(o: *mut Obj) -> u32 {
    let n = (*(o as *mut View)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut View)); }
    n
}
unsafe extern "system" fn v_get_at(o: *mut Obj, i: u32, out: *mut *mut c_void) -> Hr {
    match (&(*(o as *mut View)).items).get(i as usize) { Some(s) => { *out = hs(s); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn v_size(o: *mut Obj, n: *mut u32) -> Hr { *n = (&(*(o as *mut View)).items).len() as u32; S_OK }
unsafe extern "system" fn v_index_of(o: *mut Obj, s: *mut c_void, idx: *mut u32, found: *mut u8) -> Hr {
    let want = hstring_to_string(s);
    let p = (&(*(o as *mut View)).items).iter().position(|x| *x == want);
    *idx = p.unwrap_or(0) as u32;
    *found = p.is_some() as u8;
    S_OK
}
unsafe fn get_many(items: &[String], start: u32, cap: u32, out: *mut *mut c_void, got: *mut u32) -> Hr {
    let rest = items.get(start as usize..).unwrap_or(&[]);
    let n = rest.len().min(cap as usize);
    for (k, s) in rest[..n].iter().enumerate() { *out.add(k) = hs(s); }
    *got = n as u32;
    S_OK
}
unsafe extern "system" fn v_get_many(o: *mut Obj, start: u32, cap: u32, out: *mut *mut c_void, got: *mut u32) -> Hr {
    get_many(&(&(*(o as *mut View)).items), start, cap, out, got)
}
static VIEW_VTBL: Vtbl<10> = Vtbl([
    v_qi as *const (), v_addref as *const (), v_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    v_get_at as *const (), v_size as *const (), v_index_of as *const (), v_get_many as *const (),
]);

unsafe fn view_of(o: *mut Obj) -> *mut Obj { (o as *mut *const *const ()).sub(1) as *mut Obj }
unsafe extern "system" fn ib_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { v_qi(view_of(o), iid, out) }
unsafe extern "system" fn ib_addref(o: *mut Obj) -> u32 { v_addref(view_of(o)) }
unsafe extern "system" fn ib_release(o: *mut Obj) -> u32 { v_release(view_of(o)) }
unsafe extern "system" fn ib_first(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let v = view_of(o);
    v_addref(v);
    *out = Box::into_raw(Box::new(Iter { vtbl: ITER_VTBL.0.as_ptr(), refs: AtomicU32::new(1), view: v as *mut View, pos: AtomicU32::new(0) })) as *mut Obj;
    S_OK
}
static ITERABLE_VTBL: Vtbl<7> = Vtbl([
    ib_qi as *const (), ib_addref as *const (), ib_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    ib_first as *const (),
]);

unsafe extern "system" fn it_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_ITERATOR || i == IID_AGILE { it_addref(o); *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn it_addref(o: *mut Obj) -> u32 { (*(o as *mut Iter)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn it_release(o: *mut Obj) -> u32 {
    let n = (*(o as *mut Iter)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { let it = Box::from_raw(o as *mut Iter); v_release(it.view as *mut Obj); }
    n
}
unsafe fn items(o: *mut Obj) -> (&'static [String], u32) { let it = &*(o as *mut Iter); (&(&(*it.view)).items, it.pos.load(Ordering::Relaxed)) }
unsafe extern "system" fn it_current(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let (v, p) = items(o);
    match v.get(p as usize) { Some(s) => { *out = hs(s); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn it_has(o: *mut Obj, b: *mut u8) -> Hr { let (v, p) = items(o); *b = ((p as usize) < v.len()) as u8; S_OK }
unsafe extern "system" fn it_next(o: *mut Obj, b: *mut u8) -> Hr {
    let (v, _) = items(o);
    let p = (*(o as *mut Iter)).pos.fetch_add(1, Ordering::Relaxed) + 1;
    *b = ((p as usize) < v.len()) as u8;
    S_OK
}
unsafe extern "system" fn it_many(o: *mut Obj, cap: u32, out: *mut *mut c_void, got: *mut u32) -> Hr {
    let (v, p) = items(o);
    let hr = get_many(v, p, cap, out, got);
    (*(o as *mut Iter)).pos.fetch_add(*got, Ordering::Relaxed);
    hr
}
static ITER_VTBL: Vtbl<10> = Vtbl([
    it_qi as *const (), it_addref as *const (), it_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    it_current as *const (), it_has as *const (), it_next as *const (), it_many as *const (),
]);
