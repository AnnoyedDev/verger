use crate::com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
const IID_STATICS: Guid = Guid(0x1cc0fdfc, 0x69ee, 0x4e43, [0x99, 0x01, 0x47, 0xf1, 0x26, 0x87, 0xba, 0xf7]);
const IID_MANAGER: Guid = Guid(0xf744d97b, 0x9988, 0x44fb, [0xab, 0xd6, 0x53, 0x78, 0x84, 0x4c, 0xfa, 0x8b]);
const IID_MAP: Guid = Guid(0x72284824, 0xdb8c, 0x42f8, [0xb0, 0x8c, 0x53, 0xff, 0x35, 0x7d, 0xad, 0x82]);
const IID_CANDIDATE: Guid = Guid(0xaf5207d9, 0xc433, 0x4764, [0xb3, 0xfd, 0x8f, 0xa6, 0xbf, 0xbc, 0xba, 0xdc]);
const NOT_FOUND: Hr = 0x8007_3AA5u32 as i32;
const PACKAGE: &str = "AppleInc.AppleMusicWin";

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(n: *const u16) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, n: *const u8) -> *mut c_void;
    fn GetModuleFileNameW(m: *mut c_void, b: *mut u16, n: u32) -> u32;
}
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn hs(s: &str) -> *mut c_void { std::mem::ManuallyDrop::new(HString::new(s)).0 }
unsafe fn trace_iid(what: &str, i: &Guid) { crate::diag::trace(&format!("{what}: no interface {:08x}-{:04x}-{:04x}-{:02x?}", i.0, i.1, i.2, i.3)); }

type LoadStr = unsafe extern "system" fn(usize, usize, *const u16, *mut *mut u16) -> Hr;
type Free = unsafe extern "system" fn(*mut c_void);
struct Mrm { mgr: usize, ctx: usize, load: LoadStr, free: Free }
fn mrm() -> Option<&'static Mrm> {
    static M: std::sync::OnceLock<Option<Mrm>> = std::sync::OnceLock::new();
    M.get_or_init(|| unsafe {
        let m = LoadLibraryW(wide("MRM.dll").as_ptr());
        let f = |n: &[u8]| GetProcAddress(m, n.as_ptr());
        let (cm, cc, ld, fr) = (f(b"MrmCreateResourceManager\0"), f(b"MrmCreateResourceContext\0"), f(b"MrmLoadStringResourceFromResourceUri\0"), f(b"MrmFreeResource\0"));
        if m.is_null() || [cm, cc, ld, fr].iter().any(|p| p.is_null()) { crate::diag::trace("resmgr: MRM.dll unavailable"); return None; }
        let (mut mgr, mut ctx) = (0usize, 0usize);
        let mut exe = [0u16; 520];
        let n = GetModuleFileNameW(std::ptr::null_mut(), exe.as_mut_ptr(), 520) as usize;
        let exe = String::from_utf16_lossy(&exe[..n]);
        let pri = format!("{}\\resources.pri", exe.rsplit_once('\\').map_or("", |p| p.0));
        let hr = std::mem::transmute::<_, unsafe extern "system" fn(*const u16, *mut usize) -> Hr>(cm)(wide(&pri).as_ptr(), &mut mgr);
        if hr < 0 { crate::diag::trace(&format!("resmgr: MrmCreateResourceManager {hr:#x}")); return None; }
        std::mem::transmute::<_, unsafe extern "system" fn(usize, *mut usize) -> Hr>(cc)(mgr, &mut ctx);
        Some(Mrm { mgr, ctx, load: std::mem::transmute(ld), free: std::mem::transmute(fr) })
    }).as_ref()
}
fn load_string(map: &str, name: &str) -> Option<String> {
    let m = mrm()?;
    for uri in crate::uri::resource_uris(map, name) {
        let mut out = std::ptr::null_mut();
        if unsafe { (m.load)(m.mgr, m.ctx, wide(&uri).as_ptr(), &mut out) } >= 0 && !out.is_null() {
            let s = unsafe { let n = (0..).take_while(|&i| *out.add(i) != 0).count(); String::from_utf16_lossy(std::slice::from_raw_parts(out, n)) };
            unsafe { (m.free)(out as *mut c_void) };
            return Some(s);
        }
    }
    crate::diag::trace(&format!("resmgr: no string {map}{name}"));
    None
}

