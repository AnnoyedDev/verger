pub fn insert_index(children: &[usize], insert_above: bool, reference: Option<usize>) -> usize {
    match reference.and_then(|r| children.iter().position(|&c| c == r)) {
        Some(i) => if insert_above { i + 1 } else { i },
        None => if insert_above { children.len() } else { 0 },
    }
}

pub fn clip_copy(x: i32, y: i32, sw: u32, sh: u32, bw: u32, bh: u32) -> Option<(u32, u32, [u32; 4])> {
    let (l, t) = ((-x).max(0), (-y).max(0));
    let r = (sw as i64).min(bw as i64 - x as i64);
    let b = (sh as i64).min(bh as i64 - y as i64);
    if (l as i64) >= r || (t as i64) >= b { return None; }
    Some(((x + l) as u32, (y + t) as u32, [l as u32, t as u32, r as u32, b as u32]))
}

pub fn bmp(w: u32, h: u32, pitch: usize, px: &[u8]) -> Vec<u8> {
    let row = w as usize * 4;
    let size = 54 + row * h as usize;
    let mut v = Vec::with_capacity(size);
    v.extend_from_slice(b"BM");
    v.extend_from_slice(&(size as u32).to_le_bytes());
    v.extend_from_slice(&[0, 0, 0, 0]);
    v.extend_from_slice(&54u32.to_le_bytes());
    v.extend_from_slice(&40u32.to_le_bytes());
    v.extend_from_slice(&(w as i32).to_le_bytes());
    v.extend_from_slice(&(-(h as i32)).to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&32u16.to_le_bytes());
    v.extend_from_slice(&[0u8; 24]);
    for y in 0..h as usize { v.extend_from_slice(&px[y * pitch..y * pitch + row]); }
    v
}

#[cfg(windows)]
pub use win::*;

#[cfg(windows)]
mod win {
    use super::{bmp, clip_copy, insert_index};
    use crate::com::*;
    use crate::diag::trace;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
    use std::sync::{LazyLock, Mutex};

    const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
    const IID_DEVICE: Guid = g(0xc37ea93a, 0xe7aa, 0x450d, [0xb1, 0x6f, 0x97, 0x46, 0xcb, 0x04, 0x07, 0xf3]);
    const IID_DEVICE2: Guid = g(0x75f6468d, 0x1b8e, 0x447c, [0x9b, 0xc6, 0x75, 0xfe, 0xa8, 0x0b, 0x5b, 0x25]);
    const IID_DESKTOP: Guid = g(0x5f4633fe, 0x1e08, 0x4cb8, [0x8c, 0x75, 0xce, 0x24, 0x33, 0x3f, 0x56, 0x02]);
    const IID_DESKTOP_PARTNER: Guid = g(0xd14b6158, 0xc3fa, 0x4bce, [0x9c, 0x1f, 0xb6, 0x1d, 0x86, 0x65, 0xea, 0xb0]);
    const IID_DESKTOP_PARTNER3: Guid = g(0x28d6ad3d, 0xee2a, 0x4bcd, [0x94, 0x19, 0x7d, 0x54, 0x80, 0x04, 0x35, 0xb1]);
    const IID_DEVICE_INTERNAL: Guid = g(0x6b556968, 0x2d25, 0x11e2, [0x99, 0xf6, 0x8b, 0xc3, 0x60, 0x88, 0x70, 0x9b]);
    const IID_DEVICE3: Guid = g(0x0987cb06, 0xf916, 0x48bf, [0x8d, 0x35, 0xce, 0x76, 0x41, 0x78, 0x1b, 0xd9]);
    const IID_VISUAL: Guid = g(0x4d93059d, 0x097b, 0x4651, [0x9a, 0x60, 0xf0, 0xf2, 0x51, 0x16, 0xe2, 0xf3]);
    const IID_VISUAL2: Guid = g(0xe8de1639, 0x4331, 0x4b26, [0xbc, 0x5f, 0x6a, 0x32, 0x1d, 0x34, 0x7a, 0x85]);
    const IID_VISUAL_DEBUG: Guid = g(0xfed2b808, 0x5eb4, 0x43a0, [0xae, 0xa3, 0x35, 0xf6, 0x52, 0x80, 0xf9, 0x1b]);
    const IID_VISUAL3: Guid = g(0x2775f462, 0xb6c1, 0x4015, [0xb0, 0xbe, 0xb3, 0xe7, 0xd6, 0xa4, 0x97, 0x6d]);
    const IID_VISUAL_PARTNER: Guid = g(0x2c4eef28, 0x1bc0, 0x4736, [0xb7, 0xdd, 0xb6, 0x26, 0x92, 0xf9, 0xbd, 0x67]);
    const IID_TARGET: Guid = g(0xeacdd04c, 0x117e, 0x4e17, [0x88, 0xf4, 0xd1, 0xb1, 0x2b, 0x0e, 0x3d, 0x89]);
    const IID_SURFACE: Guid = g(0xbb8a4953, 0x2c99, 0x4f5a, [0x96, 0xf5, 0x48, 0x19, 0x02, 0x7f, 0xa3, 0xac]);
    const IID_VSURFACE: Guid = g(0xae471c51, 0x5f53, 0x4a24, [0x8d, 0x3e, 0xd0, 0xc3, 0x9c, 0x30, 0xb3, 0xf0]);
    const IID_SURFACE_INTERNAL: Guid = g(0x5680c979, 0x14c8, 0x48b5, [0x8b, 0x92, 0x32, 0x47, 0x37, 0x9f, 0xd9, 0x07]);
    const IID_SURFACE_FACTORY: Guid = g(0xe334bc12, 0x3937, 0x4e02, [0x85, 0xeb, 0xfc, 0xf4, 0xeb, 0x30, 0xd2, 0xc8]);
    const IID_D3D11_DEVICE: Guid = g(0xdb6f6ddb, 0xac77, 0x4e88, [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40]);
    const IID_TEXTURE2D: Guid = g(0x6f15aaf2, 0xd208, 0x4e89, [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c]);
    const IID_DXGI_DEVICE: Guid = g(0x54ec77fa, 0x1377, 0x44e6, [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c]);
    const IID_DXGI_FACTORY2: Guid = g(0x50c83a1c, 0xe072, 0x4c48, [0x87, 0xb0, 0x36, 0x30, 0xfa, 0x36, 0xa6, 0xd0]);

