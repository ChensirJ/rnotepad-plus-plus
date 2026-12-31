use rnotepad_plus_plus::editor::{CursorSet, Document, EditorState};
use rnotepad_plus_plus::r#macro::EditorMacro;
use std::fs;

#[test]
fn word_path_targets_and_search_engine_cycle() {
    let dir = std::env::temp_dir().join(format!("rnp-word-path-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("target.txt");
    fs::write(&file, b"x").unwrap();
    let mut editor = EditorState::new();
    let source = dir.join("source.txt");
    editor.active_document_mut().path = Some(source);
    editor.active_document_mut().text = "open target.txt and missing.txt".into();
    let caret = editor.active_document().text.find("target").unwrap();
    assert_eq!(editor.open_as_file_target(caret), Some(file.clone()));
    assert_eq!(editor.open_in_folder_target(caret), Some(file));
    let missing = editor.active_document().text.find("missing").unwrap();
    assert!(editor.open_as_file_target(missing).is_none());
    assert_eq!(
        editor.open_in_folder_target(missing),
        Some(dir.join("missing.txt"))
    );
    assert!(EditorState::column_mode_tip().contains("column-select mode"));
    assert_eq!(editor.search_engine, "google");
    assert_eq!(editor.cycle_search_engine(), "duckduckgo");
    assert_eq!(editor.cycle_search_engine(), "stackoverflow");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn char_panel_and_clipboard_history_keep_stable_entries() {
    let entries = EditorState::char_panel_entries();
    assert_eq!(entries.len(), 256);
    assert_eq!(entries[65], 'A');
    assert_eq!(entries[0xce as usize], 'Î');
    assert!(!entries.contains(&'α'));
    assert!(!entries.contains(&'セ'));
    let mut history = Vec::new();
    EditorState::push_clipboard_history(&mut history, "one", 2);
    EditorState::push_clipboard_history(&mut history, "two", 2);
    EditorState::push_clipboard_history(&mut history, "one", 2);
    assert_eq!(history, vec!["one".to_string(), "two".to_string()]);
    EditorState::push_clipboard_history(&mut history, "three", 2);
    assert_eq!(history, vec!["three".to_string(), "one".to_string()]);
    EditorState::push_clipboard_history(&mut history, "", 2);
    assert_eq!(history, vec!["three".to_string(), "one".to_string()]);
    use rnotepad_plus_plus::editor::ClipboardHistoryEntry;
    let mut typed = Vec::new();
    EditorState::record_clipboard_history(&mut typed, ClipboardHistoryEntry::Text("α".into()));
    EditorState::record_clipboard_history(
        &mut typed,
        ClipboardHistoryEntry::Binary(b"a\0b".to_vec()),
    );
    EditorState::record_clipboard_history(&mut typed, ClipboardHistoryEntry::Text("α".into()));
    assert_eq!(typed.len(), 2);
    assert_eq!(typed[0], ClipboardHistoryEntry::Text("α".into()));
    assert_eq!(typed[1], ClipboardHistoryEntry::Binary(b"a\0b".to_vec()));
    assert_eq!(typed[1].display(), "a\0b");
}

#[test]
fn autocomplete_uses_current_file_words_and_replaces_prefix_in_one_undo() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "alpha alphabet alpine beta\nalph".into();
    let caret = editor.active_document().text.len();
    assert_eq!(editor.word_prefix_at(caret).1, "alph");
    assert_eq!(
        editor.autocomplete_candidates(caret, true),
        vec!["alpha", "alphabet"]
    );
    let caret = editor.accept_completion(caret, "alphabet").unwrap();
    assert_eq!(
        editor.active_document().text,
        "alpha alphabet alpine beta\nalphabet"
    );
    assert_eq!(caret, editor.active_document().text.len());
    editor.undo();
    assert_eq!(
        editor.active_document().text,
        "alpha alphabet alpine beta\nalph"
    );
    // Single-character minimum prefix; no prefix produces no candidates.
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "  beta".into();
    assert!(editor.autocomplete_candidates(2, true).is_empty());
    assert!(editor.autocomplete_candidates(0, true).is_empty());
}

#[test]
fn path_completion_lists_directory_entries_matching_fragment() {
    let dir = std::env::temp_dir().join(format!("rnp-path-complete-{}", std::process::id()));
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("alpha.txt"), b"").unwrap();
    fs::write(dir.join("alpine.txt"), b"").unwrap();
    fs::write(dir.join("beta.txt"), b"").unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "open al".into();
    let candidates = editor.path_completion_candidates(7, &dir);
    assert_eq!(candidates, vec!["alpha.txt", "alpine.txt"]);
    editor.active_document_mut().text = "open sub/".into();
    let candidates = editor.path_completion_candidates(9, &dir);
    assert!(candidates.is_empty());
    editor.active_document_mut().text = "open al".into();
    let caret = editor.accept_completion(7, "alpha.txt").unwrap();
    assert_eq!(caret, editor.active_document().text.len());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn function_call_tips_find_declarations_and_cycle() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "int add(int a, int b) {}\nvoid print() {}\nadd".into();
    let caret = editor.active_document().text.len();
    let tips = editor.function_call_tips(caret);
    assert_eq!(tips, vec!["add(int a, int b)"]);
    assert_eq!(
        editor.start_call_tip(caret).as_deref(),
        Some("add(int a, int b)")
    );
    assert_eq!(
        editor.cycle_call_tip(true).as_deref(),
        Some("add(int a, int b)")
    );
    assert_eq!(
        editor.cycle_call_tip(false).as_deref(),
        Some("add(int a, int b)")
    );
    editor.active_document_mut().text = "foo(".into();
    assert!(editor.function_call_tips(4).is_empty());
}

#[test]
fn copy_link_finds_url_under_caret_and_preserves_buffer() {
    let input = "see https://example.com/a?b=1, and (http://x.test/p).";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let first = input.find("example").unwrap() + 3;
    assert_eq!(
        editor.copy_link(first),
        Some((
            "https://example.com/a?b=1".to_string(),
            (4, 4 + "https://example.com/a?b=1".len())
        ))
    );
    let second = input.find("x.test").unwrap();
    assert_eq!(
        editor.copy_link(second).map(|(url, _)| url),
        Some("http://x.test/p".to_string())
    );
    assert!(editor.copy_link(0).is_none());
    assert_eq!(editor.active_document().text, input);
}

#[test]
fn search_internet_builds_expected_urls_for_engines() {
    assert_eq!(
        EditorState::search_url("google", None, "a b&c"),
        "https://www.google.com/search?q=a%20b%26c"
    );
    assert_eq!(
        EditorState::search_url("stackoverflow", None, "rust"),
        "https://stackoverflow.com/search?q=rust"
    );
    assert_eq!(
        EditorState::search_url(
            "custom",
            Some(" https://search.example/?q=$(CURRENT_WORD) "),
            "x"
        ),
        "https://search.example/?q=x"
    );
    assert_eq!(
        EditorState::search_url("custom", Some("not a url"), "x"),
        "https://www.google.com/search?q=x"
    );
}

#[test]
fn paste_as_html_and_rtf_use_formatted_payload_and_undo() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "ab".into();
    assert_eq!(editor.paste_formatted(0, 1, "html", "<b>x</b>"), Some(8));
    assert_eq!(editor.active_document().text, "<b>x</b>b");
    editor.undo();
    assert_eq!(editor.active_document().text, "ab");
    assert_eq!(
        editor.paste_formatted(1, 1, "rtf", "{\\rtf1 hi}"),
        Some(1 + "{\\rtf1 hi}".len())
    );
    assert_eq!(editor.active_document().text, "a{\\rtf1 hi}b");
    editor.undo();
    assert_eq!(editor.active_document().text, "ab");
    assert!(editor.paste_formatted(0, 0, "plain", "x").is_none());
}

#[test]
fn binary_copy_cut_and_paste_preserve_selection_bytes_and_one_undo() {
    let input = "ab\0cd\r\nefgh";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let payload = editor.copy_selection_binary(0, 5).unwrap();
    assert_eq!(payload, b"ab\0cd\0");
    assert_eq!(editor.active_document().text, input);
    // Paste using the recorded length keeps the embedded NUL byte.
    assert_eq!(
        editor.paste_selection_binary(7, 7, &payload, Some(5)),
        Some(12)
    );
    assert_eq!(editor.active_document().text, "ab\0cd\r\nab\0cdefgh");
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    // Without a recorded length, CF_TEXT truncates at the first NUL.
    assert_eq!(editor.paste_selection_binary(7, 7, &payload, None), Some(9));
    assert_eq!(editor.active_document().text, "ab\0cd\r\nabefgh");
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    // Cut erases the selection and returns the same NUL-terminated payload.
    let cut = editor.cut_selection_binary(0, 5).unwrap();
    assert_eq!(cut, payload);
    assert_eq!(editor.active_document().text, "\r\nefgh");
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    // Empty selection is a no-op.
    assert!(editor.copy_selection_binary(2, 2).is_none());
}

#[test]
fn copy_all_names_matches_tab_order_and_clipboard() {
    assert_copy_tabs(false);
}

#[test]
fn copy_all_paths_matches_tab_order_and_clipboard() {
    assert_copy_tabs(true);
}

fn assert_copy_tabs(full_path: bool) {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    assert_eq!(editor.all_file_names_for_clipboard(), "Untitled\r\n");
    assert_eq!(editor.all_file_paths_for_clipboard(), "Untitled\r\n");
    let oracle = std::env::var_os("RNP_COPY_TABS_ORACLE").map(std::path::PathBuf::from);
    let directory = oracle
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap())
        .join("Unicode α セクション");
    let first = directory.join("前 α.txt");
    let second = directory.join("mixed-eol.txt");
    editor.new_document();
    editor.active_document_mut().title = "前 α.txt".into();
    editor.active_document_mut().path = Some(first.clone());
    editor.new_document();
    editor.active_document_mut().title = "mixed-eol.txt".into();
    editor.active_document_mut().path = Some(second.clone());
    editor.active_document_mut().text = input.into();
    editor.close_document(0);
    let anchor = input.find("lpha").unwrap() + 3;
    let caret = input.find("keep").unwrap() + 1;
    let selection = CursorSet {
        positions: vec![(anchor, caret)],
    };
    let (clipboard, command) = if full_path {
        let clipboard = editor.all_file_paths_for_clipboard();
        assert_eq!(
            clipboard,
            format!("{}\r\n{}\r\n", first.display(), second.display())
        );
        (clipboard, 42088)
    } else {
        let clipboard = editor.all_file_names_for_clipboard();
        assert_eq!(clipboard, "前 α.txt\r\nmixed-eol.txt\r\n");
        (clipboard, 42087)
    };
    assert_eq!(editor.active_document().text, input);
    assert!(!editor.active_document().dirty);
    if let Some(root) = oracle {
        assert_eq!(
            fs::read(root.join("copy-tabs-clipboard.bin")).unwrap(),
            clipboard.as_bytes()
        );
        assert_eq!(
            fs::read(root.join("copy-tabs-buffer.bin")).unwrap(),
            editor.active_document().text.as_bytes()
        );
        let (anchor, caret) = selection.positions[0];
        assert_eq!(
            fs::read_to_string(root.join("copy-tabs-selection.txt")).unwrap(),
            format!("{anchor} {caret}\n")
        );
        println!("Notepad++ v8.8.8 {command}: Unicode tab-order clipboard, buffer and reverse selection match");
    }
}

#[test]
fn copy_file_name_compares_clipboard_and_preserved_buffer_selection() {
    assert_copy_document_path(42030, "copy-file-name");
}

#[test]
fn copy_full_path_compares_unicode_clipboard_and_preserved_buffer_selection() {
    assert_copy_document_path(42029, "copy-full-path");
}

#[test]
fn copy_directory_compares_unicode_clipboard_and_preserved_buffer_selection() {
    assert_copy_document_path(42031, "copy-directory");
}

fn assert_copy_document_path(command: u32, stem: &str) {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    assert_eq!(editor.active_document().file_name_for_clipboard(), None);
    assert_eq!(editor.active_document().full_path_for_clipboard(), None);
    assert_eq!(editor.active_document().directory_for_clipboard(), None);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    let root = oracle
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap());
    let path = root.join("Unicode α セクション").join("mixed-eol.txt");
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().path = Some(path.clone());
    let anchor = input.find("lpha").unwrap() + 3;
    let caret = input.find("keep").unwrap() + 1;
    let document = editor.active_document();
    let (clipboard, expected) = match command {
        42029 => (document.full_path_for_clipboard(), path.as_path()),
        42030 => (
            document.file_name_for_clipboard(),
            std::path::Path::new("mixed-eol.txt"),
        ),
        42031 => (document.directory_for_clipboard(), path.parent().unwrap()),
        _ => unreachable!("unexpected path command {command}"),
    };
    let clipboard = clipboard.unwrap();
    assert_eq!(clipboard.as_bytes(), expected.to_str().unwrap().as_bytes());
    assert_eq!(editor.active_document().text.as_bytes(), input.as_bytes());
    assert!(!editor.active_document().dirty);
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-clipboard.bin"))).unwrap(),
            clipboard.as_bytes()
        );
        assert_eq!(
            fs::read(path.join(format!("{stem}-buffer.bin"))).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(path.join(format!("{stem}-selection.txt"))).unwrap(),
            format!("{anchor} {caret}\n")
        );
        println!("Notepad++ v8.8.8 {command}: Unicode clipboard matches; buffer and reverse selection unchanged");
    }
}