#[repr(C)]
struct Item { vtbl: *const *const (), refs: AtomicU32, s: String }
unsafe fn new_item(vtbl: &'static [*const ()], s: String) -> *mut Obj { Box::into_raw(Box::new(Item { vtbl: vtbl.as_ptr(), refs: AtomicU32::new(1), s })) as *mut Obj }
unsafe fn text<'a>(o: *mut Obj) -> &'a str { &(*(o as *mut Item)).s }
unsafe extern "system" fn i_addref(o: *mut Obj) -> u32 { (&(*(o as *mut Item))).refs.fetch_add(1, Ordering::Relaxed) + 1 }
unsafe extern "system" fn i_release(o: *mut Obj) -> u32 {
    let n = (&(*(o as *mut Item))).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(o as *mut Item)); }
    n
}
unsafe fn item_qi(o: *mut Obj, iid: *const Guid, own: Guid, what: &str, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == own { i_addref(o); *out = o; return S_OK; }
    trace_iid(what, &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}

pub unsafe fn new_map(prefix: String) -> *mut Obj { new_item(&MAP_VTBL.0, prefix) }
unsafe extern "system" fn m_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { item_qi(o, iid, IID_MAP, "ResourceMap", out) }
unsafe extern "system" fn m_uri(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); E_NOTIMPL }
unsafe extern "system" fn m_value(o: *mut Obj, name: *mut c_void, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    match load_string(text(o), &hstring_to_string(name)) {
        Some(s) => { *out = new_item(&CAND_VTBL.0, s); S_OK }
        None => { *out = std::ptr::null_mut(); NOT_FOUND }
    }
}
unsafe extern "system" fn m_value_ctx(o: *mut Obj, name: *mut c_void, _ctx: *mut Obj, out: *mut *mut Obj) -> Hr { m_value(o, name, out) }
unsafe extern "system" fn m_subtree(o: *mut Obj, name: *mut c_void, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = new_map(format!("{}{}/", text(o), hstring_to_string(name).trim_matches('/')));
    S_OK
}
static MAP_VTBL: Vtbl<10> = Vtbl([
    m_qi as *const (), i_addref as *const (), i_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    m_uri as *const (), m_value as *const (), m_value_ctx as *const (), m_subtree as *const (),
]);

unsafe extern "system" fn c_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr { item_qi(o, iid, IID_CANDIDATE, "ResourceCandidate", out) }
unsafe extern "system" fn c_null(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); S_OK }
unsafe extern "system" fn c_true(_: *mut Obj, out: *mut u8) -> Hr { *out = 1; S_OK }
unsafe extern "system" fn c_false(_: *mut Obj, out: *mut u8) -> Hr { *out = 0; S_OK }
unsafe extern "system" fn c_string(o: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(text(o)); S_OK }
unsafe extern "system" fn c_file(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); E_NOTIMPL }
unsafe extern "system" fn c_qualifier(_: *mut Obj, _name: *mut c_void, out: *mut *mut c_void) -> Hr { *out = std::ptr::null_mut(); S_OK }
static CAND_VTBL: Vtbl<13> = Vtbl([
    c_qi as *const (), i_addref as *const (), i_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    c_null as *const (), c_true as *const (), c_false as *const (), c_true as *const (), c_string as *const (), c_file as *const (), c_qualifier as *const (),
]);

