use crate::com::*;
use crate::http::{c_addref, c_qi, c_release, d, fvt, hs, make, nyi, ours, static_factory, vt, Factory};
use crate::xmltree::{Tree, COMMENT, ELEMENT, PI, TEXT};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const fn g(a: u32, b: u16, c: u16, d: [u8; 8]) -> Guid { Guid(a, b, c, d) }
const IID_DOC: Guid = g(0xf7f3a506, 0x1e87, 0x42d6, [0xbc, 0xfb, 0xb8, 0xc8, 0x09, 0xfa, 0x54, 0x94]);
const IID_DOC_IO2: Guid = g(0x5d034661, 0x7bd8, 0x4ad5, [0x9e, 0xbf, 0x81, 0xe6, 0x34, 0x72, 0x63, 0xb1]);
const IID_DOC_IO: Guid = g(0x6cd0e74e, 0xee65, 0x4489, [0x9e, 0xbf, 0xca, 0x43, 0xe8, 0x7b, 0xa6, 0x37]);
const IID_NODE: Guid = g(0x1c741d59, 0x2122, 0x47d5, [0xa8, 0x56, 0x83, 0xf3, 0xd4, 0x21, 0x48, 0x75]);
const IID_SER: Guid = g(0x5cc5b382, 0xe6dd, 0x4991, [0xab, 0xef, 0x06, 0xd8, 0xd2, 0xe7, 0xbd, 0x0c]);
const IID_SEL: Guid = g(0x63dbba8b, 0xd0db, 0x4fe1, [0xb7, 0x45, 0xf9, 0x43, 0x3a, 0xfd, 0xc2, 0x5b]);
const IID_ELEM: Guid = g(0x2dfb8a1f, 0x6b10, 0x4ef8, [0x9f, 0x83, 0xef, 0xcc, 0xe8, 0xfa, 0xec, 0x37]);
const IID_CHARDATA: Guid = g(0x132e42ab, 0x4e36, 0x4df6, [0xb1, 0xc8, 0x0c, 0xe6, 0x2f, 0xd8, 0x8b, 0x26]);
const IID_TEXT: Guid = g(0xf931a4cb, 0x308d, 0x4760, [0xa1, 0xd5, 0x43, 0xb6, 0x74, 0x50, 0xac, 0x7e]);
const IID_LIST: Guid = g(0x8c60ad77, 0x83a4, 0x4ec1, [0x9c, 0x54, 0x7b, 0xa4, 0x29, 0xe1, 0x3d, 0xa6]);
const IID_VV_NODE: Guid = g(0x139d959e, 0xe7b5, 0x5cb6, [0xa5, 0x96, 0x4b, 0x54, 0x44, 0x78, 0xda, 0x9b]);
const IID_IT_NODE: Guid = g(0xf1146ffc, 0x8c92, 0x56e8, [0x93, 0xf1, 0x71, 0x1f, 0x86, 0x72, 0x26, 0x33]);
const IID_ITER_NODE: Guid = g(0x3833a35e, 0x2c61, 0x56bd, [0xb0, 0x93, 0x36, 0x94, 0x16, 0x5f, 0x88, 0x98]);
const IID_SETTINGS: Guid = g(0x58aa07a8, 0xfed6, 0x46f7, [0xb4, 0xc5, 0xfb, 0x1b, 0xa7, 0x21, 0x08, 0xd6]);
const E_BOUNDS: Hr = 0x8000_000Bu32 as i32;
const XML_E_INVALIDATROOTLEVEL: Hr = 0xC00C_E556u32 as i32;
const T_XNODE: u32 = 100; const T_XLIST: u32 = 101; const T_XITER: u32 = 102; const T_XSET: u32 = 103;

struct XNode { tree: Mutex<Arc<Tree>>, idx: usize }
unsafe fn xn<const K: usize>(o: *mut Obj) -> (Arc<Tree>, usize) { let x = d::<XNode, K>(o); (x.tree.lock().unwrap().clone(), x.idx) }
unsafe fn face_at(o: *mut Obj, k: usize) -> *mut Obj { (o as *mut *const *const ()).add(k) as *mut Obj }

