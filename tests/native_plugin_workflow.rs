use rnotepad_plus_plus::native_plugin::{validate_api, NativePluginApi, NATIVE_PLUGIN_ABI_VERSION};
use std::ffi::{c_char, c_void, CStr};

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built dual-view DLL and Notepad++ trace"]
fn notepadpp_dual_view_parity() {
    use rnotepad_plus_plus::notepadpp_plugin::run_dual_view_command;
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_VIEW_ORACLE").unwrap());
    let dll = PathBuf::from(std::env::var_os("RNP_VIEW_DLL").unwrap());
    let original = ["RNP_VIEW_PRIMARY", "RNP_VIEW_SECONDARY"]
        .map(|key| fs::read_to_string(std::env::var_os(key).unwrap()).unwrap());
    let official =
        fs::read(oracle.join("official-views.bin")).expect("official plug-in trace missing");
    let trace = PathBuf::from(std::env::var_os("RNP_VIEW_TRACE").unwrap());
    let mut offset = 0;
    let mut documents = original.clone();
    for active in 0..2 {
        unsafe { run_dual_view_command(&dll, "Report parity views", &mut documents, active) }
            .unwrap();
        assert_eq!(documents, original);
        let mut expected =
            format!("{active} {} {}\n", original[0].len(), original[1].len()).into_bytes();
        for text in &original {
            expected.extend_from_slice(text.as_bytes());
        }
        let end = offset + expected.len();
        let bridge = fs::read(&trace).expect("bridge plug-in trace missing");
        assert_eq!(
            official.get(offset..end),
            Some(expected.as_slice()),
            "official view {active}: {official:?}"
        );
        assert_eq!(
            bridge.get(offset..end),
            Some(expected.as_slice()),
            "bridge view {active}: {bridge:?}"
        );
        assert_eq!(bridge.len(), end);
        println!("Notepad++ v8.8.8 second view: active={active}; primary={} bytes and secondary={} bytes match in both hosts", original[0].len(), original[1].len());
        offset = end;
    }
    assert_eq!(official.len(), offset);
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built host metadata DLL and Notepad++ output"]
fn notepadpp_host_metadata_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        language::Language,
        notepadpp_plugin::run_command_with_documents,
    };

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_HOST_METADATA_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_HOST_METADATA_DLL").unwrap());
    let commands = unsafe {
        rnotepad_plus_plus::notepadpp_plugin::list_commands(&dll)
    }
    .unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].plugin, "Parity Host");
    assert_eq!(commands[0].label, "Report parity host metadata");
    assert_eq!(commands[1].label, "Set parity language rust");
    let document = std::fs::read_to_string(oracle.join("host-metadata-path.txt")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let alpha = fixture.find('α').unwrap();
    let selection = alpha..alpha + "αlpha".len();

    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    let mut documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity host metadata",
            &mut documents,
            0,
            selection.clone(),
            [Some(&document), None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    let official = std::fs::read(oracle.join("host-metadata-edited.bin")).unwrap();
    if editor.active_document().text.as_bytes() != official.as_slice() {
        let start = editor
            .active_document()
            .text
            .find("<host active")
            .unwrap_or(0);
        panic!(
            "host metadata report differs\nbranch: {}\nofficial: {}",
            &editor.active_document().text[start..],
            String::from_utf8_lossy(&official[start.min(official.len())..])
        );
    }

    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    let mut documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Set parity language rust",
            &mut documents,
            0,
            selection.clone(),
            [Some(&document), None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    assert_eq!(
        editor.active_document().text.as_bytes(),
        std::fs::read(oracle.join("host-language-edited.bin")).unwrap().as_slice()
    );

    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    editor.set_language(Language::Rust);
    let mut documents = [fixture.to_string(), String::new()];
    let session_file = std::path::PathBuf::from(
        std::env::var_os("RNP_HOST_SESSION_FILE").expect("missing RNP_HOST_SESSION_FILE"),
    );
    let _ = std::fs::remove_file(&session_file);
    std::env::set_var("RNP_HOST_METADATA_DOCUMENT", &document);
    std::env::set_var("RNP_HOST_SESSION_FILE", &session_file);
    let current_session_file = std::path::PathBuf::from(
        std::env::var_os("RNP_HOST_CURRENT_SESSION_FILE").expect("missing RNP_HOST_CURRENT_SESSION_FILE"),
    );
    let _ = std::fs::remove_file(&current_session_file);
    std::env::set_var("RNP_HOST_CURRENT_SESSION_FILE", &current_session_file);
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity host metadata",
            &mut documents,
            0,
            selection,
            [Some(&document), None],
            Some(81),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    assert_eq!(
        editor.active_document().text.as_bytes(),
        std::fs::read(oracle.join("host-language-report-edited.bin")).unwrap().as_slice()
    );
    let text = editor.active_document().text.clone();
    assert!(text.contains("buffer=1,1,0,0"), "missing buffer ID metadata: {text}");
    assert!(text.contains("modeless=1,1,1,1"), "missing modeless dialog result: {text}");
    assert!(text.contains("status=1"), "missing status bar result: {text}");
    assert!(text.contains("version=524376,525168"), "missing version result: {text}");
    assert!(text.contains("bookmark=20"), "missing bookmark id: {text}");
    assert!(text.contains("macro=0"), "missing macro status: {text}");
    assert!(text.contains("nbopen=1,"), "missing open-file counts: {text}");
    assert!(text.contains("docindex=0"), "missing current doc index: {text}");
    assert!(text.contains("cmdline=1"), "missing command line contract: {text}");
    assert!(
        text.contains("langs=81,1,81,0,-1,2,46180,4,Rust,9,Rust file"),
        "missing language metadata: {text}"
    );
    assert!(text.contains("colors=0,16777215"), "missing editor colors: {text}");
    assert!(text.contains("shortcut=0,0"), "missing shortcut lookup: {text}");
    assert!(text.contains("session=0,0"), "missing session file count: {text}");
    assert!(text.contains("appdata=0"), "missing appdata plugin allowance: {text}");
    assert!(text.contains("\nnativeLang=\n"), "missing native language file name: {text}");
    assert!(
        text.contains("nativeLangContract=1"),
        "missing native language filename contract: {text}"
    );
    assert!(
        text.contains("chrome=0,1,1,0,1,1,0,0,0,1,1,0,1,1,0,0"),
        "missing visual chrome state: {text}"
    );
    assert!(text.contains("doclist=1,1,1"), "missing doclist state: {text}");
    assert!(
        text.contains("conf=0,1,1,1,0,1,0,0,4,0"),
        "missing configuration host state: {text}"
    );
    assert!(
        text.contains("conf2=0,1,3,0,1,1,0,1,1"),
        "missing smooth-font/border/doclist host state: {text}"
    );
    assert!(
        text.contains("dark=1,0,0,2105376,3684408,4539717,2105376,176,14737632,12632256,8421504,65535,6579300,10197915,4737096"),
        "missing dark mode colors: {text}"
    );
    assert!(
        text.contains("sessionfiles=0,0"),
        "missing session file query contract: {text}"
    );
    assert!(
        text.contains("fileops=1,0,1,0,0,0,1"),
        "missing file operation host state: {text}"
    );
    assert!(
        text.contains("sessionwrite=1,1,1,1,"),
        "missing session write/readback result: {text}"
    );
    assert!(
        text.contains(&format!(",{},", document)),
        "session readback did not return the document path: {text}"
    );
    assert!(
        text.contains("sessionshape=1"),
        "missing deterministic session XML shape: {text}"
    );
    assert!(
        text.contains("currentsession=1,1,1,1,1"),
        "missing current-session write/readback: {text}"
    );
    assert!(
        current_session_file.is_file(),
        "current session file was not written"
    );
    assert!(
        text.contains("docking=1,1,1,0,1,1,1,1"),
        "missing docking host state: {text}"
    );
    assert!(
        text.contains("dockvis=0,1,1,0,1,0"),
        "missing dockable panel visibility state: {text}"
    );
    assert!(text.contains("tabcolor=-1"), "missing tab color: {text}");
    assert!(text.contains("modify=0"), "missing modify flag: {text}");
    assert!(text.contains("tabwidth=4"), "missing tab width: {text}");
    assert!(text.contains("usetabs=1"), "missing use tabs: {text}");
    assert!(text.contains("indent=0"), "missing indent: {text}");
    assert!(text.contains("codepage=65001"), "missing codepage: {text}");
    assert!(text.contains("wrapmode=0"), "missing wrap mode: {text}");
    assert!(text.contains("firstline=0"), "missing first visible line: {text}");
    assert!(text.contains("modify=0"), "pre-edit modify must be clean: {text}");
        std::env::remove_var("RNP_HOST_METADATA_DOCUMENT");
    std::env::remove_var("RNP_HOST_SESSION_FILE");
    std::env::remove_var("RNP_HOST_CURRENT_SESSION_FILE");
    let _ = std::fs::remove_file(&session_file);
    let _ = std::fs::remove_file(&current_session_file);
println!("Notepad++ v8.8.8 host metadata and language messages match in both hosts; buffer IDs, modeless dialog registration, status bar setter and active secondary view reported");

    let mut documents = [fixture.to_string(), "secondary".to_string()];
    let mut primary = documents.clone();
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity host metadata",
            &mut primary,
            0,
            0..0,
            [Some(&document), Some("secondary-path")],
            Some(0),
        )
    }
    .unwrap();
    assert!(primary[0].contains("active=0"));
    let mut secondary = documents;
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity host metadata",
            &mut secondary,
            1,
            0..0,
            [Some(&document), Some("secondary-path")],
            Some(0),
        )
    }
    .unwrap();
    // The probe appends through host._scintillaMainHandle, so the active
    // secondary view reports into the primary document while still observing
    // the secondary view's metadata.
    assert!(secondary[0].contains("active=1"), "primary report after active=1: {}", secondary[0]);
    assert!(secondary[1] == "secondary", "secondary document should be unmodified");
    println!("Notepad++ v8.8.8 host metadata and language messages match in both hosts; buffer IDs, modeless dialog registration, status bar setter and active secondary view reported");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built notification probe DLL"]
