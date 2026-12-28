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
const SCI_ADDTEXT: u32 = 2001;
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
const SCI_GETTEXTRANGEFULL: u32 = 2039;
const SCI_SETSEL: u32 = 2160;
const SCI_TARGETFROMSELECTION: u32 = 2287;
const SCI_GETTARGETTEXT: u32 = 2687;
const SCI_REPLACETARGET: u32 = 2194;
const SCI_GETSELECTIONS: u32 = 2570;
const SCI_GETEOLMODE: u32 = 2030;
const NPPM_GETCURRENTSCINTILLA: u32 = 2028;
const NPPM_GETPLUGINSCONFIGDIR: u32 = 2034;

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
    target: Range<usize>,
}

#[repr(C)]
struct NppData {
    main: Window,
    primary: Window,
    secondary: Window,
}

#[repr(C)]
struct Notification {
    sender: Window,
    id: usize,
    code: u32,
    position: isize,
    ch: i32,
    modifiers: i32,
    modification_type: i32,
    text: *const c_char,
    length: isize,
    lines_added: isize,
    message: i32,
    w_param: usize,
    l_param: isize,
    line: isize,
    fold_level_now: i32,
    fold_level_previous: i32,
    margin: i32,
    list_type: i32,
    x: i32,
    y: i32,
    token: i32,
    annotation_lines_added: isize,
    updated: i32,
    list_completion_method: i32,
    character_source: i32,
}

pub(crate) struct NotificationPlugin {
    sender: Window,
    _view: EditorWindow,
    notify: unsafe extern "C" fn(*mut Notification),
    _library: libloading::Library,
}

impl NotificationPlugin {
    /// Load one trusted DLL and initialize its host handles.
    ///
    /// # Safety
    /// The DLL must obey the synchronous Notepad++ Unicode ABI and must not
    /// retain the notification pointer or use the handles after this session.
    pub(crate) unsafe fn load(path: impl AsRef<Path>, sender: Window) -> Result<Self, String> {
        let library = libloading::Library::new(path.as_ref()).map_err(|err| err.to_string())?;
        let set_info = *library
            .get::<unsafe extern "C" fn(NppData)>(b"setInfo\0")
            .map_err(|err| err.to_string())?;
        let unicode = library
            .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
            .map_err(|err| err.to_string())?;
        if unicode() == 0 {
            return Err("Notepad++ plugin must support Unicode".into());
        }
        let notify = *library
            .get::<unsafe extern "C" fn(*mut Notification)>(b"beNotified\0")
            .map_err(|err| err.to_string())?;
        let view = create_message_window(editor_window)?;
        set_info(NppData {
            main: sender,
            primary: view.0,
            secondary: ptr::null_mut(),
        });
        Ok(Self {
            sender,
            _view: view,
            notify,
            _library: library,
        })
    }

    pub(crate) fn emit(&self, code: u32, id: usize) {
        // SCNotification contains only integers and raw pointers. The unused
        // Scintilla payload fields are zero for these NPPN events.
        let mut event: Notification = unsafe { std::mem::zeroed() };
        event.sender = self.sender;
        event.id = id;
        event.code = code;
        unsafe { (self.notify)(&mut event) };
    }
}

/// A synchronous DLL notification session for opening and closing a startup file.
pub struct NotificationSession {
    plugin: NotificationPlugin,
    _host: EditorWindow,
    editor: EditorState,
    buffer: Option<usize>,
    ready: bool,
}

impl NotificationSession {
    /// Load a trusted synchronous Notepad++ Unicode DLL.
    ///
    /// # Safety
    /// The DLL must follow the ABI and must not retain notification pointers or
    /// use the host handles after the session ends.
    pub unsafe fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let host = create_message_window(host_window)?;
        let plugin = NotificationPlugin::load(path, host.0)?;
        Ok(Self {
            plugin,
            _host: host,
            editor: EditorState::new(),
            buffer: None,
            ready: false,
        })
    }

    pub fn start(&mut self, file: impl AsRef<Path>) -> Result<(), String> {
        if self.ready {
            return Err("Notification session already started".into());
        }
        self.editor
            .open_document(file)
            .map_err(|err| err.to_string())?;
        let id = 1;
        self.buffer = Some(id);
        self.plugin.emit(1006, id); // FILEBEFOREOPEN
        self.plugin.emit(1010, id); // BUFFERACTIVATED
        self.plugin.emit(1004, id); // FILEOPENED
        self.plugin.emit(1010, id); // Startup restores focus to the opened buffer before READY.
        self.plugin.emit(1001, 0); // READY
        self.ready = true;
        Ok(())
    }

    pub fn close_file(&mut self) {
        if let Some(id) = self.buffer.take() {
            self.plugin.emit(1003, id); // FILEBEFORECLOSE
            self.editor.close_document(self.editor.active);
            self.plugin.emit(1005, id); // FILECLOSED
        }
    }
}

