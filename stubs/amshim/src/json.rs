use crate::com::*;
use std::ffi::c_void;

const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
const IID_JSON_OBJECT: Guid = g(0x064e24dd, 0x29c2, 0x4f83, [0x9a, 0xc1, 0x9e, 0xe1, 0x15, 0x78, 0xbe, 0xb3]);
const IID_JSON_VALUE: Guid = g(0xa3219ecb, 0xf0b3, 0x4dcd, [0xbe, 0xee, 0x19, 0xd4, 0x8c, 0xd3, 0xed, 0x1e]);
const IID_JSON_DEFAULTS: Guid = g(0xd960d2a2, 0xb7f0, 0x4f00, [0x8e, 0x44, 0xd8, 0x2c, 0xf4, 0x15, 0xea, 0x13]);

unsafe fn present(o: *mut Obj, name: *mut c_void) -> bool {
    let mut v: *mut Obj = std::ptr::null_mut();
    if slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut *mut Obj) -> Hr>(o, 6)(o, name, &mut v) < 0 || v.is_null() { return false; }
    let mut ty = 0i32;
    let jv = qi(v, &IID_JSON_VALUE);
    if !jv.is_null() { slot::<unsafe extern "system" fn(*mut Obj, *mut i32) -> Hr>(jv, 6)(jv, &mut ty); release(jv); }
    release(v);
    ty != 0
}

macro_rules! or_default {
    ($fn:ident, $getter:expr, $t:ty, |$d:ident| $copy:expr) => {
        unsafe extern "system" fn $fn(o: *mut Obj, name: *mut c_void, $d: $t, out: *mut $t) -> Hr {
            let j = qi(crate::extend::outer(o), &IID_JSON_OBJECT);
            if j.is_null() { return E_NOINTERFACE; }
            let hr = if present(j, name) { slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut $t) -> Hr>(j, $getter)(j, name, out) } else { *out = $copy; S_OK };
            release(j);
            hr
        }
    };
}
unsafe fn addref_obj(p: *mut Obj) -> *mut Obj { if !p.is_null() { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(p, 1)(p); } p }
#[link(name = "runtimeobject")] extern "system" { fn WindowsDuplicateString(s: *mut c_void, out: *mut *mut c_void) -> Hr; }
unsafe fn dup(s: *mut c_void) -> *mut c_void { let mut o = std::ptr::null_mut(); WindowsDuplicateString(s, &mut o); o }
or_default!(value_or, 6, *mut Obj, |d| addref_obj(d));
or_default!(object_or, 8, *mut Obj, |d| addref_obj(d));
or_default!(string_or, 10, *mut c_void, |d| dup(d));
or_default!(array_or, 9, *mut Obj, |d| addref_obj(d));
or_default!(number_or, 11, f64, |d| d);
or_default!(boolean_or, 12, u8, |d| d);

static DEFAULTS_VT: Vtbl<12> = Vtbl([
    crate::extend::t_qi::<0> as *const (), crate::extend::t_addref::<0> as *const (), crate::extend::t_release::<0> as *const (),
    getiids as *const (), getname as *const (), gettrust as *const (),
    value_or as *const (), object_or as *const (), string_or as *const (), array_or as *const (), number_or as *const (), boolean_or as *const (),
]);

const E_ILLEGAL_METHOD_CALL: Hr = 0x8000000Eu32 as Hr;
const IID_STRINGABLE: Guid = g(0x96369f54, 0x8eb6, 0x48f0, [0xab, 0xce, 0xc1, 0xb2, 0x11, 0xe6, 0x27, 0xc3]);
unsafe extern "system" fn ov_type(_: *mut Obj, out: *mut i32) -> Hr { *out = 5; S_OK }
unsafe extern "system" fn ov_stringify(o: *mut Obj, out: *mut *mut c_void) -> Hr {
    let s = qi(crate::extend::outer(o), &IID_STRINGABLE);
    if s.is_null() { crate::diag::trace("json: JsonObject.Stringify unavailable"); *out = std::ptr::null_mut(); return E_NOTIMPL; }
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut *mut c_void) -> Hr>(s, 6)(s, out);
    release(s);
    hr
}
unsafe extern "system" fn ov_illegal(_: *mut Obj, _out: *mut c_void) -> Hr { E_ILLEGAL_METHOD_CALL }
unsafe extern "system" fn ov_object(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    *out = qi(crate::extend::outer(o), &IID_JSON_OBJECT);
    if (*out).is_null() { E_NOINTERFACE } else { S_OK }
}
static OBJECT_VALUE_VT: Vtbl<13> = Vtbl([
    crate::extend::t_qi::<0> as *const (), crate::extend::t_addref::<0> as *const (), crate::extend::t_release::<0> as *const (),
    getiids as *const (), getname as *const (), gettrust as *const (),
    ov_type as *const (), ov_stringify as *const (), ov_illegal as *const (), ov_illegal as *const (), ov_illegal as *const (), ov_illegal as *const (), ov_object as *const (),
]);

