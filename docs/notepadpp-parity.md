# Notepad++ parity checklist

This checklist is the implementation map for the Rust editor. Every completed
row has a regression test or CI step named in the evidence column.

## Versioned edit-command comparison

Baseline: [Notepad++ v8.8.8](https://github.com/notepad-plus-plus/notepad-plus-plus/tree/v8.8.8).
Comparison here is against the tagged source; the Windows binary has not been
exercised. The broad coverage checklist below is not a parity verdict.

| Notepad++ command | Rust implementation | Comparison scope | Status |
|---|---|---|---|
| Trim Leading Space | `EditorState::trim_leading_whitespace_in_selection`, top-panel button | v8.8.8 `doTrim(lineHeader)` removes `^[\t ]+`. Whole-document and cross-line selection fixtures cover mixed EOL, a selection ending at the next line's start, and byte-exact undo. | Text output checked against the source rule; Windows binary and post-edit selection state unverified |
| Trim Trailing Space | `EditorState::trim_trailing_whitespace` | Existing tests; selection and EOL behavior not compared to baseline. | Implemented, parity unverified |
| Trim Leading and Trailing Space | `EditorState::trim_both_whitespace_in_selection`, top-panel button | `doTrim(lineBoth)`; Windows CI dispatches command 42043, compares the mixed-EOL selection's edited bytes, then compares the bytes after one undo. | Implemented; Windows binary verification pending |
| Remove Empty Lines | `EditorState::remove_empty_lines_in_selection`, top-panel button | Windows CI dispatches command 42055 in whole-document and reverse cross-line selection modes. It compares edited and single-undo bytes, including selected whitespace-only and unselected empty lines that must survive. | Local regression passes; Windows binary verification pending |
| Remove Empty Lines (Containing Blank Characters) | `EditorState::remove_whitespace_only_lines_in_selection`, **Remove Empty Lines (Including Spaces)** button | Windows CI dispatches command 42056 and compares edit and single-undo bytes on a mixed-LF/CRLF document containing empty lines and a space/tab-only line. | Local regression passes; Windows binary verification pending |

## Existing coverage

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
| Plugins | Notepad++ v8.8.8 Unicode plugin ABI | `src/notepadpp_plugin.rs`, `fixtures/notepadpp_append/` | Windows CI builds one DLL against the tagged headers and compares its `SCI_APPENDTEXT` output in both hosts. | First bridge and fixture implemented; Windows execution pending |
| Plugins | stable rnotepad++ native C ABI contract | `src/native_plugin.rs` | `tests/native_plugin_workflow.rs` | covered |
| Stability | long-running and large-file soak | `tests/performance_workflow.rs` | 250,000-line index plus 100 edit cycles under 5 seconds | covered |
