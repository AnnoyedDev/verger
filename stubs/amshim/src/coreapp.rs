use crate::com::*;
use std::ffi::c_void;
use std::sync::OnceLock;

const IID_PRIVATE: Guid = Guid(0x17b0e613, 0x942a, 0x422d, [0x90, 0x4c, 0xf9, 0x0d, 0xc7, 0x1a, 0x7d, 0xae]);

const IID_ICOREAPPLICATION: Guid = Guid(0x0aacf7a4, 0x5e1d, 0x49df, [0x80, 0x34, 0xfb, 0x6a, 0x68, 0xbc, 0x5e, 0xd1]);
const IID_IPROPERTYSET: Guid = Guid(0x8a43ed9f, 0xf4e6, 0x4421, [0xac, 0xf9, 0x1d, 0xab, 0x29, 0x86, 0x82, 0x0c]);

static REAL: OnceLock<Ptr> = OnceLock::new();
static PROPS: OnceLock<Ptr> = OnceLock::new();

unsafe extern "system" fn priv_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_PRIVATE { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}

unsafe extern "system" fn priv_properties(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    let p = PROPS.get_or_init(|| {
        let mut o = std::ptr::null_mut();
        if RoActivateInstance(HString::new("Windows.Foundation.Collections.PropertySet").0, &mut o) < 0 { o = std::ptr::null_mut(); }
        Ptr(o)
    }).0;
    if p.is_null() { *out = std::ptr::null_mut(); return E_NOTIMPL; }
    slot::<unsafe extern "system" fn(*mut Obj) -> u32>(p, 1)(p);
    *out = p;
    S_OK
}

unsafe extern "system" fn priv_add(_: *mut Obj, _handler: *mut c_void, token: *mut i64) -> Hr {
    if !token.is_null() { *token = 1; }
    S_OK
}
unsafe extern "system" fn priv_remove(_: *mut Obj, _token: i64) -> Hr { S_OK }

static PRIV_VTBL: Vtbl<16> = Vtbl([
    priv_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    notimpl as *const (), priv_properties as *const (), notimpl as *const (), notimpl as *const (), notimpl as *const (),
    priv_add as *const (), priv_remove as *const (), notimpl as *const (), notimpl as *const (), notimpl as *const (),
]);
static PRIV: Obj = Obj { vtbl: PRIV_VTBL.0.as_ptr() };

unsafe extern "system" fn app_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_ICOREAPPLICATION { *out = o; return S_OK; }
    *out = std::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn app_id(_: *mut Obj, out: *mut *mut c_void) -> Hr {
    *out = std::mem::ManuallyDrop::new(HString::new("App")).0;
    S_OK
}
unsafe extern "system" fn app_properties(o: *mut Obj, out: *mut *mut Obj) -> Hr {
    let mut p = std::ptr::null_mut();
    let hr = priv_properties(o, &mut p);
    if hr < 0 { *out = std::ptr::null_mut(); return hr; }
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(p, 0)(p, &IID_IPROPERTYSET, out);
    release(p);
    hr
}
unsafe extern "system" fn app_unsupported(_: *mut Obj) -> Hr {
    crate::diag::trace("ICoreApplication GetCurrentView/Run not implemented");
    E_NOTIMPL
}
static APP_VTBL: Vtbl<15> = Vtbl([
    app_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    app_id as *const (), priv_add as *const (), priv_remove as *const (), priv_add as *const (), priv_remove as *const (),
    app_properties as *const (), app_unsupported as *const (), app_unsupported as *const (), app_unsupported as *const (),
]);
static APP: Obj = Obj { vtbl: APP_VTBL.0.as_ptr() };

unsafe extern "system" fn wrap_qi(o: *mut Obj, iid: *const Guid, out: *mut *mut Obj) -> Hr {
    let i = *iid;
    if i == IID_PRIVATE { *out = &PRIV as *const Obj as *mut Obj; return S_OK; }
    if i == IID_ICOREAPPLICATION { *out = &APP as *const Obj as *mut Obj; return S_OK; }
    if i == IID_IUNKNOWN || i == IID_IINSPECTABLE || i == IID_IACTIVATIONFACTORY { *out = o; return S_OK; }
    let r = REAL.get().map_or(std::ptr::null_mut(), |r| r.0);
    if r.is_null() { *out = std::ptr::null_mut(); return E_NOINTERFACE; }
    slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(r, 0)(r, iid, out)
}
unsafe extern "system" fn wrap_activate(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    let r = REAL.get().map_or(std::ptr::null_mut(), |r| r.0);
    if r.is_null() { return E_NOTIMPL; }
    slot::<unsafe extern "system" fn(*mut Obj, *mut *mut Obj) -> Hr>(r, 6)(r, out)
}

static WRAP_VTBL: Vtbl<7> = Vtbl([
    wrap_qi as *const (), addref as *const (), release_static as *const (), getiids as *const (), getname as *const (), gettrust as *const (),
    wrap_activate as *const (),
]);
static WRAP: Obj = Obj { vtbl: WRAP_VTBL.0.as_ptr() };

pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    REAL.get_or_init(|| Ptr(wine_factory("twinapi.appcore.dll", class)));
    &WRAP as *const Obj as *mut Obj
}
