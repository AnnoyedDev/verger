use std::ffi::c_void;

pub type Hr = i32;
pub const S_OK: Hr = 0;
pub const E_NOINTERFACE: Hr = 0x8000_4002u32 as i32;
pub const E_NOTIMPL: Hr = 0x8000_4001u32 as i32;
pub const E_INVALIDARG: Hr = 0x8007_0057u32 as i32;
pub const E_FAIL: Hr = 0x8000_4005u32 as i32;
pub const CLASS_NOT_REGISTERED: Hr = 0x8004_0154u32 as i32;

#[repr(C)]
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

pub const IID_IUNKNOWN: Guid = Guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
pub const IID_IINSPECTABLE: Guid = Guid(0xaf86e2e0, 0xb12d, 0x4c6a, [0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90]);
pub const IID_IACTIVATIONFACTORY: Guid = Guid(0x00000035, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);

#[repr(C)]
pub struct Obj { pub vtbl: *const *const () }
unsafe impl Sync for Obj {}

pub struct Vtbl<const N: usize>(pub [*const (); N]);
unsafe impl<const N: usize> Sync for Vtbl<N> {}

pub struct Ptr(pub *mut Obj);
unsafe impl Send for Ptr {}
unsafe impl Sync for Ptr {}

pub unsafe fn slot<F: Copy>(o: *mut Obj, i: usize) -> F { std::mem::transmute_copy(&*(*o).vtbl.add(i)) }

pub unsafe fn qi(o: *mut Obj, iid: &Guid) -> *mut Obj {
    let mut out = std::ptr::null_mut();
    if slot::<unsafe extern "system" fn(*mut Obj, *const Guid, *mut *mut Obj) -> Hr>(o, 0)(o, iid, &mut out) < 0 {
        return std::ptr::null_mut();
    }
    out
}

pub unsafe fn release(o: *mut Obj) { slot::<unsafe extern "system" fn(*mut Obj) -> u32>(o, 2)(o); }

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
    fn VirtualProtect(a: *mut c_void, n: usize, prot: u32, old: *mut u32) -> i32;
}

#[link(name = "runtimeobject")]
extern "system" {
    fn WindowsCreateString(s: *const u16, n: u32, out: *mut *mut c_void) -> Hr;
    pub fn WindowsDeleteString(s: *mut c_void) -> Hr;
    fn WindowsGetStringRawBuffer(s: *mut c_void, len: *mut u32) -> *const u16;
    pub fn RoActivateInstance(class: *mut c_void, out: *mut *mut Obj) -> Hr;
}

pub struct HString(pub *mut c_void);
impl HString {
    pub fn new(s: &str) -> HString {
        let w: Vec<u16> = s.encode_utf16().collect();
        let mut h = std::ptr::null_mut();
        unsafe { WindowsCreateString(w.as_ptr(), w.len() as u32, &mut h) };
        HString(h)
    }
}
impl Drop for HString {
    fn drop(&mut self) { unsafe { WindowsDeleteString(self.0) }; }
}

pub unsafe fn hstring_to_string(h: *mut c_void) -> String {
    let mut n = 0;
    let p = WindowsGetStringRawBuffer(h, &mut n);
    if p.is_null() { return String::new(); }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n as usize))
}

pub unsafe fn wine_factory(dll: &str, class: *mut c_void) -> *mut Obj {
    let name: Vec<u16> = dll.encode_utf16().chain([0]).collect();
    let m = LoadLibraryW(name.as_ptr());
    if m.is_null() { return std::ptr::null_mut(); }
    let f = GetProcAddress(m, b"DllGetActivationFactory\0".as_ptr());
    if f.is_null() { return std::ptr::null_mut(); }
    let f: unsafe extern "system" fn(*mut c_void, *mut *mut Obj) -> Hr = std::mem::transmute(f);
    let mut fac = std::ptr::null_mut();
    if f(class, &mut fac) < 0 { return std::ptr::null_mut(); }
    fac
}

pub unsafe fn patch_vtbl(o: *mut Obj, i: usize, f: *const ()) {
    let e = (*o).vtbl.add(i) as *mut *const ();
    let mut old = 0;
    if VirtualProtect(e as _, 8, 0x04, &mut old) != 0 {
        *e = f;
        VirtualProtect(e as _, 8, old, &mut old);
    }
}

pub unsafe extern "system" fn addref(_: *mut Obj) -> u32 { 2 }
pub unsafe extern "system" fn release_static(_: *mut Obj) -> u32 { 1 }
pub unsafe extern "system" fn getiids(_: *mut Obj, n: *mut u32, iids: *mut *mut Guid) -> Hr {
    *n = 0;
    *iids = std::ptr::null_mut();
    S_OK
}
pub unsafe extern "system" fn getname(_: *mut Obj, s: *mut *mut c_void) -> Hr { *s = std::ptr::null_mut(); S_OK }
pub unsafe extern "system" fn gettrust(_: *mut Obj, t: *mut i32) -> Hr { *t = 0; S_OK }
pub unsafe extern "system" fn notimpl(_: *mut Obj) -> Hr { E_NOTIMPL }
