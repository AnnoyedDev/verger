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
        if !dir.is_null() { *dir = d.unwrap_or(false) as u32; }
        if !ambiguous.is_null() { *ambiguous = d.is_none() as i32; }
        S_OK
    }
    static PRIVATE_ANALYZER_VTBL: Vtbl<4> = Vtbl([t_qi::<0> as *const (), t_addref::<0> as *const (), t_release::<0> as *const (), reading_direction as *const ()]);

    unsafe extern "system" fn layout_axes(l: *mut Obj, axes: *const [u32; 2], n: u32, range: u64) -> Hr {
        let pairs: Vec<(u32, f32)> = (0..n as usize).map(|i| { let a = *axes.add(i); (a[0], f32::from_bits(a[1])) }).collect();
        let (w, st, sy) = axes_to_wws(&pairs);
        type Set = unsafe extern "system" fn(*mut Obj, u32, u64) -> Hr;
        let hr = slot::<Set>(l, 32)(l, w, range);
        if hr < 0 { return hr; }
        let hr = slot::<Set>(l, 33)(l, sy, range);
        if hr < 0 { return hr; }
        slot::<Set>(l, 34)(l, st, range)
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
    }

    unsafe extern "system" fn add_mappings(_: *mut Obj, _fallback: *mut Obj) -> Hr { S_OK }

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().collect() }
    static SYSTEM_FONTS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    unsafe fn family_font(coll: *mut Obj, name: &[u16], weight: u32, style: u32, stretch: u32) -> *mut Obj {
        if coll.is_null() { return std::ptr::null_mut(); }
        let (mut idx, mut exists) = (0u32, 0i32);
        let mut name = name.to_vec();
        name.push(0);
        if slot::<unsafe extern "system" fn(*mut Obj, *const u16, *mut u32, *mut i32) -> Hr>(coll, 5)(coll, name.as_ptr(), &mut idx, &mut exists) < 0 || exists == 0 { return std::ptr::null_mut(); }
        let mut fam = std::ptr::null_mut();
        if slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *mut Obj) -> Hr>(coll, 4)(coll, idx, &mut fam) < 0 || fam.is_null() { return std::ptr::null_mut(); }
        let mut font = std::ptr::null_mut();
        slot::<unsafe extern "system" fn(*mut Obj, u32, u32, u32, *mut *mut Obj) -> Hr>(fam, 7)(fam, weight, stretch, style, &mut font);
        release(fam);
        font
    }
    unsafe fn has_char(font: *mut Obj, c: u32) -> bool {
        let mut b = 0i32;
        !font.is_null() && slot::<unsafe extern "system" fn(*mut Obj, u32, *mut i32) -> Hr>(font, 12)(font, c, &mut b) >= 0 && b != 0
    }
    unsafe fn source_text<'a>(src: *mut Obj, pos: u32, len: u32) -> &'a [u16] {
        let (mut p, mut n) = (std::ptr::null::<u16>(), 0u32);
        if src.is_null() || slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *const u16, *mut u32) -> Hr>(src, 3)(src, pos, &mut p, &mut n) < 0 || p.is_null() { return &[]; }
        std::slice::from_raw_parts(p, n.min(len) as usize)
    }
    const FALLBACK_FAMILIES: [&str; 6] = ["Noto Sans CJK JP", "Yu Gothic UI", "Meiryo UI", "MS Gothic", "Noto Sans CJK SC", "Droid Sans Fallback"];
    unsafe fn font_for_char(c: u32, weight: u32, style: u32, stretch: u32) -> *mut Obj {
        let system = SYSTEM_FONTS.get().map_or(std::ptr::null_mut(), |&c| c as *mut Obj);
        if system.is_null() { return std::ptr::null_mut(); }
        for name in script_family(c).into_iter().chain(FALLBACK_FAMILIES) {
            let f = family_font(system, &wide(name), weight, style, stretch);
            if has_char(f, c) { return f; }
            if !f.is_null() { release(f); }
        }
        std::ptr::null_mut()
    }
    unsafe fn map_run(src: *mut Obj, pos: u32, len: u32, base: *mut Obj, family: *const u16, weight: u32, style: u32, stretch: u32) -> (*mut Obj, u32) {
        let primary = pick_font(base, family, weight, style, stretch);
        let text = source_text(src, pos, len);
        if text.is_empty() || primary.is_null() { return (primary, len); }
        let (n, covered) = split_run(text, |c| c < 0x20 || is_private_use(c) || is_ignorable(c) || has_char(primary, c));
        if covered { return (primary, n as u32); }
        let c0 = chars(text).next().map_or(0, |c| c.0);
        let alt = font_for_char(c0, weight, style, stretch);
        static TOLD: std::sync::Once = std::sync::Once::new();
        TOLD.call_once(|| crate::diag::trace(&format!("dwrite: fallback for U+{c0:04X}: {}", if alt.is_null() { "none" } else { "found" })));
        if alt.is_null() { return (primary, n as u32); }
        release(primary);
        let (m, _) = split_run(&text[..n], |c| !has_char(alt, c));
        (alt, m as u32)
    }
    unsafe extern "system" fn map_characters(_: *mut Obj, src: *mut Obj, pos: u32, len: u32, base: *mut Obj, family: *const u16,
        weight: u32, style: u32, stretch: u32, mapped_len: *mut u32, font: *mut *mut Obj, scale: *mut f32) -> Hr {
        let (f, n) = map_run(src, pos, len, base, family, weight, style, stretch);
        *font = f;
        *mapped_len = n.max(1).min(len);
        *scale = 1.0;
        S_OK
    }
    const IID_IDWRITEFONTFALLBACK1: Guid = Guid(0x2397599d, 0xdd0d, 0x4681, [0xbd, 0x6a, 0xf4, 0xf3, 0x1e, 0xaa, 0xde, 0x77]);
    const IID_IDWRITEFONTFACE5: Guid = Guid(0x98eff3a5, 0xb667, 0x479a, [0xb1, 0x45, 0xe2, 0xfa, 0x5b, 0x9f, 0xdc, 0x29]);
    unsafe extern "system" fn map_characters1(_: *mut Obj, src: *mut Obj, pos: u32, len: u32, base: *mut Obj, family: *const u16,
        axes: *const [u32; 2], n: u32, mapped_len: *mut u32, scale: *mut f32, face: *mut *mut Obj) -> Hr {
        let pairs: Vec<(u32, f32)> = (0..n as usize).map(|i| { let a = *axes.add(i); (a[0], f32::from_bits(a[1])) }).collect();
        let (w, st, sy) = axes_to_wws(&pairs);
        let (f, n) = map_run(src, pos, len, base, family, w, sy, st);
        *face = std::ptr::null_mut();
        if !f.is_null() {
            let mut ff = std::ptr::null_mut();
            if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(f, 13)(f, &mut ff) >= 0 && !ff.is_null() {
                *face = qi(ff, &IID_IDWRITEFONTFACE5);
                release(ff);
            }
            release(f);
        }
        *mapped_len = n.max(1).min(len);
        *scale = 1.0;
        S_OK
    }
    unsafe fn patch_fallback(fb: *mut Obj) {
        patch_vtbl(fb, 3, map_characters as *const ());
        let f1 = qi(fb, &IID_IDWRITEFONTFALLBACK1);
        if !f1.is_null() { patch_vtbl(f1, 4, map_characters1 as *const ()); release(f1); }
    }
    unsafe fn pick_font(base: *mut Obj, family: *const u16, weight: u32, style: u32, stretch: u32) -> *mut Obj {
        let name: Vec<u16> = if family.is_null() { Vec::new() } else { std::slice::from_raw_parts(family, (0..).take_while(|&i| *family.add(i) != 0).count()).to_vec() };
        let system = SYSTEM_FONTS.get().map_or(std::ptr::null_mut(), |&c| c as *mut Obj);
        let mut f = family_font(base, &name, weight, style, stretch);
        if f.is_null() { f = family_font(system, &name, weight, style, stretch); }
        for alt in ["Segoe UI", "Tahoma", "Liberation Sans", "DejaVu Sans", "Arial"] {
            if !f.is_null() { break; }
            f = family_font(system, &wide(alt), weight, style, stretch);
        }
        if f.is_null() && !system.is_null() {
            let mut fam = std::ptr::null_mut();
            if slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *mut Obj) -> Hr>(system, 4)(system, 0, &mut fam) >= 0 && !fam.is_null() {
                slot::<unsafe extern "system" fn(*mut Obj, u32, u32, u32, *mut *mut Obj) -> Hr>(fam, 7)(fam, weight, stretch, style, &mut f);
                release(fam);
            }
        }
        f
    }

    #[no_mangle]
    pub unsafe extern "system" fn DWriteCreateFactory(ty: u32, iid: *const Guid, out: *mut *mut Obj) -> Hr {
        let name: Vec<u16> = "dwrite.dll\0".encode_utf16().collect();
        let f = GetProcAddress(LoadLibraryW(name.as_ptr()), b"DWriteCreateFactory\0".as_ptr());
        if f.is_null() { return E_NOTIMPL; }
        let real: unsafe extern "system" fn(u32, *const Guid, *mut *mut Obj) -> Hr = std::mem::transmute(f);
        let hr = real(ty, iid, out);
        static ONCE: std::sync::Once = std::sync::Once::new();
        if hr >= 0 {
            ONCE.call_once(|| {
                let mut fac = std::ptr::null_mut();
                if real(0, &IID_IDWRITEFACTORY, &mut fac) < 0 { return; }
                let f6 = qi(fac, &IID_IDWRITEFACTORY6);
                if !f6.is_null() {
                    for model in 0..2 {
                        let mut c = std::ptr::null_mut();
                        slot::<unsafe extern "system" fn(*mut Obj, i32, i32, *mut *mut Obj) -> Hr>(f6, 51)(f6, 0, model, &mut c);
                    }
                    release(f6);
                }
                let mut coll = std::ptr::null_mut();
                if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj, i32) -> Hr>(fac, 3)(fac, &mut coll, 0) >= 0 {
                    let mut fam = std::ptr::null_mut();
                    if slot::<unsafe extern "system" fn(*mut Obj, u32, *mut *mut Obj) -> Hr>(coll, 4)(coll, 0, &mut fam) >= 0 {
                        let f2 = qi(fam, &IID_IDWRITEFONTFAMILY2);
                        if !f2.is_null() { patch_vtbl(f2, 12, matching_fonts as *const ()); release(f2); }
                        release(fam);
                    }
                    if SYSTEM_FONTS.set(coll as usize).is_err() { release(coll); }
                }
                let (mut fmt, mut lay) = (std::ptr::null_mut(), std::ptr::null_mut());
                let fam: Vec<u16> = "Tahoma\0".encode_utf16().collect();
                let loc: Vec<u16> = "en-us\0".encode_utf16().collect();
                if slot::<unsafe extern "system" fn(*mut Obj, *const u16, *mut Obj, u32, u32, u32, f32, *const u16, *mut *mut Obj) -> Hr>(fac, 15)(
                    fac, fam.as_ptr(), std::ptr::null_mut(), 400, 0, 5, 12.0, loc.as_ptr(), &mut fmt) >= 0 {
                    if slot::<unsafe extern "system" fn(*mut Obj, *const u16, u32, *mut Obj, f32, f32, *mut *mut Obj) -> Hr>(fac, 18)(
                        fac, fam.as_ptr(), 1, fmt, 100.0, 100.0, &mut lay) >= 0 {
                        patch_vtbl(lay, 84, layout_axes as *const ());
                        release(lay);
                    }
                    release(fmt);
                }
                let f2 = qi(fac, &IID_IDWRITEFACTORY2);
                if !f2.is_null() {
                    let mut b = std::ptr::null_mut();
                    if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(f2, 27)(f2, &mut b) >= 0 && !b.is_null() {
                        patch_vtbl(b, 4, add_mappings as *const ());
                        let mut fb = std::ptr::null_mut();
                        if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(b, 5)(b, &mut fb) >= 0 && !fb.is_null() {
                            patch_fallback(fb);
                            release(fb);
                        }
                        release(b);
                    }
                    let mut fb = std::ptr::null_mut();
                    if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(f2, 26)(f2, &mut fb) >= 0 && !fb.is_null() {
                        patch_fallback(fb);
                        release(fb);
                    }
                    release(f2);
                }
                let mut an = std::ptr::null_mut();
                if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(fac, 21)(fac, &mut an) >= 0 && !an.is_null() {
                    add_interface(an, &[], IID_PRIVATE_ANALYZER, &PRIVATE_ANALYZER_VTBL.0);
                    let a1 = qi(an, &IID_ANALYZER1);
                    if !a1.is_null() {
                        patch_vtbl(a1, 16, justification_opportunities as *const ());
                        patch_vtbl(a1, 17, justify_advances as *const ());
                        patch_vtbl(a1, 18, justified_glyphs as *const ());
                        release(a1);
                    }
                    release(an);
                }
                release(fac);
            });
        }
        hr
    }
}