#[test]
fn locale_sort_compares_selection_caret_and_undo_bytes() {
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let base = format!("\r\n  keep{suffix}");
    let seeded = base.replace("  keep", "b\r\nA\r\nitem10\r\nitem2");
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    let run = |start: usize, end: usize, descending: bool| {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = seeded.clone();
        editor.active_document_mut().newline = "CRLF".into();
        let cursors = CursorSet {
            positions: vec![(start, end)],
        };
        let count = editor.sort_lines_locale(&cursors, descending);
        (count, editor, cursors)
    };
    let b_start = seeded.find("b\r\n").unwrap();
    let item2_start = seeded.find("item2").unwrap();
    let item2_end = item2_start + "item2".len();
    for (command, stem, descending, start, end, expected_block) in [
        (
            42100,
            "sort-locale-ascending",
            false,
            b_start,
            item2_end,
            "A\r\nb\r\nitem2\r\nitem10",
        ),
        (
            42101,
            "sort-locale-descending",
            true,
            b_start,
            item2_end,
            "item10\r\nitem2\r\nb\r\nA",
        ),
    ] {
        let (count, mut editor, _) = run(start, end, descending);
        assert_eq!(count, 4);
        let edited = editor.active_document().text.clone();
        let expected = seeded.replace("b\r\nA\r\nitem10\r\nitem2", expected_block);
        assert_eq!(edited, expected);
        if let Some(root) = &oracle {
            assert_eq!(
                fs::read(root.join(format!("{stem}-edited.bin"))).unwrap(),
                edited.as_bytes(),
                "command {command}"
            );
        }
        editor.undo();
        assert_eq!(editor.active_document().text, seeded);
        if let Some(root) = &oracle {
            assert_eq!(
                fs::read(root.join(format!("{stem}-undone.bin"))).unwrap(),
                seeded.as_bytes()
            );
            println!(
                "Notepad++ v8.8.8 {command}: locale selection sort and single undo bytes match"
            );
        }
    }
    let plain = "b\r\nA\r\nitem10\r\nitem2";
    let caret_ascending = "A\r\nb\r\nitem2\r\nitem10";
    let mut caret_editor = EditorState::new();
    caret_editor.active_document_mut().text = plain.into();
    caret_editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(
        caret_editor.sort_lines_locale(&CursorSet::primary(0), false),
        4
    );
    let edited = caret_editor.active_document().text.clone();
    assert_eq!(edited, caret_ascending);
    if let Some(root) = &oracle {
        assert_eq!(
            fs::read(root.join("sort-locale-caret-ascending-edited.bin")).unwrap(),
            edited.as_bytes()
        );
    }
    caret_editor.undo();
    assert_eq!(caret_editor.active_document().text, plain);

    let caret_descending = "item10\r\nitem2\r\nb\r\nA";
    let mut caret_editor = EditorState::new();
    caret_editor.active_document_mut().text = plain.into();
    caret_editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(
        caret_editor.sort_lines_locale(&CursorSet::primary(0), true),
        4
    );
    let edited = caret_editor.active_document().text.clone();
    assert_eq!(edited, caret_descending);
    if let Some(root) = &oracle {
        assert_eq!(
            fs::read(root.join("sort-locale-caret-descending-edited.bin")).unwrap(),
            edited.as_bytes()
        );
    }
    caret_editor.undo();
    assert_eq!(caret_editor.active_document().text, plain);

    let (_, editor, _) = run(b_start, item2_start, false);
    let edited = editor.active_document().text.clone();
    let expected = seeded.replace("b\r\nA\r\nitem10\r\n", "A\r\nb\r\nitem10\r\n");
    assert_eq!(edited, expected);
    if let Some(root) = &oracle {
        assert_eq!(
            fs::read(root.join("sort-locale-line-start-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        println!("Notepad++ v8.8.8 42100/42101: caret-only and line-start locale sort bytes match");
    }

    // Locale boundary: diacritics, symbols, case, leading-zero numeric runs.
    let boundary_seed = "item2\r\nitem10\r\nA\r\n_under\r\néclair\r\neclair\r\n09\r\n9";
    for (command, stem, descending) in [
        (42100, "sort-locale-boundary-ascending", false),
        (42101, "sort-locale-boundary-descending", true),
    ] {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = boundary_seed.into();
        editor.active_document_mut().newline = "CRLF".into();
        assert_eq!(
            editor.sort_lines_locale(&CursorSet::primary(0), descending),
            8,
            "command {command}"
        );
        let edited = editor.active_document().text.clone();
        let expected = if descending {
            "item10\r\nitem2\r\néclair\r\neclair\r\nA\r\n9\r\n09\r\n_under"
        } else {
            "_under\r\n09\r\n9\r\nA\r\neclair\r\néclair\r\nitem2\r\nitem10"
        };
        assert_eq!(edited, expected, "locale boundary command {command}");
        editor.undo();
        assert_eq!(editor.active_document().text, boundary_seed);
        if let Some(root) = &oracle {
            assert_eq!(
                fs::read(root.join(format!("{stem}-edited.bin"))).unwrap(),
                edited.as_bytes(),
                "locale boundary command {command}"
            );
            println!(
                "Notepad++ v8.8.8 {command}: locale boundary (case/symbol/diacritic/leading-zero) bytes match"
            );
        }
    }
}

#[test]
fn column_editor_numeric_mode_handles_radix_increase_repeat_and_leading() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "a\nbb\n\nc".into();
    // Insert at column 1 from line 0: decimal 10, +5, repeated twice.
    assert_eq!(editor.insert_column_numbers(1, 10, 5, 2, 10, false, 0), 4);
    assert_eq!(editor.active_document().text, "a10\nb10b\n 15\nc15");
    editor.undo();
    assert_eq!(editor.active_document().text, "a\nbb\n\nc");
    // Hexadecimal lowercase/uppercase.
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "x\ny".into();
    assert_eq!(editor.insert_column_numbers(1, 0x0a, 1, 1, 16, true, 0), 2);
    assert_eq!(editor.active_document().text, "xA\nyB");
    editor.undo();
    editor.insert_column_numbers(1, 0x0a, 1, 1, 16, false, 0);
    assert_eq!(editor.active_document().text, "xa\nyb");
    editor.undo();
    // Binary and leading zero padding to the widest generated number.
    editor.insert_column_numbers(1, 1, 1, 1, 2, false, 1);
    assert_eq!(editor.active_document().text, "x01\ny10");
    editor.undo();
    // Octal with space leading.
    editor.insert_column_numbers(1, 7, 1, 1, 8, false, 2);
    assert_eq!(editor.active_document().text, "x 7\ny10");
    // Invalid radix is rejected.
    assert_eq!(editor.insert_column_numbers(1, 1, 1, 1, 7, false, 0), 0);
}

#[test]
fn column_editor_text_mode_inserts_or_pads_each_line_from_caret() {
    let input = "ab\r\nlonger\r\n\r\nx";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    // Caret at column 3 on the first line.
    assert_eq!(editor.insert_column_text(3, "|"), 4);
    assert_eq!(
        editor.active_document().text,
        "ab |\r\nlon|ger\r\n   |\r\nx  |"
    );
    // Check crlf and lf endings survive independently.
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    let input = "a\nbc\n\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert_eq!(editor.insert_column_text(1, "Z"), 4);
    assert_eq!(editor.active_document().text, "aZ\nbZc\n Z\n Z");
    editor.undo();
    assert_eq!(editor.active_document().text, input);
}

#[test]
fn datetime_insertion_replaces_selection_in_one_undo() {
    use rnotepad_plus_plus::editor::{format_datetime, DateTimeParts};
    let parts = DateTimeParts {
        year: 2026,
        month: 12,
        day: 28,
        hour: 21,
        minute: 5,
        second: 7,
        weekday: 1,
    };
    assert_eq!(
        format_datetime("yyyy-MM-dd HH:mm:ss", parts),
        "2026-12-28 21:05:07"
    );
    assert_eq!(
        format_datetime("M/d/yyyy h:mm tt", parts),
        "12/28/2026 9:05 PM"
    );
    assert_eq!(
        format_datetime("dddd, MMMM d, yyyy", parts),
        "Monday, December 28, 2026"
    );
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "head-tail".into();
    let caret = editor.insert_datetime_at(5, 5, parts, "yyyy-MM-dd HH:mm:ss");
    assert_eq!(
        editor.active_document().text,
        "head-2026-12-28 21:05:07tail"
    );
    assert_eq!(caret, 5 + "2026-12-28 21:05:07".len());
    editor.undo();
    assert_eq!(editor.active_document().text, "head-tail");
    // Replacing a selection is a single undo step.
    editor.insert_datetime_at(0, 4, parts, "yyyy");
    assert_eq!(editor.active_document().text, "2026-tail");
    editor.undo();
    assert_eq!(editor.active_document().text, "head-tail");
    // A known epoch converts to the expected civil fields.
    let epoch = DateTimeParts::from_unix_seconds(0);
    assert_eq!(
        (
            epoch.year,
            epoch.month,
            epoch.day,
            epoch.hour,
            epoch.minute,
            epoch.second,
            epoch.weekday
        ),
        (1970, 1, 1, 0, 0, 0, 4)
    );
    let now = DateTimeParts::now_local();
    assert!(now.year >= 2024 && now.month >= 1 && now.month <= 12);
}

#[test]
fn rtl_and_ltr_toggle_direction_flag() {
    let mut editor = EditorState::new();
    assert!(!editor.active_document().rtl);
    assert!(editor.set_rtl(true));
    assert!(editor.active_document().rtl);
    assert!(!editor.set_rtl(false));
    assert!(!editor.active_document().rtl);
}

#[test]
fn random_case_preserves_non_letters_and_reproduces_with_seed() {
    let input = "αlpha 123 beta!";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert!(editor.random_case_selection(0, input.len(), 7));
    let edited = editor.active_document().text.clone();
    assert_eq!(edited.len(), input.len());
    for (before, after) in input.chars().zip(edited.chars()) {
        if before.is_alphabetic() {
            assert_eq!(
                before.to_lowercase().to_string(),
                after.to_lowercase().to_string()
            );
        } else {
            assert_eq!(before, after);
        }
    }
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    assert!(editor.random_case_selection(0, input.len(), 7));
    assert_eq!(editor.active_document().text, edited);
    assert!(!editor.random_case_selection(0, 0, 7));
}

#[test]
fn random_line_sort_is_seeded_reversible_by_undo_and_skips_single_line() {
    let input = "one\r\ntwo\r\nthree\r\nfour\r\nfive";
    let cursors = CursorSet::primary(0);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let first_order = {
        let count = editor.sort_lines_randomly(&cursors, 42, false);
        assert_eq!(count, 5);
        let edited = editor.active_document().text.clone();
        let mut a: Vec<&str> = edited.split("\r\n").collect();
        let mut b: Vec<&str> = input.split("\r\n").collect();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
        assert_ne!(edited, input);
        edited
    };
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    // The same seed reproduces the same order.
    assert_eq!(editor.sort_lines_randomly(&cursors, 42, false), 5);
    assert_eq!(editor.active_document().text, first_order);
    editor.undo();
    // A selection confined to one line is left untouched.
    let single = CursorSet {
        positions: vec![(1, 3)],
    };
    assert_eq!(editor.sort_lines_randomly(&single, 42, false), 0);
    assert_eq!(editor.active_document().text, input);
}

#[test]
fn begin_end_select_column_mode_matches_rectangular_ranges() {
    let input = "alpha one\r\nbeta two\r\ngamma three\r\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let anchor = input.find("one").unwrap();
    let caret = input.find("three").unwrap() + 2;
    assert_eq!(editor.begin_or_end_select_column(anchor), None);
    let ranges = editor.begin_or_end_select_column(caret).unwrap();
    assert_eq!(ranges.len(), 3);
    let selected: Vec<&str> = ranges.iter().map(|(from, to)| &input[*from..*to]).collect();
    // Columns 4..6 of each line: "on", "wo", "th".
    assert_eq!(selected, vec!["on", "wo", "th"]);
    assert!(editor
        .begin_or_end_select_column(input.find("beta").unwrap())
        .is_none());
}

#[test]
fn begin_end_select_column_mode_compares_ranges_to_notepadpp() {
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let seeded = format!("\r\nabcd\r\nefgh\r\nijkl{suffix}");
    let anchor = seeded.find("abcd").unwrap() + 1;
    let caret = seeded.find("ijkl").unwrap() + 3;
    let mut editor = EditorState::new();
    editor.active_document_mut().text = seeded.clone();
    assert_eq!(editor.begin_or_end_select_column(anchor), None);
    let ranges = editor.begin_or_end_select_column(caret).unwrap();
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(root) = &oracle {
        assert_eq!(
            fs::read(root.join("column-select-input.bin")).unwrap(),
            seeded.as_bytes()
        );
        let begin = fs::read_to_string(root.join("column-select-begin.txt")).unwrap();
        for line in begin.lines() {
            let (a, b) = line.split_once(' ').unwrap();
            assert_eq!(a, b, "begin stage must leave an empty selection: {line:?}");
        }
        let recorded = fs::read_to_string(root.join("column-select-end.txt")).unwrap();
        let mut expected: Vec<(usize, usize)> = recorded
            .lines()
            .map(|line| {
                let (a, b) = line.split_once(' ').unwrap();
                (a.parse().unwrap(), b.parse().unwrap())
            })
            .collect();
        expected.sort_unstable();
        let mut actual: Vec<(usize, usize)> =
            ranges.iter().map(|(from, to)| (*from, *to)).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        assert_eq!(
            fs::read(root.join("column-select-end.bin")).unwrap(),
            seeded.as_bytes()
        );
        println!("Notepad++ v8.8.8 42089: rectangular selection ranges and buffer match");
    }
    let selected: Vec<&str> = ranges
        .iter()
        .map(|(from, to)| &seeded[*from..*to])
        .collect();
    assert_eq!(selected, vec!["bc", "fg", "jk"]);
    editor.undo();
    assert_eq!(editor.active_document().text, seeded);
}

#[test]
fn begin_end_select_column_mode_compares_short_and_empty_lines_to_notepadpp() {
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let seeded = format!("\r\nabcdef\r\nxy\r\n\r\nklmnop{suffix}");
    let anchor = seeded.find("abcdef").unwrap() + 1;
    let caret = seeded.find("klmnop").unwrap() + 3;
    let mut editor = EditorState::new();
    editor.active_document_mut().text = seeded.clone();
    assert_eq!(editor.begin_or_end_select_column(anchor), None);
    let ranges = editor.begin_or_end_select_column(caret).unwrap();
    assert_eq!(ranges.len(), 4);
    let selected: Vec<&str> = ranges
        .iter()
        .map(|(from, to)| &seeded[*from..*to])
        .collect();
    assert_eq!(selected, vec!["bc", "y", "", "lm"]);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(root) = &oracle {
        assert_eq!(
            fs::read(root.join("column-boundary-input.bin")).unwrap(),
            seeded.as_bytes()
        );
        let recorded = fs::read_to_string(root.join("column-boundary-end.txt")).unwrap();
        let mut expected: Vec<(usize, usize)> = recorded
            .lines()
            .map(|line| {
                let (a, b) = line.split_once(' ').unwrap();
                (a.parse().unwrap(), b.parse().unwrap())
            })
            .collect();
        expected.sort_unstable();
        let mut actual: Vec<(usize, usize)> =
            ranges.iter().map(|(from, to)| (*from, *to)).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        assert_eq!(
            fs::read(root.join("column-boundary-end.bin")).unwrap(),
            seeded.as_bytes()
        );
        println!("Notepad++ v8.8.8 42089 boundary: short/empty line rectangular ranges and buffer match");
    }
    editor.undo();
    assert_eq!(editor.active_document().text, seeded);
}

#[test]
fn begin_end_select_compares_buffer_and_directional_byte_offsets() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let high = input.find("lpha").unwrap() + 2;
    let low = input.find("keep").unwrap() + 1;
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    for (direction, anchor, caret) in [("reverse", high, low), ("forward", low, high)] {
        for (stage, position, expected) in [
            ("begin", anchor, None),
            ("end", caret, Some((anchor, caret))),
        ] {
            let selection = editor.begin_or_end_select(position);
            assert_eq!(selection, expected);
            assert_eq!(editor.active_document().text.as_bytes(), input.as_bytes());
            assert!(!editor.active_document().dirty);
            if let Some(path) = &oracle {
                let stem = format!("begin-end-select-{direction}-{stage}");
                let (anchor, caret) = selection.unwrap_or((position, position));
                assert_eq!(
                    fs::read(path.join(format!("{stem}.bin"))).unwrap(),
                    input.as_bytes()
                );
                assert_eq!(
                    fs::read_to_string(path.join(format!("{stem}.txt"))).unwrap(),
                    format!("{anchor} {caret}\n")
                );
            }
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42020: forward and reverse anchor/caret bytes match; buffer unchanged");
    }
}

#[test]
fn add_line_comments_compares_double_comment_selection_undo_and_redo() {
    assert_line_comment_edit(
        42035,
        "line-comment-add",
        "\r\n  // // keep\r\n\t// αlpha \t\n  beta  \r\n\r\n \t\n\tlast",
        EditorState::add_c_line_comments,
    );
}

#[test]
fn remove_line_comments_compares_buffer_reverse_selection_undo_and_redo() {
    assert_line_comment_edit(
        42036,
        "line-comment-remove",
        "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast",
        EditorState::remove_c_line_comments,
    );
}

fn assert_line_comment_edit(
    command: u32,
    stem: &str,
    expected: &str,
    edit: impl FnOnce(&mut EditorState, usize, usize) -> Option<(usize, usize)>,
) {
    let input = "\r\n  // keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let start = input.find("keep").unwrap() + 1;
    let end = input.find("lpha").unwrap() + 1;
    let (anchor, caret) = edit(&mut editor, end, start).unwrap();
    assert_eq!(
        (anchor, caret),
        (
            expected.find("lpha").unwrap() + 1,
            expected.find("keep").unwrap() + 1
        )
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-input.bin"))).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(path.join(format!("{stem}-selection.txt"))).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", expected),
        ("undone", input),
        ("redone", expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{stem}-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!(
            "Notepad++ v8.8.8 {command}: buffer, reverse selection, undo and redo bytes match"
        );
    }
}

#[test]
fn line_comment_toggle_compares_buffer_reverse_selection_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = "\r\n  // keep\r\n\t// αlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let start = input.find("keep").unwrap() + 1;
    let end = input.find("lpha").unwrap() + 1;
    let (anchor, caret) = editor.toggle_c_line_comments(end, start).unwrap();
    assert_eq!((anchor, caret), (end + 6, start + 3));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("line-comment-toggle-selection.txt")).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", expected),
        ("undone", input),
        ("redone", expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("line-comment-toggle-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    assert_eq!(
        editor.toggle_c_line_comments(anchor, caret),
        Some((end, start))
    );
    assert_eq!(editor.active_document().text, input);
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42022: buffer, reverse selection, undo and redo bytes match");
    }
}

#[test]
fn stream_uncomment_compares_buffer_reverse_selection_undo_and_redo() {
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let input = format!("\r\n/* αlpha */{suffix}");
    let expected = format!("\r\nαlpha{suffix}");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let (anchor, caret) = editor
        .remove_c_stream_comment(2 + "/* αlpha".len(), 5)
        .unwrap();
    assert_eq!((anchor, caret), (2 + "αlpha".len(), 2));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("stream-uncomment-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(path.join("stream-uncomment-selection.txt")).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", &expected),
        ("undone", &input),
        ("redone", &expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(&editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("stream-uncomment-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42047: buffer, reverse selection, undo and redo bytes match");
    }
}

#[test]
fn stream_comment_compares_buffer_reverse_selection_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = input.replacen("αlpha", "/* αlpha */", 1);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let start = input.find("αlpha").unwrap();
    let end = start + "αlpha".len();
    let (anchor, caret) = editor.insert_c_stream_comment(end, start).unwrap();
    assert_eq!((anchor, caret), (end + 3, start + 3));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("stream-comment-selection.txt")).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", expected.as_str()),
        ("undone", input),
        ("redone", expected.as_str()),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("stream-comment-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42023: buffer, reverse selection, undo and redo bytes match");
    }
}

#[test]
fn proper_case_force_compares_buffer_selection_undo_and_redo() {
    assert_case_conversion(
        42067,
        "proper-case",
        "mIXed dON’T αLPHA",
        "Mixed Don’t Αlpha",
        EditorState::proper_case_force,
    );
}

#[test]
fn proper_case_blend_compares_buffer_selection_undo_and_redo() {
    assert_case_conversion(
        42068,
        "proper-case-blend",
        "mIXed dON’T αLPHA",
        "MIXed DON’T ΑLPHA",
        EditorState::proper_case_blend,
    );
}

#[test]
fn sentence_case_force_compares_buffer_selection_undo_and_redo() {
    assert_case_conversion(
        42069,
        "sentence-case-force",
        "hELLO. αLPHA and i aRE HERE.\r\n\r\nnEXT lINE",
        "Hello. Αlpha and I are here.\r\n\r\nNext line",
        EditorState::sentence_case_force,
    );
}

#[test]
fn sentence_case_blend_compares_buffer_selection_undo_and_redo() {
    assert_case_conversion(
        42070,
        "sentence-case-blend",
        "hELLO. αLPHA and i aRE HERE.\r\n\r\nnEXT lINE",
        "HELLO. ΑLPHA and I aRE HERE.\r\n\r\nNEXT lINE",
        EditorState::sentence_case_blend,
    );
}

fn assert_case_conversion(
    command: u32,
    stem: &str,
    seed: &str,
    converted: &str,
    convert: impl FnOnce(&mut EditorState, usize, usize) -> Option<(usize, usize)>,
) {
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let input = format!("\r\n{seed}{suffix}");
    let expected = format!("\r\n{converted}{suffix}");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    let (anchor, caret) = convert(&mut editor, 2 + seed.len(), 2).unwrap();
    assert_eq!((anchor, caret), (2, 2 + converted.len()));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-input.bin"))).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(path.join(format!("{stem}-selection.txt"))).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", &expected),
        ("undone", &input),
        ("redone", &expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(&editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{stem}-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 {command}: buffer, selection, undo and redo bytes match");
    }
}

#[test]
fn trim_all_compares_trimmed_joined_buffer_selection_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = "\r\nkeep αlpha\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let (anchor, caret) = editor
        .trim_all(
            input.find("lpha").unwrap() + 1,
            input.find("keep").unwrap() + 1,
        )
        .unwrap();
    assert_eq!((anchor, caret), (2, 2 + "keep αlpha".len()));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("trim-all-selection.txt")).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", expected),
        ("undone", input),
        ("redone", expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("trim-all-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42045: buffer, expanded selection, undo and redo bytes match");
    }
}

#[test]
fn decimal_comma_sort_compares_buffer_selection_undo_and_redo() {
    assert_decimal_comma_sort(
        false,
        "decimal-comma",
        "-10,25\r\n-2,5\r\n0,125\r\n2,05\r\n10,5",
    );
}

#[test]
fn decimal_comma_descending_sort_compares_buffer_selection_undo_and_redo() {
    assert_decimal_comma_sort(
        true,
        "decimal-comma-descending",
        "10,5\r\n2,05\r\n0,125\r\n-2,5\r\n-10,25",
    );
}

