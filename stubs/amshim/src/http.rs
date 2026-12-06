use crate::com::*;
use crate::httpcore as hc;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
const IID_AGILE: Guid = g(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const IID_SELF: Guid = g(0xa3e5c1f0, 0x7d2b, 0x4c55, [0x9e, 0x61, 0x0b, 0x7f, 0x3d, 0x1a, 0x2c, 0x44]);
const IID_CLOSABLE: Guid = g(0x30d5a829, 0x7fa4, 0x4026, [0x83, 0xbb, 0xd7, 0x5b, 0xae, 0x4e, 0xa9, 0x9e]);
const IID_STRINGABLE: Guid = g(0x96369f54, 0x8eb6, 0x48f0, [0xab, 0xce, 0xc1, 0xb2, 0x11, 0xe6, 0x27, 0xc3]);
const IID_ASYNC_INFO: Guid = g(0x00000036, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_CLIENT: Guid = g(0x7fda1151, 0x3574, 0x4880, [0xa8, 0xba, 0xe6, 0xb1, 0xe0, 0x06, 0x1f, 0x3d]);
const IID_CLIENT2: Guid = g(0xcdd83348, 0xe8b7, 0x4cec, [0xb1, 0xb0, 0xdc, 0x45, 0x5f, 0xe7, 0x2c, 0x92]);
const IID_CLIENT_FACTORY: Guid = g(0xc30c4eca, 0xe3fa, 0x4f99, [0xaf, 0xb4, 0x63, 0xcc, 0x65, 0x00, 0x94, 0x62]);
const IID_FILTER: Guid = g(0xa4cb6dd5, 0x0902, 0x439e, [0xbf, 0xd7, 0xe1, 0x25, 0x52, 0xb1, 0x65, 0xce]);
const IID_BPF: Guid = g(0x71c89b09, 0xe131, 0x4b54, [0xa5, 0x3c, 0xeb, 0x43, 0xff, 0x37, 0xe9, 0xbb]);
const IID_BPF2: Guid = g(0x2ec30013, 0x9427, 0x4900, [0xa0, 0x17, 0xfa, 0x7d, 0xa3, 0xb5, 0xc9, 0xae]);
const IID_BPF3: Guid = g(0xd43f4d4c, 0xbd42, 0x43ae, [0x87, 0x17, 0xad, 0x2c, 0x8f, 0x4b, 0x29, 0x37]);
const IID_BPF4: Guid = g(0x9fe36ccf, 0x2983, 0x4893, [0x94, 0x1f, 0xeb, 0x51, 0x8c, 0xa8, 0xce, 0xf9]);
const IID_BPF_STATICS: Guid = g(0x6d4dee0c, 0xe908, 0x494e, [0xb5, 0xa3, 0x12, 0x63, 0xc9, 0xb8, 0x24, 0x2a]);
const IID_CACHE_CONTROL: Guid = g(0xc77e1cb4, 0x3cea, 0x4eb5, [0xac, 0x85, 0x04, 0xe1, 0x86, 0xe6, 0x3a, 0xb7]);
const IID_REQUEST: Guid = g(0xf5762b3c, 0x74d4, 0x4811, [0xb5, 0xdc, 0x9f, 0x8b, 0x4e, 0x2f, 0x9a, 0xbf]);
const IID_REQUEST_FACTORY: Guid = g(0x5bac994e, 0x3886, 0x412e, [0xae, 0xc3, 0x52, 0xec, 0x7f, 0x25, 0x61, 0x6f]);
const IID_RESPONSE: Guid = g(0xfee200fb, 0x8664, 0x44e0, [0x95, 0xd9, 0x42, 0x69, 0x61, 0x99, 0xbf, 0xfc]);
const IID_RESPONSE_FACTORY: Guid = g(0x52a8af99, 0xf095, 0x43da, [0xb6, 0x0f, 0x7c, 0xfc, 0x2b, 0xc7, 0xea, 0x2f]);
const IID_METHOD: Guid = g(0x728d4022, 0x700d, 0x4fe0, [0xaf, 0xa5, 0x40, 0x29, 0x9c, 0x58, 0xdb, 0xfd]);
const IID_METHOD_FACTORY: Guid = g(0x3c51d10d, 0x36d7, 0x40f8, [0xa8, 0x6d, 0xe7, 0x59, 0xca, 0xf2, 0xf8, 0x3f]);
const IID_METHOD_STATICS: Guid = g(0x64d171f0, 0xd99a, 0x4153, [0x8d, 0xc6, 0xd6, 0x8c, 0xc4, 0xcc, 0xe3, 0x17]);
const IID_CONTENT: Guid = g(0x6b14a441, 0xfba7, 0x4bd2, [0xaf, 0x0a, 0x83, 0x9d, 0xe7, 0xc2, 0x95, 0xda]);
const IID_BUFFER_CONTENT_FACTORY: Guid = g(0xbc20c193, 0xc41f, 0x4ff7, [0x91, 0x23, 0x64, 0x35, 0x73, 0x6e, 0xad, 0xc2]);
const IID_REQ_HEADERS: Guid = g(0xaf40329b, 0xb544, 0x469b, [0x86, 0xb9, 0xac, 0x3d, 0x46, 0x6f, 0xea, 0x36]);
const IID_RESP_HEADERS: Guid = g(0x7a990969, 0xfa3f, 0x41ed, [0xaa, 0xc6, 0xbf, 0x95, 0x79, 0x75, 0xc1, 0x6b]);
const IID_CONTENT_HEADERS: Guid = g(0x40612a44, 0x47ae, 0x4b7e, [0x91, 0x24, 0x69, 0x62, 0x8b, 0x64, 0xaa, 0x18]);
const IID_MEDIA: Guid = g(0x16b28533, 0xe728, 0x4fcb, [0xbd, 0xb0, 0x08, 0xa4, 0x31, 0xa1, 0x48, 0x44]);
const IID_MEDIA_FACTORY: Guid = g(0xbed747a8, 0xcd17, 0x42dd, [0x93, 0x67, 0xab, 0x9c, 0x5b, 0x56, 0xdd, 0x7d]);
const IID_MEDIA_STATICS: Guid = g(0xe04d83df, 0x1d41, 0x4d8c, [0xa2, 0xde, 0x6f, 0xd2, 0xed, 0x87, 0x39, 0x9b]);
const IID_CRED: Guid = g(0xc34cc3cb, 0x542e, 0x4177, [0xa6, 0xc7, 0xb6, 0x74, 0xce, 0x19, 0x3f, 0xbf]);
const IID_CRED_FACTORY: Guid = g(0xf21d9e91, 0x4d1c, 0x4182, [0xbf, 0xd1, 0x34, 0x47, 0x0a, 0x62, 0xf9, 0x50]);
const IID_CRED_STATICS: Guid = g(0xa69b2be6, 0xce8c, 0x4443, [0xa3, 0x5a, 0x1b, 0x72, 0x7b, 0x13, 0x10, 0x36]);
const IID_OP_RESPONSE: Guid = g(0x5d144364, 0x77d7, 0x5eca, [0x8b, 0x09, 0x93, 0x6a, 0x69, 0x44, 0x66, 0x52]);
const IID_OP_BUFFER: Guid = g(0xad960e7f, 0xd73b, 0x56e4, [0xa5, 0x8c, 0x6e, 0xc7, 0x67, 0x8c, 0xfd, 0x88]);
const IID_OP_STRING: Guid = g(0xc8bbcb29, 0x6b64, 0x5ce2, [0xa8, 0x31, 0x03, 0x8f, 0x6e, 0x02, 0x19, 0x9e]);
const IID_OP_INPUT: Guid = g(0x455aa601, 0xf13e, 0x5dee, [0xb9, 0xcb, 0x16, 0xb5, 0x31, 0x99, 0x63, 0x27]);
const IID_OP_BUFFER_U32: Guid = g(0xd26b2819, 0x897f, 0x5c7d, [0x84, 0xd6, 0x56, 0xd7, 0x96, 0x56, 0x14, 0x31]);
const IID_INPUT_STREAM: Guid = g(0x905a0fe2, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]);
const IID_IBUFFER: Guid = g(0x905a0fe0, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]);
const IID_BYTE_ACCESS: Guid = g(0x905a0fef, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]);
const IID_OP_U64: Guid = g(0x8f1db6e3, 0x6556, 0x5516, [0x82, 0x5c, 0x10, 0x21, 0xee, 0x27, 0xcd, 0x0c]);
const IID_OP_REQUEST_RESULT: Guid = g(0x97388336, 0x2eac, 0x5d76, [0xb2, 0x28, 0xd3, 0x2e, 0xf9, 0xa3, 0x81, 0x75]);
const IID_RESPONSE_DONE: Guid = g(0xbeadb572, 0xf9a3, 0x5e93, [0xb6, 0xca, 0xe3, 0x11, 0xb6, 0x59, 0x33, 0xfc]);
const IID_REQUEST_RESULT: Guid = g(0x6acf4da8, 0xb5eb, 0x4a35, [0xa9, 0x02, 0x42, 0x17, 0xfb, 0xe8, 0x20, 0xc5]);
const IID_MAP_SS: Guid = g(0xf6d1f700, 0x49c2, 0x52ae, [0x81, 0x54, 0x82, 0x6f, 0x99, 0x08, 0x77, 0x3c]);
const IID_ITERABLE_KV: Guid = g(0xe9bdaaf0, 0xcbf6, 0x5c72, [0xbe, 0x90, 0x29, 0xcb, 0xf3, 0xa1, 0x31, 0x9b]);
const IID_ITERATOR_KV: Guid = g(0x05eb86f1, 0x7140, 0x5517, [0xb8, 0x8d, 0xcb, 0xae, 0xbe, 0x57, 0xe6, 0xb1]);
const IID_KV_SS: Guid = g(0x60310303, 0x49c5, 0x52e6, [0xab, 0xc6, 0xa9, 0xb3, 0x6e, 0xcc, 0xc7, 0x16]);
const IID_REF_U64: Guid = g(0x6755e376, 0x53bb, 0x568b, [0xa1, 0x1d, 0x17, 0x23, 0x98, 0x68, 0x30, 0x9e]);
const E_BOUNDS: Hr = 0x8000_000Bu32 as i32;