static DOC_IIDS: [(Guid, usize); 6] = [(IID_DOC, 0), (IID_NODE, 1), (IID_SER, 2), (IID_SEL, 3), (IID_DOC_IO, 4), (IID_DOC_IO2, 5)];
static ELEM_IIDS: [(Guid, usize); 4] = [(IID_NODE, 0), (IID_SER, 1), (IID_SEL, 2), (IID_ELEM, 3)];
static TEXT_IIDS: [(Guid, usize); 5] = [(IID_NODE, 0), (IID_SER, 1), (IID_SEL, 2), (IID_CHARDATA, 3), (IID_TEXT, 4)];
static OTHER_IIDS: [(Guid, usize); 3] = [(IID_NODE, 0), (IID_SER, 1), (IID_SEL, 2)];

unsafe fn new_doc(tree: Arc<Tree>) -> *mut Obj {
    make(T_XNODE, &[DOC_VT.0.as_ptr(), NODE_VT1.0.as_ptr(), SER_VT2.0.as_ptr(), SEL_VT3.0.as_ptr(), DOCIO_VT.0.as_ptr(), DOCIO2_VT.0.as_ptr()], &DOC_IIDS, XNode { tree: Mutex::new(tree), idx: 0 })
}
unsafe fn new_node(tree: &Arc<Tree>, i: usize) -> *mut Obj {
    if i == 0 { return face_at(new_doc(tree.clone()), 1); }
    let data = XNode { tree: Mutex::new(tree.clone()), idx: i };
    match tree.nodes[i].kind {
        ELEMENT => make(T_XNODE, &[NODE_VT0.0.as_ptr(), SER_VT1.0.as_ptr(), SEL_VT2.0.as_ptr(), ELEM_VT.0.as_ptr()], &ELEM_IIDS, data),
        TEXT | COMMENT | PI => make(T_XNODE, &[NODE_VT0.0.as_ptr(), SER_VT1.0.as_ptr(), SEL_VT2.0.as_ptr(), CHAR_VT.0.as_ptr(), TEXT_VT.0.as_ptr()], &TEXT_IIDS, data),
        _ => make(T_XNODE, &[NODE_VT0.0.as_ptr(), SER_VT1.0.as_ptr(), SEL_VT2.0.as_ptr()], &OTHER_IIDS, data),
    }
}
unsafe fn opt_node(tree: &Arc<Tree>, i: Option<usize>, out: *mut *mut Obj) -> Hr { *out = i.map_or(std::ptr::null_mut(), |i| new_node(tree, i)); S_OK }
unsafe fn boxed(s: Option<&str>) -> *mut Obj { s.map_or(std::ptr::null_mut(), |s| crate::appdata::persist::decode(12, s)) }

