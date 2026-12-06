pub fn format_number(neg: bool, abs: f64, int_digits: i32, frac: i32, grouped: bool, point_always: bool, dec: &str, group: &str) -> String {
    let s = format!("{:.*}", frac.clamp(0, 20) as usize, abs);
    let (int, fr) = s.split_once('.').unwrap_or((&s, ""));
    let int = if int == "0" && int_digits <= 0 && !fr.is_empty() { "" } else { int };
    let int = format!("{:0>w$}", int, w = int_digits.clamp(0, 30) as usize);
    let mut out = String::new();
    if neg && s.bytes().any(|b| b.is_ascii_digit() && b != b'0') { out.push('-'); }
    for (i, c) in int.chars().enumerate() {
        if grouped && i > 0 && (int.len() - i) % 3 == 0 { out.push_str(group); }
        out.push(c);
    }
    if !fr.is_empty() || point_always { out.push_str(dec); }
    out.push_str(fr);
    out
}

#[cfg(windows)]
mod imp {
    use super::format_number;
    use crate::com::*;
    use crate::http::{c_addref, c_qi, c_release, d, fvt, hs, make, nyi, static_factory, vt, Factory};
    use std::ffi::c_void;
    use std::sync::{Mutex, OnceLock};

    const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
    const IID_FORMATTER: Guid = g(0xa5007c49, 0x7676, 0x4db7, [0x86, 0x31, 0x1b, 0x6f, 0xf2, 0x65, 0xca, 0xa9]);
    const IID_FORMATTER2: Guid = g(0xd4a8c1f0, 0x80d0, 0x4b0d, [0xa8, 0x9e, 0x88, 0x2c, 0x1e, 0x8f, 0x83, 0x10]);
    const IID_OPTIONS: Guid = g(0x80332d21, 0xaee1, 0x4a39, [0xba, 0xa2, 0x07, 0xed, 0x8c, 0x96, 0xda, 0xf6]);
    const IID_PARSER: Guid = g(0xe6659412, 0x4a13, 0x4a53, [0x83, 0xa1, 0x39, 0x2f, 0xbe, 0x4c, 0xff, 0x9f]);
    const IID_DECIMAL_FACTORY: Guid = g(0x0d018c9a, 0xe393, 0x46b8, [0xb8, 0x30, 0x7a, 0x69, 0xc8, 0xf8, 0x9f, 0xbb]);
    const T_DECIMAL: u32 = 30;

    #[link(name = "kernel32")]
    extern "system" { fn GetLocaleInfoEx(name: *const u16, ty: u32, buf: *mut u16, n: i32) -> i32; }
    fn locale(ty: u32, def: &str) -> String {
        let mut b = [0u16; 8];
        let n = unsafe { GetLocaleInfoEx(std::ptr::null(), ty, b.as_mut_ptr(), 8) };
        if n > 1 { String::from_utf16_lossy(&b[..n as usize - 1]) } else { def.into() }
    }
    fn languages() -> *mut Obj { unsafe { crate::strvec::new(&crate::glob::current_app_languages()) } }
    fn first_language() -> String { unsafe { crate::glob::current_app_languages().into_iter().next().unwrap_or_else(|| "en-US".into()) } }

    #[derive(Clone, Copy)]
    struct Opts { int_digits: i32, frac: i32, grouped: bool, point_always: bool }
    struct Decimal(Mutex<Opts>);
    static DECIMAL_IIDS: [(Guid, usize); 4] = [(IID_FORMATTER, 0), (IID_FORMATTER2, 1), (IID_OPTIONS, 2), (IID_PARSER, 3)];
    unsafe fn new_decimal() -> *mut Obj {
        make(T_DECIMAL, &[FMT_VT.0.as_ptr(), FMT2_VT.0.as_ptr(), OPTS_VT.0.as_ptr(), PARSE_VT.0.as_ptr()], &DECIMAL_IIDS,
            Decimal(Mutex::new(Opts { int_digits: 1, frac: 0, grouped: false, point_always: false })))
    }
    unsafe fn put<const K: usize>(o: *mut Obj, neg: bool, abs: f64, out: *mut *mut c_void) -> Hr {
        let p = *d::<Decimal, K>(o).0.lock().unwrap();
        *out = hs(&format_number(neg, abs, p.int_digits, p.frac, p.grouped, p.point_always, &locale(0xE, "."), &locale(0xF, ",")));
        S_OK
    }
    unsafe extern "system" fn f_int<const K: usize>(o: *mut Obj, v: i64, out: *mut *mut c_void) -> Hr { put::<K>(o, v < 0, v.unsigned_abs() as f64, out) }
    unsafe extern "system" fn f_uint<const K: usize>(o: *mut Obj, v: u64, out: *mut *mut c_void) -> Hr { put::<K>(o, false, v as f64, out) }
    unsafe extern "system" fn f_double<const K: usize>(o: *mut Obj, v: f64, out: *mut *mut c_void) -> Hr { put::<K>(o, v.is_sign_negative(), v.abs(), out) }
    static FMT_VT: Vtbl<9> = vt!(9, Decimal, 0; f_int::<0>, f_uint::<0>, f_double::<0>);
    static FMT2_VT: Vtbl<9> = vt!(9, Decimal, 1; f_int::<1>, f_uint::<1>, f_double::<1>);
    static PARSE_VT: Vtbl<9> = vt!(9, Decimal, 3; nyi::<3001>, nyi::<3002>, nyi::<3003>);

