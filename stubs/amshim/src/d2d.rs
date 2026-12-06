use crate::com::*;
use crate::extend::{add_interface, outer, t_addref, t_qi, t_release};
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

const IID_PRIVATE: Guid = Guid(0x6f72c0a2, 0x6db7, 0x46e9, [0x9b, 0x62, 0xb5, 0x8a, 0x23, 0xf4, 0x92, 0x8b]);
const IID_ID2D1DEVICE: Guid = Guid(0x47dd575d, 0xac05, 0x4cdd, [0x80, 0x49, 0x9b, 0x02, 0xcd, 0x16, 0xf4, 0x4c]);
const IID_ID2D1DEVICECONTEXT: Guid = Guid(0xe8f7fe7a, 0x191c, 0x466d, [0xad, 0x95, 0x97, 0x56, 0x78, 0xbd, 0xa9, 0x98]);
const IID_DEVICE_PRIVATE: Guid = Guid(0x46fdbfea, 0x53f8, 0x440c, [0xb9, 0xe2, 0x81, 0xdf, 0xec, 0x61, 0x2a, 0x72]);
const IID_CONTEXT_PRIVATE: Guid = Guid(0x2ea67ed7, 0xd42e, 0x4c07, [0x9d, 0xd5, 0xa9, 0x1e, 0xa2, 0x3e, 0x01, 0xd2]);
const IID_ID2D1FACTORY1: Guid = Guid(0xbb12d362, 0xdaee, 0x4b9a, [0xaa, 0x1d, 0x14, 0xba, 0x40, 0x1c, 0xfa, 0x1f]);

type QiFn = unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr;
static ORIG_QI: OnceLock<usize> = OnceLock::new();

#[repr(C)]
struct Priv { vtbl: *const *const (), refs: std::sync::atomic::AtomicU32, fac: *mut Obj }

unsafe extern "system" fn p_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    if *iid == IID_IUNKNOWN || *iid == IID_PRIVATE { p_addref(o); *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn p_addref(o: *mut Obj) -> u32 { (*(o as *mut Priv)).refs.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 }
unsafe extern "system" fn p_release(o: *mut Obj) -> u32 {
    let p = o as *mut Priv;
    let n = (*p).refs.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) - 1;
    if n == 0 { release((*p).fac); drop(Box::from_raw(p)); }
    n
}
unsafe extern "system" fn p_notimpl(_: *mut Obj) -> Hr { E_NOTIMPL }
unsafe extern "system" fn p_ok(_: *mut Obj, _flag: u32) -> Hr { S_OK }

#[repr(C)]
struct RectF { l: f32, t: f32, r: f32, b: f32 }

unsafe extern "system" fn p_region(o: *mut Obj, rects: *const [i32; 4], n: u32, out: *mut *mut Obj) -> Hr {
    let f = (*(o as *mut Priv)).fac;
    let rect: unsafe extern "system" fn(*mut Obj, *const RectF, *mut *mut Obj) -> Hr = slot(f, 5);
    let group: unsafe extern "system" fn(*mut Obj, u32, *const *mut Obj, u32, *mut *mut Obj) -> Hr = slot(f, 8);
    let mut geoms = Vec::with_capacity(n as usize);
    for i in 0..n as usize {
        let r = &*rects.add(i);
        let mut g = std::ptr::null_mut();
        let hr = rect(f, &RectF { l: r[0] as f32, t: r[1] as f32, r: r[2] as f32, b: r[3] as f32 }, &mut g);
        if hr < 0 { geoms.into_iter().for_each(|g| release(g)); return hr; }
        geoms.push(g);
    }
    let hr = group(f, 1, geoms.as_ptr(), geoms.len() as u32, out);
    geoms.into_iter().for_each(|g| release(g));
    hr
}

unsafe extern "system" fn p_create_device(o: *mut Obj, _flags: u32, dxgi: *mut Obj, out: *mut *mut Obj) -> Hr {
    let f = (*(o as *mut Priv)).fac;
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, *mut *mut Obj) -> Hr>(f, 17)(f, dxgi, out);
    if hr >= 0 {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| add_private_ifaces(*out));
    }
    hr
}