#[repr(C)]
pub(crate) struct Com<T> { faces: [*const *const (); 6], refs: AtomicU32, tag: u32, iids: &'static [(Guid, usize)], data: T }

pub(crate) unsafe fn com<T, const K: usize>(o: *mut Obj) -> *mut Com<T> { (o as *mut *const *const ()).sub(K) as *mut Com<T> }
pub(crate) unsafe fn d<T, const K: usize>(o: *mut Obj) -> &'static T { &(*com::<T, K>(o)).data }
pub(crate) unsafe fn face<T>(c: *mut Com<T>, k: usize) -> *mut Obj { &mut (*c).faces[k] as *mut _ as *mut Obj }
pub(crate) unsafe extern "system" fn c_qi<T, const K: usize>(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let c = com::<T, K>(o);
    let i = *iid;
    let k = if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == IID_SELF { Some(0) } else { (*c).iids.iter().find(|e| e.0 == i).map(|e| e.1) };
    if i == IID_WEAK_SOURCE { *out = new_weak(T_WEAKSRC, face(c, 0)); return S_OK; }
    match k {
        Some(k) => { (*c).refs.fetch_add(1, Ordering::Relaxed); *out = face(c, k); S_OK }
        None => {
            crate::diag::trace(&format!("http: object {} has no {:08x}-{:04x}-{:04x}-{:02x?}", (*c).tag, i.0, i.1, i.2, i.3));
            *out = std::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}
pub(crate) unsafe extern "system" fn c_addref<T, const K: usize>(o: *mut Obj) -> u32 { (*com::<T, K>(o)).refs.fetch_add(1, Ordering::Relaxed) + 1 }
pub(crate) unsafe extern "system" fn c_release<T, const K: usize>(o: *mut Obj) -> u32 {
    let c = com::<T, K>(o);
    let n = (*c).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(c)); }
    n
}
pub(crate) unsafe fn make<T>(tag: u32, vts: &[*const *const ()], iids: &'static [(Guid, usize)], data: T) -> *mut Obj {
    let mut faces = [std::ptr::null(); 6];
    faces[..vts.len()].copy_from_slice(vts);
    let c = Box::into_raw(Box::new(Com { faces, refs: AtomicU32::new(1), tag, iids, data }));
    face(c, 0)
}
pub(crate) unsafe fn ours<T>(o: *mut Obj, tag: u32) -> Option<&'static T> {
    if o.is_null() { return None; }
    let p = qi(o, &IID_SELF);
    if p.is_null() { return None; }
    let c = p as *mut Com<T>;
    let r = if (*c).tag == tag { Some(&(*c).data) } else { None };
    release(p);
    r
}
macro_rules! vt {
    ($n:literal, $t:ty, $k:literal; $($f:expr),* $(,)?) => {
        Vtbl::<$n>([c_qi::<$t, $k> as *const (), c_addref::<$t, $k> as *const (), c_release::<$t, $k> as *const (),
            getiids as *const (), getname as *const (), gettrust as *const (), $($f as *const ()),*])
    };
}
pub(crate) use vt;
pub(crate) unsafe extern "system" fn nyi<const ID: u32>(_: *mut Obj) -> Hr {
    crate::diag::trace(&format!("http: not implemented {ID} from {}", crate::diag::caller(2)));
    E_NOTIMPL
}
unsafe extern "system" fn ok(_: *mut Obj) -> Hr { S_OK }

