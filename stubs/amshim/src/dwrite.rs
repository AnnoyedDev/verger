pub fn axes_to_wws(axes: &[(u32, f32)]) -> (u32, u32, u32) {
    let tag = |s: &[u8; 4]| u32::from_le_bytes(*s);
    let (mut weight, mut stretch, mut style) = (400, 5, 0);
    for &(t, v) in axes {
        if t == tag(b"wght") { weight = v.round().clamp(1.0, 999.0) as u32; }
        else if t == tag(b"wdth") {
            stretch = [50.0, 62.5, 75.0, 87.5, 100.0, 112.5, 125.0, 150.0, 200.0f32].iter().position(|&w| v <= w).map_or(9, |i| i as u32 + 1);
        }
        else if t == tag(b"ital") && v >= 0.5 { style = 2; }
        else if t == tag(b"slnt") && v != 0.0 && style == 0 { style = 1; }
    }
    (weight, stretch, style)
}

pub fn strong_direction(text: &[u16]) -> Option<bool> {
    for c in char::decode_utf16(text.iter().copied()).flatten() {
        let u = c as u32;
        if matches!(u, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF) { return Some(true); }
        if c.is_alphabetic() { return Some(false); }
    }
    None
}

fn chars(text: &[u16]) -> impl Iterator<Item = (u32, usize)> + '_ {
    char::decode_utf16(text.iter().copied()).map(|c| match c { Ok(c) => (c as u32, c.len_utf16()), Err(_) => (0xfffd, 1) })
}
pub fn is_private_use(c: u32) -> bool { (0xe000..=0xf8ff).contains(&c) || c >= 0xf0000 }
pub fn is_ignorable(c: u32) -> bool {
    matches!(c, 0xad | 0x180b..=0x180f | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff | 0xe0000..=0xe0fff)
}
pub fn script_family(c: u32) -> Option<&'static str> {
    Some(match c {
        0x0590..=0x05ff | 0xfb1d..=0xfb4f => "Noto Sans Hebrew",
        0x0600..=0x06ff | 0x0750..=0x077f | 0x08a0..=0x08ff | 0xfb50..=0xfdff | 0xfe70..=0xfefe => "Noto Sans Arabic",
        0x0900..=0x097f | 0xa8e0..=0xa8ff => "Noto Sans Devanagari",
        0x0980..=0x09ff => "Noto Sans Bengali",
        0x0a00..=0x0a7f => "Noto Sans Gurmukhi",
        0x0a80..=0x0aff => "Noto Sans Gujarati",
        0x0b00..=0x0b7f => "Noto Sans Oriya",
        0x0b80..=0x0bff => "Noto Sans Tamil",
        0x0c00..=0x0c7f => "Noto Sans Telugu",
        0x0c80..=0x0cff => "Noto Sans Kannada",
        0x0d00..=0x0d7f => "Noto Sans Malayalam",
        0x0d80..=0x0dff => "Noto Sans Sinhala",
        0x0e00..=0x0e7f => "Noto Sans Thai",
        0x0e80..=0x0eff => "Noto Sans Lao",
        0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af => "Noto Sans CJK KR",
        _ => return None,
    })
}
pub fn split_run(text: &[u16], covered: impl Fn(u32) -> bool) -> (usize, bool) {
    let mut it = chars(text);
    let Some((c0, n0)) = it.next() else { return (0, true) };
    let first = covered(c0);
    let mut n = n0;
    for (c, u) in it { if covered(c) != first { break; } n += u; }
    (n, first)
}

#[cfg(windows)]
pub use win::*;

#[cfg(windows)]
mod win {
    use super::{axes_to_wws, chars, is_ignorable, is_private_use, script_family, split_run, strong_direction};
    use crate::extend::{add_interface, t_addref, t_qi, t_release};
    use crate::com::*;
    use std::ffi::c_void;

    const IID_IDWRITEFACTORY: Guid = Guid(0xb859ee5a, 0xd838, 0x4b5b, [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48]);
    const IID_IDWRITEFACTORY2: Guid = Guid(0x0439fc60, 0xca44, 0x4994, [0x8d, 0xee, 0x3a, 0x9a, 0xf7, 0xb7, 0x32, 0xec]);
    const IID_IDWRITEFACTORY6: Guid = Guid(0xf3744d80, 0x21f7, 0x42eb, [0xb3, 0x5d, 0x99, 0x5b, 0xc7, 0x2f, 0xc2, 0x23]);
    const IID_IDWRITEFONTFAMILY2: Guid = Guid(0x3ed49e77, 0xa398, 0x4261, [0xb9, 0xcf, 0xc1, 0x26, 0xc2, 0x13, 0x1e, 0xf3]);
    const IID_IDWRITEFONTLIST2: Guid = Guid(0xc0763a34, 0x77af, 0x445a, [0xb7, 0x35, 0x08, 0xc3, 0x7b, 0x0a, 0x5b, 0xf5]);

