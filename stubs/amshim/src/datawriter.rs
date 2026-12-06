#[derive(Default)]
pub struct Bytes { pub buf: Vec<u8>, pub little: bool, pub enc: i32 }
impl Bytes {
    pub fn int(&mut self, v: u64, size: usize) {
        let le = v.to_le_bytes();
        if self.little { self.buf.extend_from_slice(&le[..size]) } else { self.buf.extend(le[..size].iter().rev()) }
    }
    pub fn string(&mut self, s: &str) -> u32 {
        let n = self.buf.len();
        match self.enc {
            1 => s.encode_utf16().for_each(|u| self.buf.extend(u.to_le_bytes())),
            2 => s.encode_utf16().for_each(|u| self.buf.extend(u.to_be_bytes())),
            _ => self.buf.extend_from_slice(s.as_bytes()),
        }
        (self.buf.len() - n) as u32
    }
}

#[cfg(windows)]
mod imp {
    use super::Bytes;
    use crate::com::*;
    use crate::http::{c_addref, c_qi, c_release, d, fvt, make, nyi, static_factory, vt, Factory};
    use std::ffi::c_void;
    use std::sync::{Mutex, OnceLock};

    const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
    const IID_WRITER: Guid = g(0x64b89265, 0xd341, 0x4922, [0xb3, 0x8a, 0xdd, 0x4a, 0xf8, 0x80, 0x8c, 0x4e]);
    const IID_CLOSABLE: Guid = g(0x30d5a829, 0x7fa4, 0x4026, [0x83, 0xbb, 0xd7, 0x5b, 0xae, 0x4e, 0xa9, 0x9e]);
    const IID_WRITER_FACTORY: Guid = g(0x338c67c2, 0x8b84, 0x4c2b, [0x9c, 0x50, 0x7b, 0x87, 0x67, 0x84, 0x7a, 0x1f]);
    const T_WRITER: u32 = 32;

    struct Writer(Mutex<Bytes>);
    static WRITER_IIDS: [(Guid, usize); 2] = [(IID_WRITER, 0), (IID_CLOSABLE, 1)];
    unsafe fn new_writer() -> *mut Obj { make(T_WRITER, &[WRITER_VT.0.as_ptr(), CLOSE_VT.0.as_ptr()], &WRITER_IIDS, Writer(Mutex::new(Bytes::default()))) }
    unsafe fn w(o: *mut Obj) -> std::sync::MutexGuard<'static, Bytes> { d::<Writer, 0>(o).0.lock().unwrap() }