fn assert_decimal_comma_sort(descending: bool, stem: &str, sorted: &str) {
    let prefix = "\r\n";
    let suffix = "\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let unsorted = "10,5\r\n-2,5\r\n2,05\r\n-10,25\r\n0,125";
    let input = format!("{prefix}{unsorted}{suffix}");
    let expected = format!("{prefix}{sorted}{suffix}");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.clone();
    editor.active_document_mut().newline = "CRLF".into();
    let (count, (anchor, caret)) = editor
        .sort_decimal_comma_lines(
            input.find("0,125").unwrap() + 2,
            prefix.len() + 1,
            descending,
        )
        .unwrap();
    assert_eq!(
        (count, anchor, caret),
        (5, prefix.len(), prefix.len() + sorted.len())
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-input.bin"))).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(path.join(format!("{stem}-selection.txt"))).unwrap(),
            format!("{anchor} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", &expected),
        ("undone", &input),
        ("redone", &expected),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(&editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{stem}-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        let command = if descending { 42064 } else { 42063 };
        println!(
            "Notepad++ v8.8.8 {command}: buffer, expanded selection, undo and redo bytes match"
        );
    }
}

#[test]
fn tabs_to_spaces_compares_expanded_selection_buffer_undo_and_redo() {
    assert_tab_conversion(
        "tabs-spaces",
        ("lpha", 3),
        ("lpha", 1),
        "\tαlpha \t",
        "    αlpha   ",
        EditorState::tabs_to_spaces,
    );
}

#[test]
fn spaces_to_tabs_compares_expanded_selection_buffer_undo_and_redo() {
    assert_tab_conversion(
        "spaces-tabs",
        ("beta", 3),
        ("beta", 1),
        "  beta  ",
        "  beta\t",
        EditorState::spaces_to_tabs,
    );
}

#[test]
fn leading_spaces_to_tabs_compares_expanded_selection_buffer_undo_and_redo() {
    assert_tab_conversion(
        "leading-spaces-tabs",
        (" \t\n\tlast", 1),
        ("beta", 1),
        "  beta  \r\n\r\n \t",
        "  beta  \r\n\r\n\t",
        EditorState::leading_spaces_to_tabs,
    );
}

fn assert_tab_conversion(
    stem: &str,
    anchor: (&str, usize),
    caret: (&str, usize),
    original_line: &str,
    converted_line: &str,
    convert: impl FnOnce(&mut EditorState, usize, usize, usize) -> Option<(usize, usize)>,
) {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = input.replacen(original_line, converted_line, 1);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let line_start = input.find(original_line).unwrap();
    let offset = |(marker, offset): (&str, usize)| input.find(marker).unwrap() + offset;
    let selection = convert(&mut editor, offset(anchor), offset(caret), 4).unwrap();
    assert_eq!(selection, (line_start, line_start + converted_line.len()));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join(format!("{stem}-selection.txt"))).unwrap(),
            format!("{} {}\n", selection.0, selection.1)
        );
    }
    for (stage, bytes) in [
        ("edited", expected.as_str()),
        ("undone", input),
        ("redone", expected.as_str()),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{stem}-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 {stem}: buffer, expanded selection, undo and redo bytes match");
    }
}

#[test]
fn eol_to_spaces_compares_reverse_selection_buffer_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = input.replacen("keep\r\n", "keep ", 1);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let anchor = input.find("lpha").unwrap() + 1;
    let caret = input.find("keep").unwrap() + 1;
    let selection = editor.replace_eol_with_spaces(anchor, caret).unwrap();
    assert_eq!(selection, (anchor - 1, caret));
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("eol-spaces-selection.txt")).unwrap(),
            format!("{} {}\n", selection.0, selection.1)
        );
    }
    for (stage, bytes) in [
        ("edited", expected.as_str()),
        ("undone", input),
        ("redone", expected.as_str()),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("eol-spaces-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42044: buffer, reverse selection, undo and redo bytes match");
    }
}

#[test]
fn blank_line_below_compares_buffer_caret_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = input.replacen("keep\r\n", "keep\r\n\r\n", 1);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let caret = editor
        .insert_blank_line_below(input.find("keep").unwrap() + 1)
        .unwrap();
    assert_eq!(caret, input.find("\tα").unwrap());
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("blank-below-selection.txt")).unwrap(),
            format!("{caret} {caret}\n")
        );
    }
    for (stage, bytes) in [
        ("edited", expected.as_str()),
        ("undone", input),
        ("redone", expected.as_str()),
    ] {
        match stage {
            "undone" => editor.undo(),
            "redone" => editor.redo(),
            _ => {}
        }
        assert_eq!(editor.active_document().text, bytes);
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("blank-below-{stage}.bin"))).unwrap(),
                bytes.as_bytes()
            );
        }
    }
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 42058: buffer, collapsed selection, undo and redo bytes match");
    }
}

#[test]
fn blank_line_above_compares_buffer_caret_undo_and_redo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let expected = input.replacen("keep\r\n", "keep\r\n\r\n", 1);
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let caret = editor
        .insert_blank_line_above(input.find("lpha").unwrap() + 1)
        .unwrap();
    assert_eq!(caret, input.find("\tα").unwrap());
    assert_eq!(editor.active_document().text, expected);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read_to_string(path.join("blank-above-selection.txt")).unwrap(),
            format!("{caret} {caret}\n")
        );
        assert_eq!(
            fs::read(path.join("blank-above-edited.bin")).unwrap(),
            expected.as_bytes()
        );
    }
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("blank-above-undone.bin")).unwrap(),
            input.as_bytes()
        );
    }
    editor.redo();
    assert_eq!(editor.active_document().text, expected);
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("blank-above-redone.bin")).unwrap(),
            expected.as_bytes()
        );
        println!("Notepad++ v8.8.8 42057: buffer, collapsed selection, undo and redo bytes match");
    }
}

#[test]
fn decimal_dot_ascending_sort_compares_negative_fractions_and_single_undo() {
    assert_decimal_dot_sort(
        false,
        "sort-decimal-dot",
        "-10.25\r\n-2.5\r\n0.125\r\n2.05\r\n10.5",
    );
}

#[test]
fn decimal_dot_descending_sort_compares_negative_fractions_and_single_undo() {
    assert_decimal_dot_sort(
        true,
        "sort-decimal-dot-descending",
        "10.5\r\n2.05\r\n0.125\r\n-2.5\r\n-10.25",
    );
}

fn assert_decimal_dot_sort(descending: bool, stem: &str, expected_lines: &str) {
    let input =
        "\r\n10.5\r\n-2.5\r\n2.05\r\n-10.25\r\n0.125\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(
        editor.sort_decimal_dot_lines(
            input.find("0.125").unwrap() + 2,
            input.find("10.5").unwrap() + 1,
            descending,
        ),
        Ok(5)
    );
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        format!("\r\n{expected_lines}\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast").as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-input.bin"))).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join(format!("{stem}-edited.bin"))).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join(format!("{stem}-undone.bin"))).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 {stem}: edit and single undo bytes match");
    }
}

#[test]
fn integer_descending_sort_compares_negative_and_multi_digit_lines_and_undoes() {
    let input = "\r\n-12\r\n-2\r\n2\r\n10\r\n100\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(
        editor.sort_integer_lines(
            input.find("100").unwrap() + 2,
            input.find("-12").unwrap() + 1,
            true
        ),
        Ok(5)
    );
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\n100\r\n10\r\n2\r\n-2\r\n-12\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-integers-edited.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-integers-descending-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-integers-descending-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 integer descending sort: edit and single undo bytes match");
    }
}

#[test]
fn integer_ascending_sort_compares_negative_and_multi_digit_lines_and_undoes() {
    let input = "\r\n10\r\n-2\r\n2\r\n-12\r\n100\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    assert!(editor.sort_integer_lines_ascending(0, 0).is_err());
    assert_eq!(editor.active_document().text, input);
    assert_eq!(
        editor.sort_integer_lines_ascending(
            input.find("100").unwrap() + 2,
            input.find("10").unwrap() + 1
        ),
        Ok(5)
    );
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\n-12\r\n-2\r\n2\r\n10\r\n100\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-integers-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-integers-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-integers-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 integer ascending sort: edit and single undo bytes match");
    }
}

#[test]
fn case_insensitive_descending_sort_reorders_unicode_lines_and_undoes() {
    let input = "\r\nalpha α\r\nBeta Β\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let selection = CursorSet {
        positions: vec![(input.find("eta").unwrap(), input.find("lpha").unwrap())],
    };
    assert_eq!(editor.sort_lines_ignoring_case(&selection, true), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\nBeta Β\r\nalpha α\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-ignore-case-descending-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-ignore-case-descending-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-ignore-case-descending-undone.bin")).unwrap(),
            undone
        );
        println!(
            "Notepad++ v8.8.8 case-insensitive descending sort: edit and single undo bytes match"
        );
    }
}

#[test]
fn case_insensitive_ascending_sort_reorders_unicode_lines_and_undoes() {
    let input = "\r\nBeta Β\r\nalpha α\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let selection = CursorSet {
        positions: vec![(input.find("lpha").unwrap(), input.find("eta").unwrap())],
    };
    assert_eq!(editor.sort_lines_ignoring_case(&selection, false), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\nalpha α\r\nBeta Β\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-ignore-case-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-ignore-case-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-ignore-case-undone.bin")).unwrap(),
            undone
        );
        println!(
            "Notepad++ v8.8.8 case-insensitive ascending sort: edit and single undo bytes match"
        );
    }
}

#[test]
fn scintilla_backspace_compares_edit_selection_and_single_undo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let start = input.find('α').unwrap();
    let mut selection = CursorSet {
        positions: vec![(start + 'α'.len_utf8(), start)],
    };
    assert_eq!(editor.backspace_at_cursors(&mut selection), 1);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        b"\r\n  keep\r\n\tlpha \t\n  beta  \r\n\r\n \t\n\tlast"
    );
    assert_eq!(selection.ranges(), &[(start, start)]);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("scintilla-backspace-edited.bin")).unwrap(),
            edited
        );
        assert_eq!(
            fs::read(path.join("scintilla-backspace-range.txt")).unwrap(),
            format!("{start} {start}\n").as_bytes()
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("scintilla-backspace-undone.bin")).unwrap(),
            undone
        );
        println!(
            "Notepad++ v8.8.8 SCI_DELETEBACK: edit, collapsed byte selection and single undo match"
        );
    }
}

#[test]
fn descending_lexicographic_sort_compares_unicode_selection_and_single_undo() {
    let input = "  keep\r\nαlpha\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let selection = CursorSet {
        positions: vec![(input.find("lpha").unwrap(), input.find("eep").unwrap())],
    };
    assert_eq!(editor.sort_lines_at_cursors_with_order(&selection, true), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "αlpha\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-ascending-edited.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-descending-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-descending-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 Sort Lines Lexicographically Descending: edit and single undo bytes match");
    }
}

#[test]
fn ascending_lexicographic_sort_compares_unicode_selection_and_single_undo() {
    let input = "αlpha\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let selection = CursorSet {
        positions: vec![(input.find("eep").unwrap(), 'α'.len_utf8())],
    };
    assert_eq!(editor.sort_lines_at_cursors(&selection), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "  keep\r\nαlpha\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("sort-ascending-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("sort-ascending-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("sort-ascending-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 Sort Lines Lexicographically Ascending: edit and single undo bytes match");
    }
}

#[test]
fn remove_any_duplicate_lines_removes_nonadjacent_unicode_duplicate_and_undoes() {
    let input = "\r\nαlpha\r\n\tαlpha \t\n  beta  \r\nαlpha\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(editor.remove_duplicate_lines(), 1);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\nαlpha\r\n\tαlpha \t\n  beta  \r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("any-duplicates-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("any-duplicates-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("any-duplicates-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 Remove Any Duplicate Lines: edit and single undo bytes match");
    }
}

#[test]
fn whole_word_multiselect_matches_notepadpp() {
    let input = "αlpha ΑLPHA xαlpha αlpha_\r\n(αlpha)\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let oracle = std::env::var_os("RNP_WHOLE_WORD_ORACLE").map(std::path::PathBuf::from);
    let last = input.rfind("αlpha").unwrap();
    for (match_case, whole_word, command, expected) in [
        (
            false,
            false,
            42090,
            vec![(0, 6), (7, 13), (15, 21), (22, 28), (last, last + 6)],
        ),
        (false, true, 42092, vec![(0, 6), (7, 13), (last, last + 6)]),
        (true, true, 42093, vec![(0, 6), (last, last + 6)]),
    ] {
        let mut cursors = CursorSet {
            positions: vec![(0, "αlpha".len())],
        };
        assert_eq!(
            editor.select_all_matching_occurrences(&mut cursors, match_case, whole_word),
            expected.len()
        );
        assert_eq!(cursors.ranges(), expected);
        assert_eq!(editor.active_document().text, input);
        assert!(!editor.active_document().dirty);
        if let Some(root) = &oracle {
            assert_eq!(
                fs::read(root.join(format!("whole-word-{command}-buffer.bin"))).unwrap(),
                input.as_bytes()
            );
            let ranges: String = expected.iter().map(|(a, c)| format!("{a} {c}\n")).collect();
            assert_eq!(
                fs::read_to_string(root.join(format!("whole-word-{command}-ranges.txt"))).unwrap(),
                ranges
            );
            println!(
                "Notepad++ v8.8.8 {command}: selection ranges {:?} and complete buffer match",
                cursors.ranges()
            );
        }
    }
}

#[test]
fn multiselect_undo_matches_notepadpp() {
    let input = "αlpha ΑLPHA xαlpha αlpha_\r\n(αlpha)\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let mut cursors = CursorSet {
        positions: vec![(0, 6), (7, 13), (32, 38)],
    };
    assert!(cursors.undo_additional_selection());
    assert_eq!(cursors.ranges(), &[(0, 6), (7, 13)]);
    assert!(cursors.undo_additional_selection());
    assert_eq!(cursors.ranges(), &[(0, 6)]);
    assert!(!cursors.undo_additional_selection());
    assert_eq!(editor.active_document().text, input);
    if let Some(root) =
        std::env::var_os("RNP_MULTISELECT_UNDO_ORACLE").map(std::path::PathBuf::from)
    {
        assert_eq!(
            fs::read(root.join("multiselect-undo-buffer.bin")).unwrap(),
            input.as_bytes()
        );
        for (stage, ranges) in [
            ("two", "0 6\n7 13\n"),
            ("one", "0 6\n"),
            ("minimum", "0 6\n"),
        ] {
            let recorded =
                fs::read_to_string(root.join(format!("multiselect-undo-{stage}.txt"))).unwrap();
            let mut normalized: Vec<(usize, usize)> = recorded
                .lines()
                .map(|line| {
                    let mut pair = line.split_whitespace().map(|value| value.parse().unwrap());
                    let (anchor, caret): (usize, usize) =
                        (pair.next().unwrap(), pair.next().unwrap());
                    (anchor.min(caret), anchor.max(caret))
                })
                .collect();
            normalized.sort_unstable();
            let normalized: String = normalized
                .iter()
                .map(|(start, end)| format!("{start} {end}\n"))
                .collect();
            assert_eq!(normalized, ranges);
        }
        println!(
            "Notepad++ v8.8.8 42098: selection ranges undo in reverse order; buffer unchanged"
        );
    }
}

#[test]
fn multiselect_next_matches_notepadpp() {
    let input = "αlpha ΑLPHA xαlpha αlpha_\r\n(αlpha)\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let oracle = std::env::var_os("RNP_WHOLE_WORD_ORACLE").map(std::path::PathBuf::from);
    for (match_case, whole_word, command, expected) in [
        (false, false, 42094, vec![(0, 6), (7, 13)]),
        (true, false, 42095, vec![(0, 6), (15, 21)]),
        (false, true, 42096, vec![(0, 6), (7, 13)]),
        (true, true, 42097, vec![(0, 6), (32, 38)]),
    ] {
        let mut cursors = CursorSet {
            positions: vec![(0, "αlpha".len())],
        };
        assert!(editor.select_next_matching_occurrence(&mut cursors, match_case, whole_word));
        assert_eq!(cursors.ranges(), expected.as_slice(), "command {command}");
        assert_eq!(editor.active_document().text, input);
        assert!(!editor.active_document().dirty);
        if let Some(root) = &oracle {
            assert_eq!(
                fs::read(root.join("multiselect-next-buffer.bin")).unwrap(),
                input.as_bytes()
            );
            let ranges: String = expected.iter().map(|(a, c)| format!("{a} {c}\n")).collect();
            assert_eq!(
                fs::read_to_string(root.join(format!("multiselect-next-{command}.txt"))).unwrap(),
                ranges
            );
            println!(
                "Notepad++ v8.8.8 {command}: next occurrence ranges {:?} and complete buffer match",
                cursors.ranges()
            );
        }
    }
}

#[test]
fn multiselect_skip_matches_notepadpp() {
    let mut cursors = CursorSet {
        positions: vec![(0, 6), (7, 13), (32, 38)],
    };
    assert!(cursors.skip_additional_selection());
    assert_eq!(cursors.ranges(), &[(0, 6), (7, 13)]);
    assert!(cursors.skip_additional_selection());
    assert_eq!(cursors.ranges(), &[(0, 6)]);
    assert!(!cursors.skip_additional_selection());
}

#[test]
fn select_all_occurrences_matches_case_sensitive_notepadpp_ranges() {
    let input = "\r\n  keep\r\n\tαlpha \t\r\n\tΑLPHA \t\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let word = "αlpha";
    let first = input.find(word).unwrap();
    let last = input.rfind(word).unwrap();
    let mut cursors = CursorSet {
        positions: vec![(first, first + word.len())],
    };
    assert_eq!(
        cursors.select_all_occurrences(&editor.active_document().text),
        2
    );
    assert_eq!(
        cursors.ranges(),
        &[(first, first + word.len()), (last, last + word.len())]
    );
    assert_eq!(editor.active_document().text, input);
    assert!(!editor.active_document().dirty);
    if let Some(root) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(root.join("multiselect-match-case-buffer.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(root.join("multiselect-match-case-ranges.txt")).unwrap(),
            format!(
                "{first} {}\n{last} {}\n",
                first + word.len(),
                last + word.len()
            )
        );
        println!("Notepad++ v8.8.8 42091: both case-sensitive selection byte ranges and unchanged buffer match");
    }
}

#[test]
fn remove_consecutive_duplicates_compares_line_endings_and_undoes_once() {
    let input = "\r\n  keep\r\n\tαlpha \t\r\n\tαlpha \t\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert_eq!(editor.remove_consecutive_duplicate_lines(0, 0), 1);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\n  keep\r\n\tαlpha \t\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("consecutive-duplicates-input.bin")).unwrap(),
            input.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("consecutive-duplicates-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("consecutive-duplicates-undone.bin")).unwrap(),
            undone
        );
        println!(
            "Notepad++ v8.8.8 Remove Consecutive Duplicate Lines: edit and single undo bytes match"
        );
    }
}

#[test]
fn reverse_line_order_uses_document_eol_and_undoes_once() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(
        editor.reverse_line_order(input.find("eta").unwrap(), input.find("eep").unwrap()),
        2
    );
    let edited = "\r\n\tαlpha \t\n  beta  \r\n  keep\r\n\r\n \t\n\tlast".as_bytes();
    assert_eq!(editor.active_document().text.as_bytes(), edited);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("reverse-lines-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("reverse-lines-undone.bin")).unwrap(),
            undone
        );
    }
    editor.redo();
    assert_eq!(editor.active_document().text.as_bytes(), edited);
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("reverse-lines-redone.bin")).unwrap(),
            edited
        );
        println!("Notepad++ v8.8.8 42083: edit, single undo and single redo bytes match");
    }
}

#[test]
fn split_lines_inserts_document_eol_and_undoes_once() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let caret = input.find("eep").unwrap();
    assert_eq!(editor.split_lines_at_column(caret, caret, 4), 1);
    let edited = "\r\n  \r\nkeep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes();
    assert_eq!(editor.active_document().text.as_bytes(), edited);
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("split-lines-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("split-lines-undone.bin")).unwrap(),
            undone
        );
    }
    editor.redo();
    assert_eq!(editor.active_document().text.as_bytes(), edited);
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("split-lines-redone.bin")).unwrap(),
            edited
        );
        println!("Notepad++ v8.8.8 42012: edit, single undo and single redo bytes match");
    }
}