const IID_ITERABLE: Guid = Guid(0x9895431e, 0xa817, 0x5509, [0x91, 0xe6, 0xd9, 0x0a, 0x93, 0x3e, 0xd8, 0x30]);
unsafe extern "system" fn all_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    *out = if *iid == IID_ITERABLE { &ITERABLE as *const Obj as *mut Obj } else { o };
    S_OK
}
unsafe extern "system" fn all_lookup(_: *mut Obj, key: *mut c_void, out: *mut *mut Obj) -> Hr {
    let k = hstring_to_string(key);
    crate::diag::trace(&format!("resmgr: AllResourceMaps[{k}]"));
    *out = new_map(if k.is_empty() || k == PACKAGE { "ms-resource:///".into() } else { format!("ms-resource://{k}/") });
    S_OK
}
unsafe extern "system" fn all_size(_: *mut Obj, n: *mut u32) -> Hr { *n = 1; S_OK }
unsafe extern "system" fn all_haskey(_: *mut Obj, _key: *mut c_void, out: *mut u8) -> Hr { *out = 1; S_OK }
unsafe extern "system" fn all_split(_: *mut Obj, a: *mut *mut Obj, b: *mut *mut Obj) -> Hr { *a = std::ptr::null_mut(); *b = std::ptr::null_mut(); S_OK }
static ALL_VTBL: Vtbl<10> = Vtbl([
    all_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    all_lookup as *const (), all_size as *const (), all_haskey as *const (), all_split as *const (),
]);
static ALL: Obj = Obj { vtbl: ALL_VTBL.0.as_ptr() };

unsafe extern "system" fn any_qi(o: *mut Obj, _iid: *const Guid, out: *mut *mut Obj) -> Hr { i_addref(o); *out = o; S_OK }
unsafe extern "system" fn static_qi(o: *mut Obj, _iid: *const Guid, out: *mut *mut Obj) -> Hr { *out = o; S_OK }
unsafe extern "system" fn it_first(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_item(&ITER_VTBL.0, String::new()); S_OK }
static ITERABLE_VTBL: Vtbl<7> = Vtbl([
    static_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    it_first as *const (),
]);
static ITERABLE: Obj = Obj { vtbl: ITERABLE_VTBL.0.as_ptr() };
unsafe fn at_end(o: *mut Obj) -> bool { !text(o).is_empty() }
unsafe extern "system" fn iter_current(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    if at_end(o) { *out = std::ptr::null_mut(); return 0x8000_000Bu32 as i32; }
    *out = &PAIR as *const Obj as *mut Obj;
    S_OK
}
unsafe extern "system" fn iter_has(o: *mut Obj, out: *mut u8) -> Hr { *out = !at_end(o) as u8; S_OK }
unsafe extern "system" fn iter_next(o: *mut Obj, out: *mut u8) -> Hr { (*(o as *mut Item)).s = "end".into(); *out = 0; S_OK }
unsafe extern "system" fn iter_many(o: *mut Obj, cap: u32, items: *mut *mut Obj, n: *mut u32) -> Hr {
    *n = 0;
    if cap > 0 && !at_end(o) { *items = &PAIR as *const Obj as *mut Obj; *n = 1; (*(o as *mut Item)).s = "end".into(); }
    S_OK
}
static ITER_VTBL: Vtbl<10> = Vtbl([
    any_qi as *const (), i_addref as *const (), i_release as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    iter_current as *const (), iter_has as *const (), iter_next as *const (), iter_many as *const (),
]);
unsafe extern "system" fn pair_key(_: *mut Obj, out: *mut *mut c_void) -> Hr { *out = hs(PACKAGE); S_OK }
unsafe extern "system" fn pair_value(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_map("ms-resource:///".into()); S_OK }
static PAIR_VTBL: Vtbl<8> = Vtbl([
    static_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    pair_key as *const (), pair_value as *const (),
]);
static PAIR: Obj = Obj { vtbl: PAIR_VTBL.0.as_ptr() };