unsafe extern "system" fn n_value<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let (t, i) = xn::<K>(o);
    *out = boxed(matches!(t.nodes[i].kind, TEXT | COMMENT | PI).then(|| t.nodes[i].value.as_str()));
    S_OK
}
unsafe extern "system" fn n_type<const K: usize>(o: *mut Obj, out: *mut i32) -> Hr { let (t, i) = xn::<K>(o); *out = t.nodes[i].kind; S_OK }
unsafe extern "system" fn n_name<const K: usize>(o: *mut Obj, out: *mut *mut c_void) -> Hr { let (t, i) = xn::<K>(o); *out = hs(t.name(i)); S_OK }
unsafe extern "system" fn n_parent<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); opt_node(&t, t.nodes[i].parent, out) }
unsafe extern "system" fn n_children<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); let c = t.nodes[i].children.clone(); *out = new_list(t, c); S_OK }
unsafe extern "system" fn n_first<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); opt_node(&t, t.nodes[i].children.first().copied(), out) }
unsafe extern "system" fn n_last<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); opt_node(&t, t.nodes[i].children.last().copied(), out) }
unsafe extern "system" fn n_prev<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); opt_node(&t, t.sibling(i, -1), out) }
unsafe extern "system" fn n_next<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<K>(o); opt_node(&t, t.sibling(i, 1), out) }
unsafe extern "system" fn n_has_children<const K: usize>(o: *mut Obj, out: *mut u8) -> Hr { let (t, i) = xn::<K>(o); *out = !t.nodes[i].children.is_empty() as u8; S_OK }
unsafe extern "system" fn n_owner<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr { let (t, _) = xn::<K>(o); *out = new_doc(t); S_OK }
unsafe extern "system" fn n_null<const K: usize>(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); S_OK }
unsafe extern "system" fn n_local<const K: usize>(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let (t, i) = xn::<K>(o);
    *out = boxed((t.nodes[i].kind == ELEMENT).then(|| t.nodes[i].name.rsplit(':').next().unwrap_or("")));
    S_OK
}
unsafe extern "system" fn ok(_: *mut Obj) -> Hr { S_OK }
macro_rules! node_vt { ($k:literal) => { vt!(29, XNode, $k;
    n_value::<$k>, nyi::<900>, n_type::<$k>, n_name::<$k>, n_parent::<$k>, n_children::<$k>, n_first::<$k>, n_last::<$k>, n_prev::<$k>, n_next::<$k>,
    nyi::<901>, n_has_children::<$k>, n_owner::<$k>, nyi::<902>, nyi::<903>, nyi::<904>, nyi::<905>, nyi::<906>, n_null::<$k>, n_local::<$k>, n_null::<$k>, ok, nyi::<907>) } }
static NODE_VT0: Vtbl<29> = node_vt!(0);
static NODE_VT1: Vtbl<29> = node_vt!(1);

unsafe extern "system" fn s_xml<const K: usize>(o: *mut Obj, out: *mut *mut c_void) -> Hr { let (t, i) = xn::<K>(o); *out = hs(&t.xml(i)); S_OK }
unsafe extern "system" fn s_text<const K: usize>(o: *mut Obj, out: *mut *mut c_void) -> Hr { let (t, i) = xn::<K>(o); *out = hs(&t.inner_text(i)); S_OK }
static SER_VT1: Vtbl<9> = vt!(9, XNode, 1; s_xml::<1>, s_text::<1>, nyi::<910>);
static SER_VT2: Vtbl<9> = vt!(9, XNode, 2; s_xml::<2>, s_text::<2>, nyi::<910>);
static SEL_VT2: Vtbl<10> = vt!(10, XNode, 2; nyi::<911>, nyi::<912>, nyi::<913>, nyi::<914>);
static SEL_VT3: Vtbl<10> = vt!(10, XNode, 3; nyi::<911>, nyi::<912>, nyi::<913>, nyi::<914>);

unsafe extern "system" fn e_tag(o: *mut Obj, out: *mut *mut c_void) -> Hr { let (t, i) = xn::<3>(o); *out = hs(&t.nodes[i].name); S_OK }
unsafe extern "system" fn e_attr(o: *mut Obj, name: *mut c_void, out: *mut *mut c_void) -> Hr {
    let (t, i) = xn::<3>(o);
    let n = hstring_to_string(name);
    *out = hs(t.nodes[i].attrs.iter().find(|a| a.0 == n).map_or("", |a| a.1.as_str()));
    S_OK
}
unsafe extern "system" fn e_attr_ns(o: *mut Obj, _ns: *mut Obj, name: *mut c_void, out: *mut *mut c_void) -> Hr { e_attr(o, name, out) }
unsafe extern "system" fn e_by_tag(o: *mut Obj, name: *mut c_void, out: *mut *mut Obj) -> Hr { let (t, i) = xn::<3>(o); by_tag(t, i, name, out) }
unsafe fn by_tag(t: Arc<Tree>, i: usize, name: *mut c_void, out: *mut *mut Obj) -> Hr {
    let mut v = vec![];
    t.by_tag(i, &hstring_to_string(name), &mut v);
    *out = new_list(t, v);
    S_OK
}
static ELEM_VT: Vtbl<19> = vt!(19, XNode, 3; e_tag, e_attr, nyi::<920>, nyi::<921>, nyi::<922>, nyi::<923>, nyi::<924>, e_by_tag, nyi::<925>, e_attr_ns, nyi::<926>, nyi::<927>, nyi::<928>);