fn notepadpp_lifecycle_probe() {
    use rnotepad_plus_plus::notepadpp_plugin::NotificationSession;

    let dll = std::env::var_os("RNP_NOTIFICATION_DLL").unwrap();
    let file = std::env::var_os("RNP_NOTIFICATION_DOCUMENT").unwrap();
    let mut session = unsafe { NotificationSession::load(dll) }.unwrap();
    session.start(file).unwrap();
    session.close_file();
    drop(session);
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the released Windows DLL and Notepad++ output"]
fn released_url_plugin_dual_host() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_ORACLE").unwrap());
    let dll = PathBuf::from(std::env::var_os("RNP_RELEASED_URL_PLUGIN").unwrap());
    let input = fs::read_to_string(oracle.join("mixed-eol.txt")).unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let start = input.find("  keep").unwrap();
    unsafe {
        run_command(
            &dll,
            "Encode URL",
            &mut editor,
            start..start + "  keep".len(),
        )
    }
    .expect("rnotepad++ must load the released DLL and invoke Encode URL");
    assert_eq!(
        editor.active_document().text,
        input.replacen("  keep", "%20%20keep", 1)
    );
    let encoded = "%20%20keep";
    unsafe {
        run_command(
            &dll,
            "Decode URL",
            &mut editor,
            start..start + encoded.len(),
        )
    }
    .expect("rnotepad++ must invoke Decode URL");
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        editor.active_document().text.as_bytes(),
        fs::read(oracle.join("url-plugin-decoded.bin")).unwrap()
    );
    editor.undo();
    assert_eq!(
        editor.active_document().text,
        input.replacen("  keep", encoded, 1)
    );
    assert_eq!(
        editor.active_document().text.as_bytes(),
        fs::read(oracle.join("url-plugin-decoded-undone.bin")).unwrap()
    );
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        editor.active_document().text.as_bytes(),
        fs::read(oracle.join("url-plugin-undone.bin")).unwrap()
    );
    println!("Released URL Plugin 1.2.0.0 x64: both hosts loaded and ran Encode and Decode URL; edit, decode and undo bytes match");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the released mimeTools DLL and Notepad++ output"]
fn released_mime_plugin_dual_host() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_ORACLE").unwrap());
    let dll = PathBuf::from(std::env::var_os("RNP_RELEASED_MIME_PLUGIN").unwrap());
    let input = fs::read_to_string(std::env::var_os("RNP_NOTEPADPP_DOCUMENT").unwrap()).unwrap();
    let expected = fs::read(oracle.join("mime-base64-edited.bin")).unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let start = input.find("keep").unwrap();
    unsafe {
        run_command(
            &dll,
            "Base64 Encode with padding",
            &mut editor,
            start..start + "keep".len(),
        )
    }
    .expect("rnotepad++ must load mimeTools and invoke Base64 Encode with padding");
    assert_eq!(
        editor.active_document().text.as_bytes(),
        expected.as_slice()
    );
    let encoded = editor.active_document().text.clone();
    unsafe { run_command(&dll, "Base64 Decode", &mut editor, start..start + 8) }
        .expect("rnotepad++ must invoke Base64 Decode");
    assert_eq!(
        editor.active_document().text.as_bytes(),
        fs::read(oracle.join("mime-base64-decoded.bin")).unwrap()
    );
    assert_eq!(editor.active_document().text, input);
    let encoded_text = String::from_utf8(expected.clone()).unwrap();
    assert!(encoded_text[start..].starts_with("a2VlcA=="));
    let _ = encoded;
    println!("Released mimeTools 3.2 x64: both hosts loaded and ran Base64 Encode and Decode; bytes match");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the released NppConverter DLL and Notepad++ output"]
fn released_converter_plugin_dual_host() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_ORACLE").unwrap());
    let dll = PathBuf::from(std::env::var_os("RNP_RELEASED_CONVERTER_PLUGIN").unwrap());
    let input = fs::read_to_string(std::env::var_os("RNP_NOTEPADPP_DOCUMENT").unwrap()).unwrap();
    let expected_hex = fs::read(oracle.join("converter-hex-edited.bin")).unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let start = input.find("keep").unwrap();
    unsafe {
        run_command(
            &dll,
            "ASCII -> HEX",
            &mut editor,
            start..start + "keep".len(),
        )
    }
    .expect("rnotepad++ must load the released NppConverter DLL and invoke ASCII -> HEX");
    assert_eq!(
        editor.active_document().text.as_bytes(),
        expected_hex.as_slice(),
        "ASCII -> HEX output must match Notepad++ v8.8.8"
    );
    let hex_end = start + "keep".len() * 2;
    unsafe { run_command(&dll, "HEX -> ASCII", &mut editor, start..hex_end) }
        .expect("rnotepad++ must invoke HEX -> ASCII");
    assert_eq!(
        editor.active_document().text.as_bytes(),
        fs::read(oracle.join("converter-ascii-decoded.bin")).unwrap()
    );
    assert_eq!(editor.active_document().text, input);
    // Notepad++'s NppConverter performs several Scintilla edits per command,
    // so its undo stack has more steps; the bridge coalesces one command into
    // one replacement. Both hosts must restore the fixture on undo.
    editor.undo();
    assert_eq!(
        editor.active_document().text.as_bytes(),
        expected_hex.as_slice()
    );
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    println!("Released NppConverter 4.7 x64: both hosts loaded and ran ASCII -> HEX and HEX -> ASCII; bytes match");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built DLL and Notepad++ output"]
fn notepadpp_append_plugin_matches_official_host() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_append_command};
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_ORACLE").unwrap());
    let plugin = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_PLUGIN").unwrap());
    let mut editor = EditorState::new();
    let input =
        fs::read_to_string(oracle.join("Unicode α セクション").join("mixed-eol.txt")).unwrap();
    editor.active_document_mut().text = input.clone();
    unsafe { run_append_command(plugin, "Append parity marker", &mut editor) }.unwrap();
    let expected = format!("{input} [native plugin]");
    assert_eq!(editor.active_document().text, expected);
    assert_eq!(
        fs::read(oracle.join("plugin-append-edited.bin")).unwrap(),
        expected.as_bytes()
    );
    println!("Notepad++ v8.8.8 native append plugin: output bytes match");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built DLL and Notepad++ output"]
