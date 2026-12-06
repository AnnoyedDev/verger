use crate::com::*;
use std::ffi::c_void;

const IID_IPACKAGEMANAGER: Guid = Guid(0x9a7d4b65, 0x5e8f, 0x4fc7, [0xa2, 0xe5, 0x7f, 0x69, 0x25, 0xcb, 0x8b, 0x53]);
const IID_ITERABLE: Guid = Guid(0x69ad6aa7, 0x0c49, 0x5f27, [0xa5, 0xeb, 0xef, 0x4d, 0x59, 0x46, 0x7b, 0x6d]);
const IID_ITERATOR: Guid = Guid(0x0217f069, 0x025c, 0x5ee6, [0xa8, 0x7f, 0xe7, 0x82, 0xe3, 0xb6, 0x23, 0xae]);
const IID_AGILE: Guid = Guid(0x94ea2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);

unsafe extern "system" fn it_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    let me = if o == &ITERATOR as *const Obj as *mut Obj { IID_ITERATOR } else { IID_ITERABLE };
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_AGILE || i == me { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn first(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = &ITERATOR as *const Obj as *mut Obj; S_OK }
unsafe extern "system" fn current(_: *mut Obj, out: *mut *mut Obj) -> Hr { *out = std::ptr::null_mut(); 0x8000_000Bu32 as i32 }
unsafe extern "system" fn has_current(_: *mut Obj, b: *mut u8) -> Hr { *b = 0; S_OK }
unsafe extern "system" fn move_next(_: *mut Obj, b: *mut u8) -> Hr { *b = 0; S_OK }
unsafe extern "system" fn get_many(_: *mut Obj, _n: u32, _items: *mut *mut Obj, got: *mut u32) -> Hr { *got = 0; S_OK }
static ITERABLE_VTBL: Vtbl<7> = Vtbl([
    it_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    first as *const (),
]);
static ITERATOR_VTBL: Vtbl<10> = Vtbl([
    it_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    current as *const (), has_current as *const (), move_next as *const (), get_many as *const (),
]);
static ITERABLE: Obj = Obj { vtbl: ITERABLE_VTBL.0.as_ptr() };
static ITERATOR: Obj = Obj { vtbl: ITERATOR_VTBL.0.as_ptr() };

unsafe fn empty(out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = &ITERABLE as *const Obj as *mut Obj;
    S_OK
}
unsafe extern "system" fn find0(_: *mut Obj, out: *mut *mut Obj) -> Hr { empty(out) }
unsafe extern "system" fn find1(_: *mut Obj, _a: *mut c_void, out: *mut *mut Obj) -> Hr { empty(out) }
unsafe extern "system" fn find2(_: *mut Obj, _a: *mut c_void, _b: *mut c_void, out: *mut *mut Obj) -> Hr { empty(out) }
unsafe extern "system" fn find3(_: *mut Obj, _a: *mut c_void, _b: *mut c_void, _c: *mut c_void, out: *mut *mut Obj) -> Hr { empty(out) }

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let f = wine_factory("appxdeploymentclient.dll", class);
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !f.is_null() {
        ONCE.call_once(|| {
            let mut inst = std::ptr::null_mut();
            if slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(f, 6)(f, &mut inst) < 0 || inst.is_null() { return; }
            let pm = qi(inst, &IID_IPACKAGEMANAGER);
            release(inst);
            if pm.is_null() { return; }
            for (s, fun) in [(11, find0 as *const ()), (12, find1 as *const ()), (13, find2 as *const ()), (14, find3 as *const ()), (19, find1 as *const ()), (20, find2 as *const ())] {
                patch_vtbl(pm, s, fun);
            }
            release(pm);
        });
    }
    f
}
