use std::ffi::{c_char, c_void};

#[repr(C)]
pub struct NativePluginApi {
    abi_version: u32,
    name: *const c_char,
    tool_count: usize,
    call: Option<unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char>,
    free_string: Option<unsafe extern "C" fn(*mut c_char)>,
    user_data: *mut c_void,
}

unsafe impl Sync for NativePluginApi {}

static NAME: &[u8] = b"rnotepad-fixture\0";

unsafe extern "C" fn call(_: *const c_char, _: *const c_char) -> *mut c_char {
    std::ptr::null_mut()
}
unsafe extern "C" fn free_string(_: *mut c_char) {}

#[no_mangle]
pub extern "C" fn rnp_plugin_init() -> *const NativePluginApi {
    static API: NativePluginApi = NativePluginApi {
        abi_version: 1,
        name: NAME.as_ptr().cast(),
        tool_count: 1,
        call: Some(call),
        free_string: Some(free_string),
        user_data: std::ptr::null_mut(),
    };
    &API
}
