use std::ffi::c_void;

#[link(name = "rpcrt4")]
extern "system" { fn NdrStubCall2(this: *mut c_void, channel: *mut c_void, msg: *mut c_void, phase: *mut u32) -> i32; }

#[export_name = "NdrStubCall3"]
pub unsafe extern "system" fn ndr_stub_call3(this: *mut c_void, channel: *mut c_void, msg: *mut c_void, phase: *mut u32) -> i32 {
    NdrStubCall2(this, channel, msg, phase)
}