    const FMT_B8G8R8A8: u32 = 87;

    #[link(name = "user32")]
    extern "system" { fn GetClientRect(h: *mut c_void, r: *mut [i32; 4]) -> i32; fn GetClassNameW(h: *mut c_void, b: *mut u16, n: i32) -> i32; fn InternalGetWindowText(h: *mut c_void, b: *mut u16, n: i32) -> i32; fn GetAncestor(h: *mut c_void, f: u32) -> *mut c_void; fn IsWindowVisible(h: *mut c_void) -> i32; }
    #[link(name = "kernel32")]
    extern "system" {
        fn QueryPerformanceCounter(v: *mut i64) -> i32;
        fn QueryPerformanceFrequency(v: *mut i64) -> i32;
        fn CreateEventW(a: *mut c_void, manual: i32, init: i32, name: *const u16) -> *mut c_void;
        fn SetEvent(h: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn DuplicateHandle(sp: *mut c_void, h: *mut c_void, tp: *mut c_void, out: *mut *mut c_void, access: u32, inherit: i32, opts: u32) -> i32;
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
    }

    fn gs(i: &Guid) -> String {
        format!("{{{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{}}}", i.0, i.1, i.2, i.3[0], i.3[1],
                i.3[2..].iter().map(|b| format!("{b:02x}")).collect::<String>())
    }

    struct Own(*mut Obj);
    unsafe impl Send for Own {}
    unsafe impl Sync for Own {}
    impl Own {
        unsafe fn add(o: *mut Obj) -> Own { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(o, 1)(o); Own(o) }
    }
    impl Clone for Own { fn clone(&self) -> Own { unsafe { Own::add(self.0) } } }
    impl Drop for Own { fn drop(&mut self) { if !self.0.is_null() { unsafe { release(self.0) } } } }

    #[repr(C)]
    struct Com<T> { vt: *const *const (), refs: AtomicU32, d: T }
    fn new_com<T, const N: usize>(vt: &'static Vtbl<N>, d: T) -> *mut Obj {
        Box::into_raw(Box::new(Com { vt: vt.0.as_ptr(), refs: AtomicU32::new(1), d })) as *mut Obj
    }
    unsafe fn data<'a, T>(o: *mut Obj) -> &'a T { &(*(o as *mut Com<T>)).d }
    unsafe fn is<const N: usize>(o: *mut Obj, vt: &'static Vtbl<N>) -> bool { !o.is_null() && (*o).vtbl == vt.0.as_ptr() }
    unsafe extern "system" fn c_addref<T>(o: *mut Obj) -> u32 { (*(o as *mut Com<T>)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
    unsafe extern "system" fn c_release<T>(o: *mut Obj) -> u32 {
        let n = (*(o as *mut Com<T>)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
        if n == 0 { let _dl = crate::d2d::D2dLock::new(); drop(Box::from_raw(o as *mut Com<T>)); }
        n
    }
    unsafe fn answer(o: *mut Obj, out: *mut *mut Obj) -> Hr {
        slot::<unsafe extern "system" fn(*mut Obj) -> u32>(o, 1)(o);
        *out = o;
        S_OK
    }
    unsafe fn miss(what: &str, iid: *const Guid, out: *mut *mut Obj) -> Hr {
        trace(&format!("dcomp {what} QI miss {}", gs(&*iid)));
        *out = std::ptr::null_mut();
        E_NOINTERFACE
    }
    unsafe extern "system" fn ok(_: *mut Obj) -> Hr { S_OK }

    unsafe extern "system" fn sink_qi(o: *mut Obj, _: *const Guid, out: *mut *mut Obj) -> Hr { *out = o; S_OK }
    static SINK_VTBL: Vtbl<64> = {
        let mut v = [ok as *const (); 64];
        v[0] = sink_qi as *const ();
        v[1] = addref as *const ();
        v[2] = release_static as *const ();
        Vtbl(v)
    };
    static SINK: Obj = Obj { vtbl: SINK_VTBL.0.as_ptr() };
    unsafe extern "system" fn create_sink(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = &SINK as *const Obj as *mut Obj; S_OK }

    struct Effect { opacity: std::sync::atomic::AtomicU32 }
    unsafe extern "system" fn e_qi(o: *mut Obj, _: *const Guid, out: *mut *mut Obj) -> Hr { answer(o, out) }
    unsafe extern "system" fn e_opacity(o: *mut Obj, v: f32) -> Hr { data::<Effect>(o).opacity.store(v.to_bits(), Ordering::Relaxed); S_OK }
    unsafe extern "system" fn e_opacity_anim(_: *mut Obj, _a: *mut Obj) -> Hr { trace("dcomp EffectGroup animated opacity ignored"); S_OK }
    static EFFECT_VTBL: Vtbl<6> = Vtbl([e_qi as *const (), c_addref::<Effect> as *const (), c_release::<Effect> as *const (),
        e_opacity_anim as *const (), e_opacity as *const (), ok as *const ()]);
    unsafe extern "system" fn create_effect_group(_: *mut Obj, out: *mut *mut Obj) -> Hr {
        *out = new_com(&EFFECT_VTBL, Effect { opacity: std::sync::atomic::AtomicU32::new(1f32.to_bits()) });
        S_OK
    }
    unsafe fn hidden(e: &Option<Own>) -> bool { e.as_ref().is_some_and(|e| f32::from_bits(data::<Effect>(e.0).opacity.load(Ordering::Relaxed)) <= 0.0) }

    struct Tex { tex: Own, w: u32, h: u32 }
    struct Surface { d3d: Own, fmt: u32, tex: Mutex<Tex> }

    unsafe fn texture(d3d: *mut Obj, w: u32, h: u32, fmt: u32) -> Result<Own, Hr> {
        #[repr(C)]
        struct Desc { w: u32, h: u32, mips: u32, arr: u32, fmt: u32, samples: u32, quality: u32, usage: u32, bind: u32, cpu: u32, misc: u32 }
        let misc = if fmt == FMT_B8G8R8A8 || fmt == 91 { 0x200 } else { 0 };
        let d = Desc { w: w.max(1), h: h.max(1), mips: 1, arr: 1, fmt, samples: 1, quality: 0, usage: 0, bind: 0x20 | 0x8, cpu: 0, misc };
        let mut t = std::ptr::null_mut();
        let hr = slot::<unsafe extern "system" fn(*mut Obj, *const Desc, *const c_void, *mut *mut Obj) -> Hr>(d3d, 5)(d3d, &d, std::ptr::null(), &mut t);
        if hr < 0 { trace(&format!("dcomp CreateTexture2D {w}x{h} fmt {fmt} failed {hr:#x}")); return Err(hr); }
        Ok(Own(t))
    }
    unsafe fn context(d3d: *mut Obj) -> Own {
        let mut c = std::ptr::null_mut();
        slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj)>(d3d, 40)(d3d, &mut c);
        Own(c)
    }
    unsafe fn copy(ctx: *mut Obj, dst: *mut Obj, x: u32, y: u32, src: *mut Obj, bx: [u32; 4]) {
        let b = [bx[0], bx[1], 0, bx[2], bx[3], 1];
        slot::<unsafe extern "system" fn(*mut Obj, *mut Obj, u32, u32, u32, u32, *mut Obj, u32, *const [u32; 6])>(ctx, 46)(ctx, dst, 0, x, y, 0, src, 0, &b);
    }

    unsafe extern "system" fn s_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
        let i = *iid;
        if i == IID_IUNKNOWN || i == IID_SURFACE || i == IID_VSURFACE { return answer(o, out); }
        if i == IID_SURFACE_INTERNAL { *out = new_com(&SURF_INTERNAL_VTBL, Own::add(o)); return S_OK; }
        miss("surface", iid, out)
    }
    unsafe extern "system" fn s_begin(o: *mut Obj, rect: *const [i32; 4], iid: *const Guid, out: *mut *mut Obj, off: *mut [i32; 2]) -> Hr {
        let _dl = crate::d2d::D2dLock::new();
        let t = data::<Surface>(o).tex.lock().unwrap();
        let hr = slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(t.tex.0, 0)(t.tex.0, iid, out);
        if hr < 0 { trace(&format!("dcomp BeginDraw wants {}", gs(&*iid))); return hr; }
        if FRAMES.load(Ordering::Relaxed) < 5 { trace(&format!("dcomp BeginDraw {o:?} -> {:?} as {} rect {:?}", *out, gs(&*iid), rect.as_ref())); }
        if !off.is_null() { *off = if rect.is_null() { [0, 0] } else { [(*rect)[0], (*rect)[1]] }; }
