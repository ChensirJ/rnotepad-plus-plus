# rnotepad++

A fast, cross-platform text editor foundation written in Rust, inspired by Notepad++. The core is dependency-light and designed for large files: it builds a sparse line index and reads only the requested ranges instead of loading an entire document.

## Current capabilities

- Rust core with LF/CRLF, UTF-8, and binary-safe line access
- Sparse indexing for fast random access in very large files
- Cross-platform CLI and native GUI shell (macOS, Linux, Windows via egui/eframe)
- Multi-document tabs, editing, save, undo/redo, and basic find
- Cross-platform CLI (macOS, Linux, Windows through Rust's standard library)
- MCP stdio server for AI/editor automation

## CLI

```sh
cargo run -- file.txt 42
cargo run -- file.txt --stats
cargo run -- file.txt --stride 4096 --chunk-size 65536
cargo run --features gui -- --gui
cargo run -- --mcp
cargo run -- --version
```

Line numbers are zero-based. MCP exposes `read_line`, `read_lines`, `file_stats`, `search_file`, and atomic exact-text `replace_file` tools using JSON-RPC over stdin/stdout. Build a release binary with `cargo build --release`.

## Roadmap

The editor shell, multi-document tabs, syntax highlighting, search/replace, undo/redo, settings, plugin manifests, and native packaging are implemented incrementally on this portable core.

### Editor shortcuts

- `Cmd/Ctrl+N` new document
- `Cmd/Ctrl+S` save
- `Cmd/Ctrl+F` focus find

## Acceptance checks

The repository keeps repeatable checks for the core editor contract:

```sh
cargo test --features gui
cargo check --release --features gui
cargo bench --bench editor_commands
cargo bench --features gui --bench highlighter
```

The cross-platform workflow additionally builds the GUI and runs the large-file
benchmark on Linux x86_64, macOS ARM64, and Windows x86_64. A release is
accepted only when all three jobs pass functional tests, release compilation,
and the performance smoke benchmark; packaged archives are then checked before
their SHA-256 values are recorded.

The GUI Open button uses the native file picker. Documents retain UTF-8 and detected LF/CRLF metadata; configuration is persisted on exit.

### Performance smoke test

```sh
fallocate -l 100M large.txt  # Linux (use `mkfile 100m large.txt` on macOS)
time cargo run --release -- large.txt --stats
```

## License scope

MITNC-1.1 applies only to original project material that the project copyright holder has authority to relicense. Third-party material, dependencies, and assets remain subject to their respective licenses. See [LICENSE](LICENSE).
