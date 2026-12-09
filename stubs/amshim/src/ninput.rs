pub const TAP: u32 = 2;
pub const SECONDARY_TAP: u32 = 3;

#[derive(Default)]
pub struct Ic { pub cfg: [u32; 7], pub units: u32, down: Option<(u32, [i32; 2])>, moved: bool, last: Option<(u32, [i32; 2], u32)> }

pub struct Limits { pub drag: [i32; 2], pub dbl: [i32; 2], pub dbl_ms: u32 }

impl Ic {
    pub fn feed(&mut self, flags: u32, px: [i32; 2], time: u32, l: &Limits) -> Option<(u32, u32)> {
        let near = |a: [i32; 2], r: [i32; 2]| (a[0] - px[0]).abs() <= r[0] && (a[1] - px[1]).abs() <= r[1];
        if flags & 4 != 0 {
            match self.down {
                None => { self.down = Some((if flags & 0x20 != 0 { 3 } else { 1 }, px)); self.moved = false; }
                Some((_, p)) => if !near(p, l.drag) { self.moved = true; },
            }
            return None;
        }
        let (b, p) = self.down.take()?;
        if self.moved || !near(p, l.drag) { return None; }
        if b == 3 { return (self.cfg[SECONDARY_TAP as usize] & 1 != 0).then_some((SECONDARY_TAP, 1)); }
        if self.cfg[TAP as usize] & 1 == 0 { return None; }
        let count = match self.last {
            Some((t, p, 1)) if self.cfg[TAP as usize] & 2 != 0 && time.wrapping_sub(t) <= l.dbl_ms && near(p, l.dbl) => 2,
            _ => 1,
        };
        self.last = Some((time, px, count));
        Some((TAP, count))
    }
}

#[cfg(windows)]
mod exports {
    use super::*;
    use crate::pointer::PointerInfo;
    use std::ffi::c_void;

    #[repr(C)]
    struct Output { id: u32, flags: u32, ty: u32, x: f32, y: f32, args: [u32; 15] }
    struct Ctx { ic: Ic, cb: usize, data: usize, buf: Vec<PointerInfo> }

    #[link(name = "user32")]
    extern "system" { fn GetSystemMetrics(i: i32) -> i32; fn GetDoubleClickTime() -> u32; }

    const E_INVALIDARG: i32 = 0x8007_0057u32 as i32;

    unsafe fn ctx<'a>(h: *mut c_void) -> Option<&'a mut Ctx> { (h as *mut Ctx).as_mut() }

    unsafe fn process(c: &mut Ctx, infos: &[PointerInfo]) {
        let l = Limits { drag: [GetSystemMetrics(68), GetSystemMetrics(69)], dbl: [GetSystemMetrics(36), GetSystemMetrics(37)], dbl_ms: GetDoubleClickTime() };
        for i in infos {
            let Some((id, count)) = c.ic.feed(i.flags, i.px, i.time, &l) else { continue };
            let (x, y) = if c.ic.units == 1 { (i.px[0] as f32, i.px[1] as f32) } else { (i.himetric[0] as f32, i.himetric[1] as f32) };
            let mut o = Output { id, flags: 3, ty: i.ty, x, y, args: [0; 15] };
            o.args[0] = count;
            crate::diag::trace(&format!("ninput: interaction {id} count {count} at {x},{y}"));
            if c.cb != 0 { std::mem::transmute::<usize, unsafe extern "system" fn(usize, *const Output)>(c.cb)(c.data, &o); }
        }
    }