    unsafe extern "system" fn matching_fonts(fam: *mut Obj, axes: *const [u32; 2], n: u32, out: *mut *mut Obj) -> Hr {
        *out = std::ptr::null_mut();
        let pairs: Vec<(u32, f32)> = (0..n as usize).map(|i| { let a = *axes.add(i); (a[0], f32::from_bits(a[1])) }).collect();
        let (w, s, st) = axes_to_wws(&pairs);
        let mut list = std::ptr::null_mut();
        let hr = slot::<unsafe extern "system" fn(*mut Obj, u32, u32, u32, *mut *mut Obj) -> Hr>(fam, 8)(fam, w, s, st, &mut list);
        if hr < 0 { return hr; }
        let hr = slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(list, 0)(list, &IID_IDWRITEFONTLIST2, out);
        release(list);
        hr
    }

    const IID_ANALYZER1: Guid = Guid(0x80dad800, 0xe21f, 0x4e83, [0x96, 0xce, 0xbf, 0xcc, 0xe5, 0x00, 0xdb, 0x7c]);
    unsafe extern "system" fn justification_opportunities(_: *mut Obj, _face: *mut Obj, _em: f32, _sa: u64, _len: u32, glyphs: u32,
        _text: *const u16, _cmap: *const u16, _props: *const u16, out: *mut [u32; 4]) -> Hr {
        if out.is_null() { return E_INVALIDARG; }
        std::ptr::write_bytes(out, 0, glyphs as usize);
        S_OK
    }
    unsafe extern "system" fn justify_advances(_: *mut Obj, _width: f32, glyphs: u32, _jo: *const [u32; 4], adv: *const f32, off: *const [f32; 2],
        out_adv: *mut f32, out_off: *mut [f32; 2]) -> Hr {
        if adv.is_null() || out_adv.is_null() { return E_INVALIDARG; }
        std::ptr::copy(adv, out_adv, glyphs as usize);
        if !off.is_null() && !out_off.is_null() { std::ptr::copy(off, out_off, glyphs as usize); }
        S_OK
    }
    unsafe extern "system" fn justified_glyphs(_: *mut Obj, _face: *mut Obj, _em: f32, _sa: u64, len: u32, glyphs: u32, max: u32,
        cmap: *const u16, ids: *const u16, _adv: *const f32, jadv: *const f32, joff: *const [f32; 2], _props: *const u16,
        actual: *mut u32, out_cmap: *mut u16, out_ids: *mut u16, out_adv: *mut f32, out_off: *mut [f32; 2]) -> Hr {
        if actual.is_null() { return E_INVALIDARG; }
        *actual = glyphs;
        if max < glyphs { return 0x8007_007Au32 as i32; }
        std::ptr::copy(cmap, out_cmap, len as usize);
        std::ptr::copy(ids, out_ids, glyphs as usize);
        std::ptr::copy(jadv, out_adv, glyphs as usize);
        std::ptr::copy(joff, out_off, glyphs as usize);
        S_OK
    }
    const IID_PRIVATE_ANALYZER: Guid = Guid(0xb7e6163e, 0x7f46, 0x43b4, [0x84, 0xb3, 0xe4, 0xe6, 0x24, 0x9c, 0x36, 0x5e]);

    unsafe extern "system" fn reading_direction(_: *mut Obj, src: *mut Obj, pos: u32, len: u32, dir: *mut u32, ambiguous: *mut i32) -> Hr {
        let mut text = Vec::new();
        let mut at = pos;
        while !src.is_null() && at < pos.saturating_add(len) {
            let (mut p, mut n) = (std::ptr::null::<u16>(), 0u32);
            if slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *const u16, *mut u32) -> Hr>(src, 3)(src, at, &mut p, &mut n) < 0 || p.is_null() || n == 0 { break; }
            let n = n.min(pos + len - at);
            text.extend_from_slice(std::slice::from_raw_parts(p, n as usize));
            at += n;
        }
        let d = strong_direction(&text);