    unsafe extern "system" fn o_languages(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = languages(); S_OK }
    unsafe extern "system" fn o_region(_: *mut Obj, out: *mut *mut c_void) -> Hr {
        let l = first_language();
        *out = hs(l.rsplit('-').next().filter(|r| r.len() == 2).unwrap_or("US"));
        S_OK
    }
    unsafe extern "system" fn o_resolved(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&first_language()); S_OK }
    unsafe extern "system" fn o_get_i(o: *mut Obj, out: *mut i32, which: u8) -> Hr { let p = *d::<Decimal, 2>(o).0.lock().unwrap(); *out = if which == 0 { p.int_digits } else { p.frac }; S_OK }
    unsafe extern "system" fn o_int(o: *mut Obj, out: *mut i32) -> Hr { o_get_i(o, out, 0) }
    unsafe extern "system" fn o_frac(o: *mut Obj, out: *mut i32) -> Hr { o_get_i(o, out, 1) }
    unsafe extern "system" fn o_put_int(o: *mut Obj, v: i32) -> Hr { d::<Decimal, 2>(o).0.lock().unwrap().int_digits = v; S_OK }
    unsafe extern "system" fn o_put_frac(o: *mut Obj, v: i32) -> Hr { d::<Decimal, 2>(o).0.lock().unwrap().frac = v; S_OK }
    unsafe extern "system" fn o_grouped(o: *mut Obj, out: *mut u8) -> Hr { *out = d::<Decimal, 2>(o).0.lock().unwrap().grouped as u8; S_OK }
    unsafe extern "system" fn o_put_grouped(o: *mut Obj, v: u8) -> Hr { d::<Decimal, 2>(o).0.lock().unwrap().grouped = v != 0; S_OK }
    unsafe extern "system" fn o_point(o: *mut Obj, out: *mut u8) -> Hr { *out = d::<Decimal, 2>(o).0.lock().unwrap().point_always as u8; S_OK }
    unsafe extern "system" fn o_put_point(o: *mut Obj, v: u8) -> Hr { d::<Decimal, 2>(o).0.lock().unwrap().point_always = v != 0; S_OK }
    unsafe extern "system" fn latn(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs("Latn"); S_OK }
    unsafe extern "system" fn ignore(_: *mut Obj, _v: *mut c_void) -> Hr { S_OK }
    static OPTS_VT: Vtbl<20> = vt!(20, Decimal, 2; o_languages, o_region, o_int, o_put_int, o_frac, o_put_frac, o_grouped, o_put_grouped,
        o_point, o_put_point, latn, ignore, o_resolved, o_region);

    unsafe extern "system" fn act_decimal(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_decimal(); S_OK }
    unsafe extern "system" fn create_decimal(_: *mut Obj, _langs: *mut Obj, _region: *mut c_void, out: *mut *mut Obj) -> Hr { *out = new_decimal(); S_OK }
    static DECIMAL_F0: Vtbl<7> = fvt!(7, 0; act_decimal);
    static DECIMAL_F1: Vtbl<7> = fvt!(7, 1; create_decimal);

    pub unsafe fn factory(class: &str) -> *mut Obj {
        static DF: [(Guid, usize); 2] = [(IID_IACTIVATIONFACTORY, 0), (IID_DECIMAL_FACTORY, 1)];
        static C: OnceLock<usize> = OnceLock::new();
        match class {
            "Windows.Globalization.NumberFormatting.DecimalFormatter" => static_factory(&C, &[DECIMAL_F0.0.as_ptr(), DECIMAL_F1.0.as_ptr()], &DF),
            _ => std::ptr::null_mut(),
        }
    }
}
#[cfg(windows)]
pub use imp::factory;

#[cfg(test)]
mod tests {
    use super::format_number as f;
    #[test]
    fn formats() {
        assert_eq!(f(false, 5.0, 2, 0, false, false, ",", " "), "05");
        assert_eq!(f(false, 185.0, 1, 0, false, false, ",", " "), "185");
        assert_eq!(f(false, 1234567.0, 1, 0, true, false, ",", " "), "1 234 567");
        assert_eq!(f(true, 1.26, 1, 1, false, false, ",", " "), "-1,3");
        assert_eq!(f(false, 0.5, 0, 2, false, false, ".", ","), ".50");
        assert_eq!(f(false, 0.0, 0, 0, false, false, ".", ","), "0");
        assert_eq!(f(true, 0.0, 1, 0, false, false, ".", ","), "0");
        assert_eq!(f(false, 3.0, 1, 0, false, true, ".", ","), "3.");
    }
}
