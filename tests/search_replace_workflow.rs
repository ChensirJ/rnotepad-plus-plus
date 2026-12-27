use rnotepad_plus_plus::editor::EditorState;

#[test]
fn search_replace_workflow_is_reproducible() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "alpha beta\nalpha gamma\n".into();
    let matches = editor.find_all("alpha", true, false);
    assert_eq!(matches.len(), 2);
    assert_eq!(editor.replace_all("alpha", "omega"), 2);
    assert_eq!(editor.active_document().text, "omega beta\nomega gamma\n");
}

#[test]
fn search_replace_matrix_covers_case_and_word_boundaries() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "Alpha alphabet ALPHA".into();

    assert_eq!(editor.find_all("alpha", false, true), vec![0, 15]);
    assert_eq!(
        editor.replace_all_matching("alpha", "omega", false, true),
        2
    );
    assert_eq!(editor.active_document().text, "omega alphabet omega");
}