unsafe extern "system" fn c_data(o: *mut Obj, out: *mut *mut c_void) -> Hr { let (t, i) = xn::<3>(o); *out = hs(&t.nodes[i].value); S_OK }
unsafe extern "system" fn c_len(o: *mut Obj, out: *mut u32) -> Hr { let (t, i) = xn::<3>(o); *out = t.nodes[i].value.encode_utf16().count() as u32; S_OK }
unsafe extern "system" fn c_sub(o: *mut Obj, off: u32, n: u32, out: *mut *mut c_void) -> Hr {
    let (t, i) = xn::<3>(o);
    let w: Vec<u16> = t.nodes[i].value.encode_utf16().collect();
    if off as usize > w.len() { *out = std::ptr::null_mut(); return E_INVALIDARG; }
    *out = hs(&String::from_utf16_lossy(&w[off as usize..(off as usize).saturating_add(n as usize).min(w.len())]));
    S_OK
}
static CHAR_VT: Vtbl<14> = vt!(14, XNode, 3; c_data, nyi::<930>, c_len, c_sub, nyi::<931>, nyi::<932>, nyi::<933>, nyi::<934>);
static TEXT_VT: Vtbl<7> = vt!(7, XNode, 4; nyi::<935>);

unsafe extern "system" fn doc_root(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let (t, _) = xn::<0>(o);
    *out = t.document_element().map_or(std::ptr::null_mut(), |r| face_at(new_node(&t, r), 3));
    S_OK
}
unsafe extern "system" fn doc_by_tag(o: *mut Obj, name: *mut c_void, out: *mut *mut Obj) -> Hr { let (t, _) = xn::<0>(o); by_tag(t, 0, name, out) }
unsafe extern "system" fn doc_uri(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); S_OK }
static DOC_VT: Vtbl<23> = vt!(23, XNode, 0; doc_uri, nyi::<940>, doc_root, nyi::<941>, nyi::<942>, nyi::<943>, nyi::<944>, nyi::<945>, nyi::<946>, nyi::<947>,
    doc_by_tag, nyi::<948>, doc_uri, nyi::<949>, nyi::<950>, nyi::<951>, nyi::<952>);
unsafe fn load<const K: usize>(o: *mut Obj, text: &str, keep_ws: bool) -> Hr {
    match Tree::parse(text, keep_ws) {
        Ok(t) => {
            crate::diag::trace(&format!("xml: loaded {} bytes, root <{}>, {} nodes, ws={keep_ws}", text.len(), t.document_element().map_or("", |r| t.name(r)), t.nodes.len()));
            *d::<XNode, K>(o).tree.lock().unwrap() = Arc::new(t); S_OK
        }
        Err(e) => { crate::diag::trace(&format!("xml: LoadXml failed: {e}")); XML_E_INVALIDATROOTLEVEL }
    }
}
unsafe fn keep_ws(settings: *mut Obj) -> bool {
    let mut ws = 0u8;
    if !settings.is_null() { slot::<unsafe extern "system" fn(*mut Obj, *mut u8) -> Hr>(settings, 14)(settings, &mut ws); }
    ws != 0
}
unsafe extern "system" fn io_load(o: *mut Obj, text: *mut c_void) -> Hr { load::<4>(o, &hstring_to_string(text), false) }
unsafe extern "system" fn io_load_with(o: *mut Obj, text: *mut c_void, settings: *mut Obj) -> Hr { load::<4>(o, &hstring_to_string(text), keep_ws(settings)) }
fn decode_bytes(b: &[u8]) -> String {
    if let Some(r) = b.strip_prefix(&[0xff, 0xfe]) { return String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()); }
    String::from_utf8_lossy(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b)).into_owned()
}
unsafe fn load_buffer(o: *mut Obj, buf: *mut Obj, settings: *mut Obj) -> Hr {
    match crate::crypto::read_buffer(buf) { Some(b) => load::<5>(o, &decode_bytes(&b), keep_ws(settings)), None => E_INVALIDARG }
}
unsafe extern "system" fn io2_load(o: *mut Obj, buf: *mut Obj) -> Hr { load_buffer(o, buf, std::ptr::null_mut()) }
unsafe extern "system" fn io2_load_with(o: *mut Obj, buf: *mut Obj, settings: *mut Obj) -> Hr { load_buffer(o, buf, settings) }
static DOCIO2_VT: Vtbl<8> = vt!(8, XNode, 5; io2_load, io2_load_with);
static DOCIO_VT: Vtbl<9> = vt!(9, XNode, 4; io_load, io_load_with, nyi::<953>);

