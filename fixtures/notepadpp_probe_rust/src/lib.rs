use std::ffi::c_void;

#[repr(C)]
pub struct FuncItem {
    name: [u16; 64],
    command: Option<unsafe extern "C" fn()>,
    id: i32,
    checked: bool,
    shortcut: *mut c_void,
}

#[repr(C)]
pub struct NppData {
    main: *mut c_void,
    primary: *mut c_void,
    secondary: *mut c_void,
}

fn wide(text: &str) -> [u16; 64] {
    let mut result = [0u16; 64];
    for (slot, unit) in result.iter_mut().zip(text.encode_utf16()) {
        *slot = unit;
    }
    result
}

unsafe extern "C" fn noop() {}

static mut COMMANDS: [FuncItem; 2] = [
    FuncItem {
        name: [0; 64],
        command: None,
        id: 0,
        checked: false,
        shortcut: std::ptr::null_mut(),
    },
    FuncItem {
        name: [0; 64],
        command: None,
        id: 0,
        checked: false,
        shortcut: std::ptr::null_mut(),
    },
];

#[no_mangle]
pub extern "C" fn isUnicode() -> i32 {
    1
}

#[no_mangle]
pub extern "C" fn getName() -> *const u16 {
    // "Probe Fixture\0" encoded as UTF-16, NUL terminated.
    static NAME: [u16; 14] = [
        80, 114, 111, 98, 101, 32, 70, 105, 120, 116, 117, 114, 101, 0,
    ];
    NAME.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn getFuncsArray(count: *mut i32) -> *const FuncItem {
    let commands = &raw mut COMMANDS;
    (*commands)[0].name = wide("First probe");
    (*commands)[0].command = Some(noop);
    (*commands)[0].id = 10001;
    (*commands)[1].name = wide("Second &probe");
    (*commands)[1].command = Some(noop);
    (*commands)[1].id = 10002;
    if !count.is_null() {
        *count = 2;
    }
    commands.cast()
}

#[no_mangle]
pub extern "C" fn setInfo(_: NppData) {}
#[no_mangle]
pub extern "C" fn beNotified(_: *mut c_void) {}
#[no_mangle]
pub extern "C" fn messageProc(_: u32, _: usize, _: isize) -> isize {
    1
}