const IID_WEAK_SOURCE: Guid = g(0x00000038, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_WEAK_REF: Guid = g(0x00000037, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const T_WEAKSRC: u32 = 15; const T_WEAKREF: u32 = 16;
static WEAKSRC_IIDS: [(Guid, usize); 1] = [(IID_WEAK_SOURCE, 0)];
static WEAKREF_IIDS: [(Guid, usize); 1] = [(IID_WEAK_REF, 0)];
unsafe fn new_weak(tag: u32, target: *mut Obj) -> *mut Obj {
    let (vt, iids): (*const *const (), &'static [(Guid, usize)]) = if tag == T_WEAKSRC { (WEAKSRC_VT.0.as_ptr(), &WEAKSRC_IIDS) } else { (WEAKREF_VT.0.as_ptr(), &WEAKREF_IIDS) };
    make(tag, &[vt], iids, P::add(target))
}
unsafe extern "system" fn weak_get(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_weak(T_WEAKREF, d::<P, 0>(o).0); S_OK }
unsafe extern "system" fn weak_resolve(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let t = d::<P, 0>(o).0;
    slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(t, 0)(t, iid, out)
}
static WEAKSRC_VT: Vtbl<4> = Vtbl([c_qi::<P, 0> as *const (), c_addref::<P, 0> as *const (), c_release::<P, 0> as *const (), weak_get as *const ()]);
static WEAKREF_VT: Vtbl<4> = Vtbl([c_qi::<P, 0> as *const (), c_addref::<P, 0> as *const (), c_release::<P, 0> as *const (), weak_resolve as *const ()]);

pub(crate) struct P(pub(crate) *mut Obj);
unsafe impl Send for P {}
unsafe impl Sync for P {}
impl P {
    fn null() -> P { P(std::ptr::null_mut()) }
    pub(crate) unsafe fn add(o: *mut Obj) -> P { if !o.is_null() { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(o, 1)(o); } P(o) }
    pub(crate) unsafe fn out(&self) -> *mut Obj { P::add(self.0).into_raw() }
    pub(crate) fn into_raw(self) -> *mut Obj { let p = self.0; std::mem::forget(self); p }
}
impl Drop for P { fn drop(&mut self) { if !self.0.is_null() { unsafe { release(self.0) } } } }

pub(crate) fn hs(s: &str) -> *mut c_void { std::mem::ManuallyDrop::new(HString::new(s)).0 }
unsafe fn obj_string(o: *mut Obj, slot_no: usize) -> String {
    let mut h = std::ptr::null_mut();
    if o.is_null() || slot::<unsafe extern "system" fn(*mut Obj, *mut *mut c_void) -> Hr>(o, slot_no)(o, &mut h) < 0 { return String::new(); }
    let s = hstring_to_string(h);
    WindowsDeleteString(h);
    s
}
unsafe fn to_string(o: *mut Obj) -> String {
    let s = qi(o, &IID_STRINGABLE);
    if s.is_null() { return String::new(); }
    let r = obj_string(s, 6);
    release(s);
    r
}

const T_CLIENT: u32 = 1; const T_FILTER: u32 = 2; const T_REQUEST: u32 = 3; const T_RESPONSE: u32 = 4; const T_METHOD: u32 = 5;
const T_CONTENT: u32 = 6; const T_HEADERS: u32 = 7; const T_VALUE: u32 = 8; const T_OP: u32 = 9; const T_ITER: u32 = 10;
const T_KV: u32 = 11; const T_CACHE: u32 = 12; const T_REF: u32 = 13; const T_FACTORY: u32 = 14;

struct Headers { kind: u8, list: Mutex<Vec<(String, String)>> }
static HDR_IIDS: [[(Guid, usize); 4]; 3] = [
    [(IID_REQ_HEADERS, 0), (IID_MAP_SS, 1), (IID_ITERABLE_KV, 2), (IID_STRINGABLE, 3)],
    [(IID_RESP_HEADERS, 0), (IID_MAP_SS, 1), (IID_ITERABLE_KV, 2), (IID_STRINGABLE, 3)],
    [(IID_CONTENT_HEADERS, 0), (IID_MAP_SS, 1), (IID_ITERABLE_KV, 2), (IID_STRINGABLE, 3)],
];
unsafe fn new_headers(kind: u8, list: Vec<(String, String)>) -> *mut Obj {
    let own: *const *const () = match kind { 0 => REQ_HDR_VT.0.as_ptr(), 1 => RESP_HDR_VT.0.as_ptr(), _ => CONTENT_HDR_VT.0.as_ptr() };
    make(T_HEADERS, &[own, MAP_VT.0.as_ptr(), ITERABLE_VT.0.as_ptr(), HDR_STR_VT.0.as_ptr()], &HDR_IIDS[kind as usize], Headers { kind, list: Mutex::new(list) })
}
fn headers_list(o: *mut Obj) -> Vec<(String, String)> { unsafe { ours::<Headers>(o, T_HEADERS).map_or(Vec::new(), |h| h.list.lock().unwrap().clone()) } }
unsafe extern "system" fn h_append(o: *mut Obj, n: *mut c_void, v: *mut c_void) -> Hr {
    hc::append(&mut d::<Headers, 0>(o).list.lock().unwrap(), &hstring_to_string(n), &hstring_to_string(v));
    S_OK
}
unsafe extern "system" fn h_try_append(o: *mut Obj, n: *mut c_void, v: *mut c_void, r: *mut u8) -> Hr { h_append(o, n, v); *r = 1; S_OK }
unsafe extern "system" fn h_put_authorization(o: *mut Obj, v: *mut Obj) -> Hr {
    let mut l = d::<Headers, 0>(o).list.lock().unwrap();
    if v.is_null() { hc::remove(&mut l, "Authorization"); } else { hc::set(&mut l, "Authorization", &to_string(v)); }
    S_OK
}
unsafe extern "system" fn h_get_content_length(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    *out = match hc::get(&d::<Headers, 0>(o).list.lock().unwrap(), "Content-Length").and_then(|v| v.parse::<u64>().ok()) {
        Some(n) => make(T_REF, &[REF_VT.0.as_ptr()], &REF_IIDS, n),
        None => std::ptr::null_mut(),
    };
    S_OK
}
const IID_CONTENT_RANGE: Guid = g(0x04d967d3, 0xa4f6, 0x495c, [0x95, 0x30, 0x85, 0x79, 0xfc, 0xba, 0x8a, 0xa9]);
const T_RANGE: u32 = 29;
struct Range { raw: String, unit: String, span: Option<(u64, u64)>, len: Option<u64> }
static RANGE_IIDS: [(Guid, usize); 2] = [(IID_CONTENT_RANGE, 0), (IID_STRINGABLE, 1)];
unsafe extern "system" fn h_get_content_range(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let raw = hc::get(&d::<Headers, 0>(o).list.lock().unwrap(), "Content-Range").unwrap_or_default().to_string();
    *out = match hc::parse_content_range(&raw) {
        Some((unit, span, len)) => make(T_RANGE, &[RANGE_VT.0.as_ptr(), RANGE_STR_VT.0.as_ptr()], &RANGE_IIDS, Range { raw, unit, span, len }),
        None => std::ptr::null_mut(),
    };
    S_OK
}
unsafe fn ref_u64(v: Option<u64>) -> *mut Obj { v.map_or(std::ptr::null_mut(), |n| make(T_REF, &[REF_VT.0.as_ptr()], &REF_IIDS, n)) }
unsafe extern "system" fn r_first(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = ref_u64(d::<Range, 0>(o).span.map(|s| s.0)); S_OK }
unsafe extern "system" fn r_last(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = ref_u64(d::<Range, 0>(o).span.map(|s| s.1)); S_OK }
unsafe extern "system" fn r_len(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = ref_u64(d::<Range, 0>(o).len); S_OK }
unsafe extern "system" fn r_unit(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<Range, 0>(o).unit); S_OK }
unsafe extern "system" fn r_tostring(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<Range, 1>(o).raw); S_OK }
static RANGE_VT: Vtbl<11> = vt!(11, Range, 0; r_first, r_last, r_len, r_unit, nyi::<2901>);
static RANGE_STR_VT: Vtbl<7> = vt!(7, Range, 1; r_tostring);
unsafe extern "system" fn h_put_content_length(o: *mut Obj, v: *mut Obj) -> Hr {
    let mut l = d::<Headers, 0>(o).list.lock().unwrap();
    let mut n = 0u64;
    if v.is_null() || slot::<unsafe extern "system" fn(*mut Obj, *mut u64) -> Hr>(v, 6)(v, &mut n) < 0 { hc::remove(&mut l, "Content-Length"); }
    else { hc::set(&mut l, "Content-Length", &n.to_string()); }
    S_OK
}
unsafe extern "system" fn h_get_content_type(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let v = hc::get(&d::<Headers, 0>(o).list.lock().unwrap(), "Content-Type").map(str::to_string);
    *out = v.map_or(std::ptr::null_mut(), |v| new_media(&v));
    S_OK
}
unsafe extern "system" fn h_put_content_type(o: *mut Obj, v: *mut Obj) -> Hr {
    let s = if v.is_null() { String::new() } else { to_string(v) };
    let mut l = d::<Headers, 0>(o).list.lock().unwrap();
    if s.is_empty() { hc::remove(&mut l, "Content-Type"); } else { hc::set(&mut l, "Content-Type", &s); }
    S_OK
}
const TYPED: [(&str, Guid, &str); 14] = [
    ("Accept", g(0x3c0c6b73, 0x1342, 0x4587, [0xa0, 0x56, 0x18, 0xd0, 0x2f, 0xf6, 0x71, 0x65]), ", "),
    ("Accept-Encoding", g(0x7c0d753e, 0xe899, 0x4378, [0xb5, 0xc8, 0x41, 0x2d, 0x82, 0x07, 0x11, 0xcc]), ", "),
    ("Accept-Language", g(0x885d5abd, 0x4b4f, 0x480a, [0x89, 0xce, 0x8a, 0xed, 0xce, 0xe6, 0xe3, 0xa0]), ", "),
    ("Cache-Control", g(0x9a586b89, 0xd5d0, 0x4fbe, [0xbd, 0x9d, 0xb5, 0xb3, 0x63, 0x68, 0x11, 0xb4]), ", "),
    ("Connection", g(0xe4f56c1d, 0x5142, 0x4e00, [0x8e, 0x0f, 0x01, 0x95, 0x09, 0x33, 0x76, 0x29]), ", "),
    ("Cookie", g(0xf3f44350, 0x581e, 0x4ecc, [0x9f, 0x59, 0xe5, 0x07, 0xd0, 0x4f, 0x06, 0xe6]), "; "),
    ("Expect", g(0xe78521b3, 0xa0e2, 0x4ac4, [0x9e, 0x66, 0x79, 0x70, 0x6c, 0xb9, 0xfd, 0x58]), ", "),
    ("Transfer-Encoding", g(0x202c8c34, 0x2c03, 0x49b8, [0x96, 0x65, 0x73, 0xe2, 0x7c, 0xb2, 0xfc, 0x79]), ", "),
    ("User-Agent", g(0x877df74a, 0xd69b, 0x44f8, [0xad, 0x4f, 0x45, 0x3a, 0xf9, 0xc4, 0x2e, 0xd0]), " "),
    ("Allow", g(0x43bc3ff4, 0x6119, 0x4adf, [0x93, 0x8c, 0x34, 0xbf, 0xff, 0xcf, 0x92, 0xed]), ", "),
    ("Proxy-Authenticate", g(0xca9e5f81, 0xaee0, 0x4353, [0xa1, 0x0b, 0xe6, 0x25, 0xba, 0xbd, 0x64, 0xc2]), ", "),
    ("WWW-Authenticate", g(0xca9e5f81, 0xaee0, 0x4353, [0xa1, 0x0b, 0xe6, 0x25, 0xba, 0xbd, 0x64, 0xc2]), ", "),
    ("Content-Encoding", g(0x7d221721, 0xa6db, 0x436e, [0x8e, 0x83, 0x91, 0x59, 0x61, 0x92, 0x81, 0x9c]), ", "),
    ("Content-Language", g(0x9ebd7ca3, 0x8219, 0x44f6, [0x99, 0x02, 0x8c, 0x56, 0xdf, 0xd3, 0x34, 0x0c]), ", "),
];
static TYPED_IIDS: [[(Guid, usize); 3]; 14] = [
    [(TYPED[0].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[1].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[2].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[3].1, 0), (IID_STRINGABLE, 1), (IID_VECTOR_NAMEVALUE, 2)],
    [(TYPED[4].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[5].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[6].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[7].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[8].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[9].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[10].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[11].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[12].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
    [(TYPED[13].1, 0), (IID_STRINGABLE, 1), (IID_STRINGABLE, 1)],
];
struct Typed { headers: P, idx: usize }
const IID_VECTOR_NAMEVALUE: Guid = g(0x2cf800d4, 0x35d0, 0x545c, [0xab, 0x82, 0xf6, 0x79, 0x3b, 0xe7, 0x4c, 0xba]);
const T_TYPED: u32 = 17;
unsafe extern "system" fn h_typed<const K: usize, const N: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let headers = P::add(face(com::<Headers, K>(o), 0));
    let vt = if TYPED[N].0 == "Cache-Control" { TYPED_CACHE_VT.0.as_ptr() } else { TYPED_VT.0.as_ptr() };
    *out = make(T_TYPED, &[vt, TYPED_STR_VT.0.as_ptr(), TYPED_VEC_VT.0.as_ptr()], &TYPED_IIDS[N], Typed { headers, idx: N });
    S_OK
}
unsafe extern "system" fn ty_parse_add(o: *mut Obj, v: *mut c_void) -> Hr {
    let t = d::<Typed, 0>(o);
    let (name, _, sep) = TYPED[t.idx];
    let Some(h) = ours::<Headers>(t.headers.0, T_HEADERS) else { return E_FAIL };
    let v = hstring_to_string(v);
    let mut l = h.list.lock().unwrap();
    match l.iter_mut().find(|e| e.0.eq_ignore_ascii_case(name)) {
        Some(e) => { e.1.push_str(sep); e.1.push_str(&v); }
        None => l.push((name.to_string(), v)),
    }
    S_OK
}
unsafe extern "system" fn ty_try_parse_add(o: *mut Obj, v: *mut c_void, r: *mut u8) -> Hr { *r = (ty_parse_add(o, v) >= 0) as u8; S_OK }
unsafe extern "system" fn ty_str(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let t = d::<Typed, 1>(o);
    let v = ours::<Headers>(t.headers.0, T_HEADERS).and_then(|h| hc::get(&h.list.lock().unwrap(), TYPED[t.idx].0).map(str::to_string));
    *out = hs(&v.unwrap_or_default());
    S_OK
}
static TYPED_VT: Vtbl<8> = vt!(8, Typed, 0; ty_parse_add, ty_try_parse_add);
const IID_REF_TIMESPAN: Guid = g(0x604d0c4c, 0x91de, 0x5c2a, [0x93, 0x5f, 0x36, 0x2f, 0x13, 0xea, 0xf8, 0x00]);
static REF_TS_IIDS: [(Guid, usize); 1] = [(IID_REF_TIMESPAN, 0)];
const DIRECTIVES: [&str; 4] = ["max-age", "max-stale", "min-fresh", "s-maxage"];
unsafe extern "system" fn cc_dur_get<const I: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let secs = ty_parts(d::<Typed, 0>(o)).iter().filter_map(|p| p.split_once('=')).find(|(n, _)| n.trim().eq_ignore_ascii_case(DIRECTIVES[I]))
        .and_then(|(_, v)| v.trim().trim_matches('"').parse::<u64>().ok());
    *out = secs.map_or(std::ptr::null_mut(), |s| make(T_REF, &[REF_VT.0.as_ptr()], &REF_TS_IIDS, s * 10_000_000));
    S_OK
}
unsafe extern "system" fn cc_dur_put<const I: usize>(o: *mut Obj, v: *mut Obj) -> Hr {
    let t = d::<Typed, 0>(o);
    let Some(h) = ours::<Headers>(t.headers.0, T_HEADERS) else { return E_FAIL };
    let mut parts: Vec<String> = ty_parts(t).into_iter().filter(|p| !p.split('=').next().unwrap_or("").trim().eq_ignore_ascii_case(DIRECTIVES[I])).collect();
    let mut ticks = 0i64;
    if !v.is_null() && slot::<unsafe extern "system" fn(*mut Obj, *mut i64) -> Hr>(v, 6)(v, &mut ticks) >= 0 { parts.push(format!("{}={}", DIRECTIVES[I], ticks / 10_000_000)); }
    let mut l = h.list.lock().unwrap();
    if parts.is_empty() { hc::remove(&mut l, TYPED[t.idx].0); } else { hc::set(&mut l, TYPED[t.idx].0, &parts.join(", ")); }
    S_OK
}
static TYPED_CACHE_VT: Vtbl<16> = vt!(16, Typed, 0; cc_dur_get::<0>, cc_dur_put::<0>, cc_dur_get::<1>, cc_dur_put::<1>, cc_dur_get::<2>, cc_dur_put::<2>, cc_dur_get::<3>, cc_dur_put::<3>, ty_parse_add, ty_try_parse_add);
static TYPED_STR_VT: Vtbl<7> = vt!(7, Typed, 1; ty_str);
unsafe fn ty_parts(t: &Typed) -> Vec<String> {
    ours::<Headers>(t.headers.0, T_HEADERS).and_then(|h| hc::get(&h.list.lock().unwrap(), TYPED[t.idx].0).map(|v| v.split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect())).unwrap_or_default()
}
const IID_NAME_VALUE: Guid = g(0xd8ba7463, 0x5b9a, 0x4d1b, [0x93, 0xf9, 0xaa, 0x5b, 0x44, 0xec, 0xfd, 0xdf]);
const T_NAMEVALUE: u32 = 20;
static NV_IIDS: [(Guid, usize); 2] = [(IID_NAME_VALUE, 0), (IID_STRINGABLE, 1)];
struct NameValue { name: String, value: Mutex<String> }
unsafe extern "system" fn nv_name(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<NameValue, 0>(o).name); S_OK }
unsafe extern "system" fn nv_get(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<NameValue, 0>(o).value.lock().unwrap()); S_OK }
unsafe extern "system" fn nv_put(o: *mut Obj, v: *mut c_void) -> Hr { *d::<NameValue, 0>(o).value.lock().unwrap() = hstring_to_string(v); S_OK }
unsafe extern "system" fn nv_str(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let nv = d::<NameValue, 1>(o);
    let v = nv.value.lock().unwrap();
    *out = hs(&if v.is_empty() { nv.name.clone() } else { format!("{}={}", nv.name, v) });
    S_OK
}
static NV_VT: Vtbl<9> = vt!(9, NameValue, 0; nv_name, nv_get, nv_put);
static NV_STR_VT: Vtbl<7> = vt!(7, NameValue, 1; nv_str);
unsafe extern "system" fn tv_get_at(o: *mut Obj, i: u32, out: *mut *mut Obj) -> Hr {
    let parts = ty_parts(d::<Typed, 2>(o));
    let Some(p) = parts.get(i as usize) else { *out = std::ptr::null_mut(); return E_BOUNDS };
    let (n, v) = p.split_once('=').unwrap_or((p, ""));
    *out = make(T_NAMEVALUE, &[NV_VT.0.as_ptr(), NV_STR_VT.0.as_ptr()], &NV_IIDS, NameValue { name: n.trim().to_string(), value: Mutex::new(v.trim().trim_matches('"').to_string()) });
    S_OK
}
unsafe extern "system" fn tv_size(o: *mut Obj, n: *mut u32) -> Hr { *n = ty_parts(d::<Typed, 2>(o)).len() as u32; S_OK }
unsafe extern "system" fn tv_clear(o: *mut Obj) -> Hr {
    let t = d::<Typed, 2>(o);
    if let Some(h) = ours::<Headers>(t.headers.0, T_HEADERS) { hc::remove(&mut h.list.lock().unwrap(), TYPED[t.idx].0); }
    S_OK
}
unsafe extern "system" fn tv_append(o: *mut Obj, item: *mut Obj) -> Hr {
    let v = to_string(item);
    if v.is_empty() { crate::diag::trace("http: Cache-Control Append of an unprintable value"); return S_OK; }
    let h = HString::new(&v);
    ty_parse_add(face(com::<Typed, 2>(o), 0), h.0)
}
static TYPED_VEC_VT: Vtbl<18> = vt!(18, Typed, 2; tv_get_at, tv_size, nyi::<1808>, nyi::<1809>, nyi::<1810>, nyi::<1811>, nyi::<1812>, tv_append, nyi::<1814>, tv_clear, nyi::<1816>, nyi::<1817>);