unsafe extern "system" fn priv_unk<const S: usize>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("d2d private slot {S} not implemented, from {}", crate::diag::caller(1)));
    E_NOTIMPL
}
unsafe extern "system" fn priv_ok<const S: usize>(_: *mut Obj) -> Hr {
    static SEEN: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
    let mut seen = SEEN.lock().unwrap();
    if *seen & (1 << (S % 64)) == 0 { *seen |= 1 << (S % 64); crate::diag::trace(&format!("d2d private slot {S} ignored")); }
    S_OK
}
macro_rules! priv_vtbl {
    ($($s:literal),*) => { [t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), $(priv_unk::<$s> as *const ()),*] };
}
static DEVICE_PRIV_VTBL: Vtbl<20> = Vtbl(priv_vtbl!(3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19));
unsafe fn bind_target(dc: *mut Obj) {
    const IID_BITMAP1: Guid = Guid(0xa898a84c, 0x3873, 0x4588, [0xb0, 0x8b, 0xeb, 0xbf, 0x97, 0x8d, 0xf0, 0x41]);
    const IID_TEXTURE2D: Guid = Guid(0x6f15aaf2, 0xd208, 0x4e89, [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c]);
    let mut img = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(dc, 75)(dc, &mut img);
    if img.is_null() { return; }
    let bmp = qi(img, &IID_BITMAP1);
    release(img);
    if bmp.is_null() { return; }
    let mut surf = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(bmp, 13)(bmp, &mut surf);
    release(bmp);
    if surf.is_null() { return; }
    let tex = qi(surf, &IID_TEXTURE2D);
    release(surf);
    if tex.is_null() { return; }
    let mut dev = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(tex, 3)(tex, &mut dev);
    let mut d = [0u32; 11];
    slot::<unsafe extern "system" fn(*mut Obj, *mut [u32; 11])>(tex, 10)(tex, &mut d);
    if !dev.is_null() {
        let mut rtv = std::ptr::null_mut();
        if slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, *const c_void, *mut *mut Obj) -> Hr>(dev, 9)(dev, tex, std::ptr::null(), &mut rtv) >= 0 {
            let mut ctx = std::ptr::null_mut();
            slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(dev, 40)(dev, &mut ctx);
            if !ctx.is_null() {
                slot::<unsafe extern "system" fn(*mut Obj, u32, *const *mut Obj, *mut Obj)>(ctx, 33)(ctx, 1, &rtv, std::ptr::null_mut());
                let vp = [0.0f32, 0.0, d[0] as f32, d[1] as f32, 0.0, 1.0];
                slot::<unsafe extern "system" fn(*mut Obj, u32, *const [f32; 6])>(ctx, 44)(ctx, 1, &vp);
                let sc = [0i32, 0, d[0] as i32, d[1] as i32];
                slot::<unsafe extern "system" fn(*mut Obj, u32, *const [i32; 4])>(ctx, 45)(ctx, 1, &sc);
                release(ctx);
            }
            release(rtv);
        }
        release(dev);
    }
    release(tex);
}

