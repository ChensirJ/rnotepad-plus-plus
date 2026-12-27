use rnotepad_plus_plus::editor::EditorState;
use rnotepad_plus_plus::gui_automation::{replay, GuiAction, MenuCommand};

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