static REQ_HDR_VT: Vtbl<35> = vt!(35, Headers, 0;
    h_typed::<0, 0>, h_typed::<0, 1>, h_typed::<0, 2>, nyi::<709>, h_put_authorization, h_typed::<0, 3>, h_typed::<0, 4>, h_typed::<0, 5>, nyi::<714>, nyi::<715>,
    h_typed::<0, 6>, nyi::<717>, nyi::<718>, nyi::<719>, nyi::<720>, nyi::<721>, nyi::<722>, nyi::<723>, nyi::<724>, nyi::<725>,
    nyi::<726>, nyi::<727>, nyi::<728>, nyi::<729>, nyi::<730>, h_typed::<0, 7>, h_typed::<0, 8>, h_append, h_try_append);
static RESP_HDR_VT: Vtbl<22> = vt!(22, Headers, 0;
    nyi::<756>, nyi::<757>, h_typed::<0, 9>, h_typed::<0, 3>, h_typed::<0, 4>, nyi::<761>, nyi::<762>, nyi::<763>, nyi::<764>, h_typed::<0, 10>,
    nyi::<766>, nyi::<767>, h_typed::<0, 7>, h_typed::<0, 11>, h_append, h_try_append);
static CONTENT_HDR_VT: Vtbl<26> = vt!(26, Headers, 0;
    nyi::<806>, nyi::<807>, h_typed::<0, 12>, h_typed::<0, 13>, h_get_content_length, h_put_content_length, nyi::<812>, nyi::<813>, nyi::<814>, nyi::<815>,
    h_get_content_range, nyi::<817>, h_get_content_type, h_put_content_type, nyi::<820>, nyi::<821>, nyi::<822>, nyi::<823>, h_append, h_try_append);