const IID_MAP_STRING_JSON: Guid = g(0xc9d9a725, 0x786b, 0x5113, [0xb4, 0xb7, 0x9b, 0x61, 0x76, 0x4c, 0x22, 0x0b]);
type GetNamed = unsafe extern "system" fn(*mut Obj, *mut c_void, *mut *mut Obj) -> Hr;
unsafe fn with_object(o: *mut Obj, f: impl FnOnce(*mut Obj) -> Hr) -> Hr {
    let j = qi(crate::extend::outer(o), &IID_JSON_OBJECT);
    if j.is_null() { return E_NOINTERFACE; }
    let hr = f(j);
    release(j);
    hr
}
unsafe extern "system" fn map_lookup(o: *mut Obj, key: *mut c_void, out: *mut *mut Obj) -> Hr { with_object(o, |j| slot::<GetNamed>(j, 6)(j, key, out)) }
unsafe extern "system" fn map_haskey(o: *mut Obj, key: *mut c_void, out: *mut u8) -> Hr {
    with_object(o, |j| {
        let mut v = std::ptr::null_mut();
        *out = (slot::<GetNamed>(j, 6)(j, key, &mut v) >= 0 && !v.is_null()) as u8;
        if !v.is_null() { release(v); }
        S_OK
    })
}
unsafe extern "system" fn map_insert(o: *mut Obj, key: *mut c_void, val: *mut Obj, replaced: *mut u8) -> Hr {
    let mut had = 0u8;
    map_haskey(o, key, &mut had);
    if !replaced.is_null() { *replaced = had; }
    with_object(o, |j| slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut Obj) -> Hr>(j, 7)(j, key, val))
}
static KEYS: std::sync::Mutex<std::collections::BTreeMap<usize, Vec<String>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
static ORIG_SET: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static ORIG_RELEASE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
fn add_key(keys: &mut Vec<String>, k: String) { if !keys.contains(&k) { keys.push(k) } }
unsafe extern "system" fn hooked_set(o: *mut Obj, key: *mut c_void, val: *mut Obj) -> Hr {
    let hr = std::mem::transmute::<usize, unsafe extern "system" fn(*mut Obj, *mut c_void, *mut Obj) -> Hr>(*ORIG_SET.get().unwrap())(o, key, val);
    if hr >= 0 { add_key(KEYS.lock().unwrap().entry(o as usize).or_default(), hstring_to_string(key)); }
    hr
}
unsafe extern "system" fn hooked_release(o: *mut Obj) -> u32 {
    let n = std::mem::transmute::<usize, unsafe extern "system" fn(*mut Obj) -> u32>(*ORIG_RELEASE.get().unwrap())(o);
    if n == 0 { KEYS.lock().unwrap().remove(&(o as usize)); }
    n
}
fn keys_of(j: *mut Obj) -> Vec<String> { KEYS.lock().unwrap().get(&(j as usize)).cloned().unwrap_or_default() }

