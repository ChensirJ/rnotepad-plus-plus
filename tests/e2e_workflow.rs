use rnotepad_plus_plus::editor::{CursorSet, EditorState};
use rnotepad_plus_plus::r#macro::EditorMacro;
use std::fs;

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