unsafe extern "system" fn m_lookup(o: *mut Obj, k: *mut c_void, v: *mut *mut c_void) -> Hr {
    match hc::get(&d::<Headers, 1>(o).list.lock().unwrap(), &hstring_to_string(k)) {
        Some(s) => { *v = hs(s); S_OK }
        None => { *v = std::ptr::null_mut(); E_BOUNDS }
    }
}
unsafe extern "system" fn m_size(o: *mut Obj, n: *mut u32) -> Hr { *n = d::<Headers, 1>(o).list.lock().unwrap().len() as u32; S_OK }
unsafe extern "system" fn m_haskey(o: *mut Obj, k: *mut c_void, r: *mut u8) -> Hr { *r = hc::get(&d::<Headers, 1>(o).list.lock().unwrap(), &hstring_to_string(k)).is_some() as u8; S_OK }
unsafe extern "system" fn m_insert(o: *mut Obj, k: *mut c_void, v: *mut c_void, replaced: *mut u8) -> Hr {
    *replaced = hc::set(&mut d::<Headers, 1>(o).list.lock().unwrap(), &hstring_to_string(k), &hstring_to_string(v)) as u8;
    S_OK
}
unsafe extern "system" fn m_remove(o: *mut Obj, k: *mut c_void) -> Hr {
    if hc::remove(&mut d::<Headers, 1>(o).list.lock().unwrap(), &hstring_to_string(k)) { S_OK } else { E_BOUNDS }
}
unsafe extern "system" fn m_clear(o: *mut Obj) -> Hr { d::<Headers, 1>(o).list.lock().unwrap().clear(); S_OK }
static MAP_VT: Vtbl<13> = vt!(13, Headers, 1; m_lookup, m_size, m_haskey, nyi::<909>, m_insert, m_remove, m_clear);
unsafe extern "system" fn it_first(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let list = d::<Headers, 2>(o).list.lock().unwrap().clone();
    *out = make(T_ITER, &[ITER_VT.0.as_ptr()], &ITER_IIDS, Iter { list, pos: AtomicU32::new(0) });
    S_OK
}
static ITERABLE_VT: Vtbl<7> = vt!(7, Headers, 2; it_first);
unsafe extern "system" fn h_tostring(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let s: String = d::<Headers, 3>(o).list.lock().unwrap().iter().map(|(n, v)| format!("{n}: {v}\r\n")).collect();
    *out = hs(&s);
    S_OK
}
static HDR_STR_VT: Vtbl<7> = vt!(7, Headers, 3; h_tostring);

