# Notepad++ parity checklist

This checklist is the implementation map for the Rust editor. Every completed
row has a regression test or CI step named in the evidence column.

| Area | Capability | Implementation | Evidence | Status |
|---|---|---|---|---|
| Editing | open/save, tabs, undo/redo | `src/editor.rs` | `tests/e2e_workflow.rs` | covered |
| Editing | multi-cursor and selections | `src/editor.rs` | editor unit tests | covered |
| Editing | duplicate/delete/sort lines | `src/editor.rs` | `editing_command_workflow_covers_common_notepad_commands` | covered |
| Editing | search/replace and whole-word matching | `src/editor.rs`, `src/mcp.rs` | `tests/search_replace_workflow.rs` | covered |
| Editing | encoding and EOL preservation | `src/editor.rs` | editor unit tests | covered |
| Editing | syntax highlighting and language detection | `src/highlighter.rs`, `src/language.rs` | unit tests | covered |
| Navigation | bookmarks and code folding | `src/gui.rs`, `src/editor.rs` | GUI smoke and editor tests | covered |
| Automation | macros | `src/macro.rs` | macro unit tests | covered |
| Integration | MCP stdio JSON-RPC | `src/mcp.rs` | `tests/mcp_workflow.rs` | covered |
| Integration | external-process plugins | `src/plugin.rs` | `tests/plugin_workflow.rs` | covered |
| Printing | HTML export and platform command | `src/print.rs` | `tests/print_workflow.rs`, CI smoke | covered |
| GUI | startup on Linux/macOS/Windows | `.github/workflows/build.yml` | GUI startup smoke | covered |
| GUI | deterministic menu/shortcut action replay | `src/gui_automation.rs` | `tests/gui_automation_workflow.rs` | covered |
| GUI | native mouse/window interaction matrix | pending | platform GUI driver | planned |
| Plugins | native NP++ ABI compatibility | pending | compatibility host and fixtures | planned |
| Plugins | stable rnotepad++ native C ABI contract | `src/native_plugin.rs` | `tests/native_plugin_workflow.rs` | covered |
| Stability | long-running and large-file soak | `tests/performance_workflow.rs` | 250,000-line index plus 100 edit cycles under 5 seconds | covered |
