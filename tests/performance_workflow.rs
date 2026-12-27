use rnotepad_plus_plus::editor::EditorState;
use rnotepad_plus_plus::LargeFile;
use std::fs;
use std::time::Instant;

#[test]
fn sparse_index_meets_smoke_threshold() {
    let path = std::env::temp_dir().join(format!("rnp-perf-{}.txt", std::process::id()));
    let content = "rnotepad++ performance line\n".repeat(20_000);
    fs::write(&path, content).unwrap();
    let start = Instant::now();
    let file = LargeFile::open(&path, 1024, 64 * 1024).unwrap();
    assert_eq!(file.line_count(), 20_000);
    assert!(
        start.elapsed().as_secs_f64() < 1.0,
        "sparse index exceeded 1 second"
    );
    fs::remove_file(path).unwrap();
}

#[test]
fn bulk_replace_meets_smoke_threshold() {
    let mut editor = EditorState::new();
    editor.active_document_mut().text = "needle\n".repeat(100_000);
    let start = Instant::now();
    assert_eq!(editor.replace_all("needle", "replacement"), 100_000);
    assert!(
        start.elapsed().as_secs_f64() < 1.0,
        "bulk replace exceeded 1 second"
    );
}