struct Iter { list: Vec<(String, String)>, pos: AtomicU32 }
static ITER_IIDS: [(Guid, usize); 1] = [(IID_ITERATOR_KV, 0)];
unsafe fn kv(k: &str, v: &str) -> *mut Obj { make(T_KV, &[KV_VT.0.as_ptr()], &KV_IIDS, (k.to_string(), v.to_string())) }
unsafe extern "system" fn i_current(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let it = d::<Iter, 0>(o);
    match it.list.get(it.pos.load(Ordering::Relaxed) as usize) { Some((k, v)) => { *out = kv(k, v); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn i_has(o: *mut Obj, r: *mut u8) -> Hr { let it = d::<Iter, 0>(o); *r = ((it.pos.load(Ordering::Relaxed) as usize) < it.list.len()) as u8; S_OK }
unsafe extern "system" fn i_next(o: *mut Obj, r: *mut u8) -> Hr {
    let it = d::<Iter, 0>(o);
    let p = (it.pos.load(Ordering::Relaxed) as usize + 1).min(it.list.len());
    it.pos.store(p as u32, Ordering::Relaxed);
    *r = (p < it.list.len()) as u8;
    S_OK
}
unsafe extern "system" fn i_many(o: *mut Obj, cap: u32, items: *mut *mut Obj, n: *mut u32) -> Hr {
    let it = d::<Iter, 0>(o);
    let start = it.pos.load(Ordering::Relaxed) as usize;
    let take: Vec<_> = it.list.iter().skip(start).take(cap as usize).collect();
    for (i, (k, v)) in take.iter().enumerate() { *items.add(i) = kv(k, v); }
    it.pos.store((start + take.len()) as u32, Ordering::Relaxed);
    *n = take.len() as u32;
    S_OK
}
static ITER_VT: Vtbl<10> = vt!(10, Iter, 0; i_current, i_has, i_next, i_many);
static KV_IIDS: [(Guid, usize); 1] = [(IID_KV_SS, 0)];
unsafe extern "system" fn kv_key(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<(String, String), 0>(o).0); S_OK }
unsafe extern "system" fn kv_value(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<(String, String), 0>(o).1); S_OK }
static KV_VT: Vtbl<8> = vt!(8, (String, String), 0; kv_key, kv_value);
static REF_IIDS: [(Guid, usize); 1] = [(IID_REF_U64, 0)];
unsafe extern "system" fn ref_value(o: *mut Obj, v: *mut u64) -> Hr { *v = *d::<u64, 0>(o); S_OK }
static REF_VT: Vtbl<7> = vt!(7, u64, 0; ref_value);

struct Value { cred: bool, a: Mutex<String>, b: Mutex<String> }
static MEDIA_IIDS: [(Guid, usize); 2] = [(IID_MEDIA, 0), (IID_STRINGABLE, 1)];
static CRED_IIDS: [(Guid, usize); 2] = [(IID_CRED, 0), (IID_STRINGABLE, 1)];
unsafe fn new_media(s: &str) -> *mut Obj {
    let (m, c) = hc::parse_media(s);
    make(T_VALUE, &[MEDIA_VT.0.as_ptr(), VALUE_STR_VT.0.as_ptr()], &MEDIA_IIDS, Value { cred: false, a: Mutex::new(m), b: Mutex::new(c) })
}
unsafe fn new_cred(scheme: String, token: String) -> *mut Obj {
    make(T_VALUE, &[CRED_VT.0.as_ptr(), VALUE_STR_VT.0.as_ptr()], &CRED_IIDS, Value { cred: true, a: Mutex::new(scheme), b: Mutex::new(token) })
}
unsafe extern "system" fn v_get_b(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<Value, 0>(o).b.lock().unwrap()); S_OK }
unsafe extern "system" fn v_put_b(o: *mut Obj, v: *mut c_void) -> Hr { *d::<Value, 0>(o).b.lock().unwrap() = hstring_to_string(v); S_OK }
unsafe extern "system" fn v_get_a(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(&d::<Value, 0>(o).a.lock().unwrap()); S_OK }
unsafe extern "system" fn v_put_a(o: *mut Obj, v: *mut c_void) -> Hr { *d::<Value, 0>(o).a.lock().unwrap() = hstring_to_string(v); S_OK }
static MEDIA_VT: Vtbl<11> = vt!(11, Value, 0; v_get_b, v_put_b, v_get_a, v_put_a, nyi::<1010>);
static CRED_VT: Vtbl<9> = vt!(9, Value, 0; nyi::<1106>, v_get_a, v_get_b);
unsafe extern "system" fn v_tostring(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let v = d::<Value, 1>(o);
    let (a, b) = (v.a.lock().unwrap().clone(), v.b.lock().unwrap().clone());
    *out = hs(&if v.cred { if b.is_empty() { a } else { format!("{a} {b}") } } else { hc::format_media(&a, &b) });
    S_OK
}
static VALUE_STR_VT: Vtbl<7> = vt!(7, Value, 1; v_tostring);

