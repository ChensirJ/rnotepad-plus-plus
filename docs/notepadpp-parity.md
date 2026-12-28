# Notepad++ parity checklist

This checklist is the implementation map for the Rust editor. Every completed
row has a regression test or CI step named in the evidence column.

## Versioned edit-command comparison

Baseline: [Notepad++ v8.8.8](https://github.com/notepad-plus-plus/notepad-plus-plus/tree/v8.8.8).
See the [per-command inventory](notepadpp-edit-command-inventory.md) for the
full `IDM_EDIT_*` scope and commands without a binary comparison.
See the [shortcut and Scintilla action inventory](notepadpp-shortcut-action-inventory.md) for separately tracked dispatch paths.
The official Windows binary was exercised at commit `0296db8` in
[run 52197550724, Windows job 161411541269](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52197550724/job/161411541269).
The byte-comparison step passed before the workflow was cancelled. These
results apply to the fixtures, not full command parity.

| Notepad++ command | Rust implementation | Comparison scope | Status |
|---|---|---|---|
| Cut | `EditorState::cut_selection`, top-panel button | Command 42001; reverse-select `αlpha` in a mixed-EOL document. Compare Notepad++ system clipboard text (decoded from UTF-16 and encoded as UTF-8) with the rnotepad++ clipboard payload, then compare edited and single-undo buffer bytes. | Clipboard payload, edit and undo match in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Copy | `EditorState::copy_selection`, top-panel button | Command 42002; reverse-select `αlp`. Compare Windows `CF_UNICODETEXT` from Notepad++ with the rnotepad++ clipboard payload as UTF-8, and verify both document buffers remain byte-identical to the original. | Unicode clipboard payload matches; buffer unchanged in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Paste | `EditorState::paste_selection`, document paste event | Command 42005; paste `αlp` from the Unicode clipboard over `beta` in a mixed-EOL document and compare edited and single-undo buffer bytes. | Edit and undo match in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Undo | `EditorState::undo`, top-panel Undo button | Delete a reverse-selected two-byte `α` from a mixed-EOL document. Compare the edited buffer and recovery after a single Notepad++ menu dispatch (`42003`). | Windows comparison pending |
| Backspace (Scintilla) | `EditorState::backspace_at_cursors` | `SCI_DELETEBACK` (`2326`), the default Backspace action. Delete a reverse-selected UTF-8 `α`; compare the edited buffer, collapsed selection byte range and buffer after one undo. | Windows direct-message comparison pending |
| Redo | `EditorState::redo` | Command 42004; delete a reverse Unicode selection spanning CRLF and LF, undo once, then redo once. Compare the full buffer at all three stages. | Edit, undo and redo match in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Split Lines | `EditorState::split_lines_at_column`, top-panel button (80 columns) | Command 42012; constrain wrapping with a fixed Scintilla edge and split the caret line in a mixed-EOL document. Compare the inserted CRLF and single-undo bytes. The Rust command uses character columns; viewport/font-dependent wrapping is not covered. | Windows comparison pending |
| Reverse Line Order | `EditorState::reverse_line_order`, top-panel button | Command 42083; reverse a Unicode stream selection using the document's CRLF delimiter, leaving an embedded LF inside its item. Compare edited and single-undo buffer bytes. | Windows comparison pending |
| Remove Consecutive Duplicate Lines | `EditorState::remove_consecutive_duplicate_lines`, top-panel button | Command 42077; seed adjacent Unicode lines with CRLF and LF, remove only a byte-identical adjacent duplicate, and compare the edited and single-undo buffers. | Windows comparison pending |
| Remove Any Duplicate Lines | `EditorState::remove_duplicate_lines`, Ctrl/Command+Alt+D | Command 42079; seed two non-adjacent CRLF-terminated `αlpha` lines in a mixed-EOL buffer. Compare the input, the first occurrence retained after removal, and the buffer after one undo. | Edit and single-undo bytes match in [Windows job 161446618693](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52208523687/job/161446618693); the subsequent GUI Save step failed independently. |
| Sort Lines Lexicographically Ascending | `EditorState::sort_lines_at_cursors` | Command 42059; reverse-select parts of two unsorted CRLF lines containing ASCII and Unicode, leaving subsequent LF and CRLF lines untouched. Compare edited and single-undo buffer bytes. | Windows comparison pending |
| Sort Lines Lexicographically Descending | `EditorState::sort_lines_at_cursors_with_order` | Command 42060; reverse-select parts of the two CRLF lines in the ascending fixture output, sort descending, and compare the edited and single-undo buffers. | Windows comparison pending |
| Select All | `CursorSet::select_all`, GUI Select All shortcut | Command 42007; expand a partial reverse selection to the entire mixed-EOL Unicode document. Compare Scintilla's selection start and end in bytes and confirm that the buffer is unchanged. | Byte range `0..40` matches; buffer unchanged in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Move Line Up | `EditorState::move_lines` | Command 42014; move the complete lines of a partial reverse selection above the preceding CRLF line. | Edit and single-undo bytes match in [Windows job 161433485610](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52204414564/job/161433485610) |
| Indent | `EditorState::indent_lines_at_cursors` | Command 42008; add one leading tab to an already tab-indented Unicode line with a partial reverse selection in the mixed-EOL fixture. | Edit and undo match in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Unindent | `EditorState::unindent_lines_at_cursors` | Command 42009; remove one leading tab from an LF-terminated Unicode line. | Edit and undo match in [Windows job 161440172017](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206512548/job/161440172017) |
| Transpose Line | `EditorState::transpose_line`, top-panel button | [v8.8.8 `Parameters.cpp`](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/Parameters.cpp#L589) binds Ctrl+T to `SCI_LINETRANSPOSE` (`2339`) rather than menu ID `42011`. | [Windows job 161442421188](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52207220305/job/161442421188): legacy dispatch left the buffer unchanged; Scintilla edit and single-undo bytes match. |
| Move Line Down | `EditorState::move_lines` | Command 42015; partial reverse selection moves a CRLF line and an LF line below the next CRLF line. | Edit and single-undo comparison step passed in [Windows job 161434280298](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52204663905/job/161434280298) |
| Delete selection | `EditorState::delete_at_cursors` | Command 42006; reverse selection from inside `beta` to inside `keep`, crossing both CRLF and LF. | Edit and single-undo comparison step passed in [Windows job 161432576787](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52204133209/job/161432576787) |
| Duplicate Current Line | `EditorState::duplicate_lines_at_cursors` | Command 42010; mixed EOL with CRLF document mode, targeting an LF-terminated line and the final unterminated line. | Edit and single-undo comparison step passed in [Windows job 161429829401](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52203286267/job/161429829401) |
| Join Lines | `EditorState::join_selected_lines`, top-panel button | Command 42013, partial reverse selection spanning CRLF and LF. | Edit and single-undo comparison step passed in [Windows job 161427925067](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52202685065/job/161427925067) |
| Uppercase | `EditorState::uppercase_selections` | Command 42016; reverse selection with Greek and ASCII characters spanning two lines. | Edit and single-undo comparison step passed in [Windows job 161430552744](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52203511826/job/161430552744) |
| Lowercase | `EditorState::lowercase_selections` | Command 42017; reverse selection of `ΑLPHA` and `BETA` in a mixed-EOL document. | Edit and single-undo comparison step passed in [Windows job 161431324296](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52203744491/job/161431324296) |
| Invert Case | `EditorState::toggle_case_selections` | Command 42071; reverse selection of `keep`, `ΑLPHA`, and `BETA` across CRLF and LF. | Edit and single-undo comparison step passed in [Windows job 161432002307](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52203953335/job/161432002307) |
| Trim Leading Space | `EditorState::trim_leading_whitespace_in_selection`, top-panel button | Local whole-document and selection tests; Windows binary exercised on the mixed-EOL cross-line selection. | Windows edit and single-undo bytes match for the selection fixture |
| Trim Trailing Space | `EditorState::trim_trailing_whitespace_in_selection`, top-panel button | Command 42024, mixed-EOL reverse cross-line selection. | Edit and single-undo comparison step passed in [Windows job 161426850674](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52202352360/job/161426850674) |
| Trim Leading and Trailing Space | `EditorState::trim_both_whitespace_in_selection`, top-panel button | Command 42043, mixed-EOL cross-line selection. | Windows edit and single-undo bytes match |
| Remove Empty Lines | `EditorState::remove_empty_lines_in_selection`, top-panel button | Command 42055 in whole-document and reverse cross-line selection modes. | Windows edit and single-undo bytes match in both modes |
| Remove Empty Lines (Containing Blank Characters) | `EditorState::remove_whitespace_only_lines_in_selection`, **Remove Empty Lines (Including Spaces)** button | Command 42056, mixed-LF/CRLF document with empty and space/tab-only lines. | Windows edit and single-undo bytes match for the whole-document fixture |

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
| GUI | native mouse/window interaction matrix | platform GUI drivers | Linux Xvfb and [Windows job 161423398030](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52201277397/job/161423398030) verified that clicking Save wrote the expected bytes; the Windows job subsequently failed in performance-benchmark linking. | Partial |
| Plugins | Notepad++ v8.8.8 Unicode plugin ABI | `src/notepadpp_plugin.rs`, `fixtures/notepadpp_append/` | [Windows job 161412658690](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52197877871/job/161412658690) at `537f634`: the same DLL ran **Append parity marker** in both hosts; `notepadpp_append_plugin_matches_official_host` passed. | Byte-exact output verified for synchronous `SCI_APPENDTEXT` only |
| Plugins | Notepad++ Unicode selection command | `src/notepadpp_plugin.rs`, `fixtures/notepadpp_selection/` | [Windows job 161418276689](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52199656735/job/161418276689) at `b058228`: the same DLL read `αlpha` via `SCI_GETSELTEXT` and wrapped it via `SCI_REPLACESEL`. | Windows edit and single-undo bytes match for the UTF-8 selection fixture |
| Plugins | Notepad++ caret-position insertion | `SCI_GETCURRENTPOS`, `SCI_INSERTTEXT` | [Windows job 161425028608](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52201782326/job/161425028608) at `68468e4`: the same DLL inserted `<caret>` immediately after the two-byte `α`. | Windows edit and single-undo bytes match |
| Plugins | Notepad++ document and line reads | `SCI_GETLENGTH`, `SCI_GETLINECOUNT`, `SCI_GETLINE` | The same DLL reported 40 bytes, 7 lines, and the exact bytes of the first three lines, including a UTF-8 `α` line ending in LF. Both hosts undid the appended report once. | Byte assertions passed in [Windows job 161444532229](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52207876901/job/161444532229); the later GUI Save step failed independently. |
| Plugins | [URL Plugin 1.2.0.0 x64](https://github.com/SinghRajenM/nppURLPlugin/releases/tag/1.2.0.0) | Unmodified release DLL; current-view query, selection byte range and `SCI_GETTEXTRANGE` | Pin the release archive hash, point both hosts at the same DLL, and run Encode URL in replace-in-place mode on `  keep`. Compare `%20%20keep` and the single-undo buffer. | Windows execution pending |
| Plugins | stable rnotepad++ native C ABI contract | `src/native_plugin.rs` | `tests/native_plugin_workflow.rs` | covered |
| Stability | long-running and large-file soak | `tests/performance_workflow.rs` | 250,000-line index plus 100 edit cycles under 5 seconds | covered |
