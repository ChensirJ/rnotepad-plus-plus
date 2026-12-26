use crate::LargeFile;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};

#[derive(Deserialize)]
struct Request {
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}
#[derive(Serialize)]
struct Response {
    jsonrpc: &'static str,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

fn response(id: Option<Value>, result: Value) -> Response {
    Response {
        jsonrpc: "2.0",
        id,
        result: Some(result),
        error: None,
    }
}
fn error(id: Option<Value>, code: i32, message: impl Into<String>) -> Response {
    Response {
        jsonrpc: "2.0",
        id,
        result: None,
        error: Some(json!({"code": code, "message": message.into()})),
    }
}

#[cfg(windows)]
fn replace_path(temporary: &str, path: &str) -> io::Result<()> {
    // Windows does not replace an existing destination with rename(2).
    fs::remove_file(path)?;
    fs::rename(temporary, path)
}

#[cfg(not(windows))]
fn replace_path(temporary: &str, path: &str) -> io::Result<()> {
    fs::rename(temporary, path)
}

fn call_tool(name: &str, args: &Value) -> Result<Value, String> {
    let path = args
        .get("path")
        .and_then(Value::as_str)
        .ok_or("path is required")?;
    if name == "replace_file" {
        let old = args
            .get("old")
            .and_then(Value::as_str)
            .ok_or("old is required")?;
        let new = args
            .get("new")
            .and_then(Value::as_str)
            .ok_or("new is required")?;
        if old.is_empty() {
            return Err("old must not be empty".into());
        }
        let max = args
            .get("max_replacements")
            .and_then(Value::as_u64)
            .unwrap_or(10_000)
            .clamp(1, 100_000) as usize;
        let whole_word = args
            .get("whole_word")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let matches: Vec<(usize, usize)> = text
            .match_indices(old)
            .filter(|(start, _)| {
                !whole_word
                    || (text[..*start]
                        .chars()
                        .next_back()
                        .map_or(true, |ch| !ch.is_alphanumeric() && ch != '_'))
            })
            .filter(|(start, _)| {
                !whole_word
                    || (text[*start + old.len()..]
                        .chars()
                        .next()
                        .map_or(true, |ch| !ch.is_alphanumeric() && ch != '_'))
            })
            .map(|(start, _)| (start, start + old.len()))
            .collect();
        let count = matches.len();
        if count > max {
            return Err(format!(
                "replacement count exceeds max_replacements ({max})"
            ));
        }
        let mut updated = text;
        for (start, end) in matches.into_iter().rev() {
            updated.replace_range(start..end, new);
        }
        let temporary = format!("{path}.rnotepad.tmp");
        fs::write(&temporary, updated).map_err(|e| e.to_string())?;
        if let Err(error) = replace_path(&temporary, path) {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
        return Ok(json!({"path": path, "replacements": count}));
    }
    let file = LargeFile::open(path, 1024, 64 * 1024).map_err(|e| e.to_string())?;
    match name {
        "read_line" => {
            let line = args
                .get("line")
                .and_then(Value::as_u64)
                .ok_or("line is required")?;
            let value = file
                .read_line(line)
                .map_err(|e| e.to_string())?
                .ok_or("line is out of range")?;
            Ok(json!({"path": path, "line": line, "content": value}))
        }
        "read_lines" => {
            let start = args
                .get("start")
                .and_then(Value::as_u64)
                .ok_or("start is required")?;
            let end = args
                .get("end")
                .and_then(Value::as_u64)
                .unwrap_or(start + 100);
            if end < start || end - start > 1000 {
                return Err("end must be >= start and span at most 1000 lines".into());
            }
            let mut lines = Vec::new();
            for line in start..end {
                let Some(content) = file.read_line(line).map_err(|e| e.to_string())? else {
                    break;
                };
                lines.push(json!({"line": line, "content": content}));
            }
            Ok(json!({"path": path, "start": start, "lines": lines}))
        }
        "file_stats" => Ok(
            json!({"path": path, "bytes": file.byte_len(), "lines": file.line_count(), "checkpoints": file.checkpoint_count()}),
        ),
        "search_file" => {
            let query = args
                .get("query")
                .and_then(Value::as_str)
                .ok_or("query is required")?;
            if query.is_empty() {
                return Err("query must not be empty".into());
            }
            let case_sensitive = args
                .get("case_sensitive")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let whole_word = args
                .get("whole_word")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let max_results = args
                .get("max_results")
                .and_then(Value::as_u64)
                .unwrap_or(1000)
                .clamp(1, 10_000) as usize;
            let needle = if case_sensitive {
                query.to_string()
            } else {
                query.to_lowercase()
            };
            let mut matches = Vec::new();
            for line in 0..file.line_count() {
                if let Some(text) = file.read_line(line).map_err(|e| e.to_string())? {
                    let haystack = if case_sensitive {
                        text.clone()
                    } else {
                        text.to_lowercase()
                    };
                    if matches.len() < max_results
                        && haystack.match_indices(&needle).any(|(i, _)| {
                            !whole_word
                                || ((i == 0
                                    || (!haystack[..i]
                                        .chars()
                                        .next_back()
                                        .unwrap()
                                        .is_alphanumeric()
                                        && haystack[..i].chars().next_back().unwrap() != '_'))
                                    && (i + needle.len() == haystack.len()
                                        || (!haystack[i + needle.len()..]
                                            .chars()
                                            .next()
                                            .unwrap()
                                            .is_alphanumeric()
                                            && haystack[i + needle.len()..]
                                                .chars()
                                                .next()
                                                .unwrap()
                                                != '_')))
                        })
                    {
                        matches.push(json!({"line": line, "text": text}));
                    }
                    if matches.len() >= max_results {
                        break;
                    }
                }
            }
            Ok(
                json!({"path": path, "query": query, "max_results": max_results, "matches": matches}),
            )
        }
        _ => Err(format!("unknown tool: {name}")),
    }
}

pub fn serve() -> io::Result<()> {
    let stdin = io::stdin();
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let input = line?;
        let request: Result<Request, _> = serde_json::from_str(&input);
        let result = match request {
            Ok(req) => {
                let id = req.id.clone();
                match req.method.as_str() {
                    "initialize" => response(
                        id,
                        json!({"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"rnotepad++","version":env!("CARGO_PKG_VERSION")}}),
                    ),
                    "notifications/initialized" => continue,
                    "tools/list" => response(
                        id,
                        json!({"tools":[
                            {"name":"read_line","description":"Read one zero-based line from a large file","inputSchema":{"type":"object","required":["path","line"],"properties":{"path":{"type":"string"},"line":{"type":"integer","minimum":0}}}},
                            {"name":"read_lines","description":"Read a bounded zero-based line range from a large file","inputSchema":{"type":"object","required":["path","start"],"properties":{"path":{"type":"string"},"start":{"type":"integer","minimum":0},"end":{"type":"integer","minimum":0,"maximum":1000}}}},
                            {"name":"file_stats","description":"Return byte and line counts without loading the file","inputSchema":{"type":"object","required":["path"],"properties":{"path":{"type":"string"}}}},
                         {"name":"search_file","description":"Find matching lines in a large file","inputSchema":{"type":"object","required":["path","query"],"properties":{"path":{"type":"string"},"query":{"type":"string"},"case_sensitive":{"type":"boolean","default":true},"whole_word":{"type":"boolean","default":false},"max_results":{"type":"integer","minimum":1,"maximum":10000,"default":1000}}}},
                         {"name":"replace_file","description":"Atomically replace exact UTF-8 text in a file","inputSchema":{"type":"object","required":["path","old","new"],"properties":{"path":{"type":"string"},"old":{"type":"string"},"new":{"type":"string"},"whole_word":{"type":"boolean","default":false},"max_replacements":{"type":"integer","minimum":1,"maximum":100000,"default":10000}}}}
                        ]}),
                    ),
                    "tools/call" => match (
                        req.params.get("name").and_then(Value::as_str),
                        req.params.get("arguments"),
                    ) {
                        (Some(name), Some(args)) => match call_tool(name, args) {
                            Ok(value) => response(
                                id,
                                json!({"content":[{"type":"text","text":value.to_string()}]}),
                            ),
                            Err(e) => error(id, -32000, e),
                        },
                        _ => error(id, -32602, "name and arguments are required"),
                    },
                    _ => error(id, -32601, format!("method not found: {}", req.method)),
                }
            }
            Err(e) => error(None, -32700, e.to_string()),
        };
        serde_json::to_writer(&mut output, &result).map_err(io::Error::other)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::call_tool;
    use std::fs;
    #[test]
    fn search_tool_returns_matching_lines() {
        let path = std::env::temp_dir().join(format!("rnp_mcp_{}.txt", std::process::id()));
        fs::write(&path, "Rust rust runner\nrust_value\nother\n").unwrap();
        let result = call_tool("search_file", &serde_json::json!({"path": path, "query": "rust", "case_sensitive": false, "whole_word": true})).unwrap();
        assert_eq!(result["matches"].as_array().unwrap().len(), 1);
        let result = call_tool("search_file", &serde_json::json!({"path": path, "query": "rust", "case_sensitive": false, "whole_word": true})).unwrap();
        assert_eq!(result["matches"].as_array().unwrap().len(), 1);
        let result = call_tool(
            "read_lines",
            &serde_json::json!({"path": path, "start": 0, "end": 2}),
        )
        .unwrap();
        assert_eq!(result["lines"].as_array().unwrap().len(), 2);
        let result = call_tool(
            "search_file",
            &serde_json::json!({"path": path, "query": "rust", "max_results": 1}),
        )
        .unwrap();
        assert_eq!(result["matches"].as_array().unwrap().len(), 1);
        assert!(call_tool(
            "search_file",
            &serde_json::json!({"path": path, "query": ""})
        )
        .is_err());
        fs::write(&path, "one two one").unwrap();
        let result = call_tool(
            "replace_file",
            &serde_json::json!({"path": path, "old": "one", "new": "1"}),
        )
        .unwrap();
        assert_eq!(result["replacements"], 2);
        assert_eq!(fs::read_to_string(&path).unwrap(), "1 two 1");
        fs::write(&path, "a a a").unwrap();
        assert!(call_tool(
            "replace_file",
            &serde_json::json!({"path": path, "old": "a", "new": "b", "max_replacements": 2}),
        )
        .is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "a a a");
        let result = call_tool(
            "replace_file",
            &serde_json::json!({"path": path, "old": "missing", "new": "b"}),
        )
        .unwrap();
        assert_eq!(result["replacements"], 0);
        assert_eq!(fs::read_to_string(&path).unwrap(), "a a a");
        fs::write(&path, "rust rust_value rust").unwrap();
        let result = call_tool(
            "replace_file",
            &serde_json::json!({"path": path, "old": "rust", "new": "R", "whole_word": true}),
        )
        .unwrap();
        assert_eq!(result["replacements"], 2);
        assert_eq!(fs::read_to_string(&path).unwrap(), "R rust_value R");
        fs::write(&path, "Grüße Grüße_value").unwrap();
        let result = call_tool(
            "replace_file",
            &serde_json::json!({"path": path, "old": "Grüße", "new": "OK", "whole_word": true}),
        )
        .unwrap();
        assert_eq!(result["replacements"], 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), "OK Grüße_value");
        let _ = fs::remove_file(path);
    }
}