unsafe extern "system" fn mg_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == IID_MANAGER { *out = o; return S_OK; }
    trace_iid("ResourceManager", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn mg_main(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_map("ms-resource:///".into()); S_OK }
unsafe extern "system" fn mg_all(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = &ALL as *const Obj as *mut Obj; S_OK }
unsafe extern "system" fn mg_context(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = context(); S_OK }
unsafe extern "system" fn mg_pri(_: *mut Obj, _files: *mut Obj) -> Hr { S_OK }
static MGR_VTBL: Vtbl<11> = Vtbl([
    mg_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    mg_main as *const (), mg_all as *const (), mg_context as *const (), mg_pri as *const (), mg_pri as *const (),
]);
static MGR: Obj = Obj { vtbl: MGR_VTBL.0.as_ptr() };

unsafe extern "system" fn st_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == IID_STATICS || i == IID_IACTIVATIONFACTORY { *out = o; return S_OK; }
    trace_iid("ResourceManager statics", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn st_current(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = &MGR as *const Obj as *mut Obj; S_OK }
unsafe extern "system" fn st_is_ref(_: *mut Obj, s: *mut c_void, out: *mut u8) -> Hr { *out = hstring_to_string(s).starts_with("ms-resource:") as u8; S_OK }
static ST_VTBL: Vtbl<8> = Vtbl([
    st_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    st_current as *const (), st_is_ref as *const (),
]);
static STATICS: Obj = Obj { vtbl: ST_VTBL.0.as_ptr() };
pub fn factory() -> *mut Obj { &STATICS as *const Obj as *mut Obj }

const IID_CONTEXT: Guid = Guid(0x2fa22f4b, 0x707e, 0x4b27, [0xad, 0x0d, 0xd0, 0xd8, 0xcd, 0x46, 0x8f, 0xd2]);
const IID_CONTEXT_STATICS2: Guid = Guid(0x41f752ef, 0x12af, 0x41b9, [0xab, 0x36, 0xb1, 0xeb, 0x4b, 0x51, 0x24, 0x60]);
unsafe extern "system" fn cx_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == IID_CONTEXT { *out = o; return S_OK; }
    trace_iid("ResourceContext", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn cx_ok(_: *mut Obj) -> Hr { S_OK }
unsafe extern "system" fn cx_ok1(_: *mut Obj, _a: *mut c_void) -> Hr { S_OK }
unsafe extern "system" fn cx_notimpl(_: *mut Obj, _out: *mut *mut Obj) -> Hr { crate::diag::trace("ResourceContext.QualifierValues not implemented"); E_NOTIMPL }
unsafe extern "system" fn cx_clone(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = context(); S_OK }
unsafe extern "system" fn cx_languages(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = crate::strvec::new(&crate::glob::current_app_languages()); S_OK }
static CX_VTBL: Vtbl<13> = Vtbl([
    cx_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    cx_notimpl as *const (), cx_ok as *const (), cx_ok1 as *const (), cx_ok1 as *const (), cx_clone as *const (), cx_languages as *const (), cx_ok1 as *const (),
]);
static CONTEXT: Obj = Obj { vtbl: CX_VTBL.0.as_ptr() };
fn context() -> *mut Obj { &CONTEXT as *const Obj as *mut Obj }

unsafe extern "system" fn cs_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == IID_CONTEXT_STATICS2 || i == IID_IACTIVATIONFACTORY { *out = o; return S_OK; }
    trace_iid("ResourceContext statics", &i);
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn cs_get(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = context(); S_OK }
unsafe extern "system" fn cs_set(_: *mut Obj, _k: *mut c_void, _v: *mut c_void) -> Hr { S_OK }
static CS_VTBL: Vtbl<11> = Vtbl([
    cs_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    cs_get as *const (), cs_set as *const (), cx_ok as *const (), cx_ok1 as *const (), cs_get as *const (),
]);
static CONTEXT_STATICS: Obj = Obj { vtbl: CS_VTBL.0.as_ptr() };
pub fn context_factory() -> *mut Obj { &CONTEXT_STATICS as *const Obj as *mut Obj }