fn notepadpp_selection_plugin_matches_official_host() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};
    use std::{fs, path::PathBuf};

    let oracle = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_ORACLE").unwrap());
    let plugin = PathBuf::from(std::env::var_os("RNP_NOTEPADPP_SELECTION_PLUGIN").unwrap());
    let input =
        fs::read_to_string(oracle.join("Unicode α セクション").join("mixed-eol.txt")).unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let selected = "αlpha";
    let start = input.find(selected).unwrap();
    unsafe {
        run_command(
            &plugin,
            "Wrap parity selection",
            &mut editor,
            start..start + selected.len(),
        )
    }
    .unwrap();
    assert_eq!(
        editor.active_document().text,
        input.replacen(selected, "[αlpha]", 1)
    );
    assert_eq!(
        fs::read(oracle.join("plugin-selection-edited.bin")).unwrap(),
        editor.active_document().text.as_bytes()
    );
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        fs::read(oracle.join("plugin-selection-undone.bin")).unwrap(),
        editor.active_document().text.as_bytes()
    );
    println!("Notepad++ v8.8.8 native selection plugin: edit and undo bytes match");

    let caret = start + 'α'.len_utf8();
    unsafe {
        run_command(
            &plugin,
            "Insert parity marker at caret",
            &mut editor,
            caret..caret,
        )
    }
    .unwrap();
    assert_eq!(
        editor.active_document().text,
        input.replacen("αlpha", "α<caret>lpha", 1)
    );
    assert_eq!(
        fs::read(oracle.join("plugin-caret-edited.bin")).unwrap(),
        editor.active_document().text.as_bytes()
    );
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        fs::read(oracle.join("plugin-caret-undone.bin")).unwrap(),
        editor.active_document().text.as_bytes()
    );
    println!("Notepad++ v8.8.8 native caret insertion: edit and undo bytes match");

    unsafe { run_command(plugin, "Report parity document lines", &mut editor, 0..0) }.unwrap();
    let expected = format!(
        "{input}\n<lines {} 7>\r\n  keep\r\n\tαlpha \t\n",
        input.len()
    );
    assert_eq!(editor.active_document().text, expected);
    assert_eq!(
        fs::read(oracle.join("plugin-lines-edited.bin")).unwrap(),
        expected.as_bytes()
    );
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        fs::read(oracle.join("plugin-lines-undone.bin")).unwrap(),
        input.as_bytes()
    );
    println!(
        "Notepad++ v8.8.8 native document read: byte length, line count, line bytes and undo match"
    );
}

unsafe extern "C" fn call(_: *const c_char, _: *const c_char) -> *mut c_char {
    std::ptr::null_mut()
}
unsafe extern "C" fn free(_: *mut c_char) {}

#[test]
fn native_plugin_fixture_matches_stable_abi_contract() {
    assert_eq!(
        std::mem::align_of::<NativePluginApi>(),
        std::mem::align_of::<usize>()
    );
    assert!(std::mem::size_of::<NativePluginApi>() >= std::mem::size_of::<usize>() * 4);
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

#[test]
fn native_plugin_fixture_rejects_empty_tool_table() {
    let name = c"fixture";
    let api = NativePluginApi {
        abi_version: NATIVE_PLUGIN_ABI_VERSION,
        name: name.as_ptr(),
        tool_count: 0,
        call: Some(call),
        free_string: Some(free),
        user_data: std::ptr::null_mut(),
    };
    assert_eq!(validate_api(&api), Err("native plugin exposes no tools"));
}

#[test]
fn native_plugin_fixture_rejects_missing_name_and_callbacks() {
    let missing_name = NativePluginApi {
        abi_version: NATIVE_PLUGIN_ABI_VERSION,
        name: std::ptr::null(),
        tool_count: 1,
        call: Some(call),
        free_string: Some(free),
        user_data: std::ptr::null_mut(),
    };
    assert_eq!(
        validate_api(&missing_name),
        Err("native plugin name is null")
    );

    let name = c"fixture";
    let missing_callbacks = NativePluginApi {
        abi_version: NATIVE_PLUGIN_ABI_VERSION,
        name: name.as_ptr(),
        tool_count: 1,
        call: None,
        free_string: None,
        user_data: std::ptr::null_mut(),
    };
    assert_eq!(
        validate_api(&missing_callbacks),
        Err("native plugin callbacks are incomplete")
    );
}

#[test]
fn native_plugin_loader_reports_missing_fixture() {
    let path = std::env::temp_dir().join("rnp-missing-native-plugin");
    let result = unsafe { rnotepad_plus_plus::native_plugin::NativePlugin::load(path) };
    assert!(result.is_err());
}

#[test]
fn native_plugin_loader_loads_built_fixture() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/native_plugin/target/release");
    #[cfg(target_os = "windows")]
    let file = directory.join("rnotepad_native_fixture.dll");
    #[cfg(target_os = "macos")]
    let file = directory.join("librnotepad_native_fixture.dylib");
    #[cfg(target_os = "linux")]
    let file = directory.join("librnotepad_native_fixture.so");
    if !file.exists() {
        return;
    }
    let plugin = unsafe { rnotepad_plus_plus::native_plugin::NativePlugin::load(file) }.unwrap();
    assert!(plugin.is_loaded());
    assert_eq!(plugin.api.tool_count, 1);
    let name = unsafe { CStr::from_ptr(plugin.api.name) }.to_str().unwrap();
    assert_eq!(name, "rnotepad-fixture");
    let call = plugin.api.call.unwrap();
    let free_string = plugin.api.free_string.unwrap();
    let result = unsafe { call(c"echo".as_ptr(), c"{}".as_ptr()) };
    assert!(result.is_null());
    unsafe { free_string(result) };
}

#[test]
fn native_plugin_loader_loads_alternate_fixture() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/native_plugin_alt/target/release");
    #[cfg(target_os = "windows")]
    let file = directory.join("rnotepad_native_alt_fixture.dll");
    #[cfg(target_os = "macos")]
    let file = directory.join("librnotepad_native_alt_fixture.dylib");
    #[cfg(target_os = "linux")]
    let file = directory.join("librnotepad_native_alt_fixture.so");
    if !file.exists() {
        return;
    }
    let plugin = unsafe { rnotepad_plus_plus::native_plugin::NativePlugin::load(file) }.unwrap();
    assert!(plugin.is_loaded());
    assert_eq!(plugin.api.tool_count, 2);
    let name = unsafe { CStr::from_ptr(plugin.api.name) }.to_str().unwrap();
    assert_eq!(name, "rnotepad-alt-fixture");
    let call = plugin.api.call.unwrap();
    let result = unsafe { call(c"second-tool".as_ptr(), c"{}".as_ptr()) };
    assert!(result.is_null());
}

#[cfg(not(windows))]
#[test]
fn native_notepadpp_command_enumeration_loads_probe_fixture() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/notepadpp_probe_rust/target/debug");
    #[cfg(target_os = "macos")]
    let file = directory.join("libnotepadpp_probe_fixture.dylib");
    #[cfg(target_os = "linux")]
    let file = directory.join("libnotepadpp_probe_fixture.so");
    if !file.exists() {
        return;
    }
    // The portable enumeration helper is only compiled on Windows x64, so the
    // cross-platform check loads the fixture through the same ABI shape.
    let library = unsafe { libloading::Library::new(&file) }.unwrap();
    let name = unsafe { library.get::<unsafe extern "C" fn() -> *const u16>(b"getName\0") }.unwrap();
    let mut length = 0usize;
    unsafe {
        while *name().add(length) != 0 {
            length += 1;
        }
    }
    let plugin = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(name(), length) });
    assert_eq!(plugin, "Probe Fixture");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built rights probe DLL and Notepad++ output"]