    #[no_mangle]
    pub unsafe extern "system" fn CreateInteractionContext(out: *mut *mut c_void) -> i32 {
        if out.is_null() { return E_INVALIDARG; }
        *out = Box::into_raw(Box::new(Ctx { ic: Ic::default(), cb: 0, data: 0, buf: Vec::new() })) as *mut c_void;
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn DestroyInteractionContext(h: *mut c_void) -> i32 {
        if h.is_null() { return E_INVALIDARG; }
        drop(Box::from_raw(h as *mut Ctx));
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn RegisterOutputCallbackInteractionContext(h: *mut c_void, cb: usize, data: usize) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        (c.cb, c.data) = (cb, data);
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn SetInteractionConfigurationInteractionContext(h: *mut c_void, n: u32, cfg: *const [u32; 2]) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        if n > 0 && cfg.is_null() { return E_INVALIDARG; }
        for e in std::slice::from_raw_parts(cfg, n as usize) { if let Some(v) = c.ic.cfg.get_mut(e[0] as usize) { *v = e[1]; } }
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn GetInteractionConfigurationInteractionContext(h: *mut c_void, n: u32, cfg: *mut [u32; 2]) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        if n > 0 && cfg.is_null() { return E_INVALIDARG; }
        for e in std::slice::from_raw_parts_mut(cfg, n as usize) { e[1] = c.ic.cfg.get(e[0] as usize).copied().unwrap_or(0); }
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn SetPropertyInteractionContext(h: *mut c_void, prop: u32, v: u32) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        if prop == 1 { c.ic.units = v; }
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn GetPropertyInteractionContext(h: *mut c_void, prop: u32, v: *mut u32) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        if v.is_null() { return E_INVALIDARG; }
        *v = match prop { 1 => c.ic.units, 3 => 1, _ => 0 };
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn GetStateInteractionContext(h: *mut c_void, _info: *const PointerInfo, state: *mut u32) -> i32 {
        if ctx(h).is_none() || state.is_null() { return E_INVALIDARG; }
        *state = 0;
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn BufferPointerPacketsInteractionContext(h: *mut c_void, n: u32, infos: *const PointerInfo) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        if n > 0 && infos.is_null() { return E_INVALIDARG; }
        c.buf.extend_from_slice(std::slice::from_raw_parts(infos, n as usize));
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn ProcessBufferedPacketsInteractionContext(h: *mut c_void) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        let buf = std::mem::take(&mut c.buf);
        process(c, &buf);
        0
    }
    #[no_mangle]
    pub unsafe extern "system" fn ProcessPointerFramesInteractionContext(h: *mut c_void, entries: u32, pointers: u32, infos: *const PointerInfo) -> i32 {
        let Some(c) = ctx(h) else { return E_INVALIDARG };
        let n = entries as usize * pointers as usize;
        if n > 0 && infos.is_null() { return E_INVALIDARG; }
        process(c, std::slice::from_raw_parts(infos, n));
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const L: Limits = Limits { drag: [4, 4], dbl: [4, 4], dbl_ms: 500 };
    #[test]
    fn taps() {
        let mut ic = Ic::default();
        ic.cfg[TAP as usize] = 3;
        ic.cfg[SECONDARY_TAP as usize] = 1;
        assert_eq!(ic.feed(0x26, [10, 10], 0, &L), None);
        assert_eq!(ic.feed(0x2, [11, 10], 50, &L), Some((SECONDARY_TAP, 1)));
        assert_eq!(ic.feed(0x2, [11, 10], 60, &L), None);
        assert_eq!(ic.feed(0x6, [10, 10], 100, &L), None);
        assert_eq!(ic.feed(0x2, [10, 10], 150, &L), Some((TAP, 1)));
        ic.feed(0x6, [10, 10], 200, &L);
        assert_eq!(ic.feed(0x2, [10, 10], 250, &L), Some((TAP, 2)));
        ic.feed(0x6, [10, 10], 300, &L);
        assert_eq!(ic.feed(0x2, [10, 10], 350, &L), Some((TAP, 1)));
        ic.feed(0x6, [10, 10], 2000, &L);
        ic.feed(0x6, [30, 10], 2010, &L);
        assert_eq!(ic.feed(0x2, [10, 10], 2050, &L), None);
        ic.cfg[SECONDARY_TAP as usize] = 0;
        ic.feed(0x26, [10, 10], 3000, &L);
        assert_eq!(ic.feed(0x2, [10, 10], 3050, &L), None);
    }
}