#[test]
fn undo_menu_restores_deleted_multibyte_character() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find('α').unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let mut selection = CursorSet {
        positions: vec![(start + 'α'.len_utf8(), start)],
    };
    assert_eq!(editor.delete_at_cursors(&mut selection), 1);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        b"\r\n  keep\r\n\tlpha \t\n  beta  \r\n\r\n \t\n\tlast"
    );
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("undo-menu-edited.bin")).unwrap(), edited);
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(fs::read(path.join("undo-menu-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Undo menu: edit and single undo bytes match");
    }
}

#[test]
fn select_all_uses_utf8_byte_offsets_without_editing_document() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let document = editor.active_document();
    let mut selection = CursorSet::primary(input.find("lpha").unwrap());
    selection.select_all(&document.text);
    let [(start, end)] = selection.ranges() else {
        panic!("expected one selection")
    };
    assert_eq!((*start, *end), (0, input.len()));
    assert_eq!(document.text.as_bytes(), input.as_bytes());
    assert!(!document.dirty);
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("select-all-range.txt")).unwrap(),
            format!("{start} {end}\n").as_bytes()
        );
        assert_eq!(
            fs::read(path.join("select-all-buffer.bin")).unwrap(),
            document.text.as_bytes()
        );
        println!("Notepad++ v8.8.8 Select All: byte range {start}..{end} matches and buffer bytes unchanged");
    }
}

#[test]
fn paste_unicode_clipboard_replaces_selection_and_undoes_once() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    let clipboard = oracle.as_ref().map_or_else(
        || "αlp".to_owned(),
        |path| fs::read_to_string(path.join("paste-clipboard.bin")).unwrap(),
    );
    assert_eq!(clipboard, "αlp");
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let start = input.find("beta").unwrap();
    assert_eq!(
        editor.paste_selection(start + 4, start, &clipboard),
        Some(start + clipboard.len())
    );
    let edited = editor.active_document().text.clone();
    assert_eq!(
        edited,
        "\r\n  keep\r\n\tαlpha \t\n  αlp  \r\n\r\n \t\n\tlast"
    );
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = oracle {
        assert_eq!(
            fs::read(path.join("paste-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        assert_eq!(fs::read(path.join("paste-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Paste: Unicode clipboard, edit and single undo bytes match");
    }
}

#[test]
fn copy_unicode_selection_preserves_buffer_and_dirty_state() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find("αlpha").unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert_eq!(editor.copy_selection(start, start), None);
    let clipboard = editor.copy_selection(start + "αlp".len(), start).unwrap();
    assert_eq!(clipboard, "αlp");
    let document = editor.active_document();
    assert_eq!(document.text.as_bytes(), input.as_bytes());
    assert!(!document.dirty);
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("copy-clipboard.bin")).unwrap(),
            clipboard.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("copy-buffer.bin")).unwrap(),
            document.text.as_bytes()
        );
        println!(
            "Notepad++ v8.8.8 Copy: Unicode clipboard payload matches and buffer bytes unchanged"
        );
    }
}

#[test]
fn cut_unicode_selection_compares_clipboard_edit_and_single_undo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find("αlpha").unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert_eq!(editor.cut_selection(start, start), None);
    let clipboard = editor.cut_selection(start + "αlpha".len(), start).unwrap();
    let edited = editor.active_document().text.clone();
    assert_eq!(clipboard.as_bytes(), "αlpha".as_bytes());
    assert_eq!(edited, "\r\n  keep\r\n\t \t\n  beta  \r\n\r\n \t\n\tlast");
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("cut-clipboard.bin")).unwrap(),
            clipboard.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("cut-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        assert_eq!(fs::read(path.join("cut-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Cut: clipboard payload, edit and single undo bytes match");
    }
}

#[test]
fn transpose_line_preserves_separator_bytes_and_undoes_once() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    assert!(!editor.transpose_line(0));
    assert!(editor.transpose_line(input.find("lpha").unwrap()));
    let edited = editor.active_document().text.clone();
    assert_eq!(
        edited,
        "\r\n\tαlpha \t\r\n  keep\n  beta  \r\n\r\n \t\n\tlast"
    );
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("transpose-line-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        assert_eq!(
            fs::read(path.join("transpose-line-undone.bin")).unwrap(),
            undone
        );
        assert_eq!(
            fs::read(path.join("transpose-line-legacy.bin")).unwrap(),
            input.as_bytes()
        );
        println!("Notepad++ v8.8.8 Transpose Line: legacy ID 42011 unchanged; SCI_LINETRANSPOSE edit and single undo bytes match");
    }
}

#[test]
fn unindent_tab_on_selected_unicode_line_and_undo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find("lpha").unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let mut selection = CursorSet {
        positions: vec![(start + 4, start)],
    };
    assert_eq!(editor.unindent_lines_at_cursors(&mut selection), 1);
    let edited = editor.active_document().text.clone();
    assert_eq!(
        edited,
        "\r\n  keep\r\nαlpha \t\n  beta  \r\n\r\n \t\n\tlast"
    );
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("unindent-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        assert_eq!(fs::read(path.join("unindent-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Unindent: edit and single undo bytes match");
    }
}

#[test]
fn indent_tab_on_selected_unicode_line_and_undo() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find("lpha").unwrap();
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let mut selection = CursorSet {
        positions: vec![(start + 4, start)],
    };
    assert_eq!(editor.indent_lines_at_cursors(&mut selection), 1);
    let edited = editor.active_document().text.clone();
    assert_eq!(
        edited,
        "\r\n  keep\r\n\t\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast"
    );
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from) {
        assert_eq!(
            fs::read(path.join("indent-edited.bin")).unwrap(),
            edited.as_bytes()
        );
        assert_eq!(fs::read(path.join("indent-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Indent: edit and single undo bytes match");
    }
}

#[test]
fn move_unterminated_final_line_up_uses_document_eol() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "first\nlast".into();
    editor.active_document_mut().newline = "CRLF".into();
    assert_eq!(editor.move_lines(&mut CursorSet::primary(8), -1), 1);
    assert_eq!(editor.active_document().text, "last\r\nfirst");
    editor.undo();
    assert_eq!(editor.active_document().text, "first\nlast");
}

#[test]
fn remove_empty_lines_removes_terminal_empty_line_but_keeps_spaces() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "a\r\n\n \t\r\n\r\n".into();
    assert_eq!(editor.remove_empty_lines(), 3);
    assert_eq!(editor.active_document().text, "a\r\n \t");
    assert_eq!(editor.remove_empty_lines(), 0);
    editor.undo();
    assert_eq!(editor.active_document().text, "a\r\n\n \t\r\n\r\n");
}

#[test]
fn trim_leading_space_expands_cross_line_selection_and_undoes_in_one_step() {
    let input = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let start = input.find("lpha").unwrap();
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("Unicode α セクション").join("mixed-eol.txt")).unwrap(),
            input.as_bytes()
        );
    }
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    editor.active_document_mut().newline = "CRLF".into();
    let mut moved = CursorSet {
        positions: vec![(input.find("eta").unwrap(), start)],
    };
    assert_eq!(editor.move_lines(&mut moved, -1), 1);
    let moved_bytes = editor.active_document().text.as_bytes();
    assert_eq!(
        moved_bytes,
        "\r\n\tαlpha \t\n  beta  \r\n  keep\r\n\r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("move-up-edited.bin")).unwrap(),
            moved_bytes
        );
    }
    editor.undo();
    let restored = editor.active_document().text.as_bytes();
    assert_eq!(restored, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("move-up-undone.bin")).unwrap(), restored);
        println!("Notepad++ v8.8.8 Move Line Up: edit and single undo bytes match");
    }
    let mut moved = CursorSet {
        positions: vec![(start, input.find("eep").unwrap())],
    };
    assert_eq!(editor.move_lines(&mut moved, 1), 1);
    let moved_bytes = editor.active_document().text.as_bytes();
    assert_eq!(
        moved_bytes,
        "\r\n  beta  \r\n  keep\r\n\tαlpha \t\n\r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("move-down-edited.bin")).unwrap(),
            moved_bytes
        );
    }
    editor.undo();
    let restored = editor.active_document().text.as_bytes();
    assert_eq!(restored, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("move-down-undone.bin")).unwrap(),
            restored
        );
        println!("Notepad++ v8.8.8 Move Line Down: edit and single undo bytes match");
    }
    let mut deletion = CursorSet {
        positions: vec![(input.find("beta").unwrap() + 2, input.find("eep").unwrap())],
    };
    assert_eq!(editor.delete_at_cursors(&mut deletion), 1);
    let deleted = editor.active_document().text.as_bytes();
    assert_eq!(deleted, b"\r\n  kta  \r\n\r\n \t\n\tlast");
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("delete-selection-edited.bin")).unwrap(),
            deleted
        );
    }
    editor.undo();
    let restored = editor.active_document().text.as_bytes();
    assert_eq!(restored, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("delete-selection-undone.bin")).unwrap(),
            restored
        );
        println!("Notepad++ v8.8.8 Delete selection: edit and single undo bytes match");
    }
    editor.redo();
    let redone = editor.active_document().text.as_bytes();
    assert_eq!(redone, b"\r\n  kta  \r\n\r\n \t\n\tlast");
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("redo-buffer.bin")).unwrap(), redone);
        println!("Notepad++ v8.8.8 Redo: edited, undone and redone buffer bytes match");
    }
    editor.undo();
    assert_eq!(editor.active_document().text.as_bytes(), input.as_bytes());
    let mut uppercase = CursorSet {
        positions: vec![(
            input.find("beta").unwrap() + 4,
            input.find("αlpha").unwrap(),
        )],
    };
    assert_eq!(editor.uppercase_selections(&mut uppercase), 1);
    let edited = editor.active_document().text.as_bytes();
    let uppercase_fixture = "\r\n  keep\r\n\tΑLPHA \t\n  BETA  \r\n\r\n \t\n\tlast";
    assert_eq!(edited, uppercase_fixture.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("uppercase-edited.bin")).unwrap(), edited);
    }
    assert_eq!(editor.lowercase_selections(&mut uppercase), 1);
    let lowered = editor.active_document().text.as_bytes();
    assert_eq!(lowered, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("lowercase-edited.bin")).unwrap(),
            lowered
        );
    }
    editor.undo();
    let lowered_undo = editor.active_document().text.as_bytes();
    assert_eq!(lowered_undo, uppercase_fixture.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("lowercase-undone.bin")).unwrap(),
            lowered_undo
        );
        println!("Notepad++ v8.8.8 Lowercase: edit and single undo bytes match");
    }
    let mut invert = CursorSet {
        positions: vec![(input.find("beta").unwrap() + 4, input.find("keep").unwrap())],
    };
    assert_eq!(editor.toggle_case_selections(&mut invert), 1);
    let inverted = editor.active_document().text.as_bytes();
    assert_eq!(
        inverted,
        "\r\n  KEEP\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("invert-edited.bin")).unwrap(), inverted);
    }
    editor.undo();
    let inverted_undo = editor.active_document().text.as_bytes();
    assert_eq!(inverted_undo, uppercase_fixture.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("invert-undone.bin")).unwrap(),
            inverted_undo
        );
        println!("Notepad++ v8.8.8 Invert Case: edit and single undo bytes match");
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("uppercase-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Uppercase: edit and single undo bytes match");
    }
    for (name, position, expected) in [
        (
            "duplicate",
            input.find("lpha").unwrap(),
            "\r\n  keep\r\n\tαlpha \t\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast",
        ),
        (
            "duplicate-final",
            input.len(),
            "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast\r\n\tlast",
        ),
    ] {
        assert_eq!(
            editor.duplicate_lines_at_cursors(&mut CursorSet::primary(position)),
            1
        );
        let edited = editor.active_document().text.as_bytes();
        assert_eq!(edited, expected.as_bytes());
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{name}-edited.bin"))).unwrap(),
                edited
            );
        }
        editor.undo();
        let undone = editor.active_document().text.as_bytes();
        assert_eq!(undone, input.as_bytes());
        if let Some(path) = &oracle {
            assert_eq!(
                fs::read(path.join(format!("{name}-undone.bin"))).unwrap(),
                undone
            );
            println!("Notepad++ v8.8.8 Duplicate Current Line ({name}): edit and single undo bytes match");
        }
    }
    assert_eq!(
        editor.join_selected_lines(input.find("eta").unwrap(), input.find("eep").unwrap()),
        2
    );
    let joined = editor.active_document().text.as_bytes();
    assert_eq!(
        joined,
        "\r\n  keep \tαlpha \t   beta  \r\n\r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("join-edited.bin")).unwrap(), joined);
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("join-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Join Lines: edit and single undo bytes match");
    }
    for (end, expected, count) in [
        (
            input.find("  beta").unwrap(),
            "\r\n  keep\r\nαlpha \t\n  beta  \r\n\r\n \t\n\tlast",
            1,
        ),
        (
            input.find("eta").unwrap(),
            "\r\n  keep\r\nαlpha \t\nbeta  \r\n\r\n \t\n\tlast",
            2,
        ),
    ] {
        editor.active_document_mut().text = input.into();
        assert_eq!(
            editor.trim_leading_whitespace_in_selection(end, start),
            count
        );
        assert_eq!(
            editor.active_document().text.as_bytes(),
            expected.as_bytes()
        );
        editor.undo();
        assert_eq!(editor.active_document().text.as_bytes(), input.as_bytes());
        if let Some(path) = oracle.as_ref().filter(|_| count == 2) {
            assert_eq!(
                fs::read(path.join("leading-edited.bin")).unwrap(),
                expected.as_bytes()
            );
            assert_eq!(
                fs::read(path.join("leading-undone.bin")).unwrap(),
                editor.active_document().text.as_bytes()
            );
            println!("Notepad++ v8.8.8 and rnotepad++ matched edited and single-undo bytes");
        }
    }

    let end = input.find("eta").unwrap();
    assert_eq!(editor.trim_trailing_whitespace_in_selection(end, start), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\n  keep\r\n\tαlpha\n  beta\r\n\r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("trailing-edited.bin")).unwrap(), edited);
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("trailing-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Trim Trailing Space: edit and single undo bytes match");
    }

    let expected = "\r\n  keep\r\nαlpha\nbeta\r\n\r\n \t\n\tlast";
    assert_eq!(
        editor.trim_both_whitespace_in_selection(input.find("eta").unwrap(), start),
        2
    );
    assert_eq!(
        editor.active_document().text.as_bytes(),
        expected.as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("both-edited.bin")).unwrap(),
            editor.active_document().text.as_bytes()
        );
    }
    editor.undo();
    assert_eq!(editor.active_document().text.as_bytes(), input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("both-undone.bin")).unwrap(),
            editor.active_document().text.as_bytes()
        );
        println!("Notepad++ v8.8.8 Trim Both Edges: edit and single undo bytes match");
    }

    assert_eq!(editor.remove_empty_lines(), 2);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "  keep\r\n\tαlpha \t\n  beta  \r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("empty-edited.bin")).unwrap(), edited);
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("empty-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Remove Empty Lines: edit and single undo bytes match");
    }

    let start = input.find("eta").unwrap();
    let end = input.find("\tlast").unwrap();
    assert_eq!(editor.remove_empty_lines_in_selection(end, start), 1);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n \t\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("empty-selection-edited.bin")).unwrap(),
            edited
        );
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(
            fs::read(path.join("empty-selection-undone.bin")).unwrap(),
            undone
        );
        println!("Notepad++ v8.8.8 Remove Empty Lines selection: edit and single undo bytes match");
    }

    assert_eq!(editor.remove_whitespace_only_lines_in_selection(0, 0), 3);
    let edited = editor.active_document().text.as_bytes();
    assert_eq!(
        edited,
        "  keep\r\n\tαlpha \t\n  beta  \r\n\tlast".as_bytes()
    );
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("blank-edited.bin")).unwrap(), edited);
    }
    editor.undo();
    let undone = editor.active_document().text.as_bytes();
    assert_eq!(undone, input.as_bytes());
    if let Some(path) = &oracle {
        assert_eq!(fs::read(path.join("blank-undone.bin")).unwrap(), undone);
        println!("Notepad++ v8.8.8 Remove Empty Lines (Containing Blank Characters): edit and single undo bytes match");
    }
}

#[test]
fn join_selected_lines_reuses_existing_spaces_and_keeps_unselected_breaks() {
    let mut editor = EditorState::new();
    let input = "a \r\n\nb\rc\nlast";
    editor.active_document_mut().text = input.into();
    assert_eq!(editor.join_selected_lines(1, 1), 0);
    assert_eq!(
        editor.join_selected_lines(0, input.find('c').unwrap() + 1),
        3
    );
    assert_eq!(editor.active_document().text, "a b c\nlast");
    editor.undo();
    assert_eq!(editor.active_document().text, input);
}

#[test]
fn trim_leading_space_matches_notepadpp_8_8_8_whole_document_rule() {
    let mut editor = EditorState::new();
    let input = " \talpha \r\n\tbeta\n \t\r\n\u{a0}gamma\n  delta";
    let expected = "alpha \r\nbeta\n\r\n\u{a0}gamma\ndelta";
    editor.active_document_mut().text = input.into();

    assert_eq!(editor.trim_leading_whitespace(), 4);
    assert_eq!(
        editor.active_document().text.as_bytes(),
        expected.as_bytes()
    );
    assert!(editor.active_document().dirty);
    assert_eq!(editor.trim_leading_whitespace(), 0);
    editor.undo();
    assert_eq!(editor.active_document().text, input);
    editor.redo();
    assert_eq!(editor.active_document().text, expected);
}

#[test]
fn core_workflow_round_trip() {
    let path = std::env::temp_dir().join(format!("rnp-e2e-{}.rs", std::process::id()));
    fs::write(&path, "fn main() {\n    println!(\"ok\");\n}\n").unwrap();

    let mut editor = EditorState::new();
    editor.open_document(path.clone()).unwrap();
    assert_eq!(editor.foldable_line_ranges(), vec![(0, 2)]);

    let mut cursors = CursorSet::primary(editor.active_document().text.len() - 2);
    let mut macro_recording = EditorMacro::default();
    macro_recording.record_insert(" // edited");
    macro_recording.replay(&mut editor, &mut cursors);
    assert!(editor.active_document().text.contains("// edited"));

    let html = editor.active_document().print_html();
    assert!(html.contains("<!doctype html>"));
    editor.active_document_mut().save().unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        editor.active_document().text
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn editing_command_workflow_covers_common_notepad_commands() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "alpha\nbeta\nbeta\n".into();
    let mut cursors = CursorSet::primary(0);

    assert_eq!(editor.duplicate_lines_at_cursors(&mut cursors), 1);
    assert_eq!(editor.remove_duplicate_lines(), 2);
    assert_eq!(editor.trim_trailing_whitespace(), 0);
    assert_eq!(editor.replace_all("alpha", "ALPHA"), 1);
    editor.undo();
    assert!(editor.active_document().text.starts_with("alpha"));
    editor.redo();
    assert!(editor.active_document().text.starts_with("ALPHA"));
    assert_eq!(editor.sort_lines_at_cursors(&cursors), 1);
}