static METHOD_IIDS: [(Guid, usize); 2] = [(IID_METHOD, 0), (IID_STRINGABLE, 1)];
unsafe fn new_method(m: &str) -> *mut Obj { make(T_METHOD, &[METHOD_VT.0.as_ptr(), METHOD_STR_VT.0.as_ptr()], &METHOD_IIDS, m.to_string()) }
unsafe extern "system" fn method_get(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(d::<String, 0>(o)); S_OK }
unsafe extern "system" fn method_str(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(d::<String, 1>(o)); S_OK }
static METHOD_VT: Vtbl<7> = vt!(7, String, 0; method_get);
static METHOD_STR_VT: Vtbl<7> = vt!(7, String, 1; method_str);

struct Content { body: Arc<hc::Body>, headers: P }
static CONTENT_IIDS: [(Guid, usize); 3] = [(IID_CONTENT, 0), (IID_CLOSABLE, 1), (IID_STRINGABLE, 2)];
unsafe fn new_content(body: Vec<u8>, headers: Vec<(String, String)>) -> *mut Obj { new_content_body(Arc::new(hc::Body::full(body)), headers) }
unsafe fn new_content_body(body: Arc<hc::Body>, headers: Vec<(String, String)>) -> *mut Obj {
    make(T_CONTENT, &[CONTENT_VT.0.as_ptr(), CLOSABLE_VT.0.as_ptr(), STR_EMPTY_VT.0.as_ptr()], &CONTENT_IIDS, Content { body, headers: P(new_headers(2, headers)) })
}
unsafe fn body_op(iid: Guid, b: &Arc<hc::Body>, f: fn(Vec<u8>) -> Res) -> *mut Obj {
    let op = new_op(iid);
    if b.is_done() { complete(op, b.all().map(f)); return op; }
    let (opp, b) = (P::add(op), b.clone());
    std::thread::spawn(move || unsafe { let opp = opp; mta(); complete(opp.0, b.all().map(f)); });
    op
}
unsafe extern "system" fn content_headers(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = d::<Content, 0>(o).headers.out(); S_OK }
unsafe extern "system" fn content_buffer_all(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = body_op(IID_OP_U64, &d::<Content, 0>(o).body, |v| Res::U64(v.len() as u64)); S_OK }
unsafe extern "system" fn content_read_buffer(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    *out = body_op(IID_OP_BUFFER, &d::<Content, 0>(o).body, |v| Res::Obj(P(unsafe { crate::crypto::new_buffer(&v) })));
    S_OK
}
unsafe extern "system" fn content_read_string(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    *out = body_op(IID_OP_STRING, &d::<Content, 0>(o).body, |v| Res::Str(String::from_utf8_lossy(&v).into_owned()));
    S_OK
}
unsafe extern "system" fn content_length(o: *mut Obj, n: *mut u64, r: *mut u8) -> Hr {
    let c = d::<Content, 0>(o);
    let len = if c.body.is_done() { Some(c.body.len() as u64) } else { hc::get(&headers_list(c.headers.0), "Content-Length").and_then(|v| v.trim().parse().ok()) };
    *n = len.unwrap_or(0);
    *r = len.is_some() as u8;
    S_OK
}
const T_INSTREAM: u32 = 28;
struct InStream { body: Arc<hc::Body>, pos: Mutex<usize> }
static INSTREAM_IIDS: [(Guid, usize); 2] = [(IID_INPUT_STREAM, 0), (IID_CLOSABLE, 1)];
unsafe fn in_fill(o: *mut Obj, buffer: *mut Obj, p: *mut u8, max: usize) -> Result<Res, Hr> {
    let s = d::<InStream, 0>(o);
    let mut pos = s.pos.lock().unwrap();
    let chunk = s.body.read_at(*pos, max)?;
    std::ptr::copy_nonoverlapping(chunk.as_ptr(), p, chunk.len());
    *pos += chunk.len();
    let ib = P(qi(buffer, &IID_IBUFFER));
    slot::<unsafe extern "system" fn(*mut Obj, u32) -> Hr>(ib.0, 8)(ib.0, chunk.len() as u32);
    Ok(Res::Obj(P::add(buffer)))
}
unsafe extern "system" fn in_read(o: *mut Obj, buffer: *mut Obj, count: u32, _opt: u32, out: *mut *mut Obj) -> Hr {
    *out = std::ptr::null_mut();
    let (ib, ba) = (qi(buffer, &IID_IBUFFER), qi(buffer, &IID_BYTE_ACCESS));
    let (ib, ba) = (P(ib), P(ba));
    if ib.0.is_null() || ba.0.is_null() { return E_INVALIDARG; }
    let mut cap = 0u32;
    slot::<unsafe extern "system" fn(*mut Obj, *mut u32) -> Hr>(ib.0, 6)(ib.0, &mut cap);
    let mut p = std::ptr::null_mut();
    if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut u8) -> Hr>(ba.0, 3)(ba.0, &mut p) < 0 || p.is_null() && cap > 0 { return E_INVALIDARG; }
    let max = count.min(cap) as usize;
    let s = d::<InStream, 0>(o);
    let ready = s.body.is_done() || s.body.len() > *s.pos.lock().unwrap();
    let op = new_op(IID_OP_BUFFER_U32);
    if ready { complete(op, in_fill(o, buffer, p, max)); } else {
        let (st, buf, opp, pp) = (P::add(o), P::add(buffer), P::add(op), p as usize);
        std::thread::spawn(move || unsafe { let (st, buf, opp) = (st, buf, opp); mta(); complete(opp.0, in_fill(st.0, buf.0, pp as *mut u8, max)); });
    }
    *out = op;
    S_OK
}
static INSTREAM_VT: Vtbl<7> = vt!(7, InStream, 0; in_read);
static INSTREAM_CLOSE_VT: Vtbl<7> = vt!(7, InStream, 1; ok);
unsafe extern "system" fn content_read_stream(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let st = make(T_INSTREAM, &[INSTREAM_VT.0.as_ptr(), INSTREAM_CLOSE_VT.0.as_ptr()], &INSTREAM_IIDS, InStream { body: d::<Content, 0>(o).body.clone(), pos: Mutex::new(0) });
    *out = done_op(IID_OP_INPUT, Res::Obj(P(st)));
    S_OK
}
static CONTENT_VT: Vtbl<13> = vt!(13, Content, 0; content_headers, content_buffer_all, content_read_buffer, content_read_stream, content_read_string, content_length, nyi::<612>);
static CLOSABLE_VT: Vtbl<7> = vt!(7, Content, 1; ok);
static STR_EMPTY_VT: Vtbl<7> = vt!(7, Content, 2; str_empty);
unsafe extern "system" fn str_empty(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = std::ptr::null_mut(); S_OK }

