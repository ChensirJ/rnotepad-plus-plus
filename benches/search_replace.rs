use rnotepad_plus_plus::editor::{Document, EditorState};
use std::time::Instant;

fn main() {
    let mut state = EditorState::new();
    state.documents = vec![Document::new("search benchmark")];
    state.active_document_mut().text = (0..100_000)
        .map(|n| format!("record {n}: rnotepad++ search target\n"))
        .collect();

    let start = Instant::now();
    let matches = state.find_all("target", true, true);
    let search_elapsed = start.elapsed();

    let start = Instant::now();
    let replacements = state.replace_all_matching("target", "match", true, true);
    let replace_elapsed = start.elapsed();

    println!(
        "searched {} lines: {} matches in {:?}; replaced {} matches in {:?}",
        state.active_document().text.lines().count(),
        matches.len(),
        search_elapsed,
        replacements,
        replace_elapsed
    );
}