fn notepadpp_plugin_rights_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        notepadpp_plugin::run_command,
    };

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_RIGHTS_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_RIGHTS_DLL").unwrap());
    let commands = unsafe { rnotepad_plus_plus::notepadpp_plugin::list_commands(&dll) }.unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].label, "Report parity rights");

    let official = std::fs::read_to_string(oracle.join("rights-edited.bin")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let appended = official.strip_prefix(fixture).expect("rights report prefix");
    let exe = std::fs::read_to_string(oracle.join("rights-exe.txt")).unwrap();
    let line = |name: &str| -> String {
        appended
            .lines()
            .find_map(|entry| entry.strip_prefix(&format!("{name}=")))
            .map(|rest| rest.trim_end_matches('>').to_string())
            .unwrap_or_else(|| panic!("missing {name} in {appended:?}"))
    };
    let exe_line = appended
        .lines()
        .find_map(|entry| entry.strip_prefix("<rights exe="))
        .unwrap()
        .trim_end_matches('>');
    let (official_exe, official_dir) = exe_line.split_once(" dir=").unwrap();
    assert_eq!(official_exe, exe);
    let official_home = line("home");
    let official_config = line("config");
    assert_eq!(official_home, format!("{official_dir}\\plugins"));
    assert_eq!(official_config, format!("{official_home}\\Config"));
    assert_eq!(line("cmd"), "1,23000,1,23003,1,1,1");
    assert_eq!(line("alloc"), "1,1,1,9,0,0");
    assert_eq!(line("menus"), "1,1,0");
    assert!(appended.contains("\nrelay_missing=0\n"), "{appended:?}");

    std::env::set_var("RNP_NOTEPADPP_EXE_PATH", official_exe);
    std::env::set_var("RNP_NOTEPADPP_PLUGIN_HOME", &official_home);
    std::env::set_var("RNP_NOTEPADPP_PLUGIN_CONFIG_DIR", &official_config);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    unsafe { run_command(&dll, "Report parity rights", &mut editor, 0..0) }.unwrap();
    assert_eq!(editor.active_document().text.as_bytes(), official.as_bytes());
    println!("Notepad++ v8.8.8 plugin rights: NPP paths, command/marker/indicator allocators, menu handles and relay failure match");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built relay DLLs and Notepad++ output"]
fn notepadpp_plugin_relay_parity() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_RELAY_ORACLE").unwrap());
    let source = std::path::PathBuf::from(std::env::var_os("RNP_RELAY_SOURCE_DLL").unwrap());
    let target = std::path::PathBuf::from(std::env::var_os("RNP_RELAY_DLL").unwrap());
    let official = std::fs::read(oracle.join("relay-edited.bin")).unwrap();
    let expected = b"\n<relay target msg=17185 src=ParityRelaySource.dll payload=hello-relay>\n<relay-source ok=1 unknown=0>";
    assert!(
        official.ends_with(expected),
        "official relay suffix missing: {:?}",
        String::from_utf8_lossy(&official)
    );
    std::env::set_var("RNP_NOTEPADPP_RELAY_DLL", &target);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "relay fixture".into();
    unsafe { run_command(&source, "Relay to target plugin", &mut editor, 0..0) }.unwrap();
    assert_eq!(
        editor.active_document().text.as_bytes(),
        [b"relay fixture".as_slice(), expected.as_slice()].concat().as_slice()
    );
    println!("Notepad++ v8.8.8 inter-plugin relay: messageProc delivery, internalMsg, source module and payload match");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built async DLL and Notepad++ output"]
fn notepadpp_plugin_async_parity() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_ASYNC_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_ASYNC_DLL").unwrap());
    let official = std::fs::read(oracle.join("async-edited.bin")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = [fixture.as_bytes(), b" [async]"].concat();
    assert_eq!(official, expected, "unexpected official async bytes");
    std::env::set_var("RNP_NOTEPADPP_ASYNC_PUMP_MS", "1000");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    unsafe { run_command(&dll, "Start async append", &mut editor, 0..0) }.unwrap();
    assert_eq!(editor.active_document().text.as_bytes(), official.as_slice());
    println!("Notepad++ v8.8.8 async plugin callback: delayed SendMessage append matches");
    std::env::remove_var("RNP_NOTEPADPP_ASYNC_PUMP_MS");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built notification DLL"]
fn notepadpp_lifecycle_probe_split_views() {
    use rnotepad_plus_plus::notepadpp_plugin::NotificationSession;

    let dll = std::env::var_os("RNP_NOTIFICATION_DLL").unwrap();
    let file = std::env::var_os("RNP_NOTIFICATION_DOCUMENT").unwrap();
    let trace = std::env::var_os("RNP_NOTIFICATION_TRACE").unwrap();
    std::fs::write(&trace, b"").unwrap();
    let mut session = unsafe { NotificationSession::load(dll) }.unwrap();
    session.start(file).unwrap();
    session.split_move_to_secondary().unwrap();
    drop(session);
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built dialog DLL and Notepad++ output"]
fn notepadpp_plugin_dialog_parity() {
    use rnotepad_plus_plus::{editor::EditorState, notepadpp_plugin::run_command};

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_DIALOG_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_DIALOG_DLL").unwrap());
    let official = std::fs::read(oracle.join("dialog-edited.bin")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = [fixture.as_bytes(), b"\n<dialog result=hello-dialog>"].concat();
    assert_eq!(official, expected, "unexpected official dialog bytes");
    std::env::set_var("RNP_PLUGIN_DIALOG_RESULT", "hello-dialog");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    unsafe { run_command(&dll, "Show dialog and append", &mut editor, 0..0) }.unwrap();
    assert_eq!(editor.active_document().text.as_bytes(), official.as_slice());
    std::env::remove_var("RNP_PLUGIN_DIALOG_RESULT");

    let base = editor.active_document().text.clone();
    for (mode, result) in [("apply", "multi-dialog"), ("cancel", "multi-cancel")] {
        let expected = std::fs::read(
            oracle.join(format!("dialog-multi-{mode}-edited.bin")),
        )
        .unwrap();
        std::env::set_var("RNP_PLUGIN_DIALOG_RESULT", result);
        std::env::set_var("RNP_PLUGIN_DIALOG_MULTI_MODE", mode);
        let mut multi = EditorState::new();
        multi.active_document_mut().text = base.clone();
        unsafe {
            run_command(&dll, "Show multi-control dialog and append", &mut multi, 0..0)
        }
        .unwrap();
        assert_eq!(
            multi.active_document().text.as_bytes(),
            expected.as_slice(),
            "multi-control dialog mismatch for {mode}"
        );
        let text = multi.active_document().text.clone();
        assert!(
            text.ends_with(&format!(
                "<dialog multi result={result} checked=1 action={mode}>"
            )),
            "multi-control dialog report missing for {mode}: {text}"
        );
    }
    std::env::remove_var("RNP_PLUGIN_DIALOG_RESULT");
    std::env::remove_var("RNP_PLUGIN_DIALOG_MULTI_MODE");

    // Rich dialog: edit + checkbox + radio pair + combo box + list box.
    for (mode, result, radio, combo, list) in [
        ("apply", "rich-dialog", "2", "2", "1"),
        ("cancel", "rich-cancel", "1", "0", "2"),
    ] {
        let expected = std::fs::read(oracle.join(format!("dialog-rich-{mode}-edited.bin"))).unwrap();
        std::env::set_var("RNP_PLUGIN_DIALOG_RESULT", result);
        std::env::set_var("RNP_PLUGIN_DIALOG_RICH_RADIO", radio);
        std::env::set_var("RNP_PLUGIN_DIALOG_RICH_COMBO", combo);
        std::env::set_var("RNP_PLUGIN_DIALOG_RICH_LIST", list);
        std::env::set_var("RNP_PLUGIN_DIALOG_RICH_MODE", mode);
        let mut rich = EditorState::new();
        rich.active_document_mut().text = base.clone();
        unsafe {
            run_command(&dll, "Show rich-control dialog and append", &mut rich, 0..0)
        }
        .unwrap();
        assert_eq!(
            rich.active_document().text.as_bytes(),
            expected.as_slice(),
            "rich-control dialog mismatch for {mode}"
        );
    }
    std::env::remove_var("RNP_PLUGIN_DIALOG_RESULT");
    std::env::remove_var("RNP_PLUGIN_DIALOG_RICH_RADIO");
    std::env::remove_var("RNP_PLUGIN_DIALOG_RICH_COMBO");
    std::env::remove_var("RNP_PLUGIN_DIALOG_RICH_LIST");
    std::env::remove_var("RNP_PLUGIN_DIALOG_RICH_MODE");

    // Modeless dialog: registers with NPPM_MODELESSDIALOG, returns while the
    // window is open and appends the captured text after it closes.
    for (mode, result, action) in [
        ("ok", "modeless-ok", "ok"),
        ("cancel", "modeless-cancel", "cancel"),
    ] {
        let expected = std::fs::read(oracle.join(format!("dialog-modeless-{mode}-edited.bin"))).unwrap();
        std::env::set_var("RNP_PLUGIN_DIALOG_RESULT", result);
        std::env::set_var("RNP_PLUGIN_DIALOG_MODELESS_MODE", mode);
        let mut modeless = EditorState::new();
        modeless.active_document_mut().text = base.clone();
        unsafe {
            run_command(&dll, "Show modeless dialog and append", &mut modeless, 0..0)
        }
        .unwrap();
        assert_eq!(
            modeless.active_document().text.as_bytes(),
            expected.as_slice(),
            "modeless dialog mismatch for {mode}"
        );
        let text = modeless.active_document().text.clone();
        assert!(
            text.ends_with(&format!(
                "<dialog modeless result={result} action={action}>"
            )),
            "modeless dialog report missing for {mode}: {text}"
        );
    }
    std::env::remove_var("RNP_PLUGIN_DIALOG_RESULT");
    std::env::remove_var("RNP_PLUGIN_DIALOG_MODELESS_MODE");
    println!("Notepad++ v8.8.8 plugin dialog: native edit control text, multi-control apply/cancel, rich controls, modeless and append results match");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built encoding probe DLL and Notepad++ output"]
fn notepadpp_plugin_encoding_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        notepadpp_plugin::run_command_with_encoding,
    };

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_ENCODING_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_ENCODING_DLL").unwrap());
    let official = std::fs::read(oracle.join("encoding-edited.bin")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    assert!(official.starts_with(fixture.as_bytes()));
    let eol: i32 = std::env::var("RNP_ENCODING_EOL").unwrap().parse().unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    unsafe {
        run_command_with_encoding(&dll, "Report parity encoding", &mut editor, 0..0, 4, eol)
    }
    .unwrap();
    assert_eq!(editor.active_document().text.as_bytes(), official.as_slice());
    println!("Notepad++ v8.8.8 plugin encoding: buffer encoding/EOL metadata and mutation rules match");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires Windows CI-built encoding probe DLL and Notepad++ output"]
fn notepadpp_encoding_boundaries_parity() {
    use rnotepad_plus_plus::{
        editor::{Document, EditorState},
        notepadpp_plugin::run_command_with_encoding,
    };

    let oracle = std::path::PathBuf::from(
        std::env::var_os("RNP_ENCODING_BOUNDARY_ORACLE").unwrap(),
    );
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_ENCODING_BOUNDARY_DLL").unwrap());
    let official = std::fs::read(oracle.join("encoding-boundaries.bin")).unwrap();
    let docs = std::fs::read_to_string(oracle.join("encoding-boundaries-docs.txt")).unwrap();
    let marker = b"\n<encoding buffer=1 ";
    let split = official
        .windows(marker.len())
        .position(|window| window == marker)
        .expect("encoding report marker");
    let appended = &official[split..];

    let dir = std::env::temp_dir().join(format!("rnp-encoding-boundaries-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let win1252 = dir.join("windows1252.txt");
    let utf16 = dir.join("utf16le-nobom.txt");
    let utf16be = dir.join("utf16be-bom.txt");
    let utf8bom = dir.join("utf8-bom.txt");
    let cr_only = dir.join("cr-only.txt");
    std::fs::write(&win1252, b"caf\xe9\r\nsecond\n").unwrap();
    std::fs::write(&utf16, b"c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\n\x00").unwrap();
    std::fs::write(&utf16be, b"\xfe\xff\x00c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\n").unwrap();
    std::fs::write(&utf8bom, b"\xef\xbb\xbfcaf\xc3\xa9\r\nsecond\n").unwrap();
    std::fs::write(&cr_only, b"caf\xe9\rsecond\r").unwrap();

    // Legacy ANSI bytes are exposed to plugins in the ANSI codepage view;
    // UTF-16LE without BOM is detected and surfaced as UTF-8 in Scintilla.
    let docs_lines: Vec<&str> = docs.lines().collect();
    assert!(
        docs_lines.iter().any(|line| line.starts_with(
            "doc0 len=13 eol=0 text=636166e90d0a7365636f6e640a"
        )),
        "missing ANSI legacy raw-buffer row in {docs:?}"
    );
    let doc = Document::open(&win1252).unwrap();
    assert_eq!(doc.encoding, "Windows-1252");
    assert_eq!(doc.text, "café\r\nsecond\n");
    let mut doc = doc;
    doc.save().unwrap();
    assert_eq!(std::fs::read(&win1252).unwrap(), b"caf\xe9\r\nsecond\r\n");

    let expected_utf16 = format!(
        "doc1 len={} eol=0 text={}",
        "café\r\nsecond\n".as_bytes().len(),
        "café\r\nsecond\n"
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    assert!(
        docs_lines.contains(&expected_utf16.as_str()),
        "missing {expected_utf16:?} in {docs:?}"
    );
    let utf16_doc = Document::open(&utf16).unwrap();
    assert_eq!(utf16_doc.encoding, "UTF-16LE-NoBOM");
    assert_eq!(utf16_doc.text, "café\r\nsecond\n");
    let mut utf16_doc = utf16_doc;
    utf16_doc.save().unwrap();
    assert_eq!(std::fs::read(&utf16).unwrap(), b"c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\r\x00\n\x00");

    let utf16be_doc = Document::open(&utf16be).unwrap();
    assert_eq!(utf16be_doc.encoding, "UTF-16BE");
    assert_eq!(utf16be_doc.text, "café\r\nsecond\n");
    let mut utf16be_doc = utf16be_doc;
    utf16be_doc.save().unwrap();
    assert_eq!(std::fs::read(&utf16be).unwrap(), b"\xfe\xff\x00c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\r\x00\n");

    let utf8bom_doc = Document::open(&utf8bom).unwrap();
    assert_eq!(utf8bom_doc.encoding, "UTF-8-BOM");
    assert_eq!(utf8bom_doc.text, "café\r\nsecond\n");
    let mut utf8bom_doc = utf8bom_doc;
    utf8bom_doc.save().unwrap();
    assert_eq!(std::fs::read(&utf8bom).unwrap(), b"\xef\xbb\xbfcaf\xc3\xa9\r\nsecond\r\n");

    let cr_doc = Document::open(&cr_only).unwrap();
    assert_eq!(cr_doc.encoding, "Windows-1252");
    assert_eq!(cr_doc.newline, "CR");
    assert_eq!(cr_doc.text, "café\rsecond\r");
    let mut cr_doc = cr_doc;
    cr_doc.save().unwrap();
    assert_eq!(std::fs::read(&cr_only).unwrap(), b"caf\xe9\rsecond\r");

    let mut editor = EditorState::new();
    editor.active_document_mut().text = "café\r\nsecond\n".into();
    unsafe {
        run_command_with_encoding(&dll, "Report parity encoding", &mut editor, 0..0, 0, 0)
    }
    .unwrap();
    assert!(editor.active_document().text.as_bytes().ends_with(appended));
    assert_eq!(
        &editor.active_document().text.as_bytes()[..editor.active_document().text.len() - appended.len()],
        "café\r\nsecond\n".as_bytes()
    );
    let _ = std::fs::remove_dir_all(&dir);
    println!("Notepad++ v8.8.8 encoding boundaries: Windows-1252 ANSI raw view, UTF-16LE no BOM, UTF-16BE BOM, UTF-8 BOM and CR EOL detection/save match");
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built menu probe DLL and Notepad++ output"]
fn notepadpp_view_menu_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        notepadpp_plugin::run_command_with_encoding,
    };

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_VIEW_MENU_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_VIEW_MENU_DLL").unwrap());
    let official = std::fs::read(oracle.join("view-menus-edited.bin")).unwrap();
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    // The final IDM_FORMAT_TODOS conversion restores CRLF across the whole
    // buffer, including the appended report lines.
    let mut crlf = String::new();
    let mut chars = fixture.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                crlf.push_str("\r\n");
            }
            '\n' => crlf.push_str("\r\n"),
            other => crlf.push(other),
        }
    }
    assert!(
        official.starts_with(crlf.as_bytes()),
        "official report does not start with the CRLF fixture"
    );
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    unsafe {
        run_command_with_encoding(
            &dll,
            "Report parity view and format menus",
            &mut editor,
            0..0,
            4,
            0,
        )
    }
    .unwrap();
    let actual = editor.active_document().text.clone();
    if actual.as_bytes() != official.as_slice() {
        let start = actual.find("<state").unwrap_or(0);
        panic!(
            "view menu report differs\nbranch: {}\nofficial: {}",
            &actual[start..],
            String::from_utf8_lossy(&official[official
                .windows(6)
                .position(|w| w == b"<state")
                .unwrap_or(0)..])
        );
    }
    // Toggle rows captured from the official v8.8.8 executable: wrap on/off,
    // zoom in/out/restore, whitespace/EOL/all-characters, indent guides, wrap
    // symbols and all three EOL format conversions.
    let states = [
        "state initial wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state wrap_on wrap=1 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state wrap_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state zoom_in2 wrap=0 zoom=2 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state zoom_out wrap=0 zoom=1 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state zoom_restore wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state tabspace_on wrap=0 zoom=0 viewws=1 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state tabspace_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state eol_on wrap=0 zoom=0 viewws=0 wssize=2 vieweol=1 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state eol_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state allchars_on wrap=0 zoom=0 viewws=1 wssize=2 vieweol=1 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state allchars_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state indent_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=0 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state indent_on wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state wrapsymbol_on wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=1 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state wrapsymbol_off wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=40 ends=0:0,1:8,2:19,3:28,4:30,5:34,6:40 bytes=0d0a20206b6565700d0a09ceb16c70686120090a20206265746120200d0a0d0a20090a096c617374",
        "state tounix wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=2 format=2 len=36 ends=0:0,1:7,2:17,3:26,4:27,5:30,6:36 bytes=0a20206b6565700a09ceb16c70686120090a20206265746120200a0a20090a096c617374",
        "state todos wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=42 ends=0:0,1:8,2:19,3:29,4:31,5:35,6:42 bytes=0d0a20206b6565700d0a09ceb16c70686120090d0a20206265746120200d0a0d0a20090d0a096c617374",
        "state tomac wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=1 format=1 len=36 ends=0:0,1:7,2:17,3:26,4:27,5:30,6:36 bytes=0d20206b6565700d09ceb16c70686120090d20206265746120200d0d20090d096c617374",
        "state todos_restored wrap=0 zoom=0 viewws=0 wssize=2 vieweol=0 indent=3 wflags=0 wfloc=0 eolmode=0 format=0 len=42 ends=0:0,1:8,2:19,3:29,4:31,5:35,6:42 bytes=0d0a20206b6565700d0a09ceb16c70686120090d0a20206265746120200d0a0d0a20090d0a096c617374",
    ];
    for state in states {
        assert!(actual.contains(&format!("<{state}>")), "missing view menu state: {state}\n{actual}");
    }
    assert!(
        actual.contains("ends=0:0,1:7,2:17,3:26,4:27,5:30,6:36"),
        "Unix EOL conversion line-end positions missing: {actual}"
    );
    println!("Notepad++ v8.8.8 unbound View and Format menu commands match in both hosts");
}

#[cfg(all(windows, target_pointer_width = "64"))]
fn report_diff(actual: &[u8], official: &[u8]) -> String {
    let actual_lines: Vec<&str> = std::str::from_utf8(actual)
        .unwrap_or("")
        .split('\n')
        .collect();
    let official_lines: Vec<&str> = std::str::from_utf8(official)
        .unwrap_or("")
        .split('\n')
        .collect();
    let first_byte = actual
        .iter()
        .zip(official.iter())
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| actual.len().min(official.len()));
    let line = actual_lines
        .iter()
        .zip(official_lines.iter())
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| actual_lines.len().min(official_lines.len()));
    let mut detail = format!(
        "first byte diff {first_byte}, actual_len={}, official_len={}, line={line}\n",
        actual.len(),
        official.len()
    );
    let start = line.saturating_sub(2);
    let end = (line + 8).min(actual_lines.len().max(official_lines.len()));
    for index in start..end {
        detail.push_str(&format!(
            "B[{index}]: {}\nO[{index}]: {}\n",
            actual_lines.get(index).copied().unwrap_or("<missing>"),
            official_lines.get(index).copied().unwrap_or("<missing>")
        ));
    }
    detail
}

#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built command probe DLL and Notepad++ output"]
fn notepadpp_plugin_commands_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        notepadpp_plugin::{run_command_with_documents, run_command_with_documents_mode},
    };

    let oracle =
        std::path::PathBuf::from(std::env::var_os("RNP_PLUGIN_COMMANDS_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_PLUGIN_COMMANDS_DLL").unwrap());
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";

    let unbound_official = std::fs::read(oracle.join("commands-unbound.bin")).unwrap();
    let marker = b"\n<hash ";
    let split = unbound_official
        .windows(marker.len())
        .position(|window| window == marker)
        .expect("unbound command marker");
    let expected_fixture = String::from_utf8(unbound_official[..split].to_vec()).unwrap();
    assert_eq!(expected_fixture, fixture);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = expected_fixture.clone().into();
    let mut documents = [expected_fixture.clone(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity unbound commands",
            &mut documents,
            0,
            0..0,
            [None, None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    let actual_unbound = editor.active_document().text.clone();
    assert_eq!(
        actual_unbound.as_bytes(),
        unbound_official.as_slice(),
        "unbound command report differs\nbranch: {}",
        &actual_unbound[actual_unbound.find("<hash").unwrap_or(0)..]
    );
    assert!(
        actual_unbound.contains("<hash md5 result=1 clipboard="),
        "missing md5 hash row: {actual_unbound}"
    );
    assert!(
        actual_unbound.contains("<encoding initial=4 len=472>"),
        "missing encoding mode row: {actual_unbound}"
    );
    assert!(
        actual_unbound.contains("<window mru_limit result=1 bufferSame=1 len=472>"),
        "missing window menu row: {actual_unbound}"
    );

    let options_official = std::fs::read(oracle.join("commands-options.bin")).unwrap();
    let marker = b"\n<options defaults ";
    assert!(
        options_official.starts_with(b"  \tfoo\r\n\tbar\n"),
        "options report does not start with the reset buffer"
    );
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    let mut documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity scintilla options",
            &mut documents,
            0,
            0..0,
            [None, None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    let options_actual = editor.active_document().text.clone();
    assert_eq!(
        options_actual.as_bytes(),
        options_official.as_slice(),
        "scintilla option report differs\nbranch: {}",
        &options_actual[options_actual.find("<options").unwrap_or(0)..]
    );
    for expected in [
        "options defaults anchor=0 caret=0 start=0 end=0 tabwidth=4 usetabs=1 indent=0 tabindents=1",
        "options anchor1_caret3 anchor=1 caret=3 start=1 end=3",
        "options start6",
        "options anchor2",
        "options end5",
        "options caret3_moved",
        "options start1",
        "options end4",
        "options setters",
        "options invalid",
        "options restored",
    ] {
        assert!(
            options_actual.contains(expected),
            "missing scintilla option row: {expected}\n{options_actual}"
        );
    }
    let model_official = std::fs::read(oracle.join("commands-model.bin")).unwrap();
    let mut model_editor = EditorState::new();
    model_editor.active_document_mut().text = fixture.into();
    let mut model_documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity scintilla model",
            &mut model_documents,
            0,
            0..0,
            [None, None],
            Some(0),
        )
    }
    .unwrap();
    model_editor.active_document_mut().text = model_documents[0].clone();
    let model_actual = model_editor.active_document().text.clone();
    for expected in [
        "<style style32",
        "<style set40",
        "<style style300",
        "<styled ",
        "<markers def=",
        "<markeradd ",
        "<markerlines ",
        "<markermerge ",
        "<markerdel ",
        "<indics ",
        "<indicinsert ",
        "<indicdelete ",
        "<linestate ",
        "<fold ",
        "<foldedit ",
        "<sel two",
        "<sel serialized",
        "<sel setsel",
        "<sel swap",
        "<target ",
        "<search ",
        "<replace ",
        "<replaceminimal ",
        "<targetdefault=",
    ] {
        assert!(
            model_actual.contains(expected),
            "missing scintilla model row: {expected}\n{model_actual}"
        );
    }

    let encoding_official = std::fs::read(oracle.join("commands-encoding.bin")).unwrap();
    let encoding_dir = std::env::temp_dir().join(format!(
        "rnp-commands-encoding-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&encoding_dir).unwrap();
    let encoding_path = encoding_dir.join("mixed-eol.txt");
    std::fs::write(&encoding_path, b"").unwrap();
    let encoding_path_text = encoding_path.to_str().unwrap().to_string();
    let mut encoding_editor = EditorState::new();
    encoding_editor.active_document_mut().text = fixture.into();
    let mut encoding_documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity encoding reload",
            &mut encoding_documents,
            0,
            0..0,
            [Some(&encoding_path_text), None],
            Some(0),
        )
    }
    .unwrap();
    encoding_editor.active_document_mut().text = encoding_documents[0].clone();
    let encoding_actual = encoding_editor.active_document().text.clone();
    let multitab_official = std::fs::read(oracle.join("commands-multitab.bin")).unwrap();
    let mut multitab_documents = [encoding_actual.clone(), String::new()];
    unsafe {
        run_command_with_documents_mode(
            &dll,
            "Report parity multi-tab",
            &mut multitab_documents,
            0,
            0..0,
            [Some(&encoding_path_text), None],
            Some(0),
            1,
            0,
        )
    }
    .unwrap();
    let multitab_actual = multitab_documents[0].clone();
    let _ = std::fs::remove_file(&encoding_path);
    for peer in ["mtab-2.py", "mtab-10.json", "mtab-1.txt", "mtab-3.c"] {
        let _ = std::fs::remove_file(encoding_dir.join(peer));
    }
    let _ = std::fs::remove_dir(&encoding_dir);
    let mut failures = Vec::new();
    if model_actual.as_bytes() != model_official.as_slice() {
        failures.push(format!(
            "scintilla model report differs\n{}",
            report_diff(model_actual.as_bytes(), model_official.as_slice())
        ));
    }
    if encoding_actual.as_bytes() != encoding_official.as_slice() {
        failures.push(format!(
            "encoding reload report differs\n{}",
            report_diff(encoding_actual.as_bytes(), encoding_official.as_slice())
        ));
    }
    if multitab_actual.as_bytes() != multitab_official.as_slice() {
        failures.push(format!(
            "multi-tab and window command report differs\n{}",
            report_diff(multitab_actual.as_bytes(), multitab_official.as_slice())
        ));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    for expected in [
        "<reload reset result=1>",
        "<doc utf8bom mode=1",
        "<doc utf16le_bom mode=3",
        "<doc utf16be_bom mode=2",
        "<doc utf16le_nobom mode=7",
        "<doc win1252_encode mode=4",
        "<save saved1252 result=1",
        "<doc legacy_carry_reload mode=4",
        "<doc legacy_reset_utf8 mode=4",
        "<doc conv2_utf8 mode=1",
        "<save savedUtf8 result=1",
        "<save savedUtf8Again result=0",
        "<doc conv2_ansi mode=0",
        "<save savedAnsi result=1",
        "<save savedAnsiAgain result=0",
        "<doc conv2_utf8_back mode=1",
        "<doc utf16le_mode mode=3",
        "<save savedUtf16le result=1",
        "<save savedUtf16leAgain result=0",
        "<doc savedUtf16leNobom mode=7",
        "<doc unix_eol mode=1",
        "<doc utf16be_mode mode=2",
        "<doc dos_eol mode=4",
        "<doc unix_eol2 mode=4",
        "<doc mac_eol mode=4",
        "<doc ansi_mode_clean mode=0",
        "<doc as_utf8_clean mode=4",
        "<doc utf8_mode_dirty mode=1",
        "<save savedModeSwitch result=1",
        "<save savedModeSwitchAgain result=0",
        "<doc enc45020_state mode=4",
        "<save enc45020 result=1",
        "<doc enc45038_state mode=4",
        "<doc enc45068_state mode=4",
    ] {
        assert!(
            encoding_actual.contains(expected),
            "missing encoding reload row: {expected}\n{encoding_actual}"
        );
    }
    for expected in [
        "<mtab duplicate result=1 count=5 index=1 active=mtab-2.py",
        "<mtab activate invalidIndex result=1 index=2 active=mtab-10.json",
        "<mtab activate invalidView result=1 index=1 active=mtab-2.py",
        "<mtab menu tab9 result=1 index=4 active=mtab-3.c",
        "<mtab menu tabNext result=1 index=0 active=main",
        "<mtab menu tabPrev result=1 index=4 active=mtab-3.c",
        "<mtab menu moveForward result=1 index=1 active=main",
        "<mtab menu moveBackward result=1 index=0 active=main",
        "<mtab menu mru3 result=1 index=3 active=mtab-1.txt",
        "<windowcopy copyName result=1 clipboard=seed>",
        "<windowcopy copyPath result=1 clipboard=seed>",
        "<windowsort fnAsc restore=1 result=1 index=0 active=main",
        "<windowsort fnDsc restore=1 result=1",
        "<windowsort fpAsc restore=1 result=1",
        "<windowsort fpDsc restore=1 result=1",
        "<windowsort ftAsc restore=1 result=1",
        "<windowsort ftDsc restore=1 result=1",
        "<windowsort fsAsc restore=1 result=1",
        "<windowsort fsDsc restore=1 result=1",
        "<windowsort fdAsc restore=1 result=1",
        "<windowsort fdDsc restore=1 result=1",
        "<setting trayIcon result=1",
        "<setting rememberSession result=1",
        "<openfiles all5 result=5 names=main,mtab-2.py,mtab-1.txt,mtab-10.json,mtab-3.c>",
        "<openfiles all0 result=0 names=>",
        "<openfiles all3 result=3 names=main,mtab-2.py,mtab-1.txt>",
        "<openfiles primary8 result=5 names=main,mtab-2.py,mtab-1.txt,mtab-10.json,mtab-3.c>",
        "<openfiles null result=0 names=>",
        "<lexer getMode=0 setMode=0 allocateSupported=1>",
        "<bufferinfo index=0 posMain=0 posSub=0>",
        "<bufferinfo index=1 posMain=1 posSub=1>",
        "<bufferinfo index=2 posMain=2 posSub=2>",
        "<bufferinfo index=3 posMain=3 posSub=3>",
        "<bufferinfo index=4 posMain=4 posSub=4>",
        "<bufferinfo invalid badPos=0 badView=0 unknownPosMain=-1 unknownPosSub=-1 unknownLang=-1 unknownPath=-1 sentinel=sentinel>",
        "<scnmodified initial=16483 addFirst=1 afterFirst=18531 addAgain=1 afterAgain=18531>",
        "<mischi host destroyScintilla=1 addIcon=1 addIconDark=1 makeDirty=1 saveAsNull=0 saveMissing=0 lexerNull=1 setUntitled=0 themeFunc=1 darkNull=0 darkCap=1,6,4,8,16,31 darkNoCap8=0 scratch=1 scratchBefore=0 scratchLen=7 scratchText=scratch>",
        "<savepath copyResult=1 copyDelta=3 copyPrefix=efbbbf pathSame=1 saveResult=1 savedDelta=3 savedPrefix=efbbbf modifyAfterSave=0>",
        "<dialogs preference result=1 lenSame=1 modifySame=1>",
        "<dialogs shortcutMapper result=1 lenSame=1 modifySame=1>",
        "<dialogs shortcutMacro result=1 lenSame=1 modifySame=1>",
        "<dialogs shortcutRun result=1 lenSame=1 modifySame=1>",
        "<dialogs execute result=1 lenSame=1 modifySame=1>",
        "<findinfiles result=1 nullResult=1 lenSame=1 modifySame=1>",
        "<dialogs importPlugin result=1 lenSame=1 modifySame=1>",
        "<dialogs importThemes result=1 lenSame=1 modifySame=1>",
        "<dialogs pluginsAdmin result=1 lenSame=1 modifySame=1>",
        "<untitled before=5 newResult=1 afterNew=6 indexNew=5 emptyRename=0 nullRename=0 rename=1 name=renamed-untitled.txt closeResult=1 afterClose=5>",
        "<mtab restored result=1 index=0 active=main",
        "<encodesci beforeMode=1 encode=5 afterEncodeMode=5 encodeLenSame=1 decode=5 afterDecodeMode=5 decodeLenSame=1 invalidEncode=-1 invalidDecode=-1>",
        "<encodesci16 newResult=1 encode=3 encoded=680d0a:3 restore=1>",
        "<encodesci16be newResult=1 encode=2 encoded=680d0a:3 restore=1>",
        "<encodesci8 newResult=1 encode=4 encoded=c3a9:2 restore=1>",
        "<tabmenu result=1 index=2 active=mtab-1.txt restore=1>",
    ] {
        assert!(
            multitab_actual.contains(expected),
            "missing multi-tab row: {expected}\n{multitab_actual}"
        );
    }
    println!("Notepad++ v8.8.8 unbound tool/window/encoding commands and Scintilla option messages match in both hosts");
}
#[cfg(all(windows, target_pointer_width = "64"))]
#[test]
#[ignore = "requires the Windows CI-built state probe DLL and Notepad++ output"]
fn notepadpp_plugin_state_parity() {
    use rnotepad_plus_plus::{
        editor::EditorState,
        notepadpp_plugin::run_command_with_documents,
    };

    let oracle = std::path::PathBuf::from(std::env::var_os("RNP_PLUGIN_STATE_ORACLE").unwrap());
    let dll = std::path::PathBuf::from(std::env::var_os("RNP_PLUGIN_STATE_DLL").unwrap());
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let official = std::fs::read(oracle.join("plugin-state-edited.bin")).unwrap();

    // The Scintilla state command resets the document with SCI_SETTEXT, so it
    // is compared separately from the language report that follows it.
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();
    let mut documents = [fixture.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity scintilla state",
            &mut documents,
            0,
            fixture.len()..fixture.len(),
            [None, None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    let state_official = std::fs::read(oracle.join("plugin-state-scintilla.bin")).unwrap();
    let actual_state = editor.active_document().text.clone();
    if actual_state.as_bytes() != state_official.as_slice() {
        let start = actual_state.find("<settext").unwrap_or(0);
        let expected_start = state_official
            .windows(8)
            .position(|w| w == b"<settext")
            .unwrap_or(0);
        panic!(
            "scintilla state report differs\nbranch: {}\nofficial: {}",
            &actual_state[start..],
            String::from_utf8_lossy(&state_official[expected_start..])
        );
    }

    // The preceding state command left the document as the reset
    // "alpha\r\nbeta\r\n" buffer before appending its report.
    let state_base = "alpha\r\nbeta\r\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = state_base.into();
    let mut documents = [state_base.to_string(), String::new()];
    unsafe {
        run_command_with_documents(
            &dll,
            "Report parity language menus",
            &mut documents,
            0,
            0..0,
            [None, None],
            Some(0),
        )
    }
    .unwrap();
    editor.active_document_mut().text = documents[0].clone();
    assert_eq!(editor.active_document().text.as_bytes(), official.as_slice());
    let actual = editor.active_document().text.clone();
    for expected in [
        "<langstate initial lang=0 bufferLang=0 tabwidth=4 usetabs=1 indent=3 len=13 modify=0>",
        "<menucmd result=1>",
        "<langstate cpp lang=3 bufferLang=3 tabwidth=4 usetabs=1 indent=2 len=13 modify=0>",
        "<langstate python lang=22 bufferLang=22 tabwidth=4 usetabs=0 indent=2 len=13 modify=0>",
        "<langstate yaml lang=49 bufferLang=49 tabwidth=4 usetabs=0 indent=3 len=13 modify=0>",
        "<langstate rust lang=81 bufferLang=81 tabwidth=4 usetabs=1 indent=3 len=13 modify=0>",
        "<langstate text lang=0 bufferLang=0 tabwidth=4 usetabs=1 indent=3 len=13 modify=0>",
    ] {
        assert!(
            actual.contains(expected),
            "missing language menu state: {expected}\n{actual}"
        );
    }
    // Sanity-check the Sci_GETTEXT / curline / undo / savepoint assertions
    // captured in the state report.
    for expected in [
        "<settext result=1>",
        "state after_reset len=13 textlen=13 modify=0 canundo=0 canredo=0 sel=0..0 empty=1 caret=0 readonly=0",
        "state after_replace len=13 textlen=13 modify=1 canundo=1 canredo=0 sel=5..5 empty=1 caret=5",
        "state after_undo len=13 textlen=13 modify=0 canundo=0 canredo=1",
        "state after_redo len=13 textlen=13 modify=1 canundo=1 canredo=0",
        "state after_savepoint len=13 textlen=13 modify=0 canundo=1 canredo=0",
        "state after_emptyundo len=5 textlen=5 modify=0 canundo=0 canredo=0",
        "readonly settext=1",
        "state readonly_blocked len=5 textlen=5 modify=0 canundo=0 canredo=0 sel=0..0 empty=1 caret=0 readonly=1",
        "state caret_beta len=13 textlen=13 modify=0 canundo=0 canredo=0 sel=7..7 empty=1 caret=7 readonly=0 curline=0:626574610d0a",
        "<tabwidth changed=8 usetabs=1>",
        "<tabwidth restored=4>",
    ] {
        assert!(
            actual_state.contains(expected),
            "missing scintilla state row: {expected}\n{actual_state}"
        );
    }
    println!("Notepad++ v8.8.8 plugin state messages and unbound Language menus match in both hosts");
}
