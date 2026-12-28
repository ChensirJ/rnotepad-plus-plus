//! Windows-only compatibility bridge for a subset of synchronous Scintilla commands.
use crate::editor::EditorState;
use std::{
    cell::RefCell,
    ffi::{c_char, c_void, CStr},
    ops::Range,
    path::Path,
    ptr, slice,
};

type Window = *mut c_void;
type Command = unsafe extern "C" fn();
type WindowProc = unsafe extern "system" fn(Window, u32, usize, isize) -> isize;
const SCI_APPENDTEXT: u32 = 2282;
const SCI_GETSELTEXT: u32 = 2161;
const SCI_REPLACESEL: u32 = 2170;
const SCI_GETCURRENTPOS: u32 = 2008;
const SCI_INSERTTEXT: u32 = 2003;
const SCI_GETLENGTH: u32 = 2006;
const SCI_GETLINE: u32 = 2153;
const SCI_GETLINECOUNT: u32 = 2154;
const SCI_GETSELECTIONSTART: u32 = 2143;
const SCI_GETSELECTIONEND: u32 = 2145;
const SCI_GETTEXTRANGE: u32 = 2162;
const NPPM_GETCURRENTSCINTILLA: u32 = 2028;

#[repr(C)]
struct TextRange {
    // Notepad++ v8.8.8 defines Sci_PositionCR as intptr_t, including for message 2162.
    start: isize,
    end: isize,
    output: *mut u8,
}

fn line_ends(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    bytes
        .iter()
        .enumerate()
        .filter_map(|(i, &byte)| {
            (byte == b'\n' || (byte == b'\r' && bytes.get(i + 1) != Some(&b'\n'))).then_some(i + 1)
        })
        .chain(std::iter::once(bytes.len()))
}

struct PluginDocument {
    bytes: Vec<u8>,
    selection: Range<usize>,
}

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
    static DOCUMENT: RefCell<Option<PluginDocument>> = const { RefCell::new(None) };
}

unsafe extern "system" fn editor_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("Scintilla", msg);
    if matches!(
        msg,
        SCI_APPENDTEXT
            | SCI_GETSELTEXT
            | SCI_REPLACESEL
            | SCI_GETCURRENTPOS
            | SCI_INSERTTEXT
            | SCI_GETLENGTH
            | SCI_GETLINE
            | SCI_GETLINECOUNT
            | SCI_GETSELECTIONSTART
            | SCI_GETSELECTIONEND
            | SCI_GETTEXTRANGE
    ) {
        return DOCUMENT.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(doc) = slot.as_mut() else { return 0 };
            match msg {
                SCI_GETLENGTH => return doc.bytes.len() as isize,
                SCI_GETSELECTIONSTART => return doc.selection.start as isize,
                SCI_GETSELECTIONEND => return doc.selection.end as isize,
                SCI_GETTEXTRANGE if lp != 0 => {
                    let range = &*(lp as *const TextRange);
                    let Ok(start) = usize::try_from(range.start) else {
                        return 0;
                    };
                    let end = if range.end == -1 {
                        doc.bytes.len()
                    } else {
                        let Ok(end) = usize::try_from(range.end) else {
                            return 0;
                        };
                        end
                    };
                    if let Some(text) = doc.bytes.get(start..end) {
                        if !range.output.is_null() {
                            ptr::copy_nonoverlapping(text.as_ptr(), range.output, text.len());
                            range.output.add(text.len()).write(0);
                            return text.len() as isize;
                        }
                    }
                }
                SCI_GETLINECOUNT => return line_ends(&doc.bytes).count() as isize,
                SCI_GETLINE => {
                    let mut boundaries = std::iter::once(0).chain(line_ends(&doc.bytes)).skip(wp);
                    let (Some(start), Some(end)) = (boundaries.next(), boundaries.next()) else {
                        return 0;
                    };
                    if lp != 0 {
                        ptr::copy_nonoverlapping(
                            doc.bytes.as_ptr().add(start),
                            lp as *mut u8,
                            end - start,
                        );
                    }
                    return (end - start) as isize;
                }
                SCI_GETCURRENTPOS => return doc.selection.end as isize,
                SCI_INSERTTEXT if lp != 0 => {
                    let caret = doc.selection.end;
                    let position = if wp == usize::MAX { caret } else { wp };
                    if position <= doc.bytes.len() {
                        let insertion = CStr::from_ptr(lp as *const c_char).to_bytes();
                        doc.bytes
                            .splice(position..position, insertion.iter().copied());
                        let caret = if caret > position {
                            caret + insertion.len()
                        } else {
                            caret
                        };
                        doc.selection = caret..caret;
                    }
                }
                SCI_APPENDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                    doc.bytes
                        .extend_from_slice(slice::from_raw_parts(lp as *const u8, wp));
                }
                SCI_GETSELTEXT => {
                    let selected = &doc.bytes[doc.selection.clone()];
                    if lp != 0 {
                        let output = lp as *mut u8;
                        ptr::copy_nonoverlapping(selected.as_ptr(), output, selected.len());
                        output.add(selected.len()).write(0);
                    }
                    return selected.len() as isize;
                }
                SCI_REPLACESEL if lp != 0 => {
                    let replacement = CStr::from_ptr(lp as *const c_char).to_bytes();
                    let caret = doc.selection.start + replacement.len();
                    doc.bytes
                        .splice(doc.selection.clone(), replacement.iter().copied());
                    doc.selection = caret..caret;
                }
                _ => {}
            }
            0
        });
    }
    DefWindowProcW(window, msg, wp, lp)
}

