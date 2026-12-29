# Rnotepad ++

**A cross-platform text editor and large-file toolkit written in Rust.** The project uses Notepad++ v8.8.8 as its compatibility reference and offers a desktop editor, command-line file inspection, and a stdio MCP server from the same executable.

The desktop editor is usable for everyday text editing. Notepad++ compatibility covers 73 of 102 edit-menu commands with official v8.8.8 byte fixtures, three unmodified third-party plugins, and native GUI/print flows on all three platforms. The [acceptance matrix](docs/acceptance-matrix.md) distinguishes implemented features, verified behavior, failing checks, and remaining work (shortcut-only/Scintilla dispatch breadth, full plugin ecosystem, broader GUI automation).

## Quick start

Download a published archive from [GitHub Releases](https://github.com/ChensirJ/rnotepad-plus-plus/releases), if available for your platform, or build with the stable Rust toolchain. The hosted build targets Linux x86_64, macOS ARM64, and Windows x86_64.

```sh
cargo build --locked --release                # CLI and MCP server
cargo build --locked --release --features gui # Also includes the desktop editor
cargo run --features gui -- --gui             # Start the editor
cargo run --features gui -- --gui "example.txt" # Open a specific file
```

The executable is `target/release/rnotepad-plus-plus` (`rnotepad-plus-plus.exe` on Windows, or under the configured Cargo target directory). A GUI-enabled build also opens the editor when invoked without arguments. Desktop tests need a graphical session; the CLI and MCP server do not.

## Desktop editor

![Rnotepad ++ on macOS showing a Rust source file, the main toolbar, tabs, and aligned line numbers](docs/screenshots/editor-macos.png)

*Actual macOS application screenshot.* New, Open, Save, and search are visible on the main toolbar. Less frequently used actions sit in the **Edit**, **Cursors**, **Code Folds**, and **Macro** menus. **Help** shows how to get started and lists the main shortcuts.

| Area | Available workflows |
| --- | --- |
| Files and tabs | System file picker; open, switch, edit, close and save documents; Save As; remember saved file paths between sessions. |
| Editing | Undo/redo, Unicode text, multiple cursors and selections, indentation, line duplication and reordering, comments, case conversion, sorting, whitespace cleanup and duplicate-line removal. |
| Search and navigation | Find next, find all, replace next and replace all; case-sensitive and whole-word search; bookmarks and foldable regions. |
| Display and automation | Syntax highlighting, configurable theme/font/tab width/wrapping/keymap, keyboard shortcuts, and JSON macro recording and replay. |
| Text formats | UTF-8 and Windows-1252 text workflows, with detected LF/CRLF metadata. The file inspection CLI can read raw line bytes without decoding the file as text. |
| Export and printing | Text export. Windows and macOS have a system print-dialog path; Linux exports printable HTML and can send it to the default printer via `lp`. See the acceptance matrix for native PDF test coverage. |

Common shortcuts in the default keymap:

| Shortcut | Action |
| --- | --- |
| `Cmd/Ctrl+N` | New document |
| `Cmd/Ctrl+O` | Open a file |
| `Cmd/Ctrl+S` | Save active document |
| `Cmd/Ctrl+F` | Focus Find |
| `Cmd/Ctrl+Z` | Undo |

Editor preferences are kept in `~/.rnotepad-plus-plus.json`; session recovery tracks file paths in `~/.rnotepad-plus-plus-session.json`. Session recovery reopens existing files; it does not back up unsaved edits.

## CLI and large-file access

```sh
rnotepad-plus-plus --version
rnotepad-plus-plus "example.txt" 42
rnotepad-plus-plus "example.txt" --stats
rnotepad-plus-plus "example.txt" --stats --stride 4096 --chunk-size 65536
```

- Line numbers are **zero-based**: `42` selects the 43rd line. Without a line number or `--stats`, the CLI streams lines to stdout and appends an LF to each emitted line. Use a file-copy tool if you need to preserve the original byte stream, including its separators.
- `--stats` reports file size, line count, and the number of sparse checkpoints. `--stride` is the number of lines between checkpoints (default `1024`); `--chunk-size` is the index-read buffer size in bytes (default `65536`).
- The large-file core scans to build a sparse index, then reads requested ranges from disk. The desktop editor loads editable documents into memory; sparse CLI and MCP reads are not evidence of unlimited in-memory GUI editing.

## MCP server

Launch `rnotepad-plus-plus --mcp` as a local **stdio** server. Point your MCP client's command configuration at the built executable; client configuration file names and locations vary.

```json
{
  "mcpServers": {
    "rnotepad-plus-plus": {
      "command": "[ABSOLUTE_PATH_TO_EXECUTABLE]",
      "args": ["--mcp"]
    }
  }
}
```

The server uses JSON-RPC over stdin/stdout. Clients can discover parameter schemas through `tools/list`.

| Tool | Purpose | Main arguments |
| --- | --- | --- |
| `read_line` | Read one zero-based line | `path`, `line` |
| `read_lines` | Read a bounded range of lines | `path`, `start`, optional `end` |
| `file_stats` | Report byte and line counts | `path` |
| `search_file` | Search a file and return matching lines | `path`, `query`, optional `case_sensitive`, `whole_word`, `max_results` |
| `replace_file` | Atomically replace exact UTF-8 text in an on-disk file | `path`, `old`, `new`, optional `whole_word`, `max_replacements` |

The MCP server works on files, independently of unsaved buffers in an open desktop window.

## Plugin interfaces

- **External command plugins:** the GUI's Plugins panel loads JSON manifests from `~/.rnotepad-plus-plus/plugins`. A manifest declares `name`, `version`, `tools`, and, for runnable tools, `command` and optional `command_args`. The child receives the plugin name as its final argument and a JSON object with `tool` and `arguments` on stdin; its stdout must be JSON. See [`src/plugin.rs`](src/plugin.rs) and [workflow tests](tests/plugin_workflow.rs) for examples.
- **Project native ABI:** [`src/native_plugin.rs`](src/native_plugin.rs) defines a separate versioned C-compatible ABI. This is distinct from the Notepad++ ABI.
- **Notepad++ Windows bridge:** [`src/notepadpp_plugin.rs`](src/notepadpp_plugin.rs) covers a subset of the Unicode DLL ABI and Scintilla calls. Verified evidence includes targeted DLL commands, unmodified third-party plugins (URL Plugin 1.2.0.0 URL Encode/Decode, NppConverter 4.7 ASCII↔HEX, mimeTools 3.2 Base64), lifecycle notification fixtures, and synchronous reads from either active view. The supported ABI surface and explicit gaps are in [docs/notepadpp-plugin-abi-inventory.md](docs/notepadpp-plugin-abi-inventory.md); GUI split-view and broad third-party compatibility remain incomplete.

## Testing and performance

```sh
cargo fmt --check
cargo test --locked --features gui
cargo clippy --locked --all-targets --features gui -- -D warnings
cargo check --locked --release --features gui

cargo bench --bench large_file
cargo bench --bench editor_commands
cargo bench --bench search_replace
cargo bench --features gui --bench highlighter
```

For a local stability report on Linux or macOS (on Windows, use the `.exe` example binary and `python` if `python3` is unavailable):

```sh
cargo build --locked --release --example stability_soak
python3 .github/scripts/report-stability.py target/release/examples/stability_soak 600 stability/report.json
```

The report checks editor-state consistency and records operation latencies and process peak memory. Linux and macOS report peak RSS; Windows reports peak working set. The scheduled 600-second and 30-minute jobs fail a sample when replace-all p95 exceeds 10 ms, peak memory exceeds 64 MiB, or either metric regresses more than 25% from the committed platform baseline. Original reports and stderr are retained for 90 days.

The [cross-platform build workflow](.github/workflows/build.yml) runs functional checks, platform GUI automation, compatibility fixtures, performance smoke tests and archive validation. Native GUI cases use OS mouse and keyboard input, with file-byte checks for saves and intentional missed-click controls where available.

## Compatibility and project status

| Goal | Current evidence |
| --- | --- |
| Editor parity | **70 of 102** inventoried edit menu commands have passing Notepad++ v8.8.8 fixtures. See the [command inventory](docs/notepadpp-edit-command-inventory.md), [shortcut inventory](docs/notepadpp-shortcut-action-inventory.md), and [binary comparison details](docs/notepadpp-parity.md). |
| Plugin ecosystem | Several Windows ABI fixtures and two unchanged URL Plugin 1.2.0.0 x64 commands (Encode URL, Decode URL) have passed in both hosts with undo-chain byte comparison. This is not complete plugin ecosystem compatibility. |
| Native GUI coverage | Save and Replace All → Save have platform evidence; Linux, Windows and macOS have verified two-tab saves; Windows and macOS have verified native paste/undo/redo disk bytes; Windows native Print to PDF passes with exact extracted text. macOS Print-to-PDF remains blocked by accessibility exposure; other gaps are tracked by platform. |
| Stability | All six hosted 30-minute samples have been verified: two each on Linux, Windows, and macOS. Scheduled samples enforce 10 ms replace-all p95, 64 MiB peak-memory, and 25% platform-baseline regression limits. |

See the [acceptance matrix](docs/acceptance-matrix.md) for exact scope, linked CI evidence and outstanding checks. A passing fixture applies to the named command, platform and revision, not to the entire feature group.

## License

[MITNC-1.1](LICENSE) applies only to original project material that the project copyright holder has authority to relicense. Third-party material, dependencies and assets remain under their respective licenses.