unsafe fn dump_sources(dc: *mut Obj, dir: &std::path::Path) {
    const IID_TEXTURE2D: Guid = Guid(0x6f15aaf2, 0xd208, 0x4e89, [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c]);
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let mut img = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(dc, 75)(dc, &mut img);
    if img.is_null() { return; }
    let bmp = qi(img, &Guid(0xa898a84c, 0x3873, 0x4588, [0xb0, 0x8b, 0xeb, 0xbf, 0x97, 0x8d, 0xf0, 0x41]));
    release(img);
    if bmp.is_null() { return; }
    let mut surf = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(bmp, 13)(bmp, &mut surf);
    release(bmp);
    if surf.is_null() { return; }
    let t = qi(surf, &IID_TEXTURE2D);
    release(surf);
    if t.is_null() { return; }
    let mut d3d = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(t, 3)(t, &mut d3d);
    if d3d.is_null() { release(t); return; }
    let mut ctx = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(d3d, 40)(d3d, &mut ctx);
    let mut td = [0u32; 11];
    slot::<unsafe extern "system" fn(*mut Obj, *mut [u32; 11])>(t, 10)(t, &mut td);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n < 8 { crate::dcomp::dump(d3d, ctx, t, td[0], td[1], td[4], &dir.join(format!("target-{n}-{}x{}.bmp", td[0], td[1]))); }
    crate::diag::trace(&format!("dumped target tex {t:?} fmt {}", td[4]));
    release(t);
    let (mut nv, mut vp) = (1u32, [0f32; 6]);
    slot::<unsafe extern "system" fn(*mut Obj, *mut u32, *mut [f32; 6])>(ctx, 95)(ctx, &mut nv, &mut vp);
    let (mut ns, mut sc) = (1u32, [0i32; 4]);
    slot::<unsafe extern "system" fn(*mut Obj, *mut u32, *mut [i32; 4])>(ctx, 96)(ctx, &mut ns, &mut sc);
    let mut rs = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(ctx, 94)(ctx, &mut rs);
    let mut rd = [0i32; 10];
    if !rs.is_null() { slot::<unsafe extern "system" fn(*mut Obj, *mut [i32; 10])>(rs, 7)(rs, &mut rd); release(rs); }
    let (mut bs, mut bf, mut bm) = (std::ptr::null_mut(), [0f32; 4], 0u32);
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj, *mut [f32; 4], *mut u32)>(ctx, 91)(ctx, &mut bs, &mut bf, &mut bm);
    let mut bd = [0i32; 2 + 8 * 8];
    if !bs.is_null() { slot::<unsafe extern "system" fn(*mut Obj, *mut [i32; 66])>(bs, 7)(bs, &mut bd); release(bs); }
    crate::diag::trace(&format!("batch state: vp {nv} {vp:?} scissor {ns} {sc:?} raster {rd:?} blend {:?} mask {bm:#x}", &bd[..10]));
    let read = |b: *mut Obj, off: u32, n: usize| -> Vec<u8> {
        if b.is_null() { return vec![]; }
        let mut bd = [0u32; 6];
        slot::<unsafe extern "system" fn(*mut Obj, *mut [u32; 6])>(b, 10)(b, &mut bd);
        let sd: [u32; 6] = [bd[0], 3, 0, 0x20000, 0, 0];
        let mut st = std::ptr::null_mut();
        let mut out = vec![];
        if slot::<unsafe extern "system" fn(*mut Obj, *const [u32; 6], *const c_void, *mut *mut Obj) -> Hr>(d3d, 3)(d3d, &sd, std::ptr::null(), &mut st) >= 0 {
            slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, *mut Obj)>(ctx, 47)(ctx, st, b);
            let mut m: (*const u8, u32, u32) = (std::ptr::null(), 0, 0);
            if slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, u32, u32, u32, *mut (*const u8, u32, u32)) -> Hr>(ctx, 14)(ctx, st, 0, 1, 0, &mut m) >= 0 {
                let end = (off as usize + n).min(bd[0] as usize);
                if (off as usize) < end { out = std::slice::from_raw_parts(m.0.add(off as usize), end - off as usize).to_vec(); }
                slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, u32)>(ctx, 15)(ctx, st, 0);
            }
            release(st);
        }
        out
    };
    let floats = |v: Vec<u8>| -> Vec<f32> { v.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
    let mut cb = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, u32, u32, *mut *mut Obj)>(ctx, 72)(ctx, 0, 1, &mut cb);
    crate::diag::trace(&format!("batch VS cb0 {:?}", floats(read(cb, 0, 96))));
    if !cb.is_null() { release(cb); }
    let mut cb = std::ptr::null_mut();
    slot::<unsafe extern "system" fn(*mut Obj, u32, u32, *mut *mut Obj)>(ctx, 77)(ctx, 0, 1, &mut cb);
    crate::diag::trace(&format!("batch PS cb0 {:?}", floats(read(cb, 0, 64))));
    if !cb.is_null() { release(cb); }
    let (mut vb, mut stride, mut voff) = (std::ptr::null_mut(), 0u32, 0u32);
    slot::<unsafe extern "system" fn(*mut Obj, u32, u32, *mut *mut Obj, *mut u32, *mut u32)>(ctx, 79)(ctx, 0, 1, &mut vb, &mut stride, &mut voff);
    let all = floats(read(vb, voff, 32 * 1200));
    let big: Vec<String> = all.chunks_exact(8).enumerate().filter(|(_, v)| v[0] > 150.0 || v[1] > 150.0).take(12)
        .map(|(i, v)| format!("#{i} ({},{}) z{} c{:08x} uv0({:.4},{:.4}) uv1({:.4},{:.4})", v[0], v[1], v[2], v[3].to_bits(), v[4], v[5], v[6], v[7])).collect();
    crate::diag::trace(&format!("batch VB big verts: {}", big.join(" | ")));
    let v8: Vec<&[f32]> = all.chunks_exact(8).collect();
    let v8: Vec<&[f32]> = v8.into_iter().take(624).collect();
    let text = v8.iter().filter(|v| v[6] * 704.0 < 114.0 && v[7] * 704.0 < 29.0).count();
    let mut hist = std::collections::BTreeMap::new();
    for v in &v8 { *hist.entry(((v[6] * 704.0) as i32 / 10 * 10, (v[7] * 704.0) as i32 / 10 * 10)).or_insert(0) += 1; }
    crate::diag::trace(&format!("batch uv1 histogram (10px cells): {hist:?}"));
    for (i, v) in v8.iter().enumerate().filter(|(_, v)| { let (u, w) = (v[6] * 704.0, v[7] * 704.0); (u < 45.0 && w > 0.5 && w < 28.0) || (u > 71.0 && u < 113.0 && w > 0.5 && w < 13.0) }).take(16) {
        crate::diag::trace(&format!("text vert #{i} pos ({},{}) color {:08x} uv0 ({:.5},{:.5}) = px ({:.1},{:.1}) uv1 px ({:.1},{:.1})", v[0], v[1], v[3].to_bits(), v[4], v[5], v[4] * 2048.0, v[5] * 8.0, v[6] * 704.0, v[7] * 704.0));
    }
    let mut uvs: Vec<String> = v8.iter().map(|v| format!("{:.0},{:.0}", v[6] * 704.0, v[7] * 704.0)).collect();
    uvs.dedup();
    crate::diag::trace(&format!("batch VB {} verts, {text} in text area; uv1 px: {}", v8.len(), uvs.iter().take(60).cloned().collect::<Vec<_>>().join(" ")));
    if !vb.is_null() { release(vb); }
    let (mut ib, mut ifmt, mut ioff) = (std::ptr::null_mut(), 0u32, 0u32);
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj, *mut u32, *mut u32)>(ctx, 80)(ctx, &mut ib, &mut ifmt, &mut ioff);
    crate::diag::trace(&format!("batch IB fmt {ifmt} off {ioff} {:?}", read(ib, ioff, 24)));
    if !ib.is_null() { release(ib); }
    let mut srv = [std::ptr::null_mut::<Obj>(); 2];
    slot::<unsafe extern "system" fn(*mut Obj, u32, u32, *mut *mut Obj)>(ctx, 73)(ctx, 0, 2, srv.as_mut_ptr());
    for (i, v) in srv.iter().enumerate().filter(|(_, v)| !v.is_null()) {
        let mut res = std::ptr::null_mut();
        slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(*v, 7)(*v, &mut res);
        let tex = if res.is_null() { res } else { qi(res, &IID_TEXTURE2D) };
        if !tex.is_null() {
            let mut d = [0u32; 11];
            slot::<unsafe extern "system" fn(*mut Obj, *mut [u32; 11])>(tex, 10)(tex, &mut d);
            if d[4] == 87 || d[4] == 28 {
                let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n < 8 { crate::dcomp::dump(d3d, ctx, tex, d[0], d[1], d[4], &dir.join(format!("src-{n}-slot{i}-{}x{}.bmp", d[0], d[1]))); }
            } else {
                let sd: [u32; 11] = [d[0], d[1], 1, 1, d[4], 1, 0, 3, 0, 0x20000, 0];
                let mut st = std::ptr::null_mut();
                let mut nz = usize::MAX;
                if slot::<unsafe extern "system" fn(*mut Obj, *const [u32; 11], *const c_void, *mut *mut Obj) -> Hr>(d3d, 5)(d3d, &sd, std::ptr::null(), &mut st) >= 0 {
                    slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, *mut Obj)>(ctx, 47)(ctx, st, tex);
                    let mut m: (*const u8, u32, u32) = (std::ptr::null(), 0, 0);
                    if slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, u32, u32, u32, *mut (*const u8, u32, u32)) -> Hr>(ctx, 14)(ctx, st, 0, 1, 0, &mut m) >= 0 {
                        nz = std::slice::from_raw_parts(m.0, m.1 as usize * d[1] as usize).iter().filter(|&&b| b != 0).count();
                        let row = |y: usize| std::slice::from_raw_parts(m.0.add(y * m.1 as usize + 118), 20).to_vec();
                        crate::diag::trace(&format!("A8 rows 0-4 x118..138: {:?} {:?} {:?} {:?} {:?}", row(0), row(1), row(2), row(3), row(4)));
                        slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, u32)>(ctx, 15)(ctx, st, 0);
                    }
                    release(st);
                }
                crate::diag::trace(&format!("batch source slot {i}: {}x{} format {} nonzero {nz}", d[0], d[1], d[4]));
            }
            release(tex);
        }
        if !res.is_null() { release(res); }
        release(*v);
    }
