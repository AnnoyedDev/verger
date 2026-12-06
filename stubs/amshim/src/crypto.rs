use crate::codec;
use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const IID_IBUFFER: Guid = Guid(0x905a0fe0, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]);
const IID_BYTE_ACCESS: Guid = Guid(0x905a0fef, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]);
const IID_BUFFER_STATICS: Guid = Guid(0x320b7e22, 0x3cb0, 0x4cdf, [0x86, 0x63, 0x1d, 0x28, 0x91, 0x00, 0x65, 0xeb]);
const IID_NAMES: Guid = Guid(0x6b5e0516, 0xde96, 0x4f0a, [0x8d, 0x57, 0xdc, 0xc9, 0xda, 0xe3, 0x6c, 0x76]);
const IID_PROVIDER_STATICS: Guid = Guid(0x9fac9741, 0x5cc4, 0x4336, [0xae, 0x38, 0x62, 0x12, 0xb7, 0x5a, 0x91, 0x5a]);
const IID_PROVIDER: Guid = Guid(0xbe9b3080, 0xb2c3, 0x422b, [0xbc, 0xe1, 0xec, 0x90, 0xef, 0xb5, 0xd7, 0xb5]);
const IID_HASH: Guid = Guid(0x5904d1b6, 0xad31, 0x4603, [0xa3, 0xa4, 0xb1, 0xbd, 0xa9, 0x8e, 0x25, 0x62]);
const IID_CLOSABLE: Guid = Guid(0x30d5a829, 0x7fa4, 0x4026, [0x83, 0xbb, 0xd7, 0x5b, 0xae, 0x4e, 0xa9, 0x9e]);

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(h: *mut *mut c_void, alg: *const u16, imp: *const u16, flags: u32) -> i32;
    fn BCryptHash(h: *mut c_void, secret: *const u8, n: u32, input: *const u8, len: u32, out: *mut u8, outlen: u32) -> i32;
    fn BCryptGenRandom(h: *mut c_void, buf: *mut u8, n: u32, flags: u32) -> i32;
}
#[link(name = "ole32")]
extern "system" { fn CoTaskMemAlloc(n: usize) -> *mut u8; }

fn hs(s: &str) -> *mut c_void { std::mem::ManuallyDrop::new(HString::new(s)).0 }

#[repr(C)]
struct Buffer { vtbl: *const *const (), access: *const *const (), refs: AtomicU32, len: AtomicU32, bytes: Box<[u8]> }

