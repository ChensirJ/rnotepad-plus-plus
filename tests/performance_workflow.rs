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

#[test]
fn large_document_soak_keeps_indexes_and_edits_consistent() {
    let started = Instant::now();
    let path = std::env::temp_dir().join(format!("rnp-soak-{}.txt", std::process::id()));
    fs::write(&path, "stable line\n".repeat(250_000)).unwrap();
    let file = LargeFile::open(&path, 2048, 64 * 1024).unwrap();
    assert_eq!(file.line_count(), 250_000);
    for line in (0..250_000).step_by(17_371) {
        assert_eq!(
            file.read_line(line).unwrap().as_deref(),
            Some("stable line")
        );
    }

    let mut editor = EditorState::new();
    editor.active_document_mut().text = "needle\n".repeat(50_000);
    for _ in 0..100 {
        assert_eq!(editor.replace_all("needle", "stable"), 50_000);
        assert_eq!(editor.replace_all("stable", "needle"), 50_000);
    }
    assert_eq!(editor.active_document().text.lines().count(), 50_000);
    assert!(
        started.elapsed().as_secs_f64() < 5.0,
        "large-document soak exceeded 5 seconds"
    );
    fs::remove_file(path).unwrap();
}
