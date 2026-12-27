use std::fs;
use std::process::Command;

#[test]
fn cli_reads_lines_and_reports_sparse_stats() {
    let path = std::env::temp_dir().join(format!("rnp-cli-{}.txt", std::process::id()));
    fs::write(&path, "alpha\nbeta\n").unwrap();
    let binary = env!("CARGO_BIN_EXE_rnotepad-plus-plus");

    let line = Command::new(binary).arg(&path).arg("1").output().unwrap();
    assert!(line.status.success());
    assert_eq!(String::from_utf8_lossy(&line.stdout), "beta\n");

    let stats = Command::new(binary)
        .arg(&path)
        .arg("--stats")
        .output()
        .unwrap();
    assert!(stats.status.success());
    let output = String::from_utf8_lossy(&stats.stdout);
    assert!(output.contains("bytes: 11"));
    assert!(output.contains("lines: 2"));
    fs::remove_file(path).unwrap();
}