pub unsafe fn new_buffer(data: &[u8]) -> *mut Obj {
    Box::into_raw(Box::new(Buffer { vtbl: BUF_VTBL.0.as_ptr(), access: ACCESS_VTBL.0.as_ptr(), refs: AtomicU32::new(1), len: AtomicU32::new(data.len() as u32), bytes: data.into() })) as *mut Obj
}
unsafe extern "system" fn b_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let b = o as *mut Buffer;
    let i = *iid;
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_IBUFFER || i == IID_AGILE { o }
        else if i == IID_BYTE_ACCESS { std::ptr::addr_of_mut!((*b).access) as *mut Obj }
        else { *out = std::ptr::null_mut(); return E_NOINTERFACE };
    (&(*b)).refs.fetch_add(1, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn b_addref(o: *mut Obj) -> u32 { (&(*(o as *mut Buffer))).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn b_release(o: *mut Obj) -> u32 {
    let n = (&(*(o as *mut Buffer))).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut Buffer)); }
    n
}
unsafe extern "system" fn b_capacity(o: *mut Obj, v: *mut u32) -> Hr { *v = (&(*(o as *mut Buffer))).bytes.len() as u32; S_OK }
unsafe extern "system" fn b_len(o: *mut Obj, v: *mut u32) -> Hr { *v = (&(*(o as *mut Buffer))).len.load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn b_set_len(o: *mut Obj, v: u32) -> Hr {
    let b = &*(o as *mut Buffer);
    if v as usize > b.bytes.len() { return E_INVALIDARG; }
    b.len.store(v, Ordering::Relaxed);
    S_OK
}
static BUF_VTBL: Vtbl<9> = Vtbl([
    b_qi as *const (), b_addref as *const (), b_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    b_capacity as *const (), b_len as *const (), b_set_len as *const (),
]);
unsafe fn buf_of(o: *mut Obj) -> *mut Obj { (o as *mut *const *const ()).sub(1) as *mut Obj }
unsafe extern "system" fn a_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { b_qi(buf_of(o), iid, out) }
unsafe extern "system" fn a_addref(o: *mut Obj) -> u32 { b_addref(buf_of(o)) }
unsafe extern "system" fn a_release(o: *mut Obj) -> u32 { b_release(buf_of(o)) }
unsafe extern "system" fn a_bytes(o: *mut Obj, p: *mut *mut u8) -> Hr { *p = (&mut (*(buf_of(o) as *mut Buffer))).bytes.as_mut_ptr(); S_OK }
static ACCESS_VTBL: Vtbl<4> = Vtbl([a_qi as *const (), a_addref as *const (), a_release as *const (), a_bytes as *const ()]);

pub unsafe fn read_buffer(b: *mut Obj) -> Option<Vec<u8>> {
    if b.is_null() { return None; }
    let ib = qi(b, &IID_IBUFFER);
    if ib.is_null() { return None; }
    let mut len = 0u32;
    slot::<unsafe extern "system" fn(*mut Obj, *mut u32) -> Hr>(ib, 7)(ib, &mut len);
    release(ib);
    let ba = qi(b, &IID_BYTE_ACCESS);
    if ba.is_null() { return None; }
    let mut p = std::ptr::null_mut();
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut *mut u8) -> Hr>(ba, 3)(ba, &mut p);
    release(ba);
    if hr < 0 || (p.is_null() && len > 0) { return None; }
    Some(if len == 0 { Vec::new() } else { std::slice::from_raw_parts(p, len as usize).to_vec() })
}

unsafe fn put_buf(out: *mut *mut Obj, data: &[u8]) -> Hr { if out.is_null() { return E_INVALIDARG; } *out = new_buffer(data); S_OK }
unsafe extern "system" fn cb_compare(_: *mut Obj, a: *mut Obj, b: *mut Obj, eq: *mut u8) -> Hr { *eq = (read_buffer(a) == read_buffer(b)) as u8; S_OK }
unsafe extern "system" fn cb_random(_: *mut Obj, n: u32, out: *mut *mut Obj) -> Hr {
    let mut v = vec![0u8; n as usize];
    if n > 0 && BCryptGenRandom(std::ptr::null_mut(), v.as_mut_ptr(), n, 2) < 0 { return E_FAIL; }
    put_buf(out, &v)
}
unsafe extern "system" fn cb_random_number(_: *mut Obj, out: *mut u32) -> Hr {
    BCryptGenRandom(std::ptr::null_mut(), out as *mut u8, 4, 2);
    S_OK
}
unsafe extern "system" fn cb_from_bytes(_: *mut Obj, n: u32, data: *const u8, out: *mut *mut Obj) -> Hr {
    if n > 0 && data.is_null() { return E_INVALIDARG; }
    put_buf(out, if n == 0 { &[] } else { std::slice::from_raw_parts(data, n as usize) })
}
unsafe extern "system" fn cb_to_bytes(_: *mut Obj, b: *mut Obj, n: *mut u32, data: *mut *mut u8) -> Hr {
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    let p = CoTaskMemAlloc(v.len().max(1));
    if p.is_null() { return 0x8007_000Eu32 as i32; }
    std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
    *n = v.len() as u32;
    *data = p;
    S_OK
}
unsafe extern "system" fn cb_from_hex(_: *mut Obj, s: *mut c_void, out: *mut *mut Obj) -> Hr {
    match codec::hex_decode(&hstring_to_string(s)) { Some(v) => put_buf(out, &v), None => E_INVALIDARG }
}
unsafe extern "system" fn cb_to_hex(_: *mut Obj, b: *mut Obj, out: *mut *mut c_void) -> Hr {
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    *out = hs(&codec::hex_encode(&v));
    S_OK
}
unsafe extern "system" fn cb_from_b64(_: *mut Obj, s: *mut c_void, out: *mut *mut Obj) -> Hr {
    match codec::b64_decode(&hstring_to_string(s)) { Some(v) => put_buf(out, &v), None => E_INVALIDARG }
}
unsafe extern "system" fn cb_to_b64(_: *mut Obj, b: *mut Obj, out: *mut *mut c_void) -> Hr {
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    *out = hs(&codec::b64_encode(&v));
    S_OK
}
unsafe extern "system" fn cb_str_to_bin(_: *mut Obj, s: *mut c_void, enc: i32, out: *mut *mut Obj) -> Hr {
    put_buf(out, &codec::string_to_binary(&hstring_to_string(s), enc))
}
unsafe extern "system" fn cb_bin_to_str(_: *mut Obj, enc: i32, b: *mut Obj, out: *mut *mut c_void) -> Hr {
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    *out = hs(&codec::binary_to_string(&v, enc));
    S_OK
}
static CB_VTBL: Vtbl<17> = Vtbl([
    statics_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    cb_compare as *const (), cb_random as *const (), cb_random_number as *const (), cb_from_bytes as *const (), cb_to_bytes as *const (),
    cb_from_hex as *const (), cb_to_hex as *const (), cb_from_b64 as *const (), cb_to_b64 as *const (), cb_str_to_bin as *const (), cb_bin_to_str as *const (),
]);
static CRYPTO_BUFFER: Obj = Obj { vtbl: CB_VTBL.0.as_ptr() };