#[cfg(test)]
mod tests {
    use super::{axes_to_wws, script_family, strong_direction};
    #[test]
    fn script_families() {
        assert_eq!(script_family('ह' as u32), Some("Noto Sans Devanagari"));
        assert_eq!(script_family('ਅ' as u32), Some("Noto Sans Gurmukhi"));
        assert_eq!(script_family('آ' as u32), Some("Noto Sans Arabic"));
        assert_eq!(script_family('한' as u32), Some("Noto Sans CJK KR"));
        assert_eq!(script_family('a' as u32), None);
        assert_eq!(script_family(0xfe0f), None);
    }
    fn w(s: &str) -> Vec<u16> { s.encode_utf16().collect() }

    #[test]
    fn direction() {
        assert_eq!(strong_direction(&w("  12, Hello")), Some(false));
        assert_eq!(strong_direction(&w("(שלום) abc")), Some(true));
        assert_eq!(strong_direction(&w("مرحبا")), Some(true));
        assert_eq!(strong_direction(&w("123 !?")), None);
        assert_eq!(strong_direction(&w("日本語")), Some(false));
    }
    fn t(s: &[u8; 4]) -> u32 { u32::from_le_bytes(*s) }

    #[test]
    fn axes() {
        assert_eq!(axes_to_wws(&[]), (400, 5, 0));
        assert_eq!(axes_to_wws(&[(t(b"wght"), 700.0), (t(b"wdth"), 100.0), (t(b"ital"), 0.0), (t(b"slnt"), 0.0)]), (700, 5, 0));
        assert_eq!(axes_to_wws(&[(t(b"wght"), 349.6), (t(b"ital"), 1.0)]), (350, 5, 2));
        assert_eq!(axes_to_wws(&[(t(b"wdth"), 75.0), (t(b"slnt"), -10.0)]), (400, 3, 1));
        assert_eq!(axes_to_wws(&[(t(b"wdth"), 300.0)]), (400, 9, 0));
        assert_eq!(t(b"wght"), 0x74686777);
    }
    #[test]
    fn split_run_by_coverage() {
        let t: Vec<u16> = "ab告白cd".encode_utf16().collect();
        let latin = |c: u32| c < 0x80;
        assert_eq!(super::split_run(&t, latin), (2, true));
        assert_eq!(super::split_run(&t[2..], latin), (2, false));
        let emoji: Vec<u16> = "😀x".encode_utf16().collect();
        assert_eq!(super::split_run(&emoji, latin), (2, false));
        assert_eq!(super::split_run(&[], latin), (0, true));
        assert!(super::is_private_use(0xe712) && super::is_private_use(0x10278a) && !super::is_private_use(0x544a));
        assert!(super::is_ignorable(0xfe0f) && super::is_ignorable(0x200d) && super::is_ignorable(0xe0101) && !super::is_ignorable(0x2699));
    }
}