    unsafe extern "system" fn len(o: *mut Obj, out: *mut u32) -> Hr { *out = w(o).buf.len() as u32; S_OK }
    unsafe extern "system" fn get_enc(o: *mut Obj, out: *mut i32) -> Hr { *out = w(o).enc; S_OK }
    unsafe extern "system" fn put_enc(o: *mut Obj, v: i32) -> Hr { w(o).enc = v; S_OK }
    unsafe extern "system" fn get_order(o: *mut Obj, out: *mut i32) -> Hr { *out = !w(o).little as i32; S_OK }
    unsafe extern "system" fn put_order(o: *mut Obj, v: i32) -> Hr { w(o).little = v == 0; S_OK }
    unsafe extern "system" fn byte(o: *mut Obj, v: u8) -> Hr { w(o).buf.push(v); S_OK }
    unsafe extern "system" fn bytes(o: *mut Obj, n: u32, p: *const u8) -> Hr {
        if n > 0 { if p.is_null() { return E_INVALIDARG; } w(o).buf.extend_from_slice(std::slice::from_raw_parts(p, n as usize)); }
        S_OK
    }
    unsafe extern "system" fn buffer(o: *mut Obj, b: *mut Obj) -> Hr {
        let Some(v) = crate::crypto::read_buffer(b) else { return E_INVALIDARG };
        w(o).buf.extend_from_slice(&v);
        S_OK
    }
    unsafe extern "system" fn buffer_range(o: *mut Obj, b: *mut Obj, start: u32, n: u32) -> Hr {
        let Some(v) = crate::crypto::read_buffer(b) else { return E_INVALIDARG };
        let Some(r) = v.get(start as usize..start as usize + n as usize) else { return E_INVALIDARG };
        w(o).buf.extend_from_slice(r);
        S_OK
    }
    unsafe extern "system" fn guid(o: *mut Obj, g: *const Guid) -> Hr {
        let g = *g;
        let mut b = w(o);
        b.int(g.0 as u64, 4); b.int(g.1 as u64, 2); b.int(g.2 as u64, 2);
        b.buf.extend_from_slice(&g.3);
        S_OK
    }
    unsafe extern "system" fn int<const N: usize>(o: *mut Obj, v: u64) -> Hr { w(o).int(v, N); S_OK }
    unsafe extern "system" fn single(o: *mut Obj, v: f32) -> Hr { w(o).int(v.to_bits() as u64, 4); S_OK }
    unsafe extern "system" fn double(o: *mut Obj, v: f64) -> Hr { w(o).int(v.to_bits(), 8); S_OK }
    unsafe extern "system" fn string(o: *mut Obj, s: *mut c_void, out: *mut u32) -> Hr { *out = w(o).string(&hstring_to_string(s)); S_OK }
    unsafe extern "system" fn measure(o: *mut Obj, s: *mut c_void, out: *mut u32) -> Hr {
        let mut t = Bytes { enc: w(o).enc, ..Default::default() };
        *out = t.string(&hstring_to_string(s));
        S_OK
    }
    unsafe extern "system" fn detach(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = crate::crypto::new_buffer(&std::mem::take(&mut w(o).buf)); S_OK }
    unsafe extern "system" fn ok(_: *mut Obj) -> Hr { S_OK }
    static WRITER_VT: Vtbl<33> = vt!(33, Writer, 0; len, get_enc, put_enc, get_order, put_order, byte, bytes, buffer, buffer_range,
        byte, guid, int::<2>, int::<4>, int::<8>, int::<2>, int::<4>, int::<8>, single, double, int::<8>, int::<8>,
        string, measure, nyi::<3201>, nyi::<3202>, detach, nyi::<3203>);
    static CLOSE_VT: Vtbl<7> = vt!(7, Writer, 1; ok);

    unsafe extern "system" fn act(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_writer(); S_OK }
    unsafe extern "system" fn create(_: *mut Obj, stream: *mut Obj, out: *mut *mut Obj) -> Hr {
        if !stream.is_null() { crate::diag::trace("DataWriter on a stream: the stream is ignored"); }
        *out = new_writer();
        S_OK
    }
    static F0: Vtbl<7> = fvt!(7, 0; act);
    static F1: Vtbl<7> = fvt!(7, 1; create);
    pub unsafe fn factory() -> *mut Obj {
        static IIDS: [(Guid, usize); 2] = [(IID_IACTIVATIONFACTORY, 0), (IID_WRITER_FACTORY, 1)];
        static C: OnceLock<usize> = OnceLock::new();
        static_factory(&C, &[F0.0.as_ptr(), F1.0.as_ptr()], &IIDS)
    }
}
#[cfg(windows)]
pub use imp::factory;

#[cfg(test)]
mod tests {
    use super::Bytes;
    #[test]
    fn byte_order_and_encodings() {
        let mut b = Bytes::default();
        b.int(0x01020304, 4);
        assert_eq!(b.buf, [1, 2, 3, 4]);
        b.little = true;
        b.int(0x0102, 2);
        assert_eq!(&b.buf[4..], [2, 1]);
        let mut s = Bytes { enc: 1, ..Default::default() };
        assert_eq!(s.string("é"), 2);
        assert_eq!(s.buf, [0xe9, 0]);
        let mut u = Bytes::default();
        assert_eq!(u.string("é"), 2);
        assert_eq!(u.buf, [0xc3, 0xa9]);
    }
}
