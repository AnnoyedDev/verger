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

