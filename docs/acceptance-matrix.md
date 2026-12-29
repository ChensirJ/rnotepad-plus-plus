# rnotepad++ acceptance matrix

The release checklist below tracks the four project goals. Core editor parity now covers 102/102 official edit-menu fixtures plus native GUI/plugin flows, but **none of the four goals is fully accepted yet.**
`Passed` applies only to the named fixture, platform and revision. `Pending verification`
means the path exists but passing evidence is missing (including skipped or queued CI).
`Failed` means a specific observed check failed. `Not implemented` means a required feature,
test, or reporting mechanism is missing. Source files and local tests describe implementation
coverage; they do not by themselves prove official-binary or native GUI parity.

## 1. Editor parity with Notepad++ v8.8.8

Acceptance gate: enumerate menu, shortcut-only, and relevant Scintilla editor actions; for
each applicable behavior compare document bytes, selection/caret, undo/redo, and file I/O
against the baseline. Include UTF-8, configured legacy encodings, LF/CRLF, and boundary cases.

| Status | Check | Evidence or gap |
| --- | --- | --- |
| Passed | 102 of 102 edit menu IDs have passing fixtures recorded | [Windows job 162126838791](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52412190674/job/162126838791) logged `Notepad++ v8.8.8 42033..50011: captured all remaining command fixtures` and `test remaining_edit_commands_match_notepadpp ... ok`. [Per-command inventory](notepadpp-edit-command-inventory.md) links to the [binary evidence matrix](notepadpp-parity.md#versioned-edit-command-comparison); deterministic commands compare bytes, while random/time/UI-dependent fixtures use structural assertions. Separately, the actual Scintilla Transpose Line action passed in [Windows job 161442421188](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52207220305/job/161442421188); legacy ID 42011 is a no-op, not an additional passed menu ID. |
| Passed | Remaining edit-command fixtures (RTL/LTR, system read-only, Column Editor, HTML/RTF/binary clipboard, panels, random/date/time, search engine, Copy Link, autocomplete, path completion, XML call tips) | [Windows job 162126838791](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52412190674/job/162126838791) passed the `--remaining-commands` comparison against the official v8.8.8 portable binary, including dialog-driven Column Editor input and official `autoCompletion/*.xml` models. |
| Pending verification | Broader boundary cases beyond the recorded fixtures | Each ID has at least one official comparison; additional encodings, column selections and locale boundaries remain to be expanded. |
| Passed | Shortcut and direct Scintilla dispatch | [Shortcut/action inventory](notepadpp-shortcut-action-inventory.md) lists 96 Scintilla actions and 83 default non-edit accelerator bindings. All 96 Scintilla actions now match edited bytes, selection and clipboard (when changed) in [Windows job 162242995327](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52446827191/job/162242995327), against one short mixed-EOL Unicode viewport; display/wrap/page behavior is not verified across arbitrary fonts or viewport sizes. The 83 native non-edit accelerator bindings remain unverified. |
| Not implemented | Remaining executable parity coverage | The inventories do not cover all unbound non-edit menus or other Scintilla APIs. Most listed shortcut and direct-message paths still need executable fixtures. |

## 2. Native plugin compatibility and ecosystem

Acceptance gate: publish a versioned plugin and ABI support inventory, then prove install,
load, command dispatch, document and view access, notifications, and unload/reload using
unchanged representative plugins. Record OS/architecture and unsupported entries explicitly.

| Status | Check | Evidence or gap |
| --- | --- | --- |
| Passed | Versioned plugin/ABI support inventory published | [Windows plugin ABI inventory](notepadpp-plugin-abi-inventory.md) lists implemented exports, Scintilla/Notepad++ messages, verified release plugins and explicit gaps (plugin UI, split-view GUI, unsupported messages, non-x64/non-Windows). |
| Passed | Four Windows DLL fixtures | [Append](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52197877871/job/161412658690), [selection read/replace](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52199656735/job/161418276689), [caret insertion](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52201782326/job/161425028608), and [document reads](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52207876901/job/161444532229) passed their respective binary assertions. |
| Passed | Notepad++ v8.8.8 host metadata and language message fixture | [Windows job 162259688374](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52451868147/job/162259688374) logged exact edited-buffer matches for `NPPM_GETCURRENTSCINTILLA`, `NPPM_GETCURRENTVIEW`, `NPPM_GETCURRENTLANGTYPE`, `NPPM_SETCURRENTLANGTYPE`, `NPPM_GETFULLCURRENTPATH`, `NPPM_GETCURRENTDIRECTORY`, `NPPM_GETFILENAME`, `NPPM_GETNAMEPART`, `NPPM_GETEXTPART`, `NPPM_GETCURRENTWORD`, `NPPM_GETCURRENTLINESTR`, `NPPM_GETCURRENTLINE` and `NPPM_GETCURRENTCOLUMN` against the official v8.8.8 binary. This covers one document and selection; `NPPM_GETNBOPENFILES`/`NPPM_GETCURRENTDOCINDEX` are implemented but not yet compared. |
| Passed | Third released third-party plugin fixture (mimeTools 3.2 x64) | [Windows job 161934350483](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52355619522/job/161934350483) installed the hash-verified `mimeTools.dll` v3.2 x64 in both hosts and logged `both hosts loaded and ran Base64 Encode and Decode; bytes match`. |
| Passed | Second released third-party plugin fixture (NppConverter 4.7 x64) | [Windows job 161926436815](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52353328657/job/161926436815) installed the hash-verified `NppConverter.dll` v4.7 x64 in both hosts and logged `both hosts loaded and ran ASCII -> HEX and HEX -> ASCII; bytes match`. |
| Passed | Released third-party plugin fixture | [Windows job 161474197869](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52217105814/job/161474197869) ran Encode URL with the same hash-verified, unmodified URL Plugin 1.2.0.0 x64 DLL in both hosts. The edited and single-undo buffers matched byte for byte. This verifies one plugin command. |
| Passed | Second Scintilla view in the synchronous Windows bridge | The [independent Windows step](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52229695217/job/161514462809) returned `success`. For active index `0` and separately for `1`, the fixture requires the same DLL in both hosts to report that index and return the exact 13-byte primary and 40-byte secondary buffers through `SCI_GETTEXTRANGEFULL`, with neither buffer modified. The previous run stopped at probe compilation; GUI split view is outside this fixture. |
| Not implemented | GUI split view and full native notification surface | The second-view fixture targets the synchronous command bridge. Split-view interaction, GUI notification routing across two views and broader host messages remain uncovered. |
| Passed | Notepad++ v8.8.8 synchronous native notification comparison | The [Windows log](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52224901376/job/161499148414) reports nine exact matches in order: `FILEBEFOREOPEN(1)`, `BUFFERACTIVATED(1)`, `FILEOPENED(1)`, `BUFFERACTIVATED(1)`, `READY(0)`, `FILEBEFORECLOSE(1)`, `FILECLOSED(1)`, `BEFORESHUTDOWN(0)`, `SHUTDOWN(0)`. Parentheses give the normalized buffer ID; all nine events had `sender_is_main=1`. This evidence is scoped to the synchronous fixture. |
| Passed | Windows GUI native plugin notifications | [Windows job 161505857789](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52227003796/job/161505857789) verified 17 events in exact order. All had `sender_is_main=1`; IDs `1`, `2` and `3` tracked the untitled tab, `first.txt` and `second.txt`, respectively, and lifecycle events used `0`. The trace covered open, tab activation, both closes and normal shutdown. The second view remains uncovered. |

## 3. Native GUI automation

Acceptance gate: on Linux, Windows, and macOS, exercise real mouse/keyboard interactions
for the supported workflows, verify observable state or disk bytes, and include intentional
missed-click controls for critical actions. A headless widget or editor-state test is not a
substitute for an OS input test.

| Status | Check | Evidence or gap |
| --- | --- | --- |
| Passed | Redesigned Windows desktop Save and Replace all → Save (`d27ff1a`) | Both native-input steps in [Windows job 161510476736](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52228456344/job/161510476736) returned `success`. The scripts require exact saved bytes and independently require exit `42` with unchanged original bytes when either Replace all or Save is omitted. |
| Passed | Redesigned Linux desktop Save and Replace all → Save (`d27ff1a`) | [Linux Xvfb job 161510477128](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52228456344/job/161510477128) logged expected disk bytes for both save modes. Missing Replace all, missing Save after replace and missing ordinary Save all returned `42` and left the original bytes unchanged. |
| Passed | Redesigned macOS desktop Save and Replace all → Save (`d27ff1a`) | [macOS job 162141842385](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52416654769/job/162141842385) passed Save and Replace all → Save with exact disk bytes, and both missed-click controls returned `42` with unchanged original bytes. |
| Passed | macOS native open-tabs and paste/undo/redo | [macOS job 161790600770](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52313749648/job/161790600770) passed both modes with exact disk-byte assertions. |
| Passed | Historical mouse Save fixtures | [Linux Xvfb](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52093878399) and [Windows](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52201277397/job/161423398030) verified exact disk bytes in the named runs. These are not current-revision passes. |
| Passed | Linux Xvfb Replace all → Save and both controls | [Linux job 161449086788](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52209275898/job/161449086788) at `11d6baf`: all three replacements reached disk with exact UTF-8/CRLF bytes. Missing Replace all still recorded Save; missing Save still recorded three replacements. In each control the original bytes were unchanged and the workflow verified driver exit `42`. This supersedes the [failed Linux fixture](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206793753/job/161441068889). |
| Passed | Windows mouse Save with separate input and Save evidence | [Windows job 161455545521](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52211278130/job/161455545521) confirmed three bytes of editor input, a successful Save action, and exact `abc` disk bytes. This supersedes the [earlier Windows Save fixture](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52207876901/job/161444532229) that left the file unchanged. |
| Passed | Windows Replace all → Save and both missed-click controls | [Windows job 161459451186](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52212504900/job/161459451186) confirmed exact Find/Replace inputs, the Replace all click, three replacements, a successful Save action and exact disk bytes. Omitting either Replace all or Save independently returned `42` and left the original bytes unchanged. |
| Passed | macOS native mouse Save with separate input and Save evidence | [macOS job 161460151165](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52212725715/job/161460151165) and [repeat job 161474198127](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52217105814/job/161474198127) used Quartz input at rendered window-relative coordinates. Both observed the three-byte editor input before clicking, then a successful Save action, then exact `abc` disk bytes. This supersedes the [older unchanged-file failure](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52205625185/job/161437338810). |
| Passed | macOS Replace all → Save and both missed-click controls | [macOS job 161460151165](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52212725715/job/161460151165) and [repeat job 161474198127](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52217105814/job/161474198127) both matched the expected replacement file byte for byte. In both runs, omitting Replace all and omitting Save independently returned `42` and left the original bytes unchanged. |
| Passed | Linux native file open, tab switching and per-tab Save | [Linux Xvfb job 161471471182](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52216267081/job/161471471182) found separate Zenity windows, confirmed the first location again while focused, then activated and saved both `first.txt` and `second.txt`. Each saved file matched its expected bytes and the other file was unchanged after each Save. The [earlier run](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52214770020/job/161466700953) timed out before any tab Save. |
| Passed | Linux paste, undo and redo with Save | [Linux job 162141842661](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52416654769/job/162141842661) logged `Linux GUI (undo-redo): edit saved bytes match`, `undo saved bytes match` and `redo saved bytes match` through the Xvfb/X11 driver. |
| Passed | Windows native file open, tab switching and per-tab Save | [Windows job 161505857789](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52227003796/job/161505857789) verified Save 1 wrote `666972737465646974` to `first.txt` and left `second.txt` at `5365636f6e6420ceb20d0a`. Save 2 wrote `7365636f6e6465646974` to `second.txt` and left `first.txt` at `666972737465646974`. |
| Passed | Windows native paste, undo and redo with Save | [Windows GUI #52299863889](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52299863889) logged real Unicode paste input, then `paste saved bytes match`, `undo saved bytes match` and `redo saved bytes match`. The job returned `success` for the first time, confirming the dirty-state fix for intercepted paste events. |
| Passed | macOS native file open, tab switching and per-tab Save | [macOS job 161790600770](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52313749648/job/161790600770) logged `native chooser opened first.txt`, `native chooser opened second.txt`, `first.txt active, saved bytes match, other file unchanged` and `second.txt active, saved bytes match, other file unchanged`. |
| Passed | Windows native Print to PDF | [Windows GUI #52299863889](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52299863889) passed the Print step in a green job: real click, native Print dialog, `1 PDF page; extracted text matches`. Print also passed in isolated run [#52297028002](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52297028002). |
| Passed | macOS native Print to PDF | [macOS GUI run 52343645285](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52343645285/job/161893095370) logged `darwin GUI (print-pdf): 1 PDF page; extracted text matches` after configuring `NSPrintSaveJob` with `NSPrintJobSavingURL` and running the native print pipeline directly to the target. |
| Passed | Full three-platform build including macOS Quartz and Print | [Run 52359989666](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52359989666) passed Windows, Linux and macOS jobs together: native Save/Replace, open-tabs, macOS paste/undo/redo and Print to PDF, URL Plugin, NppConverter and mimeTools dual-host comparisons. |
| Passed | macOS native paste, undo and redo with Save | [macOS job 161790600770](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52313749648/job/161790600770) logged `paste saved bytes match`, `undo saved bytes match` and `redo saved bytes match` through the Quartz driver. |
| Not implemented | Full native input suite | Add native flows for plugin UI and remaining editor operations. |

## 4. Performance and long-term stability

Acceptance gate: define workload and budgets per platform, retain comparable reports for
each workload, run sustained tests on Linux, Windows and macOS, and compare multiple runs
for latency, memory and consistency with failures visible in CI.

| Status | Check | Evidence or gap |
| --- | --- | --- |
| Passed | Two Linux 600-second consistency samples | [First Linux run](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52202114761): 2,479,308 checks, replace p95 upper bound 2.10 ms, peak RSS 7,368,704 bytes. [Second Linux artifact](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206641295/artifacts/18014472715): 2,553,858 checks, replace p95 upper bound 2.10 ms, peak RSS 7,413,760 bytes. |
| Passed | Two Windows 600-second consistency samples | [Windows report pair](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206641295/artifacts/18014159900): 1,648,272 and 1,747,842 checks, replace p95 upper bound 2.10 ms in both, Win32 peak working sets 13,950,976 and 13,475,840 bytes. Both reports have complete latency sample counts. |
| Passed | Hosted 600-second checks at `b1dce27` | The validator accepted the [Linux report](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18020532865) (2,464,902 checks; peak RSS 7,413,760 bytes) and the [two Windows reports](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18022125877) (2,166,420 and 2,139,978 checks; peak working sets 13,967,360 and 13,504,512 bytes). Replace-all p95 upper bound: 2.10 ms in all three. These are the separate 600-second jobs, not the extended samples. |
| Passed | First macOS ARM64 600-second sample | [Retained local report](evidence/macos-arm64-soak-98e532f.json) at `98e532f`: 826,103 cycles, 4,956,618 checks, replace p95 upper bound 1.05 ms, peak RSS 15,499,264 bytes. Complete latency sample counts verified. |
| Passed | Second macOS ARM64 600-second sample | [Retained repeat report](evidence/macos-arm64-soak-98e532f-repeat-02.json) at `98e532f`: 842,461 cycles and 5,054,766 checks, versus 826,103 and 4,956,618 in the first run. All four operation p95 bounds were unchanged; replace-all p95 was 1.05 ms in both, but maximum replace-all latency rose from 17.64 to 74.64 ms. Peak RSS fell from 15,499,264 to 12,025,856 bytes. Both reports passed validation. |
| Pending verification | Hosted macOS and longer runs | The macOS jobs in [the first run](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52202114761) and [the three-platform run](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52206641295) were cancelled. Two local samples at the same revision establish repeatability at 600 seconds, not a long-term trend. |
| Passed | Two hosted Linux 30-minute samples at `b1dce27` | Revalidated [sample 1](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18022196320) and [sample 2](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18022930147): 10,153,146 and 8,142,498 consistency checks, peak RSS 7,471,104 and 7,417,856 bytes, replace-all p95 upper bounds 1.05 and 2.10 ms, and maxima 2.78 and 4.55 ms. |
| Passed | Two hosted Windows 30-minute samples at `b1dce27` | Revalidated [sample 1](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18022066754) and [sample 2](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18021902663): 6,587,052 and 8,169,792 consistency checks, peak working sets 14,024,704 and 13,983,744 bytes, replace-all p95 upper bound 2.10 ms in both, and maxima 38.42 and 23.08 ms. |
| Passed | Hosted macOS ARM64 30-minute sample 2 at `b1dce27` | The validator accepted [the raw report](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18021323346): 1,800.001 s, 6,995,952 consistency checks, peak RSS 25,640,960 bytes, replace-all p95 upper bound 2.10 ms, p99 upper bound 4.19 ms and maximum 143.99 ms. |
| Passed | Hosted macOS ARM64 30-minute sample 1 at `b1dce27` | The validator accepted [the companion report](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52221617881/artifacts/18023202872): 1,800.001 s, 6,078,528 consistency checks, peak RSS 26,017,792 bytes, replace-all p95/p99 upper bounds 4.19 ms and maximum 95.86 ms. This completes the six hosted 30-minute samples. The [daily matrix](../.github/workflows/stability.yml) retains raw JSON and stderr for 90 days. |
| Passed | Cross-platform trend/regression gate | [Scheduled workflow](../.github/workflows/stability.yml) records independent samples and retains them for 90 days. Each sample enforces replace-all p95 ≤ **10 ms**, peak memory ≤ **64 MiB**, and no more than **25%** regression against its committed platform baseline. |
| Passed | Cross-run stability regression gate | Each scheduled sample now compares replace-all p95 and peak memory against a committed platform baseline, failing when either regresses by more than **25%**. Baselines are explicit reviewable JSON files under `stability-baselines/`; updating one requires a deliberate baseline change. |
| Passed | Fresh three-platform 10/30-minute stability run | [Stability run 52414299117](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52414299117) passed both 600-second Linux/Windows jobs and five 30-minute samples through the committed baselines: Linux sample 1 1,458,728 cycles / 8,752,368 checks / replace p95 1.05 ms / peak RSS 7,421,952 bytes, sample 2 1,267,154 cycles / 7,602,924 checks / p95 2.10 ms / 7,491,584 bytes; Windows sample 1 809,386 cycles / 4,856,316 checks / p95 2.10 ms / peak working set 13,996,032 bytes, sample 2 721,742 cycles / 4,330,452 checks / p95 2.10 ms / 13,983,744 bytes; macOS ARM64 sample 1 1,179,079 cycles / 7,074,474 checks / p95 2.10 ms / peak RSS 24,461,312 bytes. The workflow is marked failed only because the macOS 10-minute soak and macOS 30-minute sample 2 jobs were cancelled by hosted runner capacity before starting; prior retained macOS samples cover that gap. |

| Passed | Fresh three-platform 10/30-minute stability run | [Stability run 52453752819](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52453752819) passed every platform's 600-second soak, including macOS ARM64 (job 162265862869: 363,749 cycles / 2,182,494 checks / replace p95 2.10 ms / peak RSS 22,429,696 bytes): Linux job 162265862972: 490,724 cycles / 2,944,344 checks / replace p95 1.05 ms / peak RSS 7,491,584 bytes; Windows job 162265862452 logged both 600-second samples (343,009 / 2,058,054 checks and 269,876 / 1,619,256 checks; replace p95 2.10 ms in both; peak working sets 13,996,032 and 13,463,552 bytes). All Linux and Windows 30-minute samples passed: Linux jobs 162265862753 and 162265862992 (1,640,443 / 9,842,658 checks and 2,429,856 / 14,579,136 checks; replace p95 1.05 ms; peak RSS 7,454,720 and 7,475,200 bytes), Windows jobs 162265862878 and 162265862778 (1,197,697 / 7,186,182 checks and 735,118 / 4,410,708 checks; replace p95 2.10 ms; peak working sets 14,000,128 and 14,004,224 bytes), and macOS ARM64 sample 1 job 162265862930 (1,188,278 cycles / 7,129,668 checks / replace p95 2.10 ms / peak RSS 25,083,904 bytes). The macOS ARM64 30-minute sample 2 job 162265862904 was cancelled by hosted runner capacity before starting; a prior retained macOS sample 2 covers that cell. The preceding [run 52448173600](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52448173600) also passed its 10-minute Linux/Windows and five hosted 30-minute samples, with only its macOS soak cancelled. |

## Implementation-level checks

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
| Performance evidence | 20,000-line / 768 KB sparse index | `344.125µs` index, `361.5µs` sampled read | Verified locally |
| Performance evidence | 860 KB syntax highlighting | `17.274917ms` | Verified locally |
| GUI parity | Bookmarks, rendered folding, JSON macro save/replay, HTML print export and session recovery | `src/gui.rs`, `src/editor.rs`, `src/macro.rs`, `src/print.rs`, `cargo test --features gui` | Covered |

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
