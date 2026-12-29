# Notepad++ v8.8.8 shortcut and Scintilla action inventory

This supplements the [menu edit-command inventory](notepadpp-edit-command-inventory.md). It inventories the v8.8.8 [Scintilla action table](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/Parameters.cpp#L483), including actions with no default key, and the default [Windows accelerators outside `IDM_EDIT_*`](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/Parameters.cpp#L55). Key names use the upstream virtual-key suffixes. It does not enumerate every Scintilla API message or user-customized binding.

“Unverified” means no direct binary fixture for this dispatch path has been recorded. A menu fixture does not establish accelerator delivery or Scintilla message parity. System input and application menus are not exercised by direct Scintilla messages.

## Scintilla actions (96)

| Message | Action | Default shortcut(s) | Menu redirect | Evidence |
|---:|---|---|---|---|
| 2013 | `SCI_SELECTALL` | `Ctrl+A` | `IDM_EDIT_SELECTALL` | Unverified |
| 2180 | `SCI_CLEAR` | `DELETE` | `IDM_EDIT_DELETE` | Unverified |
| 2004 | `SCI_CLEARALL` | `Unbound` | — | Unverified |
| 2176 | `SCI_UNDO` | `Ctrl+Z`, `Alt+BACK` | `IDM_EDIT_UNDO` | Unverified |
| 2011 | `SCI_REDO` | `Ctrl+Y`, `Ctrl+Shift+Z` | `IDM_EDIT_REDO` | Unverified |
| 2329 | `SCI_NEWLINE` | `RETURN`, `Shift+RETURN` | — | Unverified |
| 2327 | `SCI_TAB` | `TAB` | — | Unverified |
| 2328 | `SCI_BACKTAB` | `Shift+TAB` | — | Unverified |
| 2330 | `SCI_FORMFEED` | `Unbound` | — | Unverified |
| 2333 | `SCI_ZOOMIN` | `Ctrl+ADD` | `IDM_VIEW_ZOOMIN` | Unverified |
| 2334 | `SCI_ZOOMOUT` | `Ctrl+SUBTRACT` | `IDM_VIEW_ZOOMOUT` | Unverified |
| 2373 | `SCI_SETZOOM` | `Ctrl+DIVIDE` | `IDM_VIEW_ZOOMRESTORE` | Unverified |
| 2469 | `SCI_SELECTIONDUPLICATE` | `Ctrl+D` | — | Unverified |
| 2288 | `SCI_LINESJOIN` | `Unbound` | — | Unverified |
| 2169 | `SCI_SCROLLCARET` | `Unbound` | — | Unverified |
| 2324 | `SCI_EDITTOGGLEOVERTYPE` | `INSERT` | — | Unverified |
| 2401 | `SCI_MOVECARETINSIDEVIEW` | `Unbound` | — | Unverified |
| 2300 | `SCI_LINEDOWN` | `DOWN` | — | Unverified |
| 2301 | `SCI_LINEDOWNEXTEND` | `Shift+DOWN` | — | Unverified |
| 2426 | `SCI_LINEDOWNRECTEXTEND` | `Alt+Shift+DOWN` | — | Unverified |
| 2342 | `SCI_LINESCROLLDOWN` | `Ctrl+DOWN` | — | Unverified |
| 2302 | `SCI_LINEUP` | `UP` | — | Unverified |
| 2303 | `SCI_LINEUPEXTEND` | `Shift+UP` | — | Unverified |
| 2427 | `SCI_LINEUPRECTEXTEND` | `Alt+Shift+UP` | — | Unverified |
| 2343 | `SCI_LINESCROLLUP` | `Ctrl+UP` | — | Unverified |
| 2413 | `SCI_PARADOWN` | `Ctrl+OEM_6` | — | Unverified |
| 2414 | `SCI_PARADOWNEXTEND` | `Ctrl+Shift+OEM_6` | — | Unverified |
| 2415 | `SCI_PARAUP` | `Ctrl+OEM_4` | — | Unverified |
| 2416 | `SCI_PARAUPEXTEND` | `Ctrl+Shift+OEM_4` | — | Unverified |
| 2304 | `SCI_CHARLEFT` | `LEFT` | — | Unverified |
| 2305 | `SCI_CHARLEFTEXTEND` | `Shift+LEFT` | — | Unverified |
| 2428 | `SCI_CHARLEFTRECTEXTEND` | `Alt+Shift+LEFT` | — | Unverified |
| 2306 | `SCI_CHARRIGHT` | `RIGHT` | — | Unverified |
| 2307 | `SCI_CHARRIGHTEXTEND` | `Shift+RIGHT` | — | Unverified |
| 2429 | `SCI_CHARRIGHTRECTEXTEND` | `Alt+Shift+RIGHT` | — | Unverified |
| 2308 | `SCI_WORDLEFT` | `Ctrl+LEFT` | — | Unverified |
| 2309 | `SCI_WORDLEFTEXTEND` | `Ctrl+Shift+LEFT` | — | Unverified |
| 2310 | `SCI_WORDRIGHT` | `Ctrl+RIGHT` | — | Unverified |
| 2311 | `SCI_WORDRIGHTEXTEND` | `Unbound` | — | Unverified |
| 2439 | `SCI_WORDLEFTEND` | `Unbound` | — | Unverified |
| 2440 | `SCI_WORDLEFTENDEXTEND` | `Unbound` | — | Unverified |
| 2441 | `SCI_WORDRIGHTEND` | `Unbound` | — | Unverified |
| 2442 | `SCI_WORDRIGHTENDEXTEND` | `Ctrl+Shift+RIGHT` | — | Unverified |
| 2390 | `SCI_WORDPARTLEFT` | `Ctrl+OEM_2` | — | Unverified |
| 2391 | `SCI_WORDPARTLEFTEXTEND` | `Ctrl+Shift+OEM_2` | — | Unverified |
| 2392 | `SCI_WORDPARTRIGHT` | `Ctrl+OEM_5` | — | Unverified |
| 2393 | `SCI_WORDPARTRIGHTEXTEND` | `Ctrl+Shift+OEM_5` | — | Unverified |
| 2312 | `SCI_HOME` | `Unbound` | — | Unverified |
| 2313 | `SCI_HOMEEXTEND` | `Unbound` | — | Unverified |
| 2430 | `SCI_HOMERECTEXTEND` | `Unbound` | — | Unverified |
| 2345 | `SCI_HOMEDISPLAY` | `Alt+HOME` | — | Unverified |
| 2346 | `SCI_HOMEDISPLAYEXTEND` | `Unbound` | — | Unverified |
| 2349 | `SCI_HOMEWRAP` | `Unbound` | — | Unverified |
| 2450 | `SCI_HOMEWRAPEXTEND` | `Unbound` | — | Unverified |
| 2331 | `SCI_VCHOME` | `Unbound` | — | Unverified |
| 2332 | `SCI_VCHOMEEXTEND` | `Unbound` | — | Unverified |
| 2431 | `SCI_VCHOMERECTEXTEND` | `Alt+Shift+HOME` | — | Unverified |
| 2652 | `SCI_VCHOMEDISPLAY` | `Unbound` | — | Unverified |
| 2653 | `SCI_VCHOMEDISPLAYEXTEND` | `Unbound` | — | Unverified |
| 2453 | `SCI_VCHOMEWRAP` | `HOME` | — | Unverified |
| 2454 | `SCI_VCHOMEWRAPEXTEND` | `Shift+HOME` | — | Unverified |
| 2314 | `SCI_LINEEND` | `Unbound` | — | Unverified |
| 2452 | `SCI_LINEENDWRAPEXTEND` | `Shift+END` | — | Unverified |
| 2432 | `SCI_LINEENDRECTEXTEND` | `Alt+Shift+END` | — | Unverified |
| 2347 | `SCI_LINEENDDISPLAY` | `Alt+END` | — | Unverified |
| 2348 | `SCI_LINEENDDISPLAYEXTEND` | `Unbound` | — | Unverified |
| 2451 | `SCI_LINEENDWRAP` | `END` | — | Unverified |
| 2315 | `SCI_LINEENDEXTEND` | `Unbound` | — | Unverified |
| 2316 | `SCI_DOCUMENTSTART` | `Ctrl+HOME` | — | Unverified |
| 2317 | `SCI_DOCUMENTSTARTEXTEND` | `Ctrl+Shift+HOME` | — | Unverified |
| 2318 | `SCI_DOCUMENTEND` | `Ctrl+END` | — | Unverified |
| 2319 | `SCI_DOCUMENTENDEXTEND` | `Ctrl+Shift+END` | — | Unverified |
| 2320 | `SCI_PAGEUP` | `PRIOR` | — | Unverified |
| 2321 | `SCI_PAGEUPEXTEND` | `Shift+PRIOR` | — | Unverified |
| 2433 | `SCI_PAGEUPRECTEXTEND` | `Alt+Shift+PRIOR` | — | Unverified |
| 2322 | `SCI_PAGEDOWN` | `NEXT` | — | Unverified |
| 2323 | `SCI_PAGEDOWNEXTEND` | `Shift+NEXT` | — | Unverified |
| 2434 | `SCI_PAGEDOWNRECTEXTEND` | `Alt+Shift+NEXT` | — | Unverified |
| 2435 | `SCI_STUTTEREDPAGEUP` | `Unbound` | — | Unverified |
| 2436 | `SCI_STUTTEREDPAGEUPEXTEND` | `Unbound` | — | Unverified |
| 2437 | `SCI_STUTTEREDPAGEDOWN` | `Unbound` | — | Unverified |
| 2438 | `SCI_STUTTEREDPAGEDOWNEXTEND` | `Unbound` | — | Unverified |
| 2326 | `SCI_DELETEBACK` | `BACK`, `Shift+BACK` | — | [Direct comparison passed](notepadpp-parity.md#versioned-edit-command-comparison) in [Windows job 162181822947](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52428491154/job/162181822947) |
| 2344 | `SCI_DELETEBACKNOTLINE` | `Unbound` | — | Unverified |
| 2335 | `SCI_DELWORDLEFT` | `Ctrl+BACK` | — | Unverified |
| 2336 | `SCI_DELWORDRIGHT` | `Ctrl+DELETE` | — | Unverified |
| 2395 | `SCI_DELLINELEFT` | `Ctrl+Shift+BACK` | — | Unverified |
| 2396 | `SCI_DELLINERIGHT` | `Ctrl+Shift+DELETE` | — | Unverified |
| 2338 | `SCI_LINEDELETE` | `Ctrl+Shift+L` | — | Unverified |
| 2337 | `SCI_LINECUT` | `Ctrl+L` | — | Unverified |
| 2455 | `SCI_LINECOPY` | `Ctrl+Shift+X` | — | Unverified |
| 2339 | `SCI_LINETRANSPOSE` | `Ctrl+T` | — | [Direct action verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 2404 | `SCI_LINEDUPLICATE` | `Unbound` | `IDM_EDIT_DUP_LINE` | Unverified |
| 2325 | `SCI_CANCEL` | `ESCAPE` | — | Unverified |
| 2607 | `SCI_SWAPMAINANCHORCARET` | `Unbound` | — | Unverified |
| 2606 | `SCI_ROTATESELECTION` | `Unbound` | — | Unverified |

## Default application accelerators outside the edit menu (83 bindings)

| Command | Default shortcut | Native accelerator parity |
|---|---|---|
| `IDM_FILE_NEW` | `Ctrl+N` | Unverified |
| `IDM_FILE_OPEN` | `Ctrl+O` | Unverified |
| `IDM_FILE_RELOAD` | `Ctrl+R` | Unverified |
| `IDM_FILE_SAVE` | `Ctrl+S` | Unverified |
| `IDM_FILE_SAVEAS` | `Ctrl+Alt+S` | Unverified |
| `IDM_FILE_SAVEALL` | `Ctrl+Shift+S` | Unverified |
| `IDM_FILE_CLOSE` | `Ctrl+W` | Unverified |
| `IDM_FILE_CLOSEALL` | `Ctrl+Shift+W` | Unverified |
| `IDM_FILE_PRINT` | `Ctrl+P` | Unverified |
| `IDM_FILE_RESTORELASTCLOSEDFILE` | `Ctrl+Shift+T` | Unverified |
| `IDM_FILE_EXIT` | `Alt+F4` | Unverified |
| `IDM_SEARCH_FIND` | `Ctrl+F` | Unverified |
| `IDM_SEARCH_FINDINFILES` | `Ctrl+Shift+F` | Unverified |
| `IDM_SEARCH_FINDNEXT` | `F3` | Unverified |
| `IDM_SEARCH_FINDPREV` | `Shift+F3` | Unverified |
| `IDM_SEARCH_SETANDFINDNEXT` | `Ctrl+F3` | Unverified |
| `IDM_SEARCH_SETANDFINDPREV` | `Ctrl+Shift+F3` | Unverified |
| `IDM_SEARCH_VOLATILE_FINDNEXT` | `Ctrl+Alt+F3` | Unverified |
| `IDM_SEARCH_VOLATILE_FINDPREV` | `Ctrl+Alt+Shift+F3` | Unverified |
| `IDM_SEARCH_REPLACE` | `Ctrl+H` | Unverified |
| `IDM_SEARCH_FINDINCREMENT` | `Ctrl+Alt+I` | Unverified |
| `IDM_FOCUS_ON_FOUND_RESULTS` | `F7` | Unverified |
| `IDM_SEARCH_GOTOPREVFOUND` | `Shift+F4` | Unverified |
| `IDM_SEARCH_GOTONEXTFOUND` | `F4` | Unverified |
| `IDM_SEARCH_GOTOLINE` | `Ctrl+G` | Unverified |
| `IDM_SEARCH_GOTOMATCHINGBRACE` | `Ctrl+B` | Unverified |
| `IDM_SEARCH_SELECTMATCHINGBRACES` | `Ctrl+Alt+B` | Unverified |
| `IDM_SEARCH_MARK` | `Ctrl+M` | Unverified |
| `IDM_SEARCH_GOPREVMARKER1` | `Ctrl+Shift+1` | Unverified |
| `IDM_SEARCH_GOPREVMARKER2` | `Ctrl+Shift+2` | Unverified |
| `IDM_SEARCH_GOPREVMARKER3` | `Ctrl+Shift+3` | Unverified |
| `IDM_SEARCH_GOPREVMARKER4` | `Ctrl+Shift+4` | Unverified |
| `IDM_SEARCH_GOPREVMARKER5` | `Ctrl+Shift+5` | Unverified |
| `IDM_SEARCH_GOPREVMARKER_DEF` | `Ctrl+Shift+0` | Unverified |
| `IDM_SEARCH_GONEXTMARKER1` | `Ctrl+1` | Unverified |
| `IDM_SEARCH_GONEXTMARKER2` | `Ctrl+2` | Unverified |
| `IDM_SEARCH_GONEXTMARKER3` | `Ctrl+3` | Unverified |
| `IDM_SEARCH_GONEXTMARKER4` | `Ctrl+4` | Unverified |
| `IDM_SEARCH_GONEXTMARKER5` | `Ctrl+5` | Unverified |
| `IDM_SEARCH_GONEXTMARKER_DEF` | `Ctrl+0` | Unverified |
| `IDM_SEARCH_TOGGLE_BOOKMARK` | `Ctrl+F2` | Unverified |
| `IDM_SEARCH_NEXT_BOOKMARK` | `F2` | Unverified |
| `IDM_SEARCH_PREV_BOOKMARK` | `Shift+F2` | Unverified |
| `IDM_VIEW_FULLSCREENTOGGLE` | `F11` | Unverified |
| `IDM_VIEW_POSTIT` | `F12` | Unverified |
| `IDM_VIEW_TAB1` | `Ctrl+NUMPAD1` | Unverified |
| `IDM_VIEW_TAB2` | `Ctrl+NUMPAD2` | Unverified |
| `IDM_VIEW_TAB3` | `Ctrl+NUMPAD3` | Unverified |
| `IDM_VIEW_TAB4` | `Ctrl+NUMPAD4` | Unverified |
| `IDM_VIEW_TAB5` | `Ctrl+NUMPAD5` | Unverified |
| `IDM_VIEW_TAB6` | `Ctrl+NUMPAD6` | Unverified |
| `IDM_VIEW_TAB7` | `Ctrl+NUMPAD7` | Unverified |
| `IDM_VIEW_TAB8` | `Ctrl+NUMPAD8` | Unverified |
| `IDM_VIEW_TAB9` | `Ctrl+NUMPAD9` | Unverified |
| `IDM_VIEW_TAB_NEXT` | `Ctrl+NEXT` | Unverified |
| `IDM_VIEW_TAB_PREV` | `Ctrl+PRIOR` | Unverified |
| `IDM_VIEW_TAB_MOVEFORWARD` | `Ctrl+Shift+NEXT` | Unverified |
| `IDM_VIEW_TAB_MOVEBACKWARD` | `Ctrl+Shift+PRIOR` | Unverified |
| `IDM_VIEW_HIDELINES` | `Alt+H` | Unverified |
| `IDM_VIEW_SWITCHTO_OTHER_VIEW` | `F8` | Unverified |
| `IDM_VIEW_FOLDALL` | `Alt+0` | Unverified |
| `IDM_VIEW_UNFOLDALL` | `Alt+Shift+0` | Unverified |
| `IDM_VIEW_FOLD_CURRENT` | `Ctrl+Alt+F` | Unverified |
| `IDM_VIEW_UNFOLD_CURRENT` | `Ctrl+Alt+Shift+F` | Unverified |
| `IDM_VIEW_FOLD_1` | `Alt+1` | Unverified |
| `IDM_VIEW_FOLD_2` | `Alt+2` | Unverified |
| `IDM_VIEW_FOLD_3` | `Alt+3` | Unverified |
| `IDM_VIEW_FOLD_4` | `Alt+4` | Unverified |
| `IDM_VIEW_FOLD_5` | `Alt+5` | Unverified |
| `IDM_VIEW_FOLD_6` | `Alt+6` | Unverified |
| `IDM_VIEW_FOLD_7` | `Alt+7` | Unverified |
| `IDM_VIEW_FOLD_8` | `Alt+8` | Unverified |
| `IDM_VIEW_UNFOLD_1` | `Alt+Shift+1` | Unverified |
| `IDM_VIEW_UNFOLD_2` | `Alt+Shift+2` | Unverified |
| `IDM_VIEW_UNFOLD_3` | `Alt+Shift+3` | Unverified |
| `IDM_VIEW_UNFOLD_4` | `Alt+Shift+4` | Unverified |
| `IDM_VIEW_UNFOLD_5` | `Alt+Shift+5` | Unverified |
| `IDM_VIEW_UNFOLD_6` | `Alt+Shift+6` | Unverified |
| `IDM_VIEW_UNFOLD_7` | `Alt+Shift+7` | Unverified |
| `IDM_VIEW_UNFOLD_8` | `Alt+Shift+8` | Unverified |
| `IDM_MACRO_PLAYBACKRECORDEDMACRO` | `Ctrl+Shift+P` | Unverified |
| `IDM_EXECUTE` | `F5` | Unverified |
| `IDM_ABOUT` | `F1` | Unverified |