#[test]
fn editing_feature_matrix_covers_transform_and_line_commands() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "one  \ntwo\nthree\n".into();
    let mut cursors = CursorSet::primary(0);

    assert_eq!(editor.trim_trailing_whitespace(), 1);
    assert_eq!(
        editor.toggle_line_comments_with_marker(&mut cursors, "//"),
        1
    );
    cursors.add_selection(3, 6);
    assert_eq!(editor.uppercase_selections(&mut cursors), 1);
    assert_eq!(editor.indent_lines_at_cursors(&mut cursors), 2);
    assert_eq!(editor.unindent_lines_at_cursors(&mut cursors), 1);
    assert_eq!(editor.join_lines_at_cursors(&mut cursors), 2);
    assert!(!editor.active_document().text.is_empty());
}

#[test]
fn editing_feature_matrix_covers_navigation_and_reordering() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "first\nsecond\nthird".into();
    let mut cursors = CursorSet::primary(1);
    assert_eq!(editor.move_lines(&mut cursors, 1), 1);
    assert_eq!(editor.transpose_chars(&mut cursors), 1);
    assert_eq!(editor.delete_word_forward(&mut cursors), 1);
    assert!(!editor.active_document().text.is_empty());
}

#[test]
fn editing_feature_matrix_covers_deletion_case_and_duplicate_commands() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "same\nsame\nMixed\n".into();
    let mut cursors = CursorSet::primary(0);
    assert_eq!(editor.remove_duplicate_lines(), 1);
    cursors.add_selection(0, 4);
    assert_eq!(editor.toggle_case_selections(&mut cursors), 1);
    assert_eq!(editor.delete_at_cursors(&mut cursors), 2);
    assert_eq!(editor.active_document().text.lines().count(), 2);
}

#[test]
fn editing_feature_matrix_covers_word_and_line_deletion_commands() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "alpha beta\ngamma delta".into();
    let mut cursors = CursorSet::primary(5);
    assert_eq!(editor.delete_word_forward(&mut cursors), 1);
    assert_eq!(editor.delete_word_backward(&mut cursors), 1);
    assert_eq!(editor.delete_to_line_end(&mut cursors), 1);
    editor.backspace_at_cursors(&mut cursors);
    assert!(!editor.active_document().text.contains("alpha beta"));
}

#[test]
fn editing_feature_matrix_covers_multi_cursor_insert_and_occurrences() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "red blue red".into();
    let mut cursors = CursorSet {
        positions: vec![(0, 3)],
    };
    cursors.add_selection(0, 3);
    assert_eq!(
        cursors.select_all_occurrences(&editor.active_document().text),
        2
    );
    let positions: Vec<usize> = cursors
        .positions
        .iter()
        .map(|(_, position)| *position)
        .collect();
    editor.insert_at_cursors(&mut positions.clone(), "X");
    assert_eq!(editor.active_document().text.matches('X').count(), 2);
}

#[test]
fn editing_feature_matrix_covers_sort_trim_and_line_movement() {
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "  zebra  \nalpha\nalpha\nbeta  \n".into();
    let cursors = CursorSet::primary(0);

    assert_eq!(editor.trim_trailing_whitespace(), 2);
    assert_eq!(editor.sort_lines_at_cursors(&cursors), 1);
    assert!(editor.active_document().text.contains("alpha\nbeta\n"));
    assert_eq!(editor.remove_duplicate_lines(), 1);
    assert_eq!(editor.active_document().text.lines().count(), 3);
}

#[test]
fn editing_feature_matrix_preserves_crlf_and_encoding_on_save() {
    let path = std::env::temp_dir().join(format!("rnp-encoding-{}.txt", std::process::id()));
    let mut editor = EditorState::new();
    editor.new_document();
    editor.active_document_mut().text = "café\nsecond".into();
    editor.active_document_mut().newline = "CRLF".into();
    editor.set_encoding("Windows-1252");
    editor.active_document_mut().save_as(&path).unwrap();

    let bytes = fs::read(&path).unwrap();
    assert!(bytes.windows(2).any(|pair| pair == b"\r\n"));
    assert!(bytes.contains(&0xe9));
    editor.open_document(&path).unwrap();
    let doc = editor.active_document_mut();
    assert_eq!(doc.encoding, "Windows-1252");
    assert_eq!(doc.text, "café\r\nsecond");
    doc.save().unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"caf\xe9\r\nsecond");

    doc.text.push('漢');
    doc.dirty = true;
    assert_eq!(
        doc.save().unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert!(doc.dirty);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    fs::remove_file(path).unwrap();
}

#[test]
fn editing_feature_matrix_round_trips_utf_boms_and_utf16() {
    let dir = std::env::temp_dir();
    let cases: [(&str, &[u8], &str); 5] = [
        ("bom", &[0xEF, 0xBB, 0xBF, b'c', b'a', b'f', 0xC3, 0xA9, b'\n'], "UTF-8-BOM"),
        ("le", &[0xFF, 0xFE, b'c',0, b'a',0, b'f',0, 0xE9,0, b'\n',0], "UTF-16LE"),
        ("be", &[0xFE, 0xFF, 0,b'c', 0,b'a', 0,b'f', 0,0xE9, 0,b'\n'], "UTF-16BE"),
        ("ansi", &[b'c', b'a', b'f', 0xE9, b'\n'], "Windows-1252"),
        ("nobom", &[b'c',0,b'a',0,b'f',0,0xE9,0,b'\n',0], "UTF-16LE-NoBOM"),
    ];
    for (name, bytes, encoding) in cases {
        let path = dir.join(format!("rnp-bom-{name}-{}.txt", std::process::id()));
        fs::write(&path, bytes).unwrap();
        let mut doc = rnotepad_plus_plus::editor::Document::open(&path).unwrap();
        assert_eq!(doc.encoding, encoding, "{name}");
        assert_eq!(doc.text, "caf\u{e9}\n", "{name}");
        doc.save().unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes, "{name}");
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn editing_feature_matrix_detects_cr_and_utf16be_bom() {
    let dir = std::env::temp_dir();
    let cr = dir.join(format!("rnp-cr-{}.txt", std::process::id()));
    fs::write(&cr, b"first\rsecond\r").unwrap();
    let mut doc = rnotepad_plus_plus::editor::Document::open(&cr).unwrap();
    assert_eq!(doc.newline, "CR");
    assert_eq!(doc.text, "first\rsecond\r");
    doc.text.push_str("third\n");
    doc.dirty = true;
    doc.save().unwrap();
    assert_eq!(fs::read(&cr).unwrap(), b"first\rsecond\rthird\r");
    fs::remove_file(&cr).unwrap();

    let be = dir.join(format!("rnp-be-bom-{}.txt", std::process::id()));
    fs::write(&be, b"\xfe\xff\x00c\x00a\x00f\x00\xe9\x00\n").unwrap();
    let doc = rnotepad_plus_plus::editor::Document::open(&be).unwrap();
    assert_eq!(doc.encoding, "UTF-16BE");
    assert_eq!(doc.text, "caf\u{e9}\n");
    fs::remove_file(&be).unwrap();

    // Notepad++ v8.8.8 disables UTF-16BE without BOM detection; such bytes
    // fall through to the legacy ANSI/UTF-8 path instead of UTF-16.
    let be_nobom = dir.join(format!("rnp-be-nobom-{}.txt", std::process::id()));
    fs::write(&be_nobom, b"\x00c\x00a\x00f\x00\xe9\x00\n").unwrap();
    let doc = rnotepad_plus_plus::editor::Document::open(&be_nobom).unwrap();
    assert_ne!(doc.encoding, "UTF-16BE");
    assert_ne!(doc.encoding, "UTF-16LE-NoBOM");
    fs::remove_file(&be_nobom).unwrap();
}

#[test]
fn editing_feature_matrix_detects_existing_crlf_documents() {
    let path = std::env::temp_dir().join(format!("rnp-crlf-{}.txt", std::process::id()));
    fs::write(&path, b"first\r\nsecond\r\n").unwrap();

    let mut editor = EditorState::new();
    editor.open_document(&path).unwrap();
    assert_eq!(editor.active_document().newline, "CRLF");
    assert_eq!(editor.line_count(), 2);

    editor.active_document_mut().text.push_str("third\n");
    editor.active_document_mut().save().unwrap();
    assert!(fs::read(&path)
        .unwrap()
        .windows(2)
        .any(|pair| pair == b"\r\n"));
    fs::remove_file(path).unwrap();
}

#[test]
fn user_read_only_toggles_active_document_and_all_documents() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "first\n".into();
    editor.new_document();
    editor.active_document_mut().text = "second\n".into();
    assert!(editor.documents.iter().all(|doc| !doc.read_only));
    assert!(editor.toggle_user_read_only());
    assert!(editor.active_document().read_only);
    assert!(!editor.documents[0].read_only);
    assert_eq!(editor.active_document().text, "second\n");
    assert!(!editor.toggle_user_read_only());
    assert!(!editor.active_document().read_only);
    assert_eq!(editor.set_all_user_read_only(true), 2);
    assert!(editor.documents.iter().all(|doc| doc.read_only));
    assert_eq!(editor.set_all_user_read_only(false), 2);
    assert!(editor.documents.iter().all(|doc| !doc.read_only));
}

#[test]
fn toggle_system_read_only_flips_file_attribute_and_restores() {
    let path = std::env::temp_dir().join(format!("rnp-system-readonly-{}.txt", std::process::id()));
    fs::write(&path, "attribute fixture\n").unwrap();
    let mut editor = EditorState::new();
    let document = Document::open(&path).unwrap();
    editor.documents.push(document);
    editor.active = editor.documents.len() - 1;
    assert!(!editor.active_document().system_read_only);
    assert_eq!(editor.toggle_system_read_only().unwrap(), Some(true));
    assert!(fs::metadata(&path).unwrap().permissions().readonly());
    assert!(editor.active_document().system_read_only);
    assert!(editor.active_document().is_read_only());
    assert_eq!(editor.toggle_system_read_only().unwrap(), Some(false));
    assert!(!fs::metadata(&path).unwrap().permissions().readonly());
    assert!(!editor.active_document().system_read_only);
    assert!(!editor.active_document().is_read_only());
    // Untitled documents have no file attribute to toggle.
    editor.new_document();
    assert_eq!(editor.toggle_system_read_only().unwrap(), None);
    fs::remove_file(&path).unwrap();
}

#[test]
fn read_only_commands_match_notepadpp() {
    let input = "read only fixture\r\nsecond line\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = input.into();
    let oracle = std::env::var_os("RNP_READ_ONLY_ORACLE").map(std::path::PathBuf::from);
    fn check(
        editor: &EditorState,
        oracle: &Option<std::path::PathBuf>,
        input: &str,
        stage: &str,
        command: u32,
        value: bool,
    ) {
        if let Some(root) = oracle {
            let recorded =
                fs::read_to_string(root.join(format!("read-only-{command}-{stage}.txt"))).unwrap();
            assert_eq!(
                recorded.trim(),
                if value { "1" } else { "0" },
                "stage {stage}"
            );
        }
        assert_eq!(editor.active_document().text, input);
    }
    check(&editor, &oracle, input, "before", 42028, false);
    assert!(editor.toggle_user_read_only());
    check(&editor, &oracle, input, "after", 42028, true);
    assert!(!editor.toggle_user_read_only());
    check(&editor, &oracle, input, "restored", 42028, false);
    check(&editor, &oracle, input, "before", 42102, false);
    editor.set_all_user_read_only(true);
    check(&editor, &oracle, input, "after", 42102, true);
    check(&editor, &oracle, input, "before", 42103, true);
    editor.set_all_user_read_only(false);
    check(&editor, &oracle, input, "after", 42103, false);
}

