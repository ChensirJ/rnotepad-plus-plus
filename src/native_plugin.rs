use std::ffi::{c_char, c_void};
use std::path::Path;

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

pub struct NativePlugin {
    library: libloading::Library,
    pub api: &'static NativePluginApi,
}

impl NativePlugin {
    /// Load a dynamic library and validate its `rnp_plugin_init` export.
    /// Keeping the library owned by this handle guarantees callback lifetime.
    ///
    /// # Safety
    /// The library must expose a compatible `rnp_plugin_init` function and
    /// return pointers valid for the lifetime of the loaded library.
    pub unsafe fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let library = libloading::Library::new(path.as_ref()).map_err(|error| error.to_string())?;
        let init: libloading::Symbol<'_, PluginInit> = library
            .get(b"rnp_plugin_init\0")
            .map_err(|error| error.to_string())?;
        let api_ptr = init();
        let api = api_ptr
            .as_ref()
            .ok_or("native plugin returned a null API table")?;
        validate_api(api)?;
        Ok(Self { library, api })
    }

    pub fn is_loaded(&self) -> bool {
        let _ = &self.library;
        true
    }
}

pub fn validate_api(api: &NativePluginApi) -> Result<(), &'static str> {
    if api.abi_version != NATIVE_PLUGIN_ABI_VERSION {
        return Err("unsupported native plugin ABI version");
    }
    if api.name.is_null() {
        return Err("native plugin name is null");
    }
    if api.tool_count == 0 {
        return Err("native plugin exposes no tools");
    }
    if api.call.is_none() || api.free_string.is_none() {
        return Err("native plugin callbacks are incomplete");
    }
    Ok(())
}