impl Drop for NotificationSession {
    fn drop(&mut self) {
        if self.ready {
            self.plugin.emit(1019, 0); // BEFORESHUTDOWN
            self.close_file();
            self.plugin.emit(1009, 0); // SHUTDOWN
        }
    }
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

struct ViewContext {
    windows: [Window; 2],
    documents: [Option<PluginDocument>; 2],
    active: usize,
}

thread_local! {
    static VIEWS: RefCell<Option<ViewContext>> = const { RefCell::new(None) };
}

struct ViewContextGuard;

impl Drop for ViewContextGuard {
    fn drop(&mut self) {
        VIEWS.with(|slot| {
            slot.borrow_mut().take();
        });
    }
}

unsafe extern "system" fn editor_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("Scintilla", msg);
    if matches!(
        msg,
        SCI_ADDTEXT
            | SCI_APPENDTEXT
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
            | SCI_GETTEXTRANGEFULL
            | SCI_SETSEL
            | SCI_GETEOLMODE
            | SCI_GETSELECTIONS
            | SCI_TARGETFROMSELECTION
            | SCI_GETTARGETTEXT
            | SCI_REPLACETARGET
    ) {
        return VIEWS.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(views) = slot.as_mut() else { return 0 };
            let Some(index) = views
                .windows
                .iter()
                .position(|&candidate| candidate == window)
            else {
                return 0;
            };
            let Some(doc) = views.documents[index].as_mut() else {
                return 0;
            };
            match msg {
                SCI_GETLENGTH => return doc.bytes.len() as isize,
                SCI_GETSELECTIONSTART => return doc.selection.start as isize,
                SCI_GETSELECTIONEND => return doc.selection.end as isize,
                SCI_GETTEXTRANGE | SCI_GETTEXTRANGEFULL if lp != 0 => {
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
                SCI_GETSELECTIONS => return 1,
                SCI_TARGETFROMSELECTION => {
                    doc.target = doc.selection.start.min(doc.selection.end)
                        ..doc.selection.start.max(doc.selection.end);
                }
                SCI_GETTARGETTEXT if lp != 0 => {
                    let selected = doc.bytes.get(doc.target.clone()).unwrap_or(&[]);
                    let output = lp as *mut u8;
                    ptr::copy_nonoverlapping(selected.as_ptr(), output, selected.len());
                    output.add(selected.len()).write(0);
                    return selected.len() as isize;
                }
                SCI_REPLACETARGET => {
                    let replacement_len = if lp < 0 {
                        CStr::from_ptr(wp as *const c_char).to_bytes().len()
                    } else {
                        wp
                    };
                    let replacement: Vec<u8> = if lp < 0 {
                        CStr::from_ptr(wp as *const c_char).to_bytes().to_vec()
                    } else {
                        slice::from_raw_parts(lp as *const u8, replacement_len).to_vec()
                    };
                    let start = doc.target.start.min(doc.bytes.len());
                    let end = doc.target.end.min(doc.bytes.len()).max(start);
                    doc.bytes.splice(start..end, replacement.iter().copied());
                    let caret = start + replacement.len();
                    doc.selection = caret..caret;
                    doc.target = caret..caret;
                    return replacement.len() as isize;
                }
                SCI_GETEOLMODE => {
                    // Match Notepad++ document EOL mode: CRLF=0, CR=1, LF=2.
                    if doc.bytes.windows(2).any(|pair| pair == b"\r\n") {
                        return 0;
                    }
                    if doc.bytes.contains(&b'\r') {
                        return 1;
                    }
                    return 2;
                }
                SCI_SETSEL => {
                    let anchor = wp.min(doc.bytes.len());
                    let caret = if lp < 0 {
                        doc.bytes.len()
                    } else {
                        (lp as usize).min(doc.bytes.len())
                    };
                    doc.selection = anchor..caret;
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
                SCI_ADDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                    let insertion = slice::from_raw_parts(lp as *const u8, wp);
                    let position = doc.selection.end.min(doc.bytes.len());
                    doc.bytes
                        .splice(position..position, insertion.iter().copied());
                    let caret = position + insertion.len();
                    doc.selection = caret..caret;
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
        let active = VIEWS.with(|slot| slot.borrow().as_ref().map_or(0, |views| views.active));
        (lp as *mut i32).write(active as i32);
        return 1;
    }
    if msg == NPPM_GETPLUGINSCONFIGDIR && lp != 0 {
        // Plugins expect a UTF-16 buffer at lp (the same wParam/lParam shape
        // Notepad++ documents); the temp bridge provides a writable directory
        // when the environment requests one.
        if let Some(directory) = std::env::var_os("RNP_NOTEPADPP_PLUGIN_CONFIG_DIR") {
            let wide: Vec<u16> = directory
                .to_string_lossy()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let capacity = wp;
            if capacity > 0 {
                let output = lp as *mut u16;
                let copy = wide.len().min(capacity);
                ptr::copy_nonoverlapping(wide.as_ptr(), output, copy);
                *output.add(copy - 1) = 0;
                return 1;
            }
        }
        return 0;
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
    let [edited, _] = run_view_command(path.as_ref(), name, [Some(text), None], 0, selection)?;
    let edited = edited.ok_or("Plugin document missing")?;
    if edited != *text {
        editor.replace_selections(&mut [(0, text.len())], &edited);
    }
    Ok(())
}

/// Invoke a synchronous Notepad++ plugin command with two distinct Scintilla views.
/// `active` is 0 for the primary view or 1 for the secondary view.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_dual_view_command(
    path: impl AsRef<Path>,
    name: &str,
    documents: &mut [String; 2],
    active: usize,
) -> Result<(), String> {
    if active >= documents.len() {
        return Err("Active Scintilla view must be 0 or 1".into());
    }
    let [primary, secondary] = run_view_command(
        path.as_ref(),
        name,
        [Some(&documents[0]), Some(&documents[1])],
        active,
        0..0,
    )?;
    *documents = [
        primary.ok_or("Primary plugin document missing")?,
        secondary.ok_or("Secondary plugin document missing")?,
    ];
    Ok(())
}

unsafe fn run_view_command(
    path: &Path,
    name: &str,
    texts: [Option<&str>; 2],
    active: usize,
    selection: Range<usize>,
) -> Result<[Option<String>; 2], String> {
    if VIEWS.with(|slot| slot.borrow().is_some()) {
        return Err("A Notepad++ command is already running on this thread".into());
    }
    let trace = |phase| {
        if std::env::var_os("RNP_NOTEPADPP_PLUGIN_TRACE").is_some() {
            eprintln!("Notepad++ plugin bridge: {phase}");
        }
    };
    trace("loading DLL");
    let library = libloading::Library::new(path).map_err(|err| err.to_string())?;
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
    let secondary = if texts[1].is_some() {
        Some(create_message_window(editor_window)?)
    } else {
        None
    };
    let secondary_handle = secondary
        .as_ref()
        .map_or(ptr::null_mut(), |window| window.0);
    let host = create_message_window(host_window)?;
    let mut documents = texts.map(|text| {
        text.map(|text| PluginDocument {
            bytes: text.as_bytes().to_vec(),
            selection: 0..0,
            target: 0..0,
        })
    });
    documents[active]
        .as_mut()
        .ok_or("Active Scintilla document missing")?
        .selection = selection;
    VIEWS.with(|slot| {
        *slot.borrow_mut() = Some(ViewContext {
            windows: [window.0, secondary_handle],
            documents,
            active,
        })
    });
    let _context = ViewContextGuard;
    trace("calling setInfo");
    set_info(NppData {
        main: host.0,
        primary: window.0,
        secondary: secondary_handle,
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
    trace("invoking command");
    command();
    trace("command returned");
    let views = VIEWS
        .with(|slot| slot.borrow_mut().take())
        .ok_or("Plugin document missing")?;
    let [primary, secondary] = views.documents.map(|document| {
        document
            .map(|document| String::from_utf8(document.bytes))
            .transpose()
            .map_err(|err| err.to_string())
    });
    Ok([primary?, secondary?])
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