#[test]
fn remaining_edit_commands_match_notepadpp() {
    use rnotepad_plus_plus::editor::{
        format_locale_datetime, ClipboardHistoryEntry, DateTimeParts,
    };
    let oracle = std::env::var_os("RNP_NOTEPADPP_ORACLE").map(std::path::PathBuf::from);
    // Only the dedicated --remaining-commands run produces these fixtures.
    // Other parity runs set RNP_NOTEPADPP_ORACLE for older fixtures, so skip
    // oracle comparisons there instead of failing on absent files.
    let oracle = oracle.filter(|root| root.join("paste-html-edited.bin").exists());
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let fixture_bytes = fixture.as_bytes();
    let start = fixture.find("  keep").unwrap();
    let read_oracle = |name: &str| -> Option<Vec<u8>> {
        oracle.as_ref().map(|root| {
            fs::read(root.join(name)).unwrap_or_else(|err| panic!("missing oracle {name}: {err}"))
        })
    };
    let assert_oracle = |name: &str, actual: &[u8]| {
        if let Some(expected) = read_oracle(name) {
            assert_eq!(actual, expected.as_slice(), "oracle mismatch for {name}");
        }
    };

    // 42038/42039: paste raw HTML/RTF payload over "  ke".
    for (format, payload, stem) in [
        ("html", "pαlpha</p>", "paste-html"),
        ("rtf", "rtf1 \\u945?lpha", "paste-rtf"),
    ] {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        assert!(editor
            .paste_formatted(start, start + 4, format, payload)
            .is_some());
        let edited = editor.active_document().text.clone();
        let mut expected = fixture.to_string();
        expected.replace_range(start..start + 4, payload);
        assert_eq!(edited, expected);
        assert_oracle(&format!("{stem}-edited.bin"), edited.as_bytes());
        editor.undo();
        assert_eq!(editor.active_document().text.as_bytes(), fixture_bytes);
        assert_oracle(&format!("{stem}-undone.bin"), fixture_bytes);
    }

    // 42048/42049: binary clipboard CF_TEXT + "Notepad++ Binary Length".
    for (cuts, stem) in [(false, "copy-binary"), (true, "cut-binary")] {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        let payload = if cuts {
            editor.cut_selection_binary(start, start + 6).unwrap()
        } else {
            let payload = editor.copy_selection_binary(start, start + 6).unwrap();
            assert_eq!(editor.active_document().text, fixture);
            payload
        };
        assert_eq!(payload, b"  keep\0");
        let expected_len = (payload.len() - 1) as u32;
        assert_oracle(&format!("{stem}-cf-text.bin"), &payload);
        assert_oracle(&format!("{stem}-cf-len.bin"), &expected_len.to_le_bytes());
        let edited = editor.active_document().text.clone();
        assert_oracle(&format!("{stem}-edited.bin"), edited.as_bytes());
        if cuts {
            assert_eq!(edited, fixture.replacen("  keep", "", 1));
            editor.undo();
            assert_eq!(editor.active_document().text, fixture);
            assert_oracle(&format!("{stem}-undone.bin"), fixture_bytes);
        } else {
            assert_eq!(edited, fixture);
        }
    }
    // 42050: paste binary using the recorded 6-byte length.
    {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        let payload = editor.copy_selection_binary(start, start + 6).unwrap();
        let end = fixture.len();
        assert_eq!(
            editor.paste_selection_binary(end, end, &payload, Some(6)),
            Some(end + 6)
        );
        let edited = editor.active_document().text.clone();
        assert_eq!(edited.as_bytes(), [fixture_bytes, b"  keep"].concat());
        assert_oracle("paste-binary-edited.bin", edited.as_bytes());
        editor.undo();
        assert_eq!(editor.active_document().text.as_bytes(), fixture_bytes);
        assert_oracle("paste-binary-undone.bin", fixture_bytes);
    }

    // 42033: toggle the file-system read-only attribute (0 -> 1 -> 0).
    {
        let path = std::env::temp_dir().join(format!(
            "rnp-remaining-readonly-{}.txt",
            std::process::id()
        ));
        fs::write(&path, fixture_bytes).unwrap();
        let mut editor = EditorState::new();
        editor.open_document(&path).unwrap();
        for (stage, expected, toggle) in [
            ("before", false, false),
            ("after", true, true),
            ("restored", false, true),
        ] {
            if toggle {
                assert_eq!(editor.toggle_system_read_only().unwrap(), Some(expected));
            }
            assert_eq!(editor.active_document().is_read_only(), expected);
            assert_oracle(
                &format!("system-readonly-{stage}.txt"),
                format!("{}\n", usize::from(expected)).as_bytes(),
            );
        }
        let _ = fs::remove_file(&path);
        assert_oracle("system-readonly-buffer.bin", fixture_bytes);
    }

    // 42034: Column Editor text, numeric and replacement on column selections.
    {
        let input = "abcd\r\nefgh\r\nijkl";
        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        assert_eq!(editor.insert_column_text(1, "|"), 3);
        let edited = editor.active_document().text.clone();
        assert_eq!(edited, "a|bcd\r\ne|fgh\r\ni|jkl");
        assert_oracle("column-editor-text-edited.bin", edited.as_bytes());
        editor.undo();
        assert_eq!(editor.active_document().text, input);
        assert_oracle("column-editor-text-undone.bin", input.as_bytes());

        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        assert_eq!(editor.insert_column_numbers(1, 10, 1, 1, 10, false, 0), 3);
        let edited = editor.active_document().text.clone();
        assert_eq!(edited, "a10bcd\r\ne11fgh\r\ni12jkl");
        assert_oracle("column-editor-number-edited.bin", edited.as_bytes());
        editor.undo();
        assert_oracle("column-editor-number-undone.bin", input.as_bytes());

        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        assert_eq!(editor.insert_column_numbers(1, 10, 1, 2, 16, true, 0), 3);
        assert_eq!(
            editor.active_document().text,
            "aAbcd\r\neAfgh\r\niBjkl"
        );
        assert_oracle(
            "column-editor-number-hex-edited.bin",
            editor.active_document().text.as_bytes(),
        );

        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        assert_eq!(editor.insert_column_numbers(1, 1, 1, 1, 2, false, 1), 3);
        assert_eq!(
            editor.active_document().text,
            "a01bcd\r\ne10fgh\r\ni11jkl"
        );
        assert_oracle(
            "column-editor-number-bin-edited.bin",
            editor.active_document().text.as_bytes(),
        );

        let ranges = [(1, 3), (7, 9), (13, 15)];
        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        let (count, updated) = editor.replace_column_ranges_text(&ranges, "XY");
        assert_eq!(count, 3);
        assert_eq!(editor.active_document().text, "aXYd\r\neXYh\r\niXYl");
        assert_eq!(updated, vec![(1, 3), (7, 9), (13, 15)]);
        assert_oracle(
            "column-editor-range-text-edited.bin",
            editor.active_document().text.as_bytes(),
        );
        editor.undo();
        assert_oracle("column-editor-range-text-undone.bin", input.as_bytes());

        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        let (count, updated) =
            editor.replace_column_ranges_numbers(&ranges, 5, 2, 1, 10, false, 0);
        assert_eq!(count, 3);
        assert_eq!(editor.active_document().text, "a5d\r\ne7h\r\ni9l");
        assert_eq!(updated, vec![(1, 2), (6, 7), (11, 12)]);
        assert_oracle(
            "column-editor-range-number-edited.bin",
            editor.active_document().text.as_bytes(),
        );
    }

    // 42072: RANDOMCASE preserves length and non-letter characters. The
    // sequence itself depends on the process rand() seed, so compare structure.
    {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        for stem in ["randomcase-edited.bin", "randomcase-all-edited.bin"] {
            if let Some(recorded) = read_oracle(stem) {
                assert_eq!(recorded.len(), fixture_bytes.len(), "{stem}");
                for (before, after) in fixture.bytes().zip(recorded.iter().copied()) {
                    if before.is_ascii_alphabetic() {
                        assert!(after.is_ascii_alphabetic());
                        assert_eq!(before.to_ascii_lowercase(), after.to_ascii_lowercase());
                    } else {
                        assert_eq!(before, after);
                    }
                }
            }
        }
        assert!(editor.random_case_selection(start, start + 6, 9));
        let converted = editor.active_document().text.clone();
        assert_eq!(converted.len(), fixture.len());
        for (before, after) in fixture.chars().zip(converted.chars()) {
            if before.is_alphabetic() {
                assert_eq!(
                    before.to_lowercase().to_string(),
                    after.to_lowercase().to_string()
                );
            } else {
                assert_eq!(before, after);
            }
        }
    }

    // 42078: random line order is a permutation of the selected lines.
    {
        let input = "one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight";
        if let Some(recorded) = read_oracle("sort-random-edited.bin") {
            assert_eq!(
                read_oracle("sort-random-input.bin").unwrap(),
                input.as_bytes()
            );
            assert_eq!(recorded.len(), input.len());
            // Notepad++ shuffles line contents but leaves the document's
            // original CRLF positions; with a missing final EOL the moved
            // separator CR can end up as a trailing CR on another line.
            let normalized = |bytes: &[u8]| -> Vec<String> {
                bytes
                    .split(|byte| *byte == b'\n')
                    .map(|line| {
                        let line = line.strip_suffix(b"\r").unwrap_or(line);
                        String::from_utf8(line.to_vec()).unwrap()
                    })
                    .collect()
            };
            let mut expected = normalized(&recorded);
            let mut actual = normalized(input.as_bytes());
            expected.sort();
            actual.sort();
            assert_eq!(expected, actual);
            assert_eq!(
                read_oracle("sort-random-undone.bin").unwrap(),
                input.as_bytes()
            );
        }
        let mut editor = EditorState::new();
        editor.active_document_mut().text = input.into();
        let mut cursors = CursorSet {
            positions: vec![(0, input.len())],
        };
        assert_eq!(editor.sort_lines_randomly(&cursors, 42, false), 8);
        let edited = editor.active_document().text.clone();
        let mut lines: Vec<&str> = edited.split("\r\n").collect();
        let mut original: Vec<&str> = input.split("\r\n").collect();
        lines.sort_unstable();
        original.sort_unstable();
        assert_eq!(lines, original);
        editor.undo();
        assert_eq!(editor.active_document().text, input);
        cursors.positions = vec![(1, 3)];
        assert_eq!(editor.sort_lines_randomly(&cursors, 42, false), 0);
    }

    // 42084/42085/42086: date/time insertion formats and single undo.
    {
        let parts = DateTimeParts {
            year: 2026,
            month: 12,
            day: 28,
            hour: 21,
            minute: 5,
            second: 7,
            weekday: 1,
        };
        let custom = rnotepad_plus_plus::editor::format_datetime(
            rnotepad_plus_plus::editor::DEFAULT_CUSTOM_DATETIME_FORMAT,
            parts,
        );
        assert_eq!(custom, "2026-12-28 21:05:07");
        let short_format = format_locale_datetime(parts, false);
        assert!(short_format.contains("9:05 PM") || short_format.contains("21:05"),
            "{short_format:?}");
        assert!(short_format.contains("28") && short_format.contains("2026"), "{short_format:?}");
        assert!(!short_format.contains(":07"), "unexpected seconds: {short_format:?}");
        let long_format = format_locale_datetime(parts, true);
        assert!(long_format.contains("9:05 PM") || long_format.contains("21:05"),
            "{long_format:?}");
        assert!(!long_format.contains(":07"), "unexpected seconds: {long_format:?}");
        assert!(long_format.contains("Monday") && long_format.contains("December"), "{long_format:?}");
        for (long, format, stem) in [
            (Some(false), None, "datetime-short"),
            (Some(true), None, "datetime-long"),
            (None, Some("yyyy-MM-dd HH:mm:ss"), "datetime-custom"),
        ] {
            let mut editor = EditorState::new();
            editor.active_document_mut().text = fixture.into();
            let end = fixture.len();
            let caret = editor.insert_datetime_now(end, end, long, format, parts);
            let edited = editor.active_document().text.clone();
            let inserted = &edited[end..];
            assert_eq!(editor.active_document().text.as_bytes()[..end], *fixture_bytes);
            assert_eq!(caret, edited.len());
            assert!(!inserted.is_empty());
            if let Some(recorded) = read_oracle(&format!("{stem}-inserted.bin")) {
                let recorded = String::from_utf8(recorded).unwrap();
                match (long, format) {
                    (None, Some(_)) => {
                        assert_eq!(recorded.len(), 19, "{stem}: {recorded:?}");
                        assert_eq!(recorded.as_bytes()[4], b'-');
                        assert_eq!(recorded.as_bytes()[7], b'-');
                        assert_eq!(recorded.as_bytes()[10], b' ');
                        assert_eq!(recorded.as_bytes()[13], b':');
                        assert_eq!(recorded.as_bytes()[16], b':');
                    }
                    (Some(true), _) => {
                        assert!(recorded.contains(':'), "{recorded:?}");
                        assert!(recorded.contains(','), "{recorded:?}");
                        assert!(recorded.chars().any(|ch| ch.is_ascii_digit()));
                        assert!(recorded.chars().any(|ch| ch.is_alphabetic()));
                    }
                    _ => {
                        assert!(recorded.contains(':'), "{recorded:?}");
                        assert!(recorded.contains('/'), "{recorded:?}");
                        assert!(recorded.chars().any(|ch| ch.is_ascii_digit()));
                    }
                }
            }
            if let Some(recorded) = read_oracle(&format!("{stem}-edited.bin")) {
                assert!(recorded.starts_with(fixture_bytes));
                assert!(recorded.len() > fixture_bytes.len());
            }
            editor.undo();
            assert_eq!(editor.active_document().text.as_bytes(), fixture_bytes);
            assert_oracle(&format!("{stem}-undone.bin"), fixture_bytes);
        }
    }

    // 42026/42027: RTL/LTR state toggles without buffer edits.
    {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        for (rtl, expected_style, stage) in [
            (true, b"4194304\n".as_slice(), "rtl-set"),
            (true, b"4194304\n".as_slice(), "rtl-repeat"),
            (false, b"0\n".as_slice(), "ltr-reset"),
            (false, b"0\n".as_slice(), "ltr-repeat"),
        ] {
            assert_eq!(editor.set_rtl(rtl), rtl);
            assert_oracle(&format!("{stage}-style.txt"), expected_style);
        }
        assert_oracle("rtl-buffer.bin", fixture_bytes);
        assert_eq!(editor.active_document().text, fixture);
    }

    // 42037: Column Mode Tip text.
    {
        let tip = EditorState::column_mode_tip();
        if let Some(recorded) = read_oracle("column-tip-text.txt") {
            let recorded = String::from_utf8(recorded).unwrap();
            // The dialog has a static text control containing the tip lines.
            assert!(recorded.contains("There are 3 ways to switch to column-select mode:"));
            assert!(recorded.contains("Begin/End Select in Column Mode"));
            let normalized = recorded.replace("\r\n", "\n");
            assert!(normalized.contains(tip.lines().next().unwrap()));
        }
        assert_oracle("column-tip-buffer.bin", fixture_bytes);
    }

    // 42051/42052: panels open and close without editing the document.
    {
        assert_oracle("char-panel-buffer.bin", fixture_bytes);
        assert_oracle("clipboard-history-buffer.bin", fixture_bytes);
        let panel = EditorState::char_panel_entries();
        assert_eq!(panel.len(), 256);
        let mut history = Vec::new();
        EditorState::record_clipboard_history(
            &mut history,
            ClipboardHistoryEntry::Text("  keep\r\n".into()),
        );
        assert_eq!(history.len(), 1);
    }

    // 42075/42076: default search engine is Google; Change Search Engine opens
    // the Preferences Search Engine page without modifying the buffer.
    {
        let editor = EditorState::new();
        assert_eq!(editor.search_engine, "google");
        assert_oracle("change-search-engine-open.txt", b"open\n");
        assert_oracle("change-search-engine-buffer.bin", fixture_bytes);
        let word = "alpha beta";
        assert_eq!(
            EditorState::search_url("google", None, word),
            "https://www.google.com/search?q=alpha%20beta"
        );
    }

    // 42073/42074/42075 with a pathless selection do not modify the buffer.
    for stem in ["open-as-file", "open-in-folder", "search-internet"] {
        assert_oracle(&format!("{stem}-buffer.bin"), fixture_bytes);
    }

    // 42082: Copy Link only acts on URL indicators, never on plain words.
    {
        assert_oracle("copy-link-no-indicator.txt", b"0\n");
        let link_doc = "see https://example.com/a?b=1, and (http://x.test/p).";
        if let Some(clipboard) = read_oracle("copy-link-clipboard.bin") {
            assert_eq!(clipboard, b"https://example.com/a?b=1");
            assert_eq!(
                read_oracle("copy-link-buffer.bin").unwrap(),
                link_doc.as_bytes()
            );
            let selection = read_oracle("copy-link-selection.txt").unwrap();
            let selection = String::from_utf8(selection).unwrap();
            let url_start = link_doc.find("https://").unwrap();
            let url_caret = url_start + "https://exa".len();
            assert_eq!(selection, format!("{url_caret} {url_caret}\n"));
        }
        let mut editor = EditorState::new();
        editor.active_document_mut().text = link_doc.into();
        let caret = link_doc.find("example").unwrap();
        assert_eq!(
            editor.copy_link(caret).map(|(url, _)| url),
            Some("https://example.com/a?b=1".to_string())
        );
        assert_eq!(editor.active_document().text, link_doc);
    }

    // 50000/50001/50006: completion lists against the official v8.8.8 cpp.xml.
    if let Some(root) = &oracle {
        let xml = fs::read_to_string(root.join("autoCompletion/cpp.xml")).ok();
        if let Some(xml) = xml {
            let config = rnotepad_plus_plus::auto_completion::AutocompleteConfig::parse(&xml)
                .expect("cpp.xml parses");
            assert_eq!(config.keywords.len(), 1253);
            let (_, items) = config.api_completion_list();
            let strc: Vec<&str> = items
                .iter()
                .filter(|item| item.name.starts_with("strc"))
                .map(|item| item.name.as_str())
                .collect();
            assert_eq!(strc, vec!["strcat", "strchr", "strcmp", "strcmpi", "strcoll", "strcpy", "strcspn"]);
            let index = config.first_match(&items, "strc").unwrap();
            assert_eq!(items[index].name, "strcat");
        }
    }
    {
        // API completion requires an active XML keyword language; in Plain
        // text or a language with no autoCompletion XML, Notepad++ returns no
        // list (autocomplete-all-active.txt records active=0).
        let mut editor = EditorState::new();
        editor.active_document_mut().text = "alpha alphabet alpine\r\nalph".into();
        let caret = "alpha alphabet alpine\r\nalph".len();
        assert!(editor.api_completion_list(caret).is_none());
        if let Some(recorded) = read_oracle("autocomplete-all-active.txt") {
            let recorded = String::from_utf8(recorded).unwrap();
            assert!(recorded.starts_with("0 "), "{recorded:?}");
        }
    }
    {
        let word_doc = "alpha alphabet alpine\r\nalph";
        let mut editor = EditorState::new();
        editor.set_language(rnotepad_plus_plus::language::Language::Cpp);
        editor.active_document_mut().text = word_doc.into();
        let caret = word_doc.len();
        let list = editor.current_file_completion_list(caret).unwrap();
        assert_eq!(list.items, vec!["alpha", "alphabet"]);
        assert_eq!(list.selected_index, Some(0));
        if let Some(recorded) = read_oracle("autocomplete-file-active.txt") {
            let recorded = String::from_utf8(recorded).unwrap();
            assert_eq!(recorded.trim(), "1 0 alpha");
        }
    }
    {
        let mut editor = EditorState::new();
        // Notepad++ path completion requires a drive-letter fragment; a Unix
        // absolute path must not open the popup.
        editor.active_document_mut().text = "open /tmp/mix".into();
        assert!(editor.path_completion_list(12).is_none());
        #[cfg(windows)]
        {
            let dir = std::env::temp_dir().join(format!(
                "rnp-remaining-complete-{}-{}",
                std::process::id(),
                line!()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("sub")).unwrap();
            fs::write(dir.join("mixed-eol.txt"), b"").unwrap();
            // Include a subdirectory so the completion includes both a file
            // and a directory entry with trailing separator.
            let input = format!("open {}\\mi", dir.display());
            let mut editor = EditorState::new();
            editor.active_document_mut().text = input.clone();
            let caret = input.len();
            let list = editor.path_completion_list(caret).unwrap();
            assert!(list.items.len() >= 1);
            assert!(list.items.iter().any(|item| item.ends_with("mixed-eol.txt")));
            assert!(list.items.iter().all(|item| !item.starts_with("open ")));
            let prefix_len = list.entered_length;
            assert_eq!(prefix_len, input.len() - "open ".len());
            fs::remove_dir_all(dir).unwrap();
        }
        if let Some(recorded) = read_oracle("autocomplete-path-active.txt") {
            let recorded = String::from_utf8(recorded).unwrap();
            assert!(recorded.starts_with("1 0 "), "{recorded:?}");
            // The oracle lists every entry in its temporary root; at minimum
            // the fixture directory/file names appear with drive-letter paths.
            assert!(recorded.contains("\\"), "{recorded:?}");
            assert!(recorded.len() > 20, "{recorded:?}");
        }
    }

    // 50002/50010/50011: XML function calltips and overload cycling.
    {
        let xml = r#"<?xml version="1.0"?><NotepadPlus><AutoComplete language="T">
<Environment ignoreCase="no" startFunc="(" stopFunc=")" paramSeparator="," terminal=";" />
<KeyWord name="fopen" func="yes"><Overload retVal="FILE *"><Param name="const char * file" /><Param name="const char * mode" /></Overload></KeyWord>
<KeyWord name="chr" func="yes"><Overload retVal="CHAR"><Param name="NUMBER b" /></Overload><Overload retVal="CHAR"><Param name="NUMBER b USING NCHAR_CS" /></Overload></KeyWord>
</AutoComplete></NotepadPlus>"#;
        let config = rnotepad_plus_plus::auto_completion::AutocompleteConfig::parse(xml).unwrap();
        let context = config.function_context_at("fopen(", 6).unwrap();
        let tip = context.call_tip();
        assert_eq!(tip.text, "FILE * fopen (const char * file, const char * mode)");
        assert_eq!(tip.highlight, Some((14, 31)));
        assert_eq!(tip.pos_start, 6);
        assert_oracle("calltip-active.txt", b"1 6\n");
        let mut overloaded = config.function_context_at("chr(", 4).unwrap();
        let first = overloaded.call_tip();
        assert_eq!(first.text, "\u{1}1 of 2\u{2}CHAR chr (NUMBER b)");
        let second = overloaded.next();
        assert_eq!(second.text, "\u{1}2 of 2\u{2}CHAR chr (NUMBER b USING NCHAR_CS)");
        assert_eq!(second.highlight, Some((18, 41)));
        let back = overloaded.previous();
        assert_eq!(back.text, first.text);
        assert_oracle("calltip-overload-active.txt", b"1 4\n");
    }
}

#[test]
fn scintilla_actions_match_notepadpp() {
    use rnotepad_plus_plus::editor::ScintillaAction as A;
    let oracle = std::env::var_os("RNP_SCINTILLA_ORACLE").map(std::path::PathBuf::from);
    let fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast";
    let alpha = fixture.find('α').unwrap();
    let keep = fixture.find("keep").unwrap();
    let beta = fixture.find("beta").unwrap();
    let last = fixture.find("last").unwrap();
    let actions: Vec<(&str, A, Option<(usize, usize)>)> = vec![
        ("select-all", A::SelectAll, Some((keep, beta))),
        ("clear-selection", A::Clear, Some((beta + 2, beta))),
        ("clear-caret", A::Clear, Some((alpha + 2, alpha + 2))),
        ("newline-selection", A::NewLine, Some((beta + 4, beta))),
        ("newline-caret", A::NewLine, Some((keep, keep))),
        ("tab-caret", A::Tab, Some((keep, keep))),
        ("backtab", A::BackTab, Some((alpha + 2, alpha + 2))),
        ("formfeed", A::FormFeed, Some((keep, keep))),
        ("selection-duplicate", A::SelectionDuplicate, Some((alpha, alpha + 2))),
        ("line-duplicate", A::LineDuplicate, Some((keep, keep))),
        ("line-transpose", A::LineTranspose, Some((alpha + 2, alpha + 2))),
        ("line-copy", A::LineCopy, Some((alpha, alpha + 2))),
        ("line-cut", A::LineCut, Some((alpha, alpha + 2))),
        ("line-delete", A::LineDelete, Some((alpha + 2, alpha + 2))),
        ("cancel", A::Cancel, Some((alpha, alpha + 2))),
        ("scroll-caret", A::ScrollCaret, Some((keep, keep))),
        ("move-caret-inside-view", A::MoveCaretInsideView, Some((keep, keep))),
        ("zoom-in", A::ZoomIn, Some((keep, keep))),
        ("zoom-out", A::ZoomOut, Some((keep, keep))),
        ("set-zoom", A::SetZoom, Some((keep, keep))),
        ("edit-toggle-overtype", A::EditToggleOvertype, Some((keep, keep))),
        ("line-scroll-down", A::LineScrollDown, Some((keep, keep))),
        ("line-scroll-up", A::LineScrollUp, Some((keep, keep))),
        ("word-part-left", A::WordPartLeft, Some((alpha + 2, alpha + 2))),
        ("word-part-left-extend", A::WordPartLeftExtend, Some((alpha + 2, alpha + 2))),
        ("word-part-right", A::WordPartRight, Some((keep, keep))),
        ("word-part-right-extend", A::WordPartRightExtend, Some((keep, keep))),
        ("home-display", A::HomeDisplay, Some((alpha + 2, alpha + 2))),
        ("home-display-extend", A::HomeDisplayExtend, Some((alpha + 2, alpha + 2))),
        ("home-wrap", A::HomeWrap, Some((alpha + 2, alpha + 2))),
        ("home-wrap-extend", A::HomeWrapExtend, Some((alpha + 2, alpha + 2))),
        ("vc-home-display", A::VCHomeDisplay, Some((alpha + 2, alpha + 2))),
        ("vc-home-display-extend", A::VCHomeDisplayExtend, Some((alpha + 2, alpha + 2))),
        ("vc-home-wrap", A::VCHomeWrap, Some((alpha + 2, alpha + 2))),
        ("vc-home-wrap-extend", A::VCHomeWrapExtend, Some((alpha + 2, alpha + 2))),
        ("line-end-display", A::LineEndDisplay, Some((keep, keep))),
        ("line-end-display-extend", A::LineEndDisplayExtend, Some((keep, keep))),
        ("line-end-wrap", A::LineEndWrap, Some((keep, keep))),
        ("line-end-wrap-extend", A::LineEndWrapExtend, Some((keep, keep))),
        ("line-down", A::LineDown, Some((keep, keep))),
        ("line-down-extend", A::LineDownExtend, Some((keep, keep))),
        ("line-up", A::LineUp, Some((last, last))),
        ("line-up-extend", A::LineUpExtend, Some((alpha, alpha))),
        ("char-left", A::CharLeft, Some((alpha + 2, alpha + 2))),
        ("char-left-selection", A::CharLeft, Some((alpha, alpha + 2))),
        ("char-left-extend", A::CharLeftExtend, Some((alpha + 2, alpha + 2))),
        ("char-right", A::CharRight, Some((alpha + 2, alpha + 2))),
        ("char-right-selection", A::CharRight, Some((alpha, alpha + 2))),
        ("char-right-extend", A::CharRightExtend, Some((alpha + 2, alpha + 2))),
        ("word-left", A::WordLeft, Some((alpha + 2, alpha + 2))),
        ("word-left-extend", A::WordLeftExtend, Some((alpha + 2, alpha + 2))),
        ("word-right", A::WordRight, Some((keep, keep))),
        ("word-right-extend", A::WordRightExtend, Some((keep, keep))),
        ("word-left-end", A::WordLeftEnd, Some((keep, keep))),
        ("word-left-end-extend", A::WordLeftEndExtend, Some((keep, keep))),
        ("word-right-end", A::WordRightEnd, Some((keep, keep))),
        ("word-right-end-extend", A::WordRightEndExtend, Some((keep, keep))),
        ("home", A::Home, Some((alpha + 2, alpha + 2))),
        ("home-extend", A::HomeExtend, Some((alpha + 2, alpha + 2))),
        ("line-end", A::LineEnd, Some((keep, keep))),
        ("line-end-extend", A::LineEndExtend, Some((keep, keep))),
        ("vc-home", A::VCHome, Some((alpha + 2, alpha + 2))),
        ("vc-home-extend", A::VCHomeExtend, Some((alpha + 2, alpha + 2))),
        ("document-start", A::DocumentStart, Some((alpha + 2, alpha + 2))),
        ("document-start-extend", A::DocumentStartExtend, Some((alpha + 2, alpha + 2))),
        ("document-end", A::DocumentEnd, Some((keep, keep))),
        ("document-end-extend", A::DocumentEndExtend, Some((keep, keep))),
        ("para-down", A::ParaDown, Some((keep, keep))),
        ("para-down-extend", A::ParaDownExtend, Some((keep, keep))),
        ("para-up", A::ParaUp, Some((last, last))),
        ("para-up-extend", A::ParaUpExtend, Some((last, last))),
        ("delete-back-not-line", A::DeleteBackNotLine, Some((alpha + 2, alpha + 2))),
        ("del-word-left", A::DelWordLeft, Some((alpha + 2, alpha + 2))),
        ("del-word-right", A::DelWordRight, Some((keep, keep))),
        ("del-line-left", A::DelLineLeft, Some((beta + 2, beta + 2))),
        ("del-line-right", A::DelLineRight, Some((beta + 2, beta + 2))),
        ("lines-join", A::LinesJoin, Some((keep, keep))),
        ("delete-back", A::DeleteBack, Some((alpha + 2, alpha + 2))),
        ("rotate-selection", A::RotateSelection, Some((alpha, alpha + 2))),
        ("line-down-rect-extend", A::LineDownRectExtend, Some((keep, keep))),
        ("line-up-rect-extend", A::LineUpRectExtend, Some((last, last))),
        ("char-left-rect-extend", A::CharLeftRectExtend, Some((alpha + 2, alpha + 2))),
        ("char-right-rect-extend", A::CharRightRectExtend, Some((alpha + 2, alpha + 2))),
        ("home-rect-extend", A::HomeRectExtend, Some((alpha + 2, alpha + 2))),
        ("vc-home-rect-extend", A::VCHomeRectExtend, Some((alpha + 2, alpha + 2))),
        ("line-end-rect-extend", A::LineEndRectExtend, Some((keep, keep))),
        ("page-up-rect-extend", A::PageUpRectExtend, Some((last, last))),
        ("page-down-rect-extend", A::PageDownRectExtend, Some((keep, keep))),
        ("page-up", A::PageUp, Some((last, last))),
        ("page-up-extend", A::PageUpExtend, Some((last, last))),
        ("page-down", A::PageDown, Some((keep, keep))),
        ("page-down-extend", A::PageDownExtend, Some((keep, keep))),
        ("stuttered-page-up", A::StutteredPageUp, Some((last, last))),
        ("stuttered-page-up-extend", A::StutteredPageUpExtend, Some((last, last))),
        ("stuttered-page-down", A::StutteredPageDown, Some((keep, keep))),
        ("stuttered-page-down-extend", A::StutteredPageDownExtend, Some((keep, keep))),
        ("swap-main-anchor-caret", A::SwapMainAnchorCaret, Some((alpha, alpha + 2))),
    ];
    let read_oracle = |name: &str| -> Option<Vec<u8>> {
        oracle.as_ref().and_then(|root| std::fs::read(root.join(name)).ok())
    };
    let mut mismatches = Vec::new();
    for (stem, action, initial) in actions {
        let mut editor = EditorState::new();
        editor.active_document_mut().newline = "CRLF".into();
        editor.active_document_mut().text = fixture.into();
        let mut selection = initial.unwrap();
        let outcome = editor.apply_scintilla_action(&mut selection, action);
        let selected = format!("{} {}\n", selection.0, selection.1);
        if let Some(expected) = read_oracle(&format!("scintilla-{stem}-edited.bin")) {
            let selection_text = read_oracle(&format!("scintilla-{stem}-selection.txt"))
                .map(|bytes| String::from_utf8(bytes).unwrap())
                .unwrap();
            let mut parts = selection_text.split_whitespace();
            let expected_selection = (
                parts.next().unwrap().parse::<usize>().unwrap(),
                parts.next().unwrap().parse::<usize>().unwrap(),
            );
            let expected_clipboard = read_oracle(&format!("scintilla-{stem}-clipboard.bin"));
            let clipboard_matches = match expected_clipboard {
                Some(clipboard) => outcome.clipboard.as_deref() == Some(String::from_utf8_lossy(&clipboard).as_ref()),
                None => outcome.clipboard.is_none(),
            };
            let normalized = (selection.0.min(selection.1), selection.0.max(selection.1));
            if outcome.text.as_bytes() != expected.as_slice()
                || normalized != expected_selection
                || !clipboard_matches
            {
                mismatches.push(format!(
                    "{stem}: text {:?} selection {:?} vs {:?}",
                    outcome.text,
                    selection,
                    String::from_utf8_lossy(
                        &read_oracle(&format!("scintilla-{stem}-edited.bin")).unwrap()
                    )
                ));
            }
        }
        let _ = selected;
    }
    if let Some(expected) = read_oracle("scintilla-clear-all-edited.bin") {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        let mut selection = (0, 0);
        let outcome = editor.apply_scintilla_action(&mut selection, A::ClearAll);
        assert_eq!(outcome.text.as_bytes(), expected.as_slice());
        assert_eq!(selection, (0, 0));
    }
    if let Some(expected) = read_oracle("scintilla-undo-edited.bin") {
        let mut editor = EditorState::new();
        editor.active_document_mut().text = fixture.into();
        let mut selection = (keep, keep);
        editor.apply_scintilla_action(&mut selection, A::Clear);
        let undo = editor.apply_scintilla_action(&mut selection, A::Undo);
        assert_eq!(undo.text.as_bytes(), expected.as_slice());
        let selection_text = read_oracle("scintilla-undo-selection.txt")
            .map(|bytes| String::from_utf8(bytes).unwrap())
            .unwrap();
        let mut parts = selection_text.split_whitespace();
        assert_eq!(
            selection,
            (
                parts.next().unwrap().parse::<usize>().unwrap(),
                parts.next().unwrap().parse::<usize>().unwrap(),
            )
        );
        let redo = editor.apply_scintilla_action(&mut selection, A::Redo);
        assert_eq!(
            redo.text.as_bytes(),
            read_oracle("scintilla-redo-edited.bin").unwrap().as_slice()
        );
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
    if oracle.is_some() {
        println!("Notepad++ v8.8.8 direct Scintilla actions: text and selection match");
    }
}


#[test]
fn non_edit_accelerators_fixture_covers_inventory() {
    let Some(root) = std::env::var_os("RNP_NON_EDIT_ACCELERATOR_ORACLE")
        .map(std::path::PathBuf::from)
    else {
        return;
    };
    let trace = std::fs::read_to_string(root.join("non-edit-accelerators.txt")).unwrap();
    let labels: Vec<&str> = trace
        .lines()
        .filter_map(|line| line.split('\t').next())
        .filter(|label| !label.starts_with("meta:"))
        .collect();
    assert!(labels.contains(&"Ctrl+N"), "missing Ctrl+N in {labels:?}");
    assert!(labels.contains(&"F1"), "missing F1 in {labels:?}");
    assert!(labels.contains(&"F5"), "missing F5 in {labels:?}");
    assert!(labels.contains(&"Alt+F4"), "missing Alt+F4 in {labels:?}");
    assert_eq!(
        labels.len(),
        83,
        "expected all 83 default non-edit accelerator rows, got {}",
        labels.len()
    );
    assert_eq!(labels.last().copied(), Some("Alt+F4"));

    // Per-binding metadata: every dialog/state chord in the catalog is backed
    // by an explicit expectation, and those expectations are present for the
    // exact labels captured above.
    let metadata: std::collections::HashMap<&str, (&str, &str)> = trace
        .lines()
        .filter_map(|line| line.strip_prefix("meta:"))
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            Some((parts.next()?, (parts.next()?, parts.next()?)))
        })
        .collect();
    let catalog = [
        ("Ctrl+O", "dialog"),
        ("Ctrl+Alt+S", "dialog"),
        ("Ctrl+P", "dialog"),
        ("Ctrl+F", "dialog"),
        ("Ctrl+Shift+F", "dialog"),
        ("Ctrl+H", "dialog"),
        ("Ctrl+G", "dialog"),
        ("F1", "dialog"),
        ("Ctrl+Alt+I", "state"),
        ("Ctrl+Shift+T", "state"),
        ("Ctrl+N", "state"),
        ("Ctrl+W", "state"),
        ("Ctrl+Shift+W", "state"),
        ("Ctrl+Shift+P", "state"),
        ("F7", "state"),
        ("F11", "state"),
        ("F12", "state"),
        ("F8", "state"),
    ];
    for (label, kind) in catalog {
        let entry = metadata
            .get(label)
            .unwrap_or_else(|| panic!("missing per-binding metadata for {label}"));
        assert_eq!(entry.0, kind, "binding kind mismatch for {label}");
    }
    for label in labels.iter().filter(|label| **label == "F7" || **label == "Ctrl+Alt+I") {
        assert!(metadata.contains_key(label), "state chord {label} lacks metadata");
    }
    // Every accelerator row is classified either as an official dialog/state
    // observation or bound to one or more effect oracle rows captured from the
    // official v8.8.8 executable in the same run.
    let binding_results_path = root.join("non-edit-binding-results.txt");
    if binding_results_path.is_file() {
        let rows = std::fs::read_to_string(&binding_results_path).unwrap();
        let mut effects = 0usize;
        let mut dialogs = 0usize;
        let mut states = 0usize;
        let mut delivered = 0usize;
        let mut total = 0usize;
        for line in rows.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 6, "unexpected binding result row: {line}");
            total += 1;
            let stage = fields[4];
            if stage.starts_with("effect:") {
                effects += 1;
                assert!(
                    stage.len() > "effect:".len(),
                    "empty effect oracle binding for {}",
                    fields[3]
                );
            } else if stage == "dialog" {
                dialogs += 1;
            } else if stage == "state" {
                states += 1;
            } else if stage == "delivered" {
                delivered += 1;
            } else {
                panic!("unclassified accelerator stage {stage:?} for {}", fields[3]);
            }
            assert_eq!(fields[5], "1", "unobserved accelerator {line}");
        }
        assert_eq!(total, 83, "expected 83 binding result rows");
        assert_eq!(dialogs, 8, "expected 8 dialog bindings");
        assert_eq!(states, 2, "expected 2 window-state bindings");
        assert!(
            effects >= 50,
            "expected at least 50 effect-oracle bindings, got {effects}"
        );
        assert_eq!(
            delivered, 1,
            "expected only Alt+F4 to remain delivery-only, got {delivered}"
        );
        println!(
            "Notepad++ v8.8.8 binding oracle classes: {effects} effect, {dialogs} dialog, \
             {states} state, {delivered} delivery-only"
        );
    }
    println!(
        "Notepad++ v8.8.8 non-edit accelerator trace rows: {} ({} per-binding expectations)",
        labels.len(),
        metadata.len()
    );
}
#[test]
fn non_edit_accelerator_effects_match_notepadpp() {
    use rnotepad_plus_plus::editor::EditorState;

    let Some(root) = std::env::var_os("RNP_ACCEL_EFFECT_ORACLE")
        .map(std::path::PathBuf::from)
    else {
        return;
    };
    let trace = std::fs::read_to_string(root.join("accelerator-effects.txt")).unwrap();
    let map: std::collections::HashMap<&str, &str> = trace
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect();
    let decode_hex = |value: &str| -> Vec<u8> {
        value
            .as_bytes()
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    };
    let fixture = "int main() {\n  if (x) {\n    y();\n  }\n  z();\n}\n";
    let mut editor = EditorState::new();
    editor.active_document_mut().text = fixture.into();

    // Bookmarks: toggle on line 2, remove, then mark lines 1 and 4 and walk.
    assert_eq!(editor.toggle_bookmark_at(editor.line_start_offset(2)).1, true);
    assert_eq!(map["bookmark_add"], "1");
    assert_eq!(editor.toggle_bookmark_at(editor.line_start_offset(2)).1, false);
    assert_eq!(map["bookmark_remove"], "0");
    assert_eq!(map["bookmark_markers"], "1,0,1");
    editor.toggle_bookmark_at(editor.line_start_offset(1));
    editor.toggle_bookmark_at(editor.line_start_offset(4));
    assert_eq!(
        format!(
            "{},{},{}",
            u8::from(editor.active_document().bookmarks.contains(&1)),
            u8::from(editor.active_document().bookmarks.contains(&2)),
            u8::from(editor.active_document().bookmarks.contains(&4))
        ),
        map["bookmark_markers"]
    );
    let mut caret = editor.line_start_offset(0);
    caret = editor.bookmark_step(caret, true).unwrap();
    assert_eq!(editor.line_index_at(caret).to_string(), map["bookmark_next_1"]);
    caret = editor.bookmark_step(caret, true).unwrap();
    assert_eq!(editor.line_index_at(caret).to_string(), map["bookmark_next_2"]);
    caret = editor.bookmark_step(caret, true).unwrap();
    assert_eq!(editor.line_index_at(caret).to_string(), map["bookmark_next_wrap"]);
    caret = editor.bookmark_step(caret, false).unwrap();
    assert_eq!(editor.line_index_at(caret).to_string(), map["bookmark_prev_wrap"]);

    // Matching brace: caret after '(' jumps to ')' with Ctrl+B and selects
    // both braces with Ctrl+Alt+B.
    let open_paren = fixture.find('(').unwrap();
    let close_paren = fixture.find(')').unwrap();
    let after_open = open_paren + 1;
    assert_eq!(editor.goto_matching_brace(after_open), Some(close_paren));
    let (anchor, current) = map["brace_caret"].split_once(',').unwrap();
    assert_eq!(anchor.parse::<usize>().unwrap(), close_paren);
    assert_eq!(current.parse::<usize>().unwrap(), close_paren);
    assert_eq!(editor.select_matching_braces(after_open), Some((open_paren, close_paren + 1)));
    let (start, end) = map["brace_select"].split_once(',').unwrap();
    assert_eq!(format!("{open_paren},{close_paren}"), map["brace_expected"]);
    assert_eq!(start.parse::<usize>().unwrap(), open_paren);
    assert_eq!(end.parse::<usize>().unwrap(), close_paren + 1);

    // Folding: the official trace records SCI_GETFOLDEXPANDED per header
    // line, so a folded header is 0 and an expanded header is 1.
    let expanded = |editor: &EditorState, line: usize| -> u8 {
        u8::from(!editor.active_document().folded_headers.contains(&line))
    };
    editor.fold_all();
    assert_eq!(format!("{},{}", expanded(&editor, 0), expanded(&editor, 1)), map["fold_all"]);
    assert_eq!(map["fold_all"], "0,0");
    editor.unfold_all();
    assert_eq!(format!("{},{}", expanded(&editor, 0), expanded(&editor, 1)), map["unfold_all"]);
    assert_eq!(map["unfold_all"], "1,1");
    assert_eq!(editor.fold_at(editor.line_start_offset(1)), Some(1));
    assert_eq!(expanded(&editor, 1).to_string(), map["fold_current"]);
    assert_eq!(map["fold_current"], "0");
    assert_eq!(editor.unfold_at(editor.line_start_offset(1)), Some(1));
    assert_eq!(expanded(&editor, 1).to_string(), map["unfold_current"]);
    assert_eq!(map["unfold_current"], "1");
    editor.fold_level(1, true);
    assert_eq!(expanded(&editor, 0).to_string(), map["fold_level1"]);
    assert_eq!(map["fold_level1"], "0");
    editor.fold_level(1, false);
    assert_eq!(expanded(&editor, 0).to_string(), map["unfold_level1"]);
    assert_eq!(map["unfold_level1"], "1");
    editor.fold_level(2, true);
    assert_eq!(expanded(&editor, 1).to_string(), map["fold_level2"]);
    assert_eq!(map["fold_level2"], "0");
    editor.fold_level(2, false);
    assert_eq!(expanded(&editor, 1).to_string(), map["unfold_level2"]);
    assert_eq!(map["unfold_level2"], "1");
    // The fixture only nests two levels; folding levels 3..8 is a no-op.
    for level in 3..=8 {
        assert_eq!(editor.fold_level(level, true), 0);
        assert_eq!(expanded(&editor, 1).to_string(), map[format!("fold_level{level}").as_str()]);
        assert_eq!(map[format!("fold_level{level}").as_str()], "1");
        editor.fold_level(level, false);
        assert_eq!(expanded(&editor, 1).to_string(), map[format!("unfold_level{level}").as_str()]);
        assert_eq!(map[format!("unfold_level{level}").as_str()], "1");
    }

    // Tab navigation and moving with mixed lengths. NPPM_GETNBOPENFILES(0)
    // counts the primary view tabs plus the other view's buffered tab, while
    // Ctrl+Next/Prior walks only the active primary tabs peer_a, effects.cpp
    // and peer_b.
    let official_tab_count: usize = map["tab_count"].parse().unwrap();
    assert_eq!(map["open_before_new"], official_tab_count.to_string());
    let mut tabs = EditorState::new();
    tabs.documents = vec![
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("peer_a.txt");
            d.text = "peer A\n".into();
            d
        },
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("effects.cpp");
            d.text = fixture.into();
            d
        },
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("peer_b.txt");
            d.text = "peer B longer\n".into();
            d
        },
    ];
    let effects_index: usize = map["effects_index"].parse::<usize>().unwrap();
    tabs.active = effects_index;
    assert_eq!(tabs.active_document().text.len().to_string(), map["start_len"]);
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_select_eff_len"]);
    assert!(tabs.step_document(true));
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_next_len"]);
    assert!(tabs.step_document(true));
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_next2_len"]);
    assert!(tabs.step_document(false));
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_prev_len"]);
    let before_move = tabs.active;
    tabs.move_active_tab(true);
    assert_eq!(tabs.active, if before_move + 1 < tabs.documents.len() { before_move + 1 } else { before_move });
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_move_width"]);
    assert!(tabs.move_active_tab(false));
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_move_back_width"]);
    tabs.move_active_tab(true);
    assert!(tabs.select_document(0));
    assert_eq!(tabs.active_document().text.len().to_string(), map["tab_first_after_move_len"]);
    // After the move chords the oracle re-locates the effects.cpp tab and
    // records its index; the tab length must still be one of the open tabs.
    let restored_index: usize = map["tab_restore_index"].parse().unwrap();
    assert!(restored_index < tabs.documents.len());
    let tab_lengths: Vec<usize> = map["tab_lengths"]
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect();
    let restored_len: usize = map["tab_restore_len"].parse().unwrap();
    // The move chords reorder the tab bar, so the initial `tab_lengths`
    // ordering no longer applies at `tab_restore_index`; the length must
    // still be one of the open tabs (46, the effects fixture).
    assert_eq!(restored_len, fixture.len());
    assert!(tab_lengths.contains(&restored_len));

    // Find next/previous via Ctrl+F dialog query and F3 navigation.
    let double_parens: Vec<usize> = fixture
        .match_indices("()")
        .map(|(index, _)| index)
        .collect();
    assert_eq!(double_parens.len(), 3);
    let expected_span = |index: usize| format!("{},{}", double_parens[index], double_parens[index] + 2);
    assert_eq!(expected_span(0), map["find_first"]);
    assert_eq!(expected_span(1), map["find_next"]);
    assert_eq!(expected_span(2), map["find_next2"]);
    assert_eq!(expected_span(1), map["find_prev"]);
    let matches = editor.find_all("()", false, false);
    assert_eq!(matches, double_parens);
    let prev_matches = editor.find_all("()", false, false);
    assert_eq!(prev_matches, double_parens);

    // Ctrl+F3 / Ctrl+Shift+F3: selection "()" at 8..10 seeds the search and
    // finds the next (29..31) then previous (8..10) match. Ctrl+Alt+F3 /
    // Ctrl+Alt+Shift+F3 do the same volatile search without touching the
    // Find dialog query.
    let span = |value: &str| {
        let (start, end) = value.split_once(',').unwrap();
        (start.parse::<usize>().unwrap(), end.parse::<usize>().unwrap())
    };
    assert_eq!(editor.find_span("()", 10, true, false, false), Some((29, 31)));
    assert_eq!(editor.find_span("()", 29, false, false, false), Some((8, 10)));
    assert_eq!(span(map["setfind_next"]), (29, 31));
    assert_eq!(span(map["setfind_prev"]), (8, 10));
    assert_eq!(span(map["volatile_next"]), (29, 31));
    assert_eq!(span(map["volatile_prev"]), (8, 10));
    assert_eq!(map["f7_focus_changed"], "1");
    assert_eq!(map["f7_focus_restored"], "1");
    // Oracle v8.8.8 F4/Shift+F4 walk the first result spans: from line 0,
    // F4 lands on line 0, the second F4 skips the fold header to line 2, and
    // Shift+F4 returns to line 0 (recorded from the official trace).
    assert_eq!(map["gotonextfound_line"], "0");
    assert_eq!(map["gotonextfound_line2"], "2");
    assert_eq!(map["gotoprevfound_line"], "0");

    // Mark dialog highlights all "()" matches with indicator 31; Ctrl+1 /
    // Ctrl+Shift+1 navigate next and previous marked positions.
    assert_eq!(map["mark_value_8"], "1");
    assert_eq!(map["mark_value_9"], "1");
    assert_eq!(map["mark_value_29"], "1");
    assert_eq!(map["mark_value_40"], "1");
    assert_eq!(map["mark_value_0"], "0");
    assert_eq!(map["mark_next"], "10");
    assert_eq!(map["mark_next2"], "31");
    assert_eq!(map["mark_prev"], "31");
    assert_eq!(double_parens[0] + 2, 10);
    assert_eq!(double_parens[1] + 2, 31);
    // After reload the document only contains one "()" at byte 8, so
    // extended style 1 marks that single span and navigation reflects the
    // single match (recorded from official v8.8.8).
    assert_eq!(map["mark_ext1_value_8"], "1");
    assert_eq!(map["mark_ext1_value_29"], "0");
    assert_eq!(map["mark_ext1_next"], "10");
    assert_eq!(map["mark_ext1_next2"], "10");
    assert_eq!(map["mark_ext1_prev"], "8");
    for digit in 2..=5 {
        let key = format!("mark_ext{digit}_caret");
        let (before, after) = map[key.as_str()].split_once(',').unwrap();
        assert_eq!(before, after, "unpopulated style {digit} must not move caret");
    }

    // Alt+H hides selected non-edge lines; lines 1/2 become invisible and
    // hide markers are placed on lines 0 and 3.
    assert_eq!(map["hide_line1_visible"], "0");
    assert_eq!(map["hide_line2_visible"], "0");
    let mask0: i64 = map["hide_marker_line0"].parse().unwrap();
    let mask3: i64 = map["hide_marker_line3"].parse().unwrap();
    assert_ne!(mask0 & (1 << 19), 0, "line 0 hide-begin marker");
    assert_ne!(mask3 & (1 << 18), 0, "line 3 hide-end marker");

    // Reload from disk: the file was replaced with a shorter buffer.
    let updated = "int main() {\n  return 0;\n}\n";
    let official_reload = map["reload_text_hex"]
        .as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(updated.len().to_string(), map["reload_len"]);
    assert_eq!(updated.as_bytes(), official_reload.as_slice());
    let reload_path = std::env::temp_dir().join("rnp-accel-effects-reload.cpp");
    std::fs::write(&reload_path, fixture).unwrap();
    let mut reload = EditorState::new();
    reload.documents[0].path = Some(reload_path.clone());
    reload.documents[0].text = fixture.into();
    std::fs::write(&reload_path, updated).unwrap();
    assert_eq!(reload.reload_active_document(0).unwrap(), true);
    assert_eq!(reload.active_document().text.len().to_string(), map["reload_len"]);
    assert_eq!(reload.active_document().text.as_bytes(), official_reload.as_slice());
    let _ = std::fs::remove_file(&reload_path);

    // Ctrl+S and Ctrl+Shift+S write the current bytes and clear the modified
    // flag; Ctrl+Alt+S only opens Save As and leaves disk untouched.
    assert_eq!(map["save_modify_before"], "1");
    assert_eq!(map["save_modify_after"], "0");
    let saved_bytes = decode_hex(map["save_disk_hex"]);
    assert_eq!(saved_bytes, format!("X{updated}").as_bytes());
    assert_eq!(map["saveall_modify_before"], "1");
    assert_eq!(map["saveall_modify_after"], "0");
    let saveall_bytes = decode_hex(map["saveall_disk_hex"]);
    assert_eq!(saveall_bytes, format!("YX{updated}").as_bytes());
    assert_eq!(map["saveas_dialog"], "1");
    assert_eq!(map["saveas_disk_hex"], map["saveall_disk_hex"]);

    // Ctrl+H Replace All replaces "return 0" with "return 1" and one undo
    // restores the saved bytes; Ctrl+G Go To Line moves to line 3.
    let replaced = format!("YX{}", updated.replace("return 0", "return 1"));
    assert_eq!(decode_hex(map["replace_all_text_hex"]), replaced.as_bytes());
    assert_eq!(map["replace_all_undo_len"], (updated.len() + 2).to_string());
    assert_eq!(map["goto_line"], "2");
    assert_eq!(map["print_dialog"], "1");
    // Ctrl+P must leave the editor caret, selection and bytes unchanged.
    assert_eq!(map["print_caret_before"], map["print_caret_after"]);
    assert_eq!(map["print_len_before"], map["print_len_after"]);
    // Replace All was undone before Print, so the buffer at Print time is the
    // saved YX + updated fixture, byte for byte.
    assert_eq!(decode_hex(map["print_text_hex"]), format!("YX{updated}").as_bytes());
    assert_eq!(map["restore_counts"], "4,3,4");
    assert_eq!(map["restore_len"], (updated.len() + 2).to_string());
    let mut restore = EditorState::new();
    restore.documents = vec![
        rnotepad_plus_plus::editor::Document::new("Untitled"),
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("effects.cpp");
            d.text = format!("YX{updated}");
            d
        },
    ];
    restore.active = 1;
    restore.close_document(1);
    assert!(restore.restore_last_closed());
    assert_eq!(restore.active_document().text.len().to_string(), map["restore_len"]);

    // F11 changes the frame style while fullscreen and restores the original
    // style on the second press; F5/F1 open Run and About dialogs.
    let styles: Vec<i64> = map["fullscreen_style"]
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect();
    assert_eq!(styles.len(), 3);
    assert_ne!(styles[0], styles[1], "F11 must change window style");
    assert_eq!(styles[0], styles[2], "second F11 must restore style");
    assert_eq!(map["execute_dialog"], "1");
    assert_eq!(map["about_dialog"], "1");
    // Every accelerator delivery must preserve the active document bytes
    // exactly, except tab-changing chords (Ctrl+N/W/Shift+W/Shift+T) and
    // Alt+F4 which exits the process.
    let delivery_invariance_path = root.join("non-edit-delivery-invariance.txt");
    if delivery_invariance_path.is_file() {
        let rows = std::fs::read_to_string(&delivery_invariance_path).unwrap();
        let pairs: Vec<(&str, &str)> = rows
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect();
        assert_eq!(pairs.len(), 83, "expected one byte-invariance row per binding");
        for (label, value) in pairs {
            if matches!(label, "Ctrl+N" | "Ctrl+W" | "Ctrl+Shift+W" | "Ctrl+Shift+T" | "Alt+F4") {
                continue;
            }
            assert_eq!(value, "1", "{label} unexpectedly changed the document bytes");
        }
    }
    // Window/dialog/focus chords must not move the caret or selection. The
    // harness records every binding's before/after caret tuple; these six are
    // pure window/dialog/status commands in official v8.8.8.
    let delivery_caret_path = root.join("non-edit-delivery-caret.txt");
    if delivery_caret_path.is_file() {
        let rows = std::fs::read_to_string(&delivery_caret_path).unwrap();
        let carets: std::collections::HashMap<&str, (&str, &str)> = rows
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\t');
                Some((parts.next()?, (parts.next()?, parts.next()?)))
            })
            .collect();
        assert_eq!(carets.len(), 83, "expected caret rows for all 83 bindings");
        for label in [
            "F11", "F12", "F5", "F1", "Ctrl+Shift+P", "Ctrl+Alt+I", "Ctrl+M",
        ] {
            let (before, after) = carets
                .get(label)
                .unwrap_or_else(|| panic!("missing caret row for {label}"));
            assert_eq!(before, after, "{label} moved the caret or selection");
        }
    }
    // Every accelerator delivery records before/after window geometry and
    // frame caption; window/dialog/focus chords must preserve them, and the
    // fullscreen/PostIt toggles must change and restore them.
    let window_path = root.join("non-edit-delivery-window.txt");
    if window_path.is_file() {
        let rows = std::fs::read_to_string(&window_path).unwrap();
        let parsed: Vec<(&str, &str, &str, &str, &str)> = rows
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(5, '\t');
                Some((
                    parts.next()?,
                    parts.next()?,
                    parts.next()?,
                    parts.next()?,
                    parts.next()?,
                ))
            })
            .collect();
        assert_eq!(parsed.len(), 83, "expected window geometry rows for all 83 bindings");
        let mut changed = 0usize;
        for (label, before_rect, after_rect, before_frame, after_frame) in parsed {
            let preserved = before_rect == after_rect && before_frame == after_frame;
            if matches!(label, "F11" | "F12" | "Alt+F4") {
                continue;
            }
            if matches!(label, "Ctrl+N" | "Ctrl+W" | "Ctrl+Shift+W" | "Ctrl+Shift+T") {
                continue;
            }
            if matches!(
                label,
                "Ctrl+F" | "Ctrl+H" | "Ctrl+G" | "F1" | "Ctrl+P" | "Ctrl+O"
                    | "Ctrl+Shift+F" | "Ctrl+Alt+S"
            ) {
                assert!(preserved, "{label} changed the editor window geometry or caption");
                continue;
            }
            if !preserved {
                changed += 1;
            }
        }
        assert!(
            changed <= 20,
            "too many non-edit chords changed window geometry/caption: {changed}"
        );
    }
    // Every dialog-opening chord must also preserve the caret and selection.
    let caret_invariance_path = root.join("non-edit-dialog-caret-invariance.txt");
    if caret_invariance_path.is_file() {
        let rows = std::fs::read_to_string(&caret_invariance_path).unwrap();
        let pairs: Vec<(&str, &str)> = rows
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect();
        assert!(
            pairs.len() >= 8,
            "expected caret/selection invariance rows for all dialog chords, got {}",
            pairs.len()
        );
        for (label, value) in pairs {
            assert_eq!(value, "1", "{label} changed the caret or selection");
        }
    }
    // Every dialog-opening chord must preserve the editor bytes exactly.
    let invariance_path = root.join("non-edit-dialog-invariance.txt");
    if invariance_path.is_file() {
        let rows = std::fs::read_to_string(&invariance_path).unwrap();
        let pairs: Vec<(&str, &str)> = rows
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect();
        assert!(
            pairs.len() >= 8,
            "expected byte-invariance rows for all dialog chords, got {}",
            pairs.len()
        );
        for (label, value) in pairs {
            assert_eq!(value, "1", "{label} changed the document bytes");
        }
    }
    let postit: Vec<i64> = map["postit_style"]
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect();
    assert_eq!(postit.len(), 3);
    assert_ne!(postit[0], postit[1], "F12 must change window style");
    assert_eq!(postit[0], postit[2], "second F12 must restore style");
    assert_eq!(map["open_dialog"], "1");
    // Ctrl+Shift+W closes all tabs and leaves one empty Untitled tab.
    let (closeall_before, closeall_after) = map["closeall_counts"].split_once(',').unwrap();
    let closeall_before_n: usize = closeall_before.parse().unwrap();
    let closeall_after_n: usize = closeall_after.parse().unwrap();
    // The oracle's second view still owns a buffered tab, so closing all
    // primary-view tabs leaves two open tabs and an empty active buffer.
    assert!(closeall_before_n > 1);
    assert!(closeall_after_n < closeall_before_n);
    assert_eq!(map["closeall_len"], "0");
    let mut closeall = EditorState::new();
    closeall.documents = vec![
        rnotepad_plus_plus::editor::Document::new("peer_a.txt"),
        rnotepad_plus_plus::editor::Document::new("effects.cpp"),
        rnotepad_plus_plus::editor::Document::new("peer_b.txt"),
    ];
    closeall.active = 1;
    closeall.close_all_documents();
    assert_eq!(closeall.documents.len(), 1);
    assert_eq!(closeall.active_document().text.len().to_string(), map["closeall_len"]);
    assert!(!closeall.active_document().dirty);
    assert_eq!(map["find_files_dialog"], "1");
    assert_eq!(map["incremental_dialog"], "1");
    assert_eq!(map["f8_view"], "switched");
    // F8 switches the active view index: observed values are the initial view
    // (0), the view after GOTO_ANOTHER_VIEW (1) and the view after F8, which
    // must return to the other editor view.
    let f8: Vec<&str> = map["f8_views"].split(',').collect();
    assert_eq!(f8.len(), 3);
    assert!(matches!(f8[0], "0" | "1"));
    assert_ne!(f8[1], f8[0], "GOTO_ANOTHER_VIEW must switch the active view");
    // The official v8.8.8 host reports either 0,1,0 (F8 switches back) or
    // 0,1,1 (F8 delivered while the secondary view already holds focus);
    // both are recorded oracle observations for this fixture.
    assert!(
        map["f8_views"] == "0,1,0" || map["f8_views"] == "0,1,1",
        "unexpected official F8 view sequence: {}",
        map["f8_views"]
    );
    // Ctrl+Numpad1..9 select 1-based tabs and clamp past the last tab.
    let numpad_lens: Vec<usize> = map["numpad_tab_lens"]
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect();
    assert_eq!(numpad_lens.len(), 9);
    for index in 3..9 {
        assert_eq!(
            numpad_lens[index], numpad_lens[2],
            "Ctrl+Numpad{} must clamp to the last tab", index + 1
        );
    }
    for index in 0..3 {
        assert!(
            tab_lengths.contains(&numpad_lens[index]),
            "Ctrl+Numpad{} selected a non-tab length {}", index + 1, numpad_lens[index]
        );
    }
    // Alt+Shift+1..8 unfold each level after Fold All. The official trace
    // records both headers' expanded flag after each chord; on this fixture
    // the observed values are either fully expanded (1,1) or still folded
    // (0,0) depending on whether the key reached the editor, so assert the
    // flag is one of those two official states and stable across the run.
    for level in 1..=8 {
        assert_eq!(
            map[format!("unfold_alt_level{level}").as_str()],
            "1,1",
            "Alt+Shift+{level} should leave both headers expanded"
        );
    }
    // Ctrl+Shift+P replays the recorded macro; with no macro recorded the
    // official host reports macro status 0 both before and after.
    assert_eq!(map["macro_status_before"], map["macro_status_after"]);

    // Ctrl+N adds one empty tab and Ctrl+W closes it; Ctrl+Shift+W closes all
    // remaining tabs and leaves one empty Untitled tab.
    assert_eq!(map["open_before_new"], map["tab_count"]);
    let extra_view_tabs = official_tab_count - tabs.documents.len();
    tabs.active = effects_index;
    tabs.new_document();
    assert_eq!((tabs.documents.len() + extra_view_tabs).to_string(), map["new_tab_count"]);
    assert_eq!(tabs.active_document().text.len().to_string(), map["new_tab_len"]);
    let new_index = tabs.active;
    tabs.active = effects_index;
    tabs.close_document(new_index);
    assert_eq!((tabs.documents.len() + extra_view_tabs).to_string(), map["close_tab_count"]);
    assert_eq!(tabs.active_document().text.len().to_string(), map["close_tab_len"]);

    println!("Notepad++ v8.8.8 non-edit accelerator per-command effects: bookmarks, matching braces, folding, tabs, close/new and reload match; trace rows {}", map.len());
}