unsafe extern "system" fn n_md5(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs("MD5"); S_OK }
unsafe extern "system" fn n_sha1(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs("SHA1"); S_OK }
unsafe extern "system" fn n_sha256(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs("SHA256"); S_OK }
unsafe extern "system" fn n_sha384(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs("SHA384"); S_OK }
unsafe extern "system" fn n_sha512(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs("SHA512"); S_OK }
static NAMES_VTBL: Vtbl<11> = Vtbl([
    statics_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    n_md5 as *const (), n_sha1 as *const (), n_sha256 as *const (), n_sha384 as *const (), n_sha512 as *const (),
]);
static NAMES: Obj = Obj { vtbl: NAMES_VTBL.0.as_ptr() };

#[repr(C)]
struct Provider { vtbl: *const *const (), name: String, alg: usize, len: u32 }
static PROVIDERS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

unsafe fn hash(alg: usize, len: u32, data: &[u8]) -> Option<Vec<u8>> {
    let mut out = vec![0u8; len as usize];
    (BCryptHash(alg as *mut c_void, std::ptr::null(), 0, data.as_ptr(), data.len() as u32, out.as_mut_ptr(), len) >= 0).then_some(out)
}
unsafe extern "system" fn p_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_PROVIDER || i == IID_AGILE { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn p_name(o: *mut Obj, s: *mut *mut c_void) -> Hr { *s = hs(&(&*(o as *mut Provider)).name); S_OK }
unsafe extern "system" fn p_len(o: *mut Obj, v: *mut u32) -> Hr { *v = (&*(o as *mut Provider)).len; S_OK }
unsafe extern "system" fn p_hash_data(o: *mut Obj, b: *mut Obj, out: *mut *mut Obj) -> Hr {
    let p = &*(o as *mut Provider);
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    match hash(p.alg, p.len, &v) { Some(h) => put_buf(out, &h), None => E_FAIL }
}
unsafe extern "system" fn p_create_hash(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = Box::into_raw(Box::new(Hash { vtbl: HASH_VTBL.0.as_ptr(), closable: CLOSE_VTBL.0.as_ptr(), refs: AtomicU32::new(1), provider: o as usize, data: Mutex::new(Vec::new()) })) as *mut Obj;
    S_OK
}
static PROVIDER_VTBL: Vtbl<10> = Vtbl([
    p_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    p_name as *const (), p_len as *const (), p_hash_data as *const (), p_create_hash as *const (),
]);

#[repr(C)]
struct Hash { vtbl: *const *const (), closable: *const *const (), refs: AtomicU32, provider: usize, data: Mutex<Vec<u8>> }
unsafe extern "system" fn h_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let h = o as *mut Hash;
    let i = *iid;
    *out = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_HASH || i == IID_AGILE { o }
        else if i == IID_CLOSABLE { std::ptr::addr_of_mut!((*h).closable) as *mut Obj }
        else { *out = std::ptr::null_mut(); return E_NOINTERFACE };
    (&(*h)).refs.fetch_add(1, Ordering::Relaxed);
    S_OK
}
unsafe extern "system" fn h_addref(o: *mut Obj) -> u32 { (&(*(o as *mut Hash))).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn h_release(o: *mut Obj) -> u32 {
    let n = (&(*(o as *mut Hash))).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut Hash)); }
    n
}
unsafe extern "system" fn h_append(o: *mut Obj, b: *mut Obj) -> Hr {
    let Some(v) = read_buffer(b) else { return E_INVALIDARG };
    (&(*(o as *mut Hash))).data.lock().unwrap().extend_from_slice(&v);
    S_OK
}
unsafe extern "system" fn h_value(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let h = &*(o as *mut Hash);
    let data = std::mem::take(&mut *h.data.lock().unwrap());
    let p = &*(h.provider as *mut Provider);
    match hash(p.alg, p.len, &data) { Some(v) => put_buf(out, &v), None => E_FAIL }
}
static HASH_VTBL: Vtbl<8> = Vtbl([
    h_qi as *const (), h_addref as *const (), h_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    h_append as *const (), h_value as *const (),
]);
unsafe fn hash_of(o: *mut Obj) -> *mut Obj { (o as *mut *const *const ()).sub(1) as *mut Obj }
unsafe extern "system" fn c_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { h_qi(hash_of(o), iid, out) }
unsafe extern "system" fn c_addref(o: *mut Obj) -> u32 { h_addref(hash_of(o)) }
unsafe extern "system" fn c_release(o: *mut Obj) -> u32 { h_release(hash_of(o)) }
unsafe extern "system" fn c_close(_: *mut Obj) -> Hr { S_OK }
static CLOSE_VTBL: Vtbl<7> = Vtbl([
    c_qi as *const (), c_addref as *const (), c_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    c_close as *const (),
]);

