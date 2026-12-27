use std::ffi::{c_char, c_void};

/// Stable C-facing plugin contract. A native plugin exports `rnp_plugin_init`
/// and returns this table; all strings are UTF-8 and remain owned by the plugin.
#[repr(C)]
pub struct NativePluginApi {
    pub abi_version: u32,
    pub name: *const c_char,
    pub tool_count: usize,
    pub call: Option<unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char>,
    pub free_string: Option<unsafe extern "C" fn(*mut c_char)>,
    pub user_data: *mut c_void,
}

pub const NATIVE_PLUGIN_ABI_VERSION: u32 = 1;

pub type PluginInit = unsafe extern "C" fn() -> *const NativePluginApi;

pub fn validate_api(api: &NativePluginApi) -> Result<(), &'static str> {
    if api.abi_version != NATIVE_PLUGIN_ABI_VERSION {
        return Err("unsupported native plugin ABI version");
    }
    if api.name.is_null() {
        return Err("native plugin name is null");
    }
    if api.call.is_none() || api.free_string.is_none() {
        return Err("native plugin callbacks are incomplete");
    }
    Ok(())
}