struct EditorWindow(Window);

unsafe extern "system" fn host_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("host", msg);
    if msg == NPPM_GETCURRENTSCINTILLA && lp != 0 {
        (lp as *mut i32).write(0);
        return 1;
    }
    DefWindowProcW(window, msg, wp, lp)
}

fn trace_plugin_message(window: &str, msg: u32) {
    if msg >= 1024 && std::env::var_os("RNP_NOTEPADPP_PLUGIN_TRACE").is_some() {
        eprintln!("Notepad++ plugin bridge: {window} message {msg}");
    }
}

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
    let end = editor.active_document().text.len();
    run_command(path, name, editor, end..end)
}

/// Invoke a command with a UTF-8 byte selection in the primary view.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_command(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
    selection: Range<usize>,
) -> Result<(), String> {
    let text = &editor.active_document().text;
    if text.get(selection.clone()).is_none() {
        return Err("Invalid UTF-8 selection range".into());
    }
    let trace = |phase| {
        if std::env::var_os("RNP_NOTEPADPP_PLUGIN_TRACE").is_some() {
            eprintln!("Notepad++ plugin bridge: {phase}");
        }
    };
    trace("loading DLL");
    let library = libloading::Library::new(path.as_ref()).map_err(|err| err.to_string())?;
    trace("DLL loaded");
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
    let window = create_message_window(editor_window)?;
    let host = create_message_window(host_window)?;
    trace("calling setInfo");
    set_info(NppData {
        main: host.0,
        primary: window.0,
        secondary: ptr::null_mut(),
    });
    let mut count = 0;
    trace("reading command table");
    let items = get_commands(&mut count);
    if items.is_null() || !(1..=4096).contains(&count) {
        return Err("Invalid Notepad++ command table".into());
    }
    let command = slice::from_raw_parts(items, count as usize)
        .iter()
        .find_map(|item| {
            let length = item.name.iter().position(|&unit| unit == 0)?;
            let label = String::from_utf16_lossy(&item.name[..length]);
            (label == name || label.replace('&', "") == name)
                .then_some(item.command)
                .flatten()
        })
        .ok_or_else(|| format!("Unknown Notepad++ plugin command: {name}"))?;
    DOCUMENT.with(|slot| {
        *slot.borrow_mut() = Some(PluginDocument {
            bytes: text.as_bytes().to_vec(),
            selection,
        })
    });
    trace("invoking command");
    command();
    trace("command returned");
    let document = DOCUMENT
        .with(|slot| slot.borrow_mut().take())
        .ok_or("Plugin document missing")?;
    let edited = String::from_utf8(document.bytes).map_err(|err| err.to_string())?;
    if edited != *text {
        editor.replace_selections(&mut [(0, text.len())], &edited);
    }
    Ok(())
}

unsafe fn create_message_window(procedure: WindowProc) -> Result<EditorWindow, String> {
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
    if window.0.is_null() || SetWindowLongPtrW(window.0, -4, procedure as *const () as isize) == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(window)
}
