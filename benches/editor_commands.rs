use rnotepad_plus_plus::editor::{CursorSet, Document, EditorState};
use std::time::Instant;

fn main() {
    let mut state = EditorState::new();
    state.documents = vec![Document::new("benchmark")];
    state.active_document_mut().text = (0..20_000)
        .map(|n| format!("line {n} with words\n"))
        .collect();
    let mut cursors = CursorSet::primary(state.active_document().text.len());
    let start = Instant::now();
    for _ in 0..1_000 {
        state.delete_word_backward(&mut cursors);
        state.insert_at_cursors(
            &mut cursors
                .positions
                .iter_mut()
                .map(|(_, p)| *p)
                .collect::<Vec<_>>(),
            "word ",
        );
    }
    for _ in 0..1_000 {
        cursors.positions[0] = (cursors.positions[0].1, cursors.positions[0].1);
        state.delete_word_forward(&mut cursors);
        state.insert_at_cursors(
            &mut cursors
                .positions
                .iter_mut()
                .map(|(_, p)| *p)
                .collect::<Vec<_>>(),
            "word ",
        );
    }
    for _ in 0..500 {
        state.toggle_line_comments(&mut cursors);
        state.toggle_line_comments(&mut cursors);
    }
    for _ in 0..500 {
        state.indent_lines_at_cursors(&mut cursors);
        state.unindent_lines_at_cursors(&mut cursors);
    }
    for _ in 0..500 {
        cursors.positions[0].1 = state.active_document().text.len() / 2;
        cursors.select_words(&state.active_document().text);
    }
    for _ in 0..500 {
        state.join_lines_at_cursors(&mut cursors);
    }
    state
        .active_document_mut()
        .text
        .push_str("duplicate\nduplicate\n");
    state.trim_trailing_whitespace();
    state.remove_duplicate_lines();
    state.active_document_mut().text.push_str("Grüße GRÜßE\n");
    state.find_all("grüße", false, true);
    let mut replace_cursor = CursorSet::primary(0);
    state.replace_next(&mut replace_cursor, "grüße", "hello", false, true);
    state.replace_all_insensitive("grüße", "hello");
    println!(
        "editor command throughput: delete/insert, comment/indent, selection, join, trim and dedupe in {:?}",
        start.elapsed()
    );
}
