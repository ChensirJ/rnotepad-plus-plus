# rnotepad++ acceptance matrix

This matrix tracks the Notepad++-style workflows currently covered by the Rust implementation.

| Area | Workflow | Evidence | Status |
| --- | --- | --- | --- |
| Editing | Undo/redo, multi-cursor insertion and deletion | `cargo test --features gui` | Covered |
| Editing | Duplicate, move, join, indent and comment lines | `src/editor.rs`, GUI shortcuts | Covered |
| Editing | Sort ascending/descending, trim whitespace, deduplicate lines | `src/editor.rs`, editor tests | Covered |
| Editing | Uppercase, lowercase and toggle case selections | `src/editor.rs`, editor tests | Covered |
| Search | Find next, find all, replace next and replace all | `src/gui.rs`, `src/editor.rs` | Covered |
| Search E2E | Multi-match find and replace-all workflow | `tests/search_replace_workflow.rs` | Covered |
| Files | UTF-8, Windows-1252, LF/CRLF and binary detection | editor and encoding tests | Covered |
| Large files | Sparse line index and sampled reads | `cargo bench --bench large_file` | Covered |
| Configuration | Theme, font, tab width, word wrap and keymap persistence | `src/config.rs`, config test | Covered |
| MCP | Read lines, search and atomic replacement | `src/mcp.rs`, MCP tests | Covered |
| MCP E2E | JSON-RPC stdio tool discovery and file read | `tests/mcp_workflow.rs` | Covered |
| End-to-end | Open, fold detection, macro replay, HTML export and save round-trip | `tests/e2e_workflow.rs` | Covered |
| CLI | Line reads and sparse-file statistics | `tests/cli_workflow.rs`, cross-platform CI | Covered |
| Printing | Platform printer command availability smoke check | `.github/workflows/build.yml` | Covered |
| Printing E2E | Self-contained HTML print export and escaping | `tests/print_workflow.rs` | Covered |
| Performance threshold | 20,000-line sparse index and 100,000-match bulk replace under one second | `tests/performance_workflow.rs`, cross-platform CI | Covered |
| Plugins | Manifest validation, reload, command arguments and external command dispatch | `src/plugin.rs`, `tests/plugin_workflow.rs` | Covered |
| Performance | Editing, highlighting and search/replace smoke benchmarks | `benches/`, CI workflow | Covered |
| Long-running stability | Ten continuous minutes of sparse reads, replace, undo and redo | `.github/workflows/stability.yml`; one JSON report per run and Linux/macOS platform, retained for 90 days | Short local report generation verified; scheduled samples pending |
| Performance evidence | 20,000-line / 768 KB sparse index | `344.125µs` index, `361.5µs` sampled read | Verified locally |
| Performance evidence | 860 KB syntax highlighting | `17.274917ms` | Verified locally |
| GUI parity | Bookmarks, rendered folding, JSON macro save/replay, HTML print export and session recovery | `src/gui.rs`, `src/editor.rs`, `src/macro.rs`, `src/print.rs`, `cargo test --features gui` | Covered |
| Plugin ecosystem | Compatibility with established Notepad++ plugins | — | Planned |

## Reproducible gate

```sh
cargo test --features gui
cargo check --release --features gui
cargo bench --bench large_file -- benchmark-input.txt
cargo bench --bench editor_commands
cargo bench --features gui --bench highlighter
cargo bench --bench search_replace
```

The cross-platform workflow runs the same functional and performance gates before packaging Linux,
macOS ARM64 and Windows artifacts.
