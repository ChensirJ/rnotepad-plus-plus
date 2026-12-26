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
    println!(
        "editor command throughput: 1000 delete/insert + 500 comment/indent cycles in {:?}",
        start.elapsed()
    );
}