struct List { tree: Arc<Tree>, items: Vec<usize> }
static LIST_IIDS: [(Guid, usize); 3] = [(IID_LIST, 0), (IID_VV_NODE, 1), (IID_IT_NODE, 2)];
unsafe fn new_list(tree: Arc<Tree>, items: Vec<usize>) -> *mut Obj {
    make(T_XLIST, &[LIST_VT.0.as_ptr(), VV_VT.0.as_ptr(), IT_VT.0.as_ptr()], &LIST_IIDS, List { tree, items })
}
unsafe extern "system" fn l_len<const K: usize>(o: *mut Obj, out: *mut u32) -> Hr { *out = d::<List, K>(o).items.len() as u32; S_OK }
unsafe extern "system" fn l_item(o: *mut Obj, i: u32, out: *mut *mut Obj) -> Hr { let l = d::<List, 0>(o); opt_node(&l.tree, l.items.get(i as usize).copied(), out) }
unsafe extern "system" fn l_get_at(o: *mut Obj, i: u32, out: *mut *mut Obj) -> Hr {
    let l = d::<List, 1>(o);
    match l.items.get(i as usize) { Some(&n) => { *out = new_node(&l.tree, n); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn l_index_of(o: *mut Obj, node: *mut Obj, at: *mut u32, found: *mut u8) -> Hr {
    let l = d::<List, 1>(o);
    let k = ours::<XNode>(node, T_XNODE).and_then(|x| l.items.iter().position(|&n| n == x.idx && Arc::ptr_eq(&x.tree.lock().unwrap(), &l.tree)));
    *at = k.unwrap_or(0) as u32;
    *found = k.is_some() as u8;
    S_OK
}
unsafe fn many(tree: &Arc<Tree>, items: &[usize], start: usize, cap: u32, out: *mut *mut Obj) -> u32 {
    let take = &items[start.min(items.len())..][..(cap as usize).min(items.len().saturating_sub(start))];
    for (k, &n) in take.iter().enumerate() { *out.add(k) = new_node(tree, n); }
    take.len() as u32
}
unsafe extern "system" fn l_many(o: *mut Obj, start: u32, cap: u32, out: *mut *mut Obj, n: *mut u32) -> Hr { let l = d::<List, 1>(o); *n = many(&l.tree, &l.items, start as usize, cap, out); S_OK }
unsafe extern "system" fn l_first(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let l = d::<List, 2>(o);
    *out = make(T_XITER, &[ITER_VT.0.as_ptr()], &ITER_IIDS, Iter { tree: l.tree.clone(), items: l.items.clone(), pos: AtomicU32::new(0) });
    S_OK
}
static LIST_VT: Vtbl<8> = vt!(8, List, 0; l_len::<0>, l_item);
static VV_VT: Vtbl<10> = vt!(10, List, 1; l_get_at, l_len::<1>, l_index_of, l_many);
static IT_VT: Vtbl<7> = vt!(7, List, 2; l_first);

struct Iter { tree: Arc<Tree>, items: Vec<usize>, pos: AtomicU32 }
static ITER_IIDS: [(Guid, usize); 1] = [(IID_ITER_NODE, 0)];
unsafe extern "system" fn i_current(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let it = d::<Iter, 0>(o);
    match it.items.get(it.pos.load(Ordering::Relaxed) as usize) { Some(&n) => { *out = new_node(&it.tree, n); S_OK } None => { *out = std::ptr::null_mut(); E_BOUNDS } }
}
unsafe extern "system" fn i_has(o: *mut Obj, r: *mut u8) -> Hr { let it = d::<Iter, 0>(o); *r = ((it.pos.load(Ordering::Relaxed) as usize) < it.items.len()) as u8; S_OK }
unsafe extern "system" fn i_next(o: *mut Obj, r: *mut u8) -> Hr {
    let it = d::<Iter, 0>(o);
    let p = (it.pos.load(Ordering::Relaxed) as usize + 1).min(it.items.len());
    it.pos.store(p as u32, Ordering::Relaxed);
    *r = (p < it.items.len()) as u8;
    S_OK
}
unsafe extern "system" fn i_many(o: *mut Obj, cap: u32, out: *mut *mut Obj, n: *mut u32) -> Hr {
    let it = d::<Iter, 0>(o);
    let start = it.pos.load(Ordering::Relaxed) as usize;
    *n = many(&it.tree, &it.items, start, cap, out);
    it.pos.store((start + *n as usize) as u32, Ordering::Relaxed);
    S_OK
}
static ITER_VT: Vtbl<10> = vt!(10, Iter, 0; i_current, i_has, i_next, i_many);

struct Settings([AtomicU32; 5]);
static SET_IIDS: [(Guid, usize); 1] = [(IID_SETTINGS, 0)];
unsafe extern "system" fn set_get<const I: usize>(o: *mut Obj, out: *mut u32) -> Hr { *out = d::<Settings, 0>(o).0[I].load(Ordering::Relaxed); S_OK }
unsafe extern "system" fn set_getb<const I: usize>(o: *mut Obj, out: *mut u8) -> Hr { *out = d::<Settings, 0>(o).0[I].load(Ordering::Relaxed) as u8; S_OK }
unsafe extern "system" fn set_put<const I: usize>(o: *mut Obj, v: u32) -> Hr { d::<Settings, 0>(o).0[I].store(v, Ordering::Relaxed); S_OK }
unsafe extern "system" fn set_putb<const I: usize>(o: *mut Obj, v: u8) -> Hr { d::<Settings, 0>(o).0[I].store(v as u32, Ordering::Relaxed); S_OK }
static SET_VT: Vtbl<16> = vt!(16, Settings, 0; set_get::<0>, set_put::<0>, set_getb::<1>, set_putb::<1>, set_getb::<2>, set_putb::<2>, set_getb::<3>, set_putb::<3>, set_getb::<4>, set_putb::<4>);

unsafe extern "system" fn act_doc(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = new_doc(Arc::new(Tree::empty())); S_OK }
unsafe extern "system" fn act_settings(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    let v = [256, 1, 0, 0, 0].map(AtomicU32::new);
    *out = make(T_XSET, &[SET_VT.0.as_ptr()], &SET_IIDS, Settings(v));
    S_OK
}
static DOC_F0: Vtbl<7> = fvt!(7, 0; act_doc);
static SET_F0: Vtbl<7> = fvt!(7, 0; act_settings);

pub unsafe fn factory(class: &str) -> *mut Obj {
    static FAC_IIDS: [(Guid, usize); 1] = [(IID_IACTIVATIONFACTORY, 0)];
    static DOC: OnceLock<usize> = OnceLock::new();
    static SET: OnceLock<usize> = OnceLock::new();
    match class {
        "Windows.Data.Xml.Dom.XmlDocument" => static_factory(&DOC, &[DOC_F0.0.as_ptr()], &FAC_IIDS),
        "Windows.Data.Xml.Dom.XmlLoadSettings" => static_factory(&SET, &[SET_F0.0.as_ptr()], &FAC_IIDS),
        _ => std::ptr::null_mut(),
    }
}

