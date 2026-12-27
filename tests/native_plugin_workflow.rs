use rnotepad_plus_plus::native_plugin::{validate_api, NativePluginApi, NATIVE_PLUGIN_ABI_VERSION};
use std::ffi::{c_char, c_void};

unsafe extern "C" fn call(_: *const c_char, _: *const c_char) -> *mut c_char {
    std::ptr::null_mut()
}
unsafe extern "C" fn free(_: *mut c_char) {}

#[test]
fn native_plugin_fixture_matches_stable_abi_contract() {
    let name = c"fixture";
    let api = NativePluginApi {
        abi_version: NATIVE_PLUGIN_ABI_VERSION,
        name: name.as_ptr(),
        tool_count: 1,
        call: Some(call),
        free_string: Some(free),
        user_data: std::ptr::null_mut::<c_void>(),
    };
    assert_eq!(validate_api(&api), Ok(()));
}

#[test]
fn native_plugin_fixture_rejects_incompatible_abi() {
    let name = c"fixture";
    let api = NativePluginApi {
        abi_version: NATIVE_PLUGIN_ABI_VERSION + 1,
        name: name.as_ptr(),
        tool_count: 0,
        call: Some(call),
        free_string: Some(free),
        user_data: std::ptr::null_mut(),
    };
    assert_eq!(
        validate_api(&api),
        Err("unsupported native plugin ABI version")
    );
}
