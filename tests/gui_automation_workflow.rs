use rnotepad_plus_plus::editor::EditorState;
use rnotepad_plus_plus::gui_automation::{replay, replay_with_output, GuiAction, MenuCommand};

#[test]
fn headless_gui_actions_replay_menu_and_shortcut_workflow() {
    let mut editor = EditorState::new();
    let actions = [
        GuiAction::NewDocument,
        GuiAction::Insert("hello world".into()),
        GuiAction::Replace {
            query: "world".into(),
            value: "rnotepad++".into(),
        },
        GuiAction::Undo,
        GuiAction::Redo,
    ];
    assert_eq!(replay(&actions, &mut editor), 2);
    assert_eq!(editor.active_document().text, "hello rnotepad++");
}

#[test]
fn gui_action_trace_covers_menu_pointer_and_typing_inputs() {
    let mut editor = EditorState::new();
    let actions = [
        GuiAction::MenuCommand(MenuCommand::New),
        GuiAction::MouseClick { x: 240, y: 120 },
        GuiAction::Type("typed through the focused widget".into()),
        GuiAction::MenuCommand(MenuCommand::Undo),
        GuiAction::MenuCommand(MenuCommand::Redo),
    ];

    assert_eq!(replay(&actions, &mut editor), 1);
    assert_eq!(
        editor.active_document().text,
        "typed through the focused widget"
    );
}

#[test]
fn headless_gui_actions_cover_remaining_edit_commands() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "alpha beta\r\nalpha gamma\r\n".into();

    let output = replay_with_output(
        &[
            GuiAction::SetSelection {
                anchor: 0,
                caret: 5,
            },
            GuiAction::InsertDateTime {
                long: false,
                custom_format: None,
            },
        ],
        &mut editor,
    );
    assert_eq!(output.changed, 1);
    assert!(!editor.active_document().text.starts_with("alpha beta"));

    replay(&[GuiAction::Undo], &mut editor);
    assert_eq!(
        editor.active_document().text,
        "alpha beta\r\nalpha gamma\r\n"
    );

    replay(
        &[
            GuiAction::SetRtl(true),
            GuiAction::SetRtl(false),
            GuiAction::ToggleReadOnly,
            GuiAction::ToggleReadOnly,
        ],
        &mut editor,
    );
    assert_eq!(
        editor.active_document().text,
        "alpha beta\r\nalpha gamma\r\n"
    );

    let output = replay_with_output(
        &[
            GuiAction::SelectAll,
            GuiAction::PasteFormatted {
                format: "html".into(),
                payload: "<b>α</b>".into(),
            },
        ],
        &mut editor,
    );
    assert_eq!(output.changed, 1);
    assert_eq!(editor.active_document().text, "<b>α</b>");
    replay(&[GuiAction::Undo], &mut editor);
    assert_eq!(
        editor.active_document().text,
        "alpha beta\r\nalpha gamma\r\n"
    );

    let output = replay_with_output(&[GuiAction::CopyLink { caret: 0 }], &mut editor);
    assert_eq!(output.clipboard, None);

    editor.active_document_mut().text = "see https://example.com/a?b=1".into();
    let output = replay_with_output(&[GuiAction::CopyLink { caret: 10 }], &mut editor);
    assert_eq!(
        output.clipboard.as_deref(),
        Some("https://example.com/a?b=1")
    );

    editor.active_document_mut().text = "alpha beta\r\nalpha gamma\r\n".into();
    replay(
        &[
            GuiAction::SetSelection {
                anchor: 0,
                caret: 10,
            },
            GuiAction::RandomCase { seed: 7 },
        ],
        &mut editor,
    );
    assert_eq!(editor.active_document().text.len(), 25);
    replay(&[GuiAction::Undo], &mut editor);

    replay(
        &[
            GuiAction::SetSelection {
                anchor: 0,
                caret: 25,
            },
            GuiAction::SortLinesLocale { descending: true },
        ],
        &mut editor,
    );
    assert!(editor.active_document().text.starts_with("alpha gamma"));
    replay(&[GuiAction::Undo], &mut editor);

    let output = replay_with_output(
        &[GuiAction::SearchInternet {
            anchor: 0,
            caret: 5,
        }],
        &mut editor,
    );
    assert_eq!(
        output.last_url.as_deref(),
        Some("https://www.google.com/search?q=alpha")
    );

    editor.active_document_mut().text = "alpha beta\r\nalpha gamma\r\n".into();
    let output = replay_with_output(
        &[GuiAction::ReplaceAllMatching {
            query: "alpha".into(),
            value: "A".into(),
            case_sensitive: true,
            whole_word: true,
        }],
        &mut editor,
    );
    assert_eq!(output.changed, 2);
    assert_eq!(editor.active_document().text, "A beta\r\nA gamma\r\n");
}

#[test]
fn headless_gui_actions_cover_column_editor_and_completion() {
    use rnotepad_plus_plus::language::Language;
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "abcd\r\nefgh\r\nijkl".into();
    let output = replay_with_output(
        &[GuiAction::InsertColumnText {
            column: 1,
            text: "|".into(),
        }],
        &mut editor,
    );
    assert_eq!(output.changed, 3);
    assert_eq!(editor.active_document().text, "a|bcd\r\ne|fgh\r\ni|jkl");

    let mut editor = EditorState::new();
    editor.active_document_mut().text = "abcd\r\nefgh\r\nijkl".into();
    replay(
        &[GuiAction::InsertColumnNumbers {
            column: 1,
            initial: 10,
            increase: 1,
            repeat: 1,
            radix: 10,
            uppercase: false,
            leading: 0,
        }],
        &mut editor,
    );
    assert_eq!(editor.active_document().text, "a10bcd\r\ne11fgh\r\ni12jkl");

    let mut editor = EditorState::new();
    editor.set_language(Language::Cpp);
    editor.active_document_mut().text = "alpha alphabet alpine\r\nalph".into();
    let output = replay_with_output(
        &[GuiAction::CurrentFileAutocomplete { caret: 30 }],
        &mut editor,
    );
    assert_eq!(
        output.last_list.as_deref(),
        Some(["alpha".to_string(), "alphabet".to_string()].as_slice())
    );
    assert_eq!(
        editor.active_document().text,
        "alpha alphabet alpine\r\nalpha"
    );

    let mut editor = EditorState::new();
    editor.set_language(Language::Cpp);
    editor.active_document_mut().text = "strc".into();
    if editor.autocomplete_config().is_some() {
        let output = replay_with_output(&[GuiAction::Autocomplete { caret: 4 }], &mut editor);
        assert!(output.last_list.unwrap().contains(&"strcat".to_string()));
    }
}
