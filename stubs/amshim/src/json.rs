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
            release(o);
        }
        let mut f = std::ptr::null_mut();
        if RoGetActivationFactory(HString::new("Windows.Data.Json.JsonObject").0, &IID_IACTIVATIONFACTORY, &mut f) >= 0 && !f.is_null() {
            crate::extend::add_interface(f, &[], IID_JSON_OBJECT_STATICS, &STATICS_VT.0);
            release(f);
        }
    });
}
