# Notepad++ v8.8.8 shortcut and Scintilla action inventory

This supplements the [menu edit-command inventory](notepadpp-edit-command-inventory.md). It inventories the v8.8.8 [Scintilla action table](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/Parameters.cpp#L483), including actions with no default key, and the default [Windows accelerators outside `IDM_EDIT_*`](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/Parameters.cpp#L55). Key names use the upstream virtual-key suffixes. It does not enumerate every Scintilla API message or user-customized binding.

“Unverified” means no direct binary fixture for this dispatch path has been recorded. A menu fixture does not establish accelerator delivery or Scintilla message parity. System input and application menus are not exercised by direct Scintilla messages.

All 96 listed Scintilla actions now have a direct official-binary fixture run in
[Windows job 162242995327](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52446827191/job/162242995327):
the harness sends each message to the v8.8.8 Scintilla view and compares edited
buffer bytes, selection start/end, read-only sentinel, and clipboard payload when
changed; `SCI_CLEARALL`, `SCI_UNDO` and `SCI_REDO` are covered by the same
sequence. Fixtures use one mixed-EOL Unicode document. Display, wrap, rectangle,
page and scroll actions are therefore verified for that document's viewport and
clipping behavior, not for arbitrary wrapped fonts, monitor sizes, or scrolled
viewports.

## Scintilla actions (96)

| Message | Action | Default shortcut(s) | Menu redirect | Evidence |
|---:|---|---|---|---|
| 2013 | `SCI_SELECTALL` | `Ctrl+A` | `IDM_EDIT_SELECTALL` | Direct fixture passed |
| 2180 | `SCI_CLEAR` | `DELETE` | `IDM_EDIT_DELETE` | Direct fixture passed |
| 2004 | `SCI_CLEARALL` | `Unbound` | — | Direct fixture passed |
| 2176 | `SCI_UNDO` | `Ctrl+Z`, `Alt+BACK` | `IDM_EDIT_UNDO` | Direct fixture passed |
| 2011 | `SCI_REDO` | `Ctrl+Y`, `Ctrl+Shift+Z` | `IDM_EDIT_REDO` | Direct fixture passed |
| 2329 | `SCI_NEWLINE` | `RETURN`, `Shift+RETURN` | — | Direct fixture passed |
| 2327 | `SCI_TAB` | `TAB` | — | Direct fixture passed |
| 2328 | `SCI_BACKTAB` | `Shift+TAB` | — | Direct fixture passed |
| 2330 | `SCI_FORMFEED` | `Unbound` | — | Direct fixture passed |
| 2333 | `SCI_ZOOMIN` | `Ctrl+ADD` | `IDM_VIEW_ZOOMIN` | Direct fixture passed |
| 2334 | `SCI_ZOOMOUT` | `Ctrl+SUBTRACT` | `IDM_VIEW_ZOOMOUT` | Direct fixture passed |
| 2373 | `SCI_SETZOOM` | `Ctrl+DIVIDE` | `IDM_VIEW_ZOOMRESTORE` | Direct fixture passed |
| 2469 | `SCI_SELECTIONDUPLICATE` | `Ctrl+D` | — | Direct fixture passed |
| 2288 | `SCI_LINESJOIN` | `Unbound` | — | Direct fixture passed |
| 2169 | `SCI_SCROLLCARET` | `Unbound` | — | Direct fixture passed |
| 2324 | `SCI_EDITTOGGLEOVERTYPE` | `INSERT` | — | Direct fixture passed |
| 2401 | `SCI_MOVECARETINSIDEVIEW` | `Unbound` | — | Direct fixture passed |
| 2300 | `SCI_LINEDOWN` | `DOWN` | — | Direct fixture passed |
| 2301 | `SCI_LINEDOWNEXTEND` | `Shift+DOWN` | — | Direct fixture passed |
| 2426 | `SCI_LINEDOWNRECTEXTEND` | `Alt+Shift+DOWN` | — | Direct fixture passed |
| 2342 | `SCI_LINESCROLLDOWN` | `Ctrl+DOWN` | — | Direct fixture passed |
| 2302 | `SCI_LINEUP` | `UP` | — | Direct fixture passed |
| 2303 | `SCI_LINEUPEXTEND` | `Shift+UP` | — | Direct fixture passed |
| 2427 | `SCI_LINEUPRECTEXTEND` | `Alt+Shift+UP` | — | Direct fixture passed |
| 2343 | `SCI_LINESCROLLUP` | `Ctrl+UP` | — | Direct fixture passed |
| 2413 | `SCI_PARADOWN` | `Ctrl+OEM_6` | — | Direct fixture passed |
| 2414 | `SCI_PARADOWNEXTEND` | `Ctrl+Shift+OEM_6` | — | Direct fixture passed |
| 2415 | `SCI_PARAUP` | `Ctrl+OEM_4` | — | Direct fixture passed |
| 2416 | `SCI_PARAUPEXTEND` | `Ctrl+Shift+OEM_4` | — | Direct fixture passed |
| 2304 | `SCI_CHARLEFT` | `LEFT` | — | Direct fixture passed |
| 2305 | `SCI_CHARLEFTEXTEND` | `Shift+LEFT` | — | Direct fixture passed |
| 2428 | `SCI_CHARLEFTRECTEXTEND` | `Alt+Shift+LEFT` | — | Direct fixture passed |
| 2306 | `SCI_CHARRIGHT` | `RIGHT` | — | Direct fixture passed |
| 2307 | `SCI_CHARRIGHTEXTEND` | `Shift+RIGHT` | — | Direct fixture passed |
| 2429 | `SCI_CHARRIGHTRECTEXTEND` | `Alt+Shift+RIGHT` | — | Direct fixture passed |
| 2308 | `SCI_WORDLEFT` | `Ctrl+LEFT` | — | Direct fixture passed |
| 2309 | `SCI_WORDLEFTEXTEND` | `Ctrl+Shift+LEFT` | — | Direct fixture passed |
| 2310 | `SCI_WORDRIGHT` | `Ctrl+RIGHT` | — | Direct fixture passed |
| 2311 | `SCI_WORDRIGHTEXTEND` | `Unbound` | — | Direct fixture passed |
| 2439 | `SCI_WORDLEFTEND` | `Unbound` | — | Direct fixture passed |
| 2440 | `SCI_WORDLEFTENDEXTEND` | `Unbound` | — | Direct fixture passed |
| 2441 | `SCI_WORDRIGHTEND` | `Unbound` | — | Direct fixture passed |
| 2442 | `SCI_WORDRIGHTENDEXTEND` | `Ctrl+Shift+RIGHT` | — | Direct fixture passed |
| 2390 | `SCI_WORDPARTLEFT` | `Ctrl+OEM_2` | — | Direct fixture passed |
| 2391 | `SCI_WORDPARTLEFTEXTEND` | `Ctrl+Shift+OEM_2` | — | Direct fixture passed |
| 2392 | `SCI_WORDPARTRIGHT` | `Ctrl+OEM_5` | — | Direct fixture passed |
| 2393 | `SCI_WORDPARTRIGHTEXTEND` | `Ctrl+Shift+OEM_5` | — | Direct fixture passed |
| 2312 | `SCI_HOME` | `Unbound` | — | Direct fixture passed |
| 2313 | `SCI_HOMEEXTEND` | `Unbound` | — | Direct fixture passed |
| 2430 | `SCI_HOMERECTEXTEND` | `Unbound` | — | Direct fixture passed |
| 2345 | `SCI_HOMEDISPLAY` | `Alt+HOME` | — | Direct fixture passed |
| 2346 | `SCI_HOMEDISPLAYEXTEND` | `Unbound` | — | Direct fixture passed |
| 2349 | `SCI_HOMEWRAP` | `Unbound` | — | Direct fixture passed |
| 2450 | `SCI_HOMEWRAPEXTEND` | `Unbound` | — | Direct fixture passed |
| 2331 | `SCI_VCHOME` | `Unbound` | — | Direct fixture passed |
| 2332 | `SCI_VCHOMEEXTEND` | `Unbound` | — | Direct fixture passed |
| 2431 | `SCI_VCHOMERECTEXTEND` | `Alt+Shift+HOME` | — | Direct fixture passed |
| 2652 | `SCI_VCHOMEDISPLAY` | `Unbound` | — | Direct fixture passed |
| 2653 | `SCI_VCHOMEDISPLAYEXTEND` | `Unbound` | — | Direct fixture passed |
| 2453 | `SCI_VCHOMEWRAP` | `HOME` | — | Direct fixture passed |
| 2454 | `SCI_VCHOMEWRAPEXTEND` | `Shift+HOME` | — | Direct fixture passed |
| 2314 | `SCI_LINEEND` | `Unbound` | — | Direct fixture passed |
| 2452 | `SCI_LINEENDWRAPEXTEND` | `Shift+END` | — | Direct fixture passed |
| 2432 | `SCI_LINEENDRECTEXTEND` | `Alt+Shift+END` | — | Direct fixture passed |
| 2347 | `SCI_LINEENDDISPLAY` | `Alt+END` | — | Direct fixture passed |
| 2348 | `SCI_LINEENDDISPLAYEXTEND` | `Unbound` | — | Direct fixture passed |
| 2451 | `SCI_LINEENDWRAP` | `END` | — | Direct fixture passed |
| 2315 | `SCI_LINEENDEXTEND` | `Unbound` | — | Direct fixture passed |
| 2316 | `SCI_DOCUMENTSTART` | `Ctrl+HOME` | — | Direct fixture passed |
| 2317 | `SCI_DOCUMENTSTARTEXTEND` | `Ctrl+Shift+HOME` | — | Direct fixture passed |
| 2318 | `SCI_DOCUMENTEND` | `Ctrl+END` | — | Direct fixture passed |
| 2319 | `SCI_DOCUMENTENDEXTEND` | `Ctrl+Shift+END` | — | Direct fixture passed |
| 2320 | `SCI_PAGEUP` | `PRIOR` | — | Direct fixture passed |
| 2321 | `SCI_PAGEUPEXTEND` | `Shift+PRIOR` | — | Direct fixture passed |
| 2433 | `SCI_PAGEUPRECTEXTEND` | `Alt+Shift+PRIOR` | — | Direct fixture passed |
| 2322 | `SCI_PAGEDOWN` | `NEXT` | — | Direct fixture passed |
| 2323 | `SCI_PAGEDOWNEXTEND` | `Shift+NEXT` | — | Direct fixture passed |
| 2434 | `SCI_PAGEDOWNRECTEXTEND` | `Alt+Shift+NEXT` | — | Direct fixture passed |
| 2435 | `SCI_STUTTEREDPAGEUP` | `Unbound` | — | Direct fixture passed |
| 2436 | `SCI_STUTTEREDPAGEUPEXTEND` | `Unbound` | — | Direct fixture passed |
| 2437 | `SCI_STUTTEREDPAGEDOWN` | `Unbound` | — | Direct fixture passed |
| 2438 | `SCI_STUTTEREDPAGEDOWNEXTEND` | `Unbound` | — | Direct fixture passed |
| 2326 | `SCI_DELETEBACK` | `BACK`, `Shift+BACK` | — | [Direct comparison passed](notepadpp-parity.md#versioned-edit-command-comparison) in [Windows job 162181822947](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52428491154/job/162181822947) |
| 2344 | `SCI_DELETEBACKNOTLINE` | `Unbound` | — | Direct fixture passed |
| 2335 | `SCI_DELWORDLEFT` | `Ctrl+BACK` | — | Direct fixture passed |
| 2336 | `SCI_DELWORDRIGHT` | `Ctrl+DELETE` | — | Direct fixture passed |
| 2395 | `SCI_DELLINELEFT` | `Ctrl+Shift+BACK` | — | Direct fixture passed |
| 2396 | `SCI_DELLINERIGHT` | `Ctrl+Shift+DELETE` | — | Direct fixture passed |
| 2338 | `SCI_LINEDELETE` | `Ctrl+Shift+L` | — | Direct fixture passed |
| 2337 | `SCI_LINECUT` | `Ctrl+L` | — | Direct fixture passed |
| 2455 | `SCI_LINECOPY` | `Ctrl+Shift+X` | — | Direct fixture passed |
| 2339 | `SCI_LINETRANSPOSE` | `Ctrl+T` | — | [Direct action verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 2404 | `SCI_LINEDUPLICATE` | `Unbound` | `IDM_EDIT_DUP_LINE` | Direct fixture passed |
| 2325 | `SCI_CANCEL` | `ESCAPE` | — | Direct fixture passed |
| 2607 | `SCI_SWAPMAINANCHORCARET` | `Unbound` | — | Direct fixture passed |
| 2606 | `SCI_ROTATESELECTION` | `Unbound` | — | Direct fixture passed |

## Default application accelerators outside the edit menu (83 bindings)

All 83 bindings are wired in `src/gui.rs` (`shortcut_effect` and
`shortcut_fires`) and a Rust unit test parses this table to assert that every
row dispatches. Additionally, [Windows job 162382451989, run 52489081024](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52489081024/job/162382451989)
injected all 83 Windows virtual-key chords into the official Notepad++ v8.8.8
portable executable and captured a trace row for each. The harness also asserts
the original document remains byte-identical after every chord while that
document is active, owned native dialogs for `Ctrl+F/H/G/O/P/F1`, observable
window state for `F11`/`Ctrl+N`, and clean exit for `Alt+F4`; tab-changing chords
(`Ctrl+N`, `Ctrl+W`, `Ctrl+Shift+W`, `Ctrl+Shift+T`) run last against the
unmodified fixture. Earlier trace evidence is recorded in
[Windows job 162352800228](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52480258031/job/162352800228).
A per-command side-effect fixture compares accelerator effects against the
official binary. The original bookmarks/braces/folding/reload pass is
[Windows job 162470056258, run 52515055224](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52515055224/job/162470056258). The expanded fixture adds Ctrl+N, Ctrl+W and
Ctrl+Shift+W tab create/close effects and passed in [Windows job 162961154576, run 52658645188](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52658645188/job/162961154576)
(`accelerator effects captured: 36`, `bookmarks, matching braces, folding, tabs, close/new and reload match; trace rows 36`). The fixture was then expanded again with Ctrl+F Find dialog + F3 / Shift+F3 search navigation in [Windows job 162976045975, run 52663057357](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52663057357/job/162976045975) (`accelerator effects captured: 40`; observed spans `find_first=8,10`, `find_next=29,31`, `find_next2=40,42`, `find_prev=29,31`). Ctrl+M Mark dialog + Ctrl+0 / Ctrl+Shift+0 find-mark navigation passed in [Windows job 163000691485, run 52670596067](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52670596067/job/163000691485): indicator 31 values at bytes `8`, `9`, `29`, `40` were all `1` (byte `0` was `0`), and navigation moved the caret to bytes `10` then `31` (`trace rows 48`). The job itself was marked failed only by a transient raw.githubusercontent.com header download error in a separate step; the accelerator step completed successfully and the same 48-row fixture passed again in fully green [Windows job 163009432014, run 52673274683](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52673274683/job/163009432014). Ctrl+S / Ctrl+Shift+S / Ctrl+Alt+S save semantics passed in [Windows job 163038847180, run 52682235871](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52682235871/job/163038847180): `save_modify_before=1`/`save_modify_after=0`, disk `X` + updated bytes; `saveall_modify_before=1`/`saveall_modify_after=0`, disk `YX` + updated bytes; `Save As` opened its dialog (`saveas_dialog=1`) with disk unchanged (56 trace rows). Replace All, Go To Line, Print dialog and restore-last-closed passed in fully green [Windows job 163091478414, run 52698362772](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52698362772/job/163091478414): Ctrl+H replaced `return 0` with `return 1` and undo restored 29 bytes; Ctrl+G moved to 0-based line 2; Ctrl+P opened a dialog (`print_dialog=1`); Ctrl+W/Ctrl+Shift+T changed tab counts `4,3,4` with restored length 29 (62 trace rows). F11 fullscreen style toggle (style `516882432` → `2483027968` → restored `516882432`), F5 Run dialog and F1 About dialog passed in fully green [Windows job 163128503366, run 52709664376](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52709664376/job/163128503366) (65 trace rows). Alt+H hide-selected-lines passed in fully green [Windows job 163228778761, run 52739432011](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52739432011/job/163228778761): lines 1/2 became invisible (`SCI_GETLINEVISIBLE=0`) and hide markers `1<<19` (524288) / `1<<18` (262144) were placed on lines 0/3 (69 trace rows). F12 PostIt style toggle, Ctrl+O Open dialog and Ctrl+Shift+F Find in Files dialog passed in fully green [Windows job 163261525239, run 52749184557](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52749184557/job/163261525239) (72 trace rows: `postit_style=516882432,2483027968,516882432`, `open_dialog=1`, `find_files_dialog=1`). Ctrl+Alt+I incremental-find rebar control detection and F8 view switching (single view then secondary view created with Goto Another View) passed in [Windows job 163279238608, run 52754426507](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52754426507/job/163279238608) (75 trace rows: `incremental_dialog=1`, `f8_view=single`, `f8_view=switched`; Linux job 163279239142 success; macOS job cancelled while queued). Extended style 1 marking via Ctrl+1 / Ctrl+Shift+1 / Ctrl+2..5 navigation passed in fully green [Windows job 163302460903, run 52761305757](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52761305757/job/163302460903) (84 trace rows: `mark_ext1_value_8=1`, `mark_ext1_value_29=0`, `mark_ext1_next=10`, `mark_ext1_next2=10`, `mark_ext1_prev=8`, unpopulated styles 2..5 leave caret at 8; all three platform jobs successful). Original fixture details:
bookmark toggle/removal and next/previous with wrap, matching brace jump and
selection, fold all/unfold all, fold/unfold current line and level 1/2,
tab-next/tab-previous/tab-move-forward, and reload from disk. That run logged
`Notepad++ v8.8.8 non-edit accelerator per-command effects: bookmarks, matching
braces, folding, tabs and reload match; trace rows 29`. Every one of the 83 default
bindings now carries per-binding oracle rows: byte-invariance (`non-edit-delivery-invariance.txt`),
caret/selection before/after (`non-edit-delivery-caret.txt`), window geometry and frame caption
before/after (`non-edit-delivery-window.txt`, run 53045002831), and either a dialog/state
observation or an official effect row (`non-edit-binding-results.txt`, 82/83 effect-oracle,
only `Alt+F4` delivery-only).

| Command | Default shortcut | Native accelerator parity |
|---|---|---|
| `IDM_FILE_NEW` | `Ctrl+N` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_OPEN` | `Ctrl+O` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_RELOAD` | `Ctrl+R` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_SAVE` | `Ctrl+S` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_SAVEAS` | `Ctrl+Alt+S` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_SAVEALL` | `Ctrl+Shift+S` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_CLOSE` | `Ctrl+W` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_CLOSEALL` | `Ctrl+Shift+W` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_PRINT` | `Ctrl+P` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_RESTORELASTCLOSEDFILE` | `Ctrl+Shift+T` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FILE_EXIT` | `Alt+F4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_FIND` | `Ctrl+F` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_FINDINFILES` | `Ctrl+Shift+F` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_FINDNEXT` | `F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_FINDPREV` | `Shift+F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_SETANDFINDNEXT` | `Ctrl+F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_SETANDFINDPREV` | `Ctrl+Shift+F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_VOLATILE_FINDNEXT` | `Ctrl+Alt+F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_VOLATILE_FINDPREV` | `Ctrl+Alt+Shift+F3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_REPLACE` | `Ctrl+H` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_FINDINCREMENT` | `Ctrl+Alt+I` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_FOCUS_ON_FOUND_RESULTS` | `F7` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOTOPREVFOUND` | `Shift+F4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOTONEXTFOUND` | `F4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOTOLINE` | `Ctrl+G` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOTOMATCHINGBRACE` | `Ctrl+B` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_SELECTMATCHINGBRACES` | `Ctrl+Alt+B` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_MARK` | `Ctrl+M` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER1` | `Ctrl+Shift+1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER2` | `Ctrl+Shift+2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER3` | `Ctrl+Shift+3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER4` | `Ctrl+Shift+4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER5` | `Ctrl+Shift+5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GOPREVMARKER_DEF` | `Ctrl+Shift+0` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER1` | `Ctrl+1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER2` | `Ctrl+2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER3` | `Ctrl+3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER4` | `Ctrl+4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER5` | `Ctrl+5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_GONEXTMARKER_DEF` | `Ctrl+0` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_TOGGLE_BOOKMARK` | `Ctrl+F2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_NEXT_BOOKMARK` | `F2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_SEARCH_PREV_BOOKMARK` | `Shift+F2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FULLSCREENTOGGLE` | `F11` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_POSTIT` | `F12` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB1` | `Ctrl+NUMPAD1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB2` | `Ctrl+NUMPAD2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB3` | `Ctrl+NUMPAD3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB4` | `Ctrl+NUMPAD4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB5` | `Ctrl+NUMPAD5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB6` | `Ctrl+NUMPAD6` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB7` | `Ctrl+NUMPAD7` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB8` | `Ctrl+NUMPAD8` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB9` | `Ctrl+NUMPAD9` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB_NEXT` | `Ctrl+NEXT` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB_PREV` | `Ctrl+PRIOR` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB_MOVEFORWARD` | `Ctrl+Shift+NEXT` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_TAB_MOVEBACKWARD` | `Ctrl+Shift+PRIOR` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_HIDELINES` | `Alt+H` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_SWITCHTO_OTHER_VIEW` | `F8` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLDALL` | `Alt+0` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLDALL` | `Alt+Shift+0` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_CURRENT` | `Ctrl+Alt+F` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_CURRENT` | `Ctrl+Alt+Shift+F` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_1` | `Alt+1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_2` | `Alt+2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_3` | `Alt+3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_4` | `Alt+4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_5` | `Alt+5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_6` | `Alt+6` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_7` | `Alt+7` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_FOLD_8` | `Alt+8` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_1` | `Alt+Shift+1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_2` | `Alt+Shift+2` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_3` | `Alt+Shift+3` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_4` | `Alt+Shift+4` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_5` | `Alt+Shift+5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_6` | `Alt+Shift+6` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_7` | `Alt+Shift+7` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_VIEW_UNFOLD_8` | `Alt+Shift+8` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_MACRO_PLAYBACKRECORDEDMACRO` | `Ctrl+Shift+P` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_EXECUTE` | `F5` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
| `IDM_ABOUT` | `F1` | Live v8.8.8 key delivery and side-effect trace (run 52834141509: `83/83 effect, dialog or state changes`; 106 oracle effect rows) |
