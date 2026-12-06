use crate::com::*;
use crate::extend::{add_interface, outer, t_addref, t_qi, t_release};
use std::ffi::c_void;

const IID_PARTNER: Guid = Guid(0x26c5dc23, 0xe49c, 0x4b0a, [0x8f, 0x79, 0xe7, 0xb1, 0xac, 0x80, 0x4d, 0x32]);
const IID_D3D11_DEVICE1: Guid = Guid(0xa04bfb29, 0x08ef, 0x43d6, [0xa4, 0x9c, 0xa9, 0xbd, 0xbd, 0xcb, 0xe6, 0x86]);
const IID_DXGI_RESOURCE1: Guid = Guid(0x30961379, 0x4609, 0x4a41, [0x99, 0x8e, 0x54, 0xfe, 0x56, 0x7e, 0xe0, 0xc1]);
const IID_D3D11_DEVICE: Guid = Guid(0xdb6f6ddb, 0xac77, 0x4e88, [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40]);

unsafe extern "system" fn p_create_texture(o: *mut Obj, desc: *const c_void, init: *const c_void, out: *mut *mut Obj) -> Hr {
    let dev = qi(outer(o), &IID_D3D11_DEVICE);
    if dev.is_null() { return E_NOINTERFACE; }
    let mut d = if desc.is_null() { [0u32; 11] } else { *(desc as *const [u32; 11]) };
    d[10] &= !(0x2 | 0x800);
    let desc = if desc.is_null() { desc } else { &d as *const _ as *const c_void };
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *const c_void, *const c_void, *mut *mut Obj) -> Hr>(dev, 5)(dev, desc, init, out);
    release(dev);
    if !desc.is_null() { let d = &*(desc as *const [u32; 11]); crate::diag::trace(&format!("partner CreateTexture2D {}x{} fmt {} usage {} bind {:#x} misc {:#x} -> {:?}", d[0], d[1], d[4], d[7], d[8], d[10], *out)); }
    hr
}
unsafe extern "system" fn p_ok(_: *mut Obj) -> Hr { S_OK }
unsafe extern "system" fn p_unk<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("ID3D11PartnerDevice slot {S} not implemented"));
    E_NOTIMPL
}

static GUARDS: std::sync::Mutex<Vec<(usize, Option<[i32; 4]>)>> = std::sync::Mutex::new(Vec::new());
pub unsafe fn set_guard(tex: *mut Obj, r: Option<[i32; 4]>) {
    let unk = qi(tex, &IID_IUNKNOWN);
    if unk.is_null() { return; }
    release(unk);
    let mut g = GUARDS.lock().unwrap();
    g.retain(|e| e.0 != unk as usize);
    g.push((unk as usize, r));
}
unsafe extern "system" fn p_set_guard(_: *mut Obj, tex: *mut Obj, r: *const [i32; 4]) -> Hr {
    if tex.is_null() || r.is_null() { return E_INVALIDARG; }
    set_guard(tex, Some(*r));
    S_OK
}
unsafe extern "system" fn p_empty_guard(_: *mut Obj, tex: *mut Obj) -> Hr { if !tex.is_null() { set_guard(tex, None); } S_OK }
unsafe extern "system" fn p_remove_guard(_: *mut Obj, tex: *mut Obj) -> Hr { remove_guard(tex); S_OK }
pub unsafe fn remove_guard(tex: *mut Obj) {
    let unk = qi(tex, &IID_IUNKNOWN);
    if !unk.is_null() { release(unk); GUARDS.lock().unwrap().retain(|e| e.0 != unk as usize); }
}

unsafe fn current_guard(ctx: *mut Obj) -> Option<Option<[i32; 4]>> {
    if GUARDS.lock().unwrap().is_empty() { return None; }
    let mut rtv = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *mut Obj, *mut *mut Obj)>(ctx, 89)(ctx, 1, &mut rtv, std::ptr::null_mut());
    if rtv.is_null() { return None; }
    let mut res = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(rtv, 7)(rtv, &mut res);
    release(rtv);
    if res.is_null() { return None; }
    let unk = qi(res, &IID_IUNKNOWN);
    release(res);
    if unk.is_null() { return None; }
    release(unk);
    GUARDS.lock().unwrap().iter().find(|e| e.0 == unk as usize).map(|e| e.1)
}
unsafe fn guarded(ctx: *mut Obj, draw: impl FnOnce()) {
    match current_guard(ctx) {
        None => draw(),
        Some(None) => {}
        Some(Some(g)) => {
            let (mut n, mut old) = (1u32, [0i32; 4]);
            slot::<unsafe extern "system" fn(*mut Obj, *mut u32, *mut [i32; 4])>(ctx, 96)(ctx, &mut n, &mut old);
            let f = |r: [i32; 4]| r.map(|v| v as f32);
            let r = if n == 0 { g } else {
                let Some(r) = crate::geom::intersect(f(old), f(g)) else { return };
                r.map(|v| v as i32)
            };
            slot::<unsafe extern "system" fn(*mut Obj, u32, *const [i32; 4])>(ctx, 45)(ctx, 1, &r);
            draw();
            slot::<unsafe extern "system" fn(*mut Obj, u32, *const [i32; 4])>(ctx, 45)(ctx, n.min(1), &old);
        }
    }
}
static SHADOW_SOURCES: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(Vec::new());
unsafe fn texture_of(img: *mut Obj) -> *mut Obj {
    const IID_BITMAP1: Guid = Guid(0xa898a84c, 0x3873, 0x4588, [0xb0, 0x8b, 0xeb, 0xbf, 0x97, 0x8d, 0xf0, 0x41]);
    let b = qi(img, &IID_BITMAP1);
    if b.is_null() { return b; }
    let mut surf = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(b, 13)(b, &mut surf);
    release(b);
    if surf.is_null() { return surf; }
    let t = qi(surf, &IID_IUNKNOWN);
    release(surf);
    t
}
pub unsafe fn note_shadow_source(source: *mut Obj, atlas: *mut Obj) {
    let (s, a) = (texture_of(source), texture_of(atlas));
    if s.is_null() || a.is_null() { if !s.is_null() { release(s); } if !a.is_null() { release(a); } return; }
    let mut l = SHADOW_SOURCES.lock().unwrap();
    l.push((s as usize, a as usize));
    if l.len() > 16 { let (s, a) = l.remove(0); release(s as *mut Obj); release(a as *mut Obj); }
}
unsafe fn view_resource(v: *mut Obj) -> usize {
    if v.is_null() { return 0; }
    let mut res = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(v, 7)(v, &mut res);
    release(v);
    if res.is_null() { return 0; }
    let unk = qi(res, &IID_IUNKNOWN);
    release(res);
    if !unk.is_null() { release(unk); }
    unk as usize
}
unsafe fn cut_out_shadow_source(ctx: *mut Obj, draw: impl FnOnce()) {
    if SHADOW_SOURCES.lock().unwrap().is_empty() { return draw(); }
    let (mut srv, mut rtv) = (std::ptr::null_mut(), std::ptr::null_mut());
    slot::<unsafe extern "system" fn(*mut Obj, u32, u32, *mut *mut Obj)>(ctx, 73)(ctx, 0, 1, &mut srv);
    slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *mut Obj, *mut *mut Obj)>(ctx, 89)(ctx, 1, &mut rtv, std::ptr::null_mut());
    let key = (view_resource(srv), view_resource(rtv));
    let pair = { let mut l = SHADOW_SOURCES.lock().unwrap(); l.iter().position(|&p| p == key).map(|i| l.remove(i)) };
