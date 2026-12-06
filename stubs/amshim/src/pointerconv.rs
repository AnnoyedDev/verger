pub const WM_POINTERUPDATE: u32 = 0x245;
pub const WM_POINTERDOWN: u32 = 0x246;
pub const WM_POINTERUP: u32 = 0x247;
pub const WM_POINTERWHEEL: u32 = 0x24e;
pub const WM_POINTERHWHEEL: u32 = 0x24f;

#[derive(Debug, PartialEq)]
pub struct Pointer { pub msg: u32, pub hiword: u16, pub flags: u32, pub change: u32, pub wheel: i16 }

pub fn translate(msg: u32, wparam: usize) -> Option<Pointer> {
    let mk = wparam as u32 & 0xffff;
    let buttons = (if mk & 1 != 0 { 0x10 } else { 0 }) | (if mk & 2 != 0 { 0x20 } else { 0 }) | (if mk & 0x10 != 0 { 0x40 } else { 0 });
    let base = 0x2 | 0x2000 | 0x4000 | buttons | if buttons != 0 { 0x4 } else { 0 };
    let (change, down) = match msg {
        0x200 => (0, None),
        0x201 | 0x203 => (1, Some(true)), 0x202 => (2, Some(false)),
        0x204 | 0x206 => (3, Some(true)), 0x205 => (4, Some(false)),
        0x207 | 0x209 => (5, Some(true)), 0x208 => (6, Some(false)),
        0x20a | 0x20e => {
            let wheel = (wparam >> 16) as u16 as i16;
            let (m, f) = if msg == 0x20a { (WM_POINTERWHEEL, 0x80000) } else { (WM_POINTERHWHEEL, 0x100000) };
            return Some(Pointer { msg: m, hiword: wheel as u16, flags: base | f, change: 0, wheel });
        }
        _ => return None,
    };
    let only = buttons.count_ones() == 1;
    let (m, f) = match down {
        Some(true) if only => (WM_POINTERDOWN, 0x10000),
        Some(false) if buttons == 0 => (WM_POINTERUP, 0x40000),
        _ => (WM_POINTERUPDATE, 0x20000),
    };
    Some(Pointer { msg: m, hiword: (base & 0xffff) as u16, flags: base | f, change, wheel: 0 })
}

pub fn is_call_to(code: &[u8], site: usize, target: usize) -> bool {
    code.len() >= 5 && code[0] == 0xe8 && (site as i64 + 5 + i32::from_le_bytes([code[1], code[2], code[3], code[4]]) as i64) == target as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clicks() {
        let d = translate(0x201, 1).unwrap();
        assert_eq!((d.msg, d.change, d.flags & 0x10014), (WM_POINTERDOWN, 1, 0x10014));
        let u = translate(0x202, 0).unwrap();
        assert_eq!((u.msg, u.change, u.flags & 0x40004), (WM_POINTERUP, 2, 0x40000));
        let m = translate(0x200, 0).unwrap();
        assert_eq!((m.msg, m.hiword), (WM_POINTERUPDATE, 0x6002));
        assert_eq!(translate(0x204, 3).unwrap().msg, WM_POINTERUPDATE);
        let w = translate(0x20a, (0xff88usize << 16) | 0).unwrap();
        assert_eq!((w.msg, w.wheel), (WM_POINTERWHEEL, -120));
        assert_eq!(translate(0xa0, 0), None);
    }
    #[test]
    fn call_site() {
        let rel = (0xa86b0i64 - (0x8738bb + 5)) as i32;
        let mut c = vec![0xe8]; c.extend(rel.to_le_bytes());
        assert!(is_call_to(&c, 0x8738bb, 0xa86b0));
        assert!(!is_call_to(&c, 0x8738bc, 0xa86b0));
        assert!(!is_call_to(&[0x31, 0xc0, 0x0f, 0x1f, 0x00], 0x8738bb, 0xa86b0));
    }
}
