use rnotepad_plus_plus::editor::EditorState;
use rnotepad_plus_plus::gui_automation::{replay, GuiAction};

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
