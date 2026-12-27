use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn mcp_stdio_lists_tools_and_reads_file() {
    let path = std::env::temp_dir().join(format!("rnp-mcp-{}.txt", std::process::id()));
    std::fs::write(&path, "mcp content\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rnotepad-plus-plus"))
        .arg("--mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let requests = [
        serde_json::json!({"jsonrpc":"2.0", "id":1, "method":"tools/list"}),
        serde_json::json!({"jsonrpc":"2.0", "id":2, "method":"tools/call", "params": {
            "name":"read_lines", "arguments":{"path":path, "start":0, "end":1}
        }}),
    ];
    let input = requests
        .iter()
        .map(|request| request.to_string() + "\n")
        .collect::<String>();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("read_lines"));
    assert!(text.contains("mcp content"));
    std::fs::remove_file(path).unwrap();
}
