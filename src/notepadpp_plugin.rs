//! Windows-only compatibility bridge for synchronous Scintilla append commands.
use crate::editor::EditorState;
use std::{cell::RefCell, ffi::c_void, path::Path, ptr, slice};

type Window = *mut c_void;
type Command = unsafe extern "C" fn();
type WindowProc = unsafe extern "system" fn(Window, u32, usize, isize) -> isize;
const SCI_APPENDTEXT: u32 = 2282;

#[repr(C)]
struct NppData {
    main: Window,
    primary: Window,
    secondary: Window,
}

#[repr(C)]
struct FuncItem {
    name: [u16; 64],
    command: Option<Command>,
    id: i32,
    checked: bool,
    shortcut: *mut c_void,
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Window,
        menu: Window,
        instance: Window,
        param: *mut c_void,
    ) -> Window;
    fn DestroyWindow(window: Window) -> i32;
    fn SetWindowLongPtrW(window: Window, index: i32, value: isize) -> isize;
    fn DefWindowProcW(window: Window, message: u32, wp: usize, lp: isize) -> isize;
}

thread_local! {
    static APPENDED: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

unsafe extern "system" fn editor_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == SCI_APPENDTEXT && wp != 0 && wp <= isize::MAX as usize && lp != 0 {
        APPENDED.with(|slot| {
            if let Some(bytes) = slot.borrow_mut().as_mut() {
                bytes.extend_from_slice(slice::from_raw_parts(lp as *const u8, wp));
            }
        });
        return 0;
    }
    DefWindowProcW(window, msg, wp, lp)
}

struct EditorWindow(Window);

impl Drop for EditorWindow {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

/// Load a Notepad++ Unicode DLL and invoke a named command on the active document.
/// This bridge implements only synchronous `SCI_APPENDTEXT` on the primary view.
///
/// # Safety
/// The caller must trust the DLL to execute in-process and obey the Notepad++ ABI,
/// including supplying valid buffers and not retaining or using the window asynchronously.
pub unsafe fn run_append_command(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
) -> Result<(), String> {
    let library = libloading::Library::new(path.as_ref()).map_err(|err| err.to_string())?;
    let set_info = library
        .get::<unsafe extern "C" fn(NppData)>(b"setInfo\0")
        .map_err(|err| err.to_string())?;
    let get_commands = library
        .get::<unsafe extern "C" fn(*mut i32) -> *const FuncItem>(b"getFuncsArray\0")
        .map_err(|err| err.to_string())?;
    let unicode = library
        .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
        .map_err(|err| err.to_string())?;
    if unicode() == 0 {
        return Err("Notepad++ plugin must support Unicode".into());
    }
    let class = [83, 84, 65, 84, 73, 67, 0]; // STATIC
    let window = EditorWindow(CreateWindowExW(
        0,
        class.as_ptr(),
        ptr::null(),
        0,
        0,
        0,
        0,
        0,
        -3_isize as Window,
        ptr::null_mut(),
        ptr::null_mut(),
        ptr::null_mut(),
    ));
    let procedure: WindowProc = editor_window;
    if window.0.is_null() || SetWindowLongPtrW(window.0, -4, procedure as *const () as isize) == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    set_info(NppData {
        main: ptr::null_mut(),
        primary: window.0,
        secondary: ptr::null_mut(),
    });
    let mut count = 0;
    let items = get_commands(&mut count);
    if items.is_null() || !(1..=4096).contains(&count) {
        return Err("Invalid Notepad++ command table".into());
    }
    let command = slice::from_raw_parts(items, count as usize)
        .iter()
        .find_map(|item| {
            let length = item.name.iter().position(|&unit| unit == 0)?;
            (String::from_utf16_lossy(&item.name[..length]) == name)
                .then_some(item.command)
                .flatten()
        })
        .ok_or_else(|| format!("Unknown Notepad++ plugin command: {name}"))?;
    APPENDED.with(|slot| *slot.borrow_mut() = Some(Vec::new()));
    command();
    let bytes = APPENDED.with(|slot| slot.borrow_mut().take().unwrap_or_default());
    let appended = String::from_utf8(bytes).map_err(|err| err.to_string())?;
    let mut end = [editor.active_document().text.len()];
    if !appended.is_empty() {
        editor.insert_at_cursors(&mut end, &appended);
    }
    Ok(())
}