use crate::http::{c_addref, c_qi, c_release, d, make, vt};
const IID_ITERABLE_KV: Guid = g(0xdfabb6e1, 0x0411, 0x5a8f, [0xaa, 0x87, 0x35, 0x4e, 0x71, 0x10, 0xf0, 0x99]);
const IID_ITERATOR_KV: Guid = g(0xf948eac5, 0x33eb, 0x50f5, [0xb5, 0xaf, 0xe7, 0xce, 0xcf, 0x0e, 0x45, 0x01]);
const IID_KV: Guid = g(0x4deecc89, 0xb0b8, 0x5ee8, [0xa5, 0x1d, 0x1c, 0x25, 0xad, 0x9a, 0x5b, 0x01]);
const E_BOUNDS: Hr = 0x8000_000Bu32 as i32;
const T_JITER: u32 = 40; const T_JKV: u32 = 41;
struct Entry(String, *mut Obj);
impl Drop for Entry { fn drop(&mut self) { if !self.1.is_null() { unsafe { release(self.1) } } } }
struct Iter { list: Vec<Entry>, pos: std::sync::atomic::AtomicU32 }
static ITER_IIDS: [(Guid, usize); 1] = [(IID_ITERATOR_KV, 0)];
static KV_IIDS: [(Guid, usize); 1] = [(IID_KV, 0)];
unsafe fn kv(e: &Entry) -> *mut Obj { make(T_JKV, &[KV_VT.0.as_ptr()], &KV_IIDS, Entry(e.0.clone(), addref_obj(e.1))) }
unsafe extern "system" fn kv_key(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = std::mem::ManuallyDrop::new(HString::new(&d::<Entry, 0>(o).0)).0; S_OK }
unsafe extern "system" fn kv_value(o: *mut Obj, out: *mut *mut Obj) -> Hr { *out = addref_obj(d::<Entry, 0>(o).1); S_OK }
static KV_VT: Vtbl<8> = vt!(8, Entry, 0; kv_key, kv_value);
unsafe fn pos(o: *mut Obj) -> (&'static Iter, usize) { let it = d::<Iter, 0>(o); (it, it.pos.load(std::sync::atomic::Ordering::Relaxed) as usize) }
unsafe extern "system" fn i_current(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let (it, p) = pos(o);
    match it.list.get(p) { Some(e) => { *out = kv(e); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn i_has(o: *mut Obj, r: *mut u8) -> Hr { let (it, p) = pos(o); *r = (p < it.list.len()) as u8; S_OK }
unsafe extern "system" fn i_next(o: *mut Obj, r: *mut u8) -> Hr {
    let (it, p) = pos(o);
    let p = (p + 1).min(it.list.len());
    it.pos.store(p as u32, std::sync::atomic::Ordering::Relaxed);
    *r = (p < it.list.len()) as u8;
    S_OK
}
unsafe extern "system" fn i_many(o: *mut Obj, cap: u32, items: *mut *mut Obj, n: *mut u32) -> Hr {
    let (it, p) = pos(o);
    let take: Vec<&Entry> = it.list.iter().skip(p).take(cap as usize).collect();
    for (i, e) in take.iter().enumerate() { *items.add(i) = kv(e); }
    it.pos.store((p + take.len()) as u32, std::sync::atomic::Ordering::Relaxed);
    *n = take.len() as u32;
    S_OK
}
static ITER_VT: Vtbl<10> = vt!(10, Iter, 0; i_current, i_has, i_next, i_many);
unsafe extern "system" fn iterable_first(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    with_object(o, |j| {
        let list = keys_of(j).into_iter().filter_map(|k| {
            let mut v = std::ptr::null_mut();
            (slot::<GetNamed>(j, 6)(j, HString::new(&k).0, &mut v) >= 0).then(|| Entry(k, v))
        }).collect();
        *out = make(T_JITER, &[ITER_VT.0.as_ptr()], &ITER_IIDS, Iter { list, pos: std::sync::atomic::AtomicU32::new(0) });
        S_OK
    })
}
static ITERABLE_VT: Vtbl<7> = Vtbl([
    crate::extend::t_qi::<0> as *const (), crate::extend::t_addref::<0> as *const (), crate::extend::t_release::<0> as *const (),
    getiids as *const (), getname as *const (), gettrust as *const (), iterable_first as *const (),
]);
unsafe extern "system" fn map_size(o: *mut Obj, n: *mut u32) -> Hr { with_object(o, |j| { *n = keys_of(j).len() as u32; S_OK }) }
unsafe extern "system" fn map_notimpl(_: *mut Obj, _a: *mut c_void) -> Hr { crate::diag::trace("json: JsonObject IMap method not implemented"); E_NOTIMPL }
static MAP_VT: Vtbl<13> = Vtbl([
    crate::extend::t_qi::<0> as *const (), crate::extend::t_addref::<0> as *const (), crate::extend::t_release::<0> as *const (),
    getiids as *const (), getname as *const (), gettrust as *const (),
    map_lookup as *const (), map_size as *const (), map_haskey as *const (), map_notimpl as *const (), map_insert as *const (), map_notimpl as *const (), map_notimpl as *const (),
]);

const IID_JSON_OBJECT_STATICS: Guid = g(0x2289f159, 0x54de, 0x45d8, [0xab, 0xcc, 0x22, 0x60, 0x3f, 0xa0, 0x66, 0xa0]);
const IID_JSON_VALUE_STATICS: Guid = g(0x5f6b544a, 0x2f53, 0x48e1, [0x91, 0xa3, 0xf7, 0x8b, 0x50, 0xa6, 0x34, 0x5c]);
const WEB_E_INVALID_JSON_STRING: Hr = 0x83750008u32 as Hr;
#[link(name = "runtimeobject")] extern "system" { fn RoGetActivationFactory(c: *mut c_void, iid: *const Guid, out: *mut *mut Obj) -> Hr; }
unsafe extern "system" fn parse(_: *mut Obj, input: *mut c_void, out: *mut *mut Obj) -> Hr {
    *out = std::ptr::null_mut();
    let mut f = std::ptr::null_mut();
    let hr = RoGetActivationFactory(HString::new("Windows.Data.Json.JsonValue").0, &IID_JSON_VALUE_STATICS, &mut f);
    if hr < 0 { return hr; }
    let mut v: *mut Obj = std::ptr::null_mut();
    let mut hr = slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut *mut Obj) -> Hr>(f, 6)(f, input, &mut v);
    release(f);
    if hr >= 0 && !v.is_null() {
        hr = slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(v, 12)(v, out);
        release(v);
    }
    if hr < 0 { WEB_E_INVALID_JSON_STRING } else { hr }
}
unsafe extern "system" fn try_parse(o: *mut Obj, input: *mut c_void, out: *mut *mut Obj, ok: *mut u8) -> Hr {
    *ok = (parse(o, input, out) >= 0) as u8;
    S_OK
}
static STATICS_VT: Vtbl<8> = Vtbl([
    crate::extend::t_qi::<0> as *const (), crate::extend::t_addref::<0> as *const (), crate::extend::t_release::<0> as *const (),
    getiids as *const (), getname as *const (), gettrust as *const (), parse as *const (), try_parse as *const (),
]);

pub unsafe fn extend() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut o = std::ptr::null_mut();
        if RoActivateInstance(HString::new("Windows.Data.Json.JsonObject").0, &mut o) >= 0 && !o.is_null() {
            crate::extend::add_interface(o, &[IID_JSON_OBJECT, IID_JSON_VALUE], IID_JSON_DEFAULTS, &DEFAULTS_VT.0);
            let v = qi(o, &IID_JSON_VALUE);
            if v.is_null() { crate::extend::add_interface(o, &[IID_JSON_OBJECT], IID_JSON_VALUE, &OBJECT_VALUE_VT.0); } else { release(v); }
            let it = qi(o, &IID_ITERABLE_KV);
            if it.is_null() { crate::extend::add_interface(o, &[IID_JSON_OBJECT], IID_ITERABLE_KV, &ITERABLE_VT.0); } else { release(it); }
            let j = qi(o, &IID_JSON_OBJECT);
            if !j.is_null() {
                ORIG_SET.get_or_init(|| { let f = slot::<usize>(j, 7); patch_vtbl(j, 7, hooked_set as *const ()); f });
                ORIG_RELEASE.get_or_init(|| { let f = slot::<usize>(j, 2); patch_vtbl(j, 2, hooked_release as *const ()); f });
                release(j);
            }
            let m = qi(o, &IID_MAP_STRING_JSON);
            if m.is_null() { crate::extend::add_interface(o, &[IID_JSON_OBJECT], IID_MAP_STRING_JSON, &MAP_VT.0); } else { release(m); }
            release(o);
        }
        let mut f = std::ptr::null_mut();
        if RoGetActivationFactory(HString::new("Windows.Data.Json.JsonObject").0, &IID_IACTIVATIONFACTORY, &mut f) >= 0 && !f.is_null() {
            crate::extend::add_interface(f, &[], IID_JSON_OBJECT_STATICS, &STATICS_VT.0);
            release(f);
        }
    });
}