struct Request { method: Mutex<P>, uri: Mutex<P>, content: Mutex<P>, headers: P, props: P }
const IID_MAP_SO: Guid = g(0x1b0d3570, 0x0877, 0x5ec2, [0x8a, 0x2c, 0x3b, 0x95, 0x39, 0x50, 0x6a, 0xca]);
const T_PROPS: u32 = 21;
static PROPS_IIDS: [(Guid, usize); 1] = [(IID_MAP_SO, 0)];
type Props = Mutex<Vec<(String, P)>>;
unsafe extern "system" fn pm_lookup(o: *mut Obj, k: *mut c_void, v: *mut *mut Obj) -> Hr {
    let k = hstring_to_string(k);
    match d::<Props, 0>(o).lock().unwrap().iter().find(|e| e.0 == k) { Some(e) => { *v = e.1.out(); S_OK } None => { *v = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn pm_size(o: *mut Obj, n: *mut u32) -> Hr { *n = d::<Props, 0>(o).lock().unwrap().len() as u32; S_OK }
unsafe extern "system" fn pm_haskey(o: *mut Obj, k: *mut c_void, r: *mut u8) -> Hr { let k = hstring_to_string(k); *r = d::<Props, 0>(o).lock().unwrap().iter().any(|e| e.0 == k) as u8; S_OK }
unsafe extern "system" fn pm_insert(o: *mut Obj, k: *mut c_void, v: *mut Obj, replaced: *mut u8) -> Hr {
    let k = hstring_to_string(k);
    let mut l = d::<Props, 0>(o).lock().unwrap();
    let old = l.iter().position(|e| e.0 == k).map(|i| l.remove(i));
    *replaced = old.is_some() as u8;