unsafe extern "system" fn ps_open(_: *mut Obj, name: *mut c_void, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    let n = hstring_to_string(name).to_ascii_uppercase();
    let len = match n.as_str() { "MD5" => 16, "SHA1" => 20, "SHA256" => 32, "SHA384" => 48, "SHA512" => 64, _ => { *out = std::ptr::null_mut(); return E_INVALIDARG; } };
    let mut list = PROVIDERS.lock().unwrap();
    if let Some(&p) = list.iter().find(|&&p| (&*(p as *mut Provider)).name == n) { *out = p as *mut Obj; return S_OK; }
    let w: Vec<u16> = n.encode_utf16().chain([0]).collect();
    let mut alg = std::ptr::null_mut();
    if BCryptOpenAlgorithmProvider(&mut alg, w.as_ptr(), std::ptr::null(), 0) < 0 { *out = std::ptr::null_mut(); return E_FAIL; }
    let p = Box::into_raw(Box::new(Provider { vtbl: PROVIDER_VTBL.0.as_ptr(), name: n, alg: alg as usize, len })) as usize;
    list.push(p);
    *out = p as *mut Obj;
    S_OK
}
static PS_VTBL: Vtbl<7> = Vtbl([
    statics_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    ps_open as *const (),
]);
static PROVIDER_STATICS: Obj = Obj { vtbl: PS_VTBL.0.as_ptr() };

unsafe extern "system" fn statics_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    let own = if o == &CRYPTO_BUFFER as *const Obj as *mut Obj { IID_BUFFER_STATICS } else if o == &NAMES as *const Obj as *mut Obj { IID_NAMES } else { IID_PROVIDER_STATICS };
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == own { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}

pub fn buffer_factory() -> *mut Obj { &CRYPTO_BUFFER as *const Obj as *mut Obj }
pub fn names_factory() -> *mut Obj { &NAMES as *const Obj as *mut Obj }
pub fn provider_factory() -> *mut Obj { &PROVIDER_STATICS as *const Obj as *mut Obj }
