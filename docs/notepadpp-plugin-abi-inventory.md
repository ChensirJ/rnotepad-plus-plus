# Notepad++ v8.8.8 Windows plugin ABI inventory

Scope: the Windows x64 Unicode plugin ABI implemented by `src/notepadpp_plugin.rs`.
Entries are listed only when the bridge implements them and a test or dual-host fixture
exercises the path. Absence from this list means unimplemented or unverified, not supported.

## Exports and host data

| ABI surface | Implementation | Evidence |
| --- | --- | --- |
| `isUnicode` | Required to return non-zero | All Windows dual-host fixtures |
| `setInfo(NppData)` | Main, primary and secondary window handles | `--dual-view`, notification fixtures |
| `getFuncsArray` | UTF-16 command table; `&` mnemonic tolerant lookup | URL Plugin, NppConverter, mimeTools |
| `beNotified` | Synchronous lifecycle notifications with `NPPN_*` codes | Notification fixture and GUI notification trace |
| `messageProc` | Host window message entry point | Bridge fixture trace |
| `getName` / `getFuncsArray` enumeration | `notepadpp_plugin::list_commands` reads UTF-16 command labels without invoking commands; the Windows GUI Plugin manager scans `~/.rnotepad-plus-plus/plugins/*.dll`, exposes `Native Plugins: <plugin>: <label>` menu entries and a clickable command list that runs against the active document | `fixtures/notepadpp_host/ParityHost.cpp` command-table assertion, `fixtures/notepadpp_probe_rust` cross-platform loader test, and the Windows GUI scan/run/save fixture in [Windows job 162519672781](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52529694915/job/162519672781) |

## Scintilla messages (primary or selected active view)

| Message | ID | Behavior | Evidence |
| --- | ---: | --- | --- |
| `SCI_ADDTEXT` | 2001 | Insert at selection end; selection collapses after insertion | Selection/caret fixtures |
| `SCI_APPENDTEXT` | 2282 | Append bytes at document end | Append fixture and GUI notification bridge |
| `SCI_GETSELTEXT` | 2161 | Copy selection plus NUL terminator | Selection fixture |
| `SCI_REPLACESEL` | 2170 | Replace selection with NUL-terminated text | Selection fixture and released plugins |
| `SCI_GETCURRENTPOS` | 2008 | Current selection end | Caret fixture |
| `SCI_INSERTTEXT` | 2003 | Insert at byte position and move selection | Caret fixture |
| `SCI_GETLENGTH` | 2006 | UTF-8 byte length | Document-read fixture |
| `SCI_GETLINE` | 2153 | Copy one line without adding its line ending beyond the requested text | Document-read fixture |
| `SCI_GETLINECOUNT` | 2154 | Count lines including a final empty line | Document-read fixture |
| `SCI_GETSELECTIONSTART` | 2143 | Selection start | Selection and plugin fixtures |
| `SCI_GETSELECTIONEND` | 2145 | Selection end | Selection and plugin fixtures |
| `SCI_GETTEXTRANGE` | 2162 | Pointer-sized `Sci_PositionCR` text range copy (v8.8.8 x64 ABI) | URL Plugin fixture |
| `SCI_GETTEXTRANGEFULL` | 2039 | Text range copy for the active view | Dual-view fixture |
| `SCI_SETSEL` | 2160 | Replace selection range | URL Plugin and parity fixtures |
| `SCI_TARGETFROMSELECTION` | 2287 | Copy selection into target range | URL Plugin fixture |
| `SCI_GETTARGETTEXT` | 2687 | Read target text | URL Plugin fixture |
| `SCI_REPLACETARGET` | 2194 | Replace target range with NUL-terminated text | URL Plugin fixture |
| `SCI_GETSELECTIONS` | 2570 | Report one selection | Single-selection fixtures |
| `SCI_GETEOLMODE` | 2030 | Return document EOL mode | Bridge fixtures |
| `SCI_GETMODIFY` | 2159 | Return 1 once the buffer has been modified by plugin edits | Host metadata fixture |
| `SCI_GETTABWIDTH` / `SCI_GETUSETABS` / `SCI_GETINDENT` | 2121/2125/2123 | Return Notepad++ defaults 4 / 1 / 0 | Host metadata fixture |
| `SCI_GETCODEPAGE` / `SCI_GETWRAPMODE` / `SCI_GETFIRSTVISIBLELINE` | 2137/2269/2152 | Return 65001 / 0 / 0 | Host metadata fixture |
| `SCI_LINEFROMPOSITION` / `SCI_POSITIONFROMLINE` / `SCI_GETCHARAT` | 2166/2167/2007 | Position/line/chars mapping | Host metadata fixture |
| `SCI_GET/SETWRAPMODE`, `SCI_SETWRAPVISUALFLAGS`, `SCI_SETWRAPVISUALFLAGSLOCATION` | 2268/2269/2460/2462 | Word-wrap toggle and wrap visual flags state | View/Format menu fixture (`NPPM_MENUCOMMAND`) |
| `SCI_ZOOMIN`/`SCI_ZOOMOUT`/`SCI_SETZOOM`/`SCI_GETZOOM` | 2333/2334/2373/2374 | Zoom state with Scintilla bounds `-10..60` | View/Format menu fixture |
| `SCI_GET/SETVIEWWS`, `SCI_SET/GETWHITESPACESIZE`, `SCI_GET/SETVIEWEOL` | 2020/2021/2086/2087/2355/2356 | Whitespace/EOL display state | View/Format menu fixture |
| `SCI_GET/SETINDENTATIONGUIDES` | 2132/2133 | Indent guide mode; default `SC_IV_LOOKBOTH` (or `LOOKFORWARD` for Python-style languages) | View/Format menu fixture |
| `SCI_GET/SETEOLMODE`, `SCI_CONVERTEOLS`, `SCI_GETLINEENDPOSITION` | 2030/2031/2029/2136 | EOL mode and conversion matching `IDM_FORMAT_TODOS/TOUNIX/TOMAC`; line end positions | View/Format menu fixture |
| `SCI_SETTEXT`/`SCI_GETTEXT`/`SCI_GETTEXTLENGTH`/`SCI_GETCURLINE` | 2181/2182/2183/2027 | Document text replacement/readback, current-line text and caret-line offset | State fixture (`plugin-state-*`) |
| `SCI_SETSAVEPOINT`/`SCI_EMPTYUNDOBUFFER`/`SCI_CANUNDO`/`SCI_CANREDO`/`SCI_UNDO`/`SCI_REDO` | 2014/2175/2174/2016/2176/2011 | Savepoint `SCI_GETMODIFY` tracking, undo/redo history with selection restoration | State fixture |
| `SCI_SETREADONLY`/`SCI_GETREADONLY`/`SCI_GETSELECTIONEMPTY`/`SCI_GETSTYLEAT` | 2171/2140/2650/2010 | Read-only guarding (edits no-op, selections still collapse), selection emptiness, style query (`0` for plain text) | State fixture |
| `SCI_SETTABWIDTH` | 2036 | Tab width setter paired with `SCI_GETTABWIDTH`; language changes apply `langs.model.xml` tab settings (Python/YAML replace tabs with spaces) | State fixture |
| `SCI_GET/SETANCHOR`, `SCI_SETCURRENTPOS`, `SCI_SETSELECTIONSTART/END` | 2009/2026/2141/2142/2144 | Scintilla caret/anchor selection ordering and boundary semantics | Command fixture (`commands-options.bin`) |
| `SCI_GET/SETUSETABS`, `SCI_SETINDENT`, `SCI_GETINDENT`, `SCI_GETLINEINDENTATION/POSITION`, `SCI_GETCOLUMN`, `SCI_GET/SETTABINDENTS`, `SCI_GET/SETBACKSPACEUNINDENTS`, `SCI_SET/GETCODEPAGE` | 2125/2124/2122/2123/2127/2128/2129/2261/2260/2263/2262/2037/2137 | Indentation/tab settings and ScintillaWin code page validation (0/65001/DBCS pages) | Command fixture |
| `SCI_GET/SETCARETWIDTH/PERIOD/STYLE`, `SCI_GET/SETCARETLINEVISIBLE/VISIBLEALWAYS/FRAME`, `SCI_GET/SETSELECTIONLAYER`, `SCI_GET/SETCARETLINELAYER`, `SCI_GET/SETCARETSTICKY`, `SCI_GET/SETEDGECOLUMN/MODE`, `SCI_GET/SETSTATUS` | 2189/2188/2075/2076/2513/2512/2095/2096/2654/2655/2704/2705/2762/2763/2764/2765/2457/2458/2360/2361/2362/2363/2383/2382 | Appearance/layer/edge/status options with Scintilla clamping (caret width 0..20, layer raw value, style fallback) | Command fixture |
| `SCI_GET/SETINDICATORCURRENT/VALUE`, `SCI_GET/SETSELECTIONMODE`, `SCI_GET/SETMULTIPLESELECTION`, `SCI_GET/SETADDITIONALSELECTIONTYPING`, `SCI_GET/SETMOUSESELECTIONRECTANGULARSWITCH`, `SCI_GET/SETVIRTUALSPACEOPTIONS`, `SCI_GET/SETMULTIPASTE`, `SCI_GET/SETPOSITIONCACHE`, `SCI_GET/SETSCROLLWIDTH/TRACKING`, `SCI_GET/SETENDATLASTLINE`, `SCI_GETLINESTATE/VISIBLE` | 2501/2500/2503/2502/2423/2422/2564/2563/2566/2565/2669/2668/2597/2596/2615/2614/2515/2514/2275/2274/2517/2516/2278/2277/2093/2228 | Indicator/selection mode/virtual space/multi-paste/position cache/scroll width and line visibility options; invalid selection mode falls back to stream | Command fixture |
| Style setters/getters (`SCI_STYLESET/GET*` for fore/back/bold/weight/stretch/italic/eol-filled/size/size-fractional/font/underline/case/character-set/visible/changeable/hotspot/check-monospaced/invisible-representation), `SCI_STYLERESETDEFAULT`, `SCI_STYLECLEARALL` | 2050–2074, 2099, 2254–2259, 2409, 2481–2493 | Style table fields, COLORREF fore/back and default/reset/clear semantics including default monospace and initial Notepad++ styles; styles grow on demand beyond 255 | Command fixture (`commands-model.bin`, run [53179592801](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53179592801), job `164680075733`) |
| `SCI_STARTSTYLING`, `SCI_SETSTYLING`, `SCI_SETSTYLINGEX`, `SCI_GETENDSTYLED`, `SCI_GETSTYLEDTEXT(FULL)`, `SCI_GETSTYLEAT`, `SCI_GETSTYLEINDEXAT`, `SCI_CLEARDOCUMENTSTYLE`, `SCI_GETSTYLEBITSNEEDED` | 2032, 2033, 2073, 2028, 2015/2778, 2010, 2038, 2005, 4011 | Styling byte runs, styled-text extraction, style index queries, style byte clearing and deprecated bits query (returns 0 in the official v8.8.8 build) | Command fixture |
| Marker definitions/queries (`SCI_MARKERDEFINE`, `SCI_MARKERSET*`, `SCI_MARKERDEFINE{RGBAIMAGE,PIXMAP}`, `SCI_RGBAIMAGESET*`, `SCI_MARKERADD(SET)`, `SCI_MARKERDELETE*`, `SCI_MARKERGET`, `SCI_MARKERNEXT/PREVIOUS`, `SCI_MARKER{LINE, HANDLE, NUMBER}FROM*`, `SCI_MARKERSYMBOLDEFINED`, `SCI_MARKERGETLAYER`) | 2040–2049, 2017–2018, 2292–2297, 2466, 2476, 2529, 2624–2626, 2651, 2732–2735 | Marker type/layer/alpha/colors/RGBA/XPM definitions, add/set/delete/handle/line queries and marker merge semantics | Command fixture |
| Indicator fill/query (`SCI_INDICATORFILLRANGE`, `SCI_INDICATORCLEARRANGE`, `SCI_INDICATORALLONFOR`, `SCI_INDICATORSTART/END`, `SCI_INDICATORVALUEAT`, `SCI_SET/GETINDICATORCURRENT`, `SCI_SET/GETINDICATORVALUE`) | 2500–2509 | Indicator range fill/clear, all-on mask, start/end/value queries and current/value reset rules | Command fixture |
| Line state and folding (`SCI_SET/GETLINESTATE`, `SCI_GETMAXLINESTATE`, `SCI_SET/GETFOLDLEVEL`, `SCI_GETLASTCHILD`, `SCI_GETFOLDPARENT`, `SCI_FOLDLINE`, `SCI_GETLINEVISIBLE`, `SCI_GETALLLINESVISIBLE`, `SCI_GETFOLDEXPANDED`, `SCI_CONTRACTEDFOLDNEXT`, `SCI_HIDELINES`, `SCI_SHOWLINES`, `SCI_FOLDALL`) | 2092–2094, 2222–2230, 2236–2237, 2618, 2662 | Line state, fold level bits, parent/last-child, line contracting/expanding, visibility and fold-all modes (expand/contract/toggle) | Command fixture |
| Multi-selection, target, search and replace (`SCI_GETSELECTIONS`, `SCI_GETMAINSELECTION`, `SCI_GETSELECTIONEMPTY`, `SCI_GET/SETANCHOR`, `SCI_GET/SETCURRENTPOS`, `SCI_GETSELECTIONSTART/END`, `SCI_GET/SETSELECTIONMODE`, `SCI_GET/SETMOVEEXTENDSSELECTION`, `SCI_GET/SETSELECTIONSERIALIZED`, `SCI_GET/SETSELECTIONN*`, `SCI_DROPSELECTIONN`, `SCI_SET/GETTARGETSTART/END`, `SCI_SET/GETSEARCHFLAGS`, `SCI_SEARCHANCHOR`, `SCI_SEARCHNEXT/PREV`, `SCI_SEARCHINTARGET`, `SCI_REPLACETARGET`, `SCI_REPLACETARGETRE`, `SCI_REPLACETARGETMINIMAL`) | 2570, 2575–2588, 2650, 2008–2009, 2026, 2141–2145, 2190–2199, 2366–2368, 2422–2423, 2671, 2706, 2719, 2779, 2784–2785 | Multi-selection inspection/editing, rectangular/line selections, selection serialization, search flags/anchors/forward/backward/in-target, and target replacements including minimal diff replacement | Command fixture |

## Notepad++ host messages

| Message | ID | Behavior | Evidence |
| --- | ---: | --- | --- |
| `NPPM_GETCURRENTSCINTILLA` | 2028 | Return active view index `0` or `1` | Dual-view fixture |
| `NPPM_MODELESSDIALOG` | 2036 | Add/remove modeless dialog handles with Notepad++ duplicate/removal semantics | Host metadata fixture |
| `NPPM_SETSTATUSBAR` | 2048 | Accept non-empty UTF-16 status text for status parts 0-5 | Host metadata fixture |
| `NPPM_GETPOSFROMBUFFERID` | 2081 | Return `(view << 30) | index` for a buffer ID with priority-view search and `-1` for unknown IDs | Host metadata fixture; multi-tab fixture (`commands-multitab.bin`, run [53190945712](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53190945712)) |
| `NPPM_GETFULLPATHFROMBUFFERID` | 2082 | Copy full path for a buffer ID and return UTF-16 length | Host metadata fixture; multi-tab fixture |
| `NPPM_GETBUFFERIDFROMPOS` | 2083 | Return buffer ID for index/view, `0` for invalid/out-of-range positions | Host metadata fixture; multi-tab fixture (out-of-range position and invalid view) |
| `NPPM_ACTIVATEDOC` | 2052 | Switch to the requested view (or the current view for invalid views) and activate a valid tab index; out-of-range indexes leave the tab unchanged; returns `TRUE` | Multi-tab fixture |
| `NPPM_GETOPENFILENAMES_DEPRECATED` / `NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED` / `NPPM_GETOPENFILENAMESSECOND_DEPRECATED` | 2032/2041/2042 | Copy open document full paths into caller `wchar_t*[]` buffers up to the supplied count (main view then secondary view), returning the number copied; `0` for a null list | Multi-tab fixture (all/primary counts, ordering, truncation, null list, oracle run [53189288074](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53189288074)) |
| `NPPM_ALLOCATESUPPORTED_DEPRECATED` | 2104 | Return `TRUE` | Multi-tab fixture (`allocateSupported=1`) |
| `NPPM_ADDSCNMODIFIEDFLAGS` | 2141 | OR the supplied mask into the Stored `SCN_MODIFIED` event mask and return `TRUE`; queryable via `SCI_GETMODEVENTMASK` | Multi-tab fixture (`initial=16483`, after `0x800` `=18531`, idempotent repeat; run [53190945712](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53190945712)) |
| `NPPM_GETEXTERNALLEXERAUTOINDENTMODE` / `NPPM_SETEXTERNALLEXERAUTOINDENTMODE` | 2127/2128 | Return/accept external-lexer auto-indent mode by lexer name; unknown lexer returns `FALSE` | Multi-tab fixture (`getMode=0 setMode=0`) |
| `NPPM_SETUNTITLEDNAME` | 2139 | Rename an untitled buffer (trim surrounding whitespace, reject null/empty/too-long/reserved names); returns `TRUE` on success and `FALSE` for titled buffers | Multi-tab fixture (`setUntitled=0` for titled buffer, untitled trimmed rename to `renamed-untitled.txt` returns `1`; run [53195619557](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53195619557)) |
| `NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED` | 2045 | Deprecated no-op that returns `TRUE` | Multi-tab fixture (`destroyScintilla=1`) |
| `NPPM_ADDTOOLBARICON_DEPRECATED` / `NPPM_ADDTOOLBARICON_FORDARKMODE` | 2065/2125 | Register a plugin toolbar icon and return `TRUE` | Multi-tab fixture (`addIcon=1`, `addIconDark=1`) |
| `NPPM_MAKECURRENTBUFFERDIRTY` | 2068 | Mark the active buffer dirty and return `TRUE` | Multi-tab fixture (`makeDirty=1`) |
| `NPPM_SAVECURRENTFILEAS` / `NPPM_SAVEFILE` | 2102/2118 | Save the active buffer to a new path (or copy without changing current path) / save an open buffer by path; null and missing-path inputs return `FALSE` | Multi-tab fixture (`saveAsNull=0`, `saveMissing=0`, `savepath` copy/save rows with real destination paths; run [53202786572](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53202786572)) |
| `NPPM_CREATELEXER` | 2134 | Create a Lexilla lexer by name; unknown lexer returns `NULL` | Multi-tab fixture (`lexerNull=1`) |
| `NPPM_CREATESCINTILLAHANDLE` | 2044 | Create a detached Scintilla control parented to the supplied window (or main frame) and return its HWND | Multi-tab fixture (`scratch=1`, initial length `0`, `SCI_SETTEXT`→length `7`→`scratch` in run [53214279570](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53214279570)); bridge emulates Scintilla messages over a detached document |
| `NPPM_LAUNCHFINDINFILESDLG` | 2053 | Open/update the modeless Find in Files dialog with folder/filter pointers and return `TRUE` | Multi-tab fixture (`findinfiles result=1 nullResult=1 lenSame=1 modifySame=1`; run [53214279570](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53214279570)); official dialog is auto-closed by the harness, bridge models the return contract |
| `NPPM_ENCODESCI` / `NPPM_DECODESCI` | 2050/2051 | Legacy text conversion by view: `ENCODESCI` detects/strips UTF-16LE/BE or UTF-8 BOM or classifies ASCII/UTF-8 bytes and updates mode; `DECODESCI` writes bytes per current mode; both clear undo/caret and return mode, `-1` for invalid view | Multi-tab fixture (`beforeMode=1`, `encode=5`, `afterEncodeMode=5`, `decode=5`; run [53200911379](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53200911379); UTF-16LE BOM `encode=3`, `encoded=680d0a:3` in run [53209996530](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53209996530); UTF-16BE BOM `encode=2` and non-ASCII UTF-8 `encode=4` in run [53219688382](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53219688382)). UTF-16 `DECODESCI` is not oracle-compared because official v8.8.8 `Utf8_16_Write::convert` reads past its input end (heap corruption); lone-surrogate and trailing-multibyte conversions remain uncompared. |
| `NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED` | 2069 | Return a non-null `EnableThemeDialogTexture`-compatible callback pointer | Multi-tab fixture (`themeFunc=1`) |
| `NPPM_DARKMODESUBCLASSANDTHEME` | 2136 | Apply generic dark-mode subclass/theme to a plugin dialog; returns successful flag combination; null HWND or invalid flags return `0` | Multi-tab fixture (`darkNull=0`; real captioned/plain HWND flags `1,6,4,8,16,31` and no-caption `0` in run [53209996530](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53209996530); actual plugin-dialog subclassing side effects remain outside the bridge model) |
| `NPPM_TRIGGERTABBARCONTEXTMENU` | 2073 | Switch to the requested view, activate the requested tab, then show the tab context menu and return `TRUE` | Multi-tab fixture (`tabmenu result=1 index=2 active=mtab-1.txt`; run [53209996530](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53209996530)); official popup menu is auto-dismissed by the harness, the bridge models view/tab activation and return value |
| `NPPM_DOOPEN` | 2101 | Open a file into the active view with extension-derived language and file timestamp, reusing and activating an existing case-insensitive path without duplicating tabs; returns `TRUE`/`FALSE` | Multi-tab fixture |
| `NPPM_GETCURRENTBUFFERID` | 2084 | Return active buffer ID | Host metadata fixture |
| `NPPM_GETPLUGINSCONFIGDIR` | 2070 | Write UTF-16 configuration directory into caller buffer | Bridge configuration tests |
| `NPPM_GETCURRENTLANGTYPE` | 2029 | Return the active document language type | Host metadata fixture |
| `NPPM_SETCURRENTLANGTYPE` | 2030 | Set the active document language type | Host metadata fixture |
| `NPPM_GETCURRENTVIEW` | 2112 | Return the active view index | Host metadata fixture |
| `NPPM_GETFULLCURRENTPATH` | 4025 | Write the full document path | Host metadata fixture |
| `NPPM_GETCURRENTDIRECTORY` | 4026 | Write the document directory | Host metadata fixture |
| `NPPM_GETFILENAME` | 4027 | Write the file name | Host metadata fixture |
| `NPPM_GETNAMEPART` | 4028 | Write the name without extension | Host metadata fixture |
| `NPPM_GETEXTPART` | 4029 | Write the extension | Host metadata fixture |
| `NPPM_GETCURRENTWORD` | 4030 | Write the selected UTF-16 text | Host metadata fixture |
| `NPPM_GETCURRENTLINE` | 4032 | Return zero-based caret line | Host metadata fixture |
| `NPPM_GETBUFFERENCODING` | 2090 | Return Notepad++ `UniMode` for a buffer ID, `-1` for unknown IDs | Encoding fixture |
| `NPPM_SETBUFFERENCODING` | 2091 | Set Unicode mode only for new unedited documents; reject unknown IDs/modes | Encoding fixture |
| `NPPM_GETBUFFERFORMAT` | 2092 | Return EOL format (`0` CRLF, `1` CR, `2` LF) | Encoding fixture |
| `NPPM_SETBUFFERFORMAT` | 2093 | Set valid EOL format and reject unknown format values | Encoding fixture |
| `NPPM_GETCURRENTCOLUMN` | 4033 | Return tab-expanded caret column | Host metadata fixture |
| `NPPM_GETCURRENTLINESTR` | 4036 | Write the active line text including EOL | Host metadata fixture |
| `NPPM_GETNPPDIRECTORY` | 4031 | Write the Notepad++ executable directory; optional `wParam` capacity check | Rights fixture |
| `NPPM_GETNPPFULLFILEPATH` | 4034 | Write the Notepad++ executable full path; optional `wParam` capacity check | Rights fixture |
| `NPPM_GETPLUGINHOMEPATH` | 2121 | Return plugin root path length or copy UTF-16 path when `lParam` is non-null | Rights fixture |
| `NPPM_ALLOCATECMDID` | 2105 | Allocate sequential command IDs from `23000..24999`; write 0 and return 0 on overflow | Rights fixture |
| `NPPM_ALLOCATEMARKER` | 2106 | Allocate sequential marker IDs from `1..15`; write 0 and return 0 on overflow | Rights fixture |
| `NPPM_ALLOCATEINDICATOR` | 2137 | Allocate sequential indicator IDs from `9..21`; write 0 and return 0 on overflow | Rights fixture |
| `NPPM_SETMENUITEMCHECK` | 2064 | Record plugin menu check state and return 1 | Rights fixture |
| `NPPM_GETMENUHANDLE` | 2049 | Return stable non-null handles for main and plugin menu choices, null otherwise | Rights fixture |
| `NPPM_MSGTOPLUGIN` | 2071 | Relay `CommunicationInfo` to another loaded plugin by full module name through its `messageProc(NPPM_MSGTOPLUGIN, ...)`; return 0 for unknown destination | Dual-plugin relay fixture and rights fixture |
| `NPPM_GETNPPVERSION` | 2074 | Return `MAKELONG(main, aux)` from `8.88`; `wParam=TRUE` zero-pads aux to 3 digits | Host metadata fixture |
| `NPPM_GETBOOKMARKID` | 2135 | Return bookmark marker id `20` | Host metadata fixture |
| `NPPM_GETCURRENTMACROSTATUS` | 2130 | Return macro status `0` (Idle) when no macro exists | Host metadata fixture |
| `NPPM_GETTABCOLORID` | 2138 | Return `-1` when the tab has no custom color | Host metadata fixture |
| `NPPM_GETNBOPENFILES` | 2031 | Return per-view tab counts for `ALL_OPEN_FILES` (0), `PRIMARY_VIEW` (1), `SECOND_VIEW` (2); other view types return 0 | Host metadata fixture; multi-tab fixture (tab counts change as peers open) |
| `NPPM_GETCURRENTDOCINDEX` | 2047 | Return the active tab index for `MAIN_VIEW` (0) and `-1` for a hidden `SUB_VIEW` (1) | Host metadata fixture; multi-tab fixture (active index after activation/sort) |
| `NPPM_GETCURRENTCMDLINE` | 2133 | Return the command-line length; copy UTF-16 text only when the caller buffer fits, returning 0 when it does not | Host metadata fixture (`cmdline=1`, contract checked for both hosts) |
| `NPPM_GETNBUSERLANG` | 2046 | Return the default user-language count (2) and write `IDM_LANG_USER` (46180) when `lParam` is non-null | Host metadata fixture (`langs=...,2,46180,...`) |
| `NPPM_GETBUFFERLANGTYPE` | 2088 | Return a buffer's `LangType`, `-1` for invalid buffer IDs | Host metadata fixture (`langs=81,1,81,...`) |
| `NPPM_SETBUFFERLANGTYPE` | 2089 | Set a buffer's `LangType`, rejecting `L_USER` and invalid IDs/types | Host metadata fixture (`setInvalid=0`) |
| `NPPM_GETLANGUAGENAME` | 2107 | Copy the short language name and return its UTF-16 length (e.g. `Rust`) | Host metadata fixture (`nameLen=4,Rust`) |
| `NPPM_GETLANGUAGEDESC` | 2108 | Copy the long language description and return its UTF-16 length (e.g. `Rust file`) | Host metadata fixture (`descLen=9,Rust file`) |
| `NPPM_GETWINDOWSVERSION` | 2066 | Return the Windows version enum (`15` = Windows 10/11 on the CI runner) | Host metadata fixture (`winver`) |
| `NPPM_GETEDITORDEFAULTFOREGROUNDCOLOR` | 2114 | Return default editor text color as COLORREF `0x00bbggrr` (`0`) | Host metadata fixture (`colors=0,16777215`) |
| `NPPM_GETEDITORDEFAULTBACKGROUNDCOLOR` | 2115 | Return default editor background color (`0x00FFFFFF`) | Host metadata fixture (`colors=0,16777215`) |
| `NPPM_GETSHORTCUTBYCMDID` | 2100 | Return `FALSE` for unknown commands without writing the `ShortcutKey` output | Host metadata fixture (`shortcut=0,0`) |
| `NPPM_GETNBSESSIONFILES` | 2037 | Return the number of `<File>` entries in a readable session XML and write `TRUE` to the `BOOL*` valid-XML flag; `0`/`FALSE` for a missing file | Host metadata fixture (`session=0,0` for a missing path; `sessionwrite=...,1,1,...` for a saved session) |
| `NPPM_GETAPPDATAPLUGINSALLOWED` | 2111 | Return `FALSE` in the portable (local-config) configuration matching the official harness | Host metadata fixture (`appdata=0`) |
| `NPPM_GETNATIVELANGFILENAME` | 2140 | Copy the ASCII native-language file name and return its length; empty in the portable official harness, writing a NUL and returning 0 when the buffer is non-null | Host metadata fixture (`nativeLangContract=1`) |
| `NPPM_HIDETABBAR` / `NPPM_ISTABBARHIDDEN` | 2075/2076 | Toggle tab-bar visibility, returning the previous hidden state | Host metadata fixture (`chrome=0,1,1,0,...`) |
| `NPPM_HIDETOOLBAR` / `NPPM_ISTOOLBARHIDDEN` | 2094/2095 | Toggle toolbar visibility, returning the previous visible state | Host metadata fixture (`chrome=...,1,1,0,0,...`) |
| `NPPM_HIDEMENU` / `NPPM_ISMENUHIDDEN` | 2096/2097 | Toggle menu-bar visibility, returning the previous hidden state | Host metadata fixture (`chrome=...,0,1,1,0,...`) |
| `NPPM_HIDESTATUSBAR` / `NPPM_ISSTATUSBARHIDDEN` | 2098/2099 | Toggle status-bar visibility, returning the previous shown state | Host metadata fixture (`chrome=...,1,1,0,0`) |
| `NPPM_SHOWDOCLIST` / `NPPM_ISDOCLISTSHOWN` | 2109/2110 | Show/hide the document list panel and report its visibility | Host metadata fixture (`doclist=1,1,1`; hide-state query is not synchronous in the official host and is not compared) |
| `NPPM_GETCURRENTNATIVELANGENCODING` | 2103 | Return the native-language file encoding (`CP_ACP` = `0` in the portable harness) | Host metadata fixture (`conf=0,...`) |
| `NPPM_ISAUTOINDENTON` | 2129 | Return `TRUE` for the default advanced auto-indent (`1`) | Host metadata fixture (`conf=...,1,...`) |
| `NPPM_SETLINENUMBERWIDTHMODE` / `NPPM_GETLINENUMBERWIDTHMODE` | 2123/2124 | Get/set `LINENUMWIDTH_DYNAMIC` (0) / `LINENUMWIDTH_CONSTANT` (1), rejecting other values | Host metadata fixture (`conf=...,1,1,0,1,0,...`) |
| `NPPM_GETSETTINGSONCLOUDPATH` | 2122 | Return the cloud settings path length (0) and copy only when the buffer fits | Host metadata fixture (`conf=...,4,...`) |
| `NPPM_GETTOOLBARICONSETCHOICE` | 2142 | Return the toolbar icon-set state (`4` default on the official CI host) | Host metadata fixture (`conf=...,4,...`) |
| `NPPM_ISDARKMODEENABLED` | 2131 | Return whether dark mode is enabled (`FALSE` in the default portable configuration) | Host metadata fixture (`conf=...,0`) |
| `NPPM_SETSMOOTHFONT` | 2116 | Set `SCI_SETFONTQUALITY` to `SC_EFF_QUALITY_DEFAULT` (0) or `SC_EFF_QUALITY_LCD_OPTIMIZED` (3) for both views | Host metadata fixture (`conf2=0,1,3,0,...`) |
| `NPPM_SETEDITORBORDEREDGE` | 2117 | Toggle the editor border edge and return `TRUE` | Host metadata fixture (`conf2=...,1,...`) |
| `NPPM_DISABLEAUTOUPDATE` | 2119 | Disable auto-update and return `TRUE` | Host metadata fixture (`conf2=...,1,...`) |
| `NPPM_REMOVESHORTCUTBYCMDID` | 2120 | Return `FALSE` when no plugin shortcut can be removed | Host metadata fixture (`conf2=...,0,...`) |
| `NPPM_DOCLISTDISABLEPATHCOLUMN` / `NPPM_DOCLISTDISABLEEXTCOLUMN` | 2126/2113 | Toggle document-list path/extension columns and return `TRUE` | Host metadata fixture (`conf2=...,1,1`) |
| `NPPM_GETDARKMODECOLORS` | 2132 | Write the 12 `NppDarkMode::Colors` COLORREFs for the default black tone when `wParam==48` and `lParam!=NULL`; return `0` for wrong size/null | Host metadata fixture (`dark=1,0,0,...`) |
| `NPPM_GETSESSIONFILES` | 2038 | Copy each `<File filename>` path into the caller's `wchar_t**` array and return `TRUE`; `FALSE` for null/empty/unreadable sessions | Host metadata fixture (`sessionfiles=0,0` for a missing path; `sessionwrite=...,1,1,<doc>,...`) |
| `NPPM_SAVESESSION` | 2039 | Write a TinyXML-compatible `NotepadPlus/Session` XML for the `sessionInfo*` files that exist and return the session path pointer; `NULL` for null/empty paths | Host metadata fixture (`sessionwrite=1,1,1,1,<doc>,...`, `sessionshape=1` deterministic TinyXML layout/escaping check in both hosts) |
| `NPPM_SAVECURRENTSESSION` | 2040 | Write a session XML for all currently open documents with paths and return the session path pointer; `NULL` for null/empty paths | Standalone dual-host fixture (`currentsession=1,1,1,1,1`, run [53002229607](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53002229607)) |
| `NPPM_LOADSESSION` | 2058 | Return `TRUE` unconditionally, mirroring the official handler even when the session file is missing | Host metadata fixture (`fileops=...` last field) |
| `NPPM_SWITCHTOFILE` | 2061 | Switch the active buffer to a matching path and return `TRUE`, else `FALSE` | Host metadata fixture (`fileops=1,0,...`) |
| `NPPM_RELOADFILE` | 2060 | Reload a matching document from disk and return `TRUE`, else `FALSE` | Host metadata fixture (`fileops=...,1,0,...`) |
| `NPPM_SAVECURRENTFILE` | 2062 | Save the active modified document to disk and return `TRUE`; `FALSE` when clean/untitled | Host metadata fixture (`fileops=...,0,0,...`) |
| `NPPM_SAVEALLFILES` | 2063 | Save every modified document with a path and return `TRUE` if any was saved | Host metadata fixture (`fileops=...,0,0,...`) |
| `NPPM_DMMREGASDCKDLG` | 2057 | Register a dockable plugin panel (`tTbData` with client HWND, name, module name), show the client window and return `TRUE` | Host metadata fixture (`docking=1,1,1,0,...`; `dockvis=0,1,...`) |
| `NPPM_DMMGETPLUGINHWNDBYNAME` | 2067 | Return the registered panel HWND by module name (and optional panel name), or `NULL` | Host metadata fixture (`docking=...,1,1,0,...`) |
| `NPPM_DMMSHOW` / `NPPM_DMMHIDE` / `NPPM_DMMUPDATEDISPINFO` | 2054/2055/2056 | Show, hide (`ShowWindow`) or update the registered dockable panel and return `TRUE` | Host metadata fixture (`docking=...,1,1,1,1`; `dockvis=...,1,1,0,1,0`) |
| `NPPM_DMMVIEWOTHERTAB` | 2059 | Show the registered dockable panel by panel name (`ShowWindow`) and return `TRUE` | Host metadata fixture (`docking=...,1`, `dockvis=...,1,0`) |
| `NPPM_MENUCOMMAND` | 2072 | Run a Notepad++ menu command ID; bridge models the unbound View and Format IDs (`IDM_VIEW_WRAP`, zooms, whitespace/EOL/all-characters, indent guides, wrap symbols, `IDM_FORMAT_TODOS/TOUNIX/TOMAC`, `IDM_FORMAT_ANSI/UTF_8/UTF_16BE/UTF_16LE/AS_UTF_8`), Tool hash-to-clipboard IDs (`IDM_TOOL_MD5/SHA1/SHA256/SHA512_GENERATEINTOCLIPBOARD` writing lowercase hex to CF_UNICODETEXT), tab commands (`IDM_VIEW_TAB1..9` clamp to last, `TAB_START/END`, `TAB_NEXT/PREV` wrap, `TAB_MOVEFORWARD/MOVEBACKWARD`, `GOTO_START/END` move the active tab to front/back), Window MRU IDs (`IDM_WINDOW_MRU_FIRST/LIMIT`), File commands (`IDM_FILE_NEW` creating/activating an untitled tab and `IDM_FILE_CLOSE` closing the active unmodified tab), all Window natural-sort IDs (`IDM_WINDOW_SORT_{FN,FP,FT,FS,FD}_{ASC,DSC}` with numeric case-insensitive comparison, path/language/size/time keys and active-document retention), Window copy-name/path no-ops, unbound Settings IDs (`IDM_SETTING_TRAYICON`/`REMEMBER_LAST_SESSION` no-ops) and Language IDs (`IDM_LANG_C/CPP/JAVA/HTML/XML/JS/PHP/CSS/PYTHON/TEXT/SQL/YAML/JSON/RUST/TYPESCRIPT/TOML`) and returns `TRUE` | View/Format fixture ([Windows job 164311182977](https://github.com/ChensirJ/rnotepad-plus-plus/actions/jobs/164311182977)), Language fixture ([Windows job 164363651632](https://github.com/ChensirJ/rnotepad-plus-plus/actions/jobs/164363651632)), Command fixture ([Windows job 164451877039](https://github.com/ChensirJ/rnotepad-plus-plus/actions/jobs/164451877039)), Multi-tab fixture ([Windows job 164695395346](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53184443957/job/164695395346)) |

Split-view notifications are now compared frame-by-frame (tokenized sender/buffer
sequence) and match the official 12-row trace exactly; see
[Windows job 163421556850](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52796118187/job/163421556850).
The plugin dialog fixture also covers a multi-control Apply/Cancel dialog with
edit + checkbox, a rich-control dialog (edit + checkbox + radio group + combo
box + list box) and a modeless dialog registered through
`NPPM_MODELESSDIALOG`; official and bridge outputs matched for each.

## Verified unmodified release plugins (Windows x64)

| Plugin | Commands exercised | Evidence |
| --- | --- | --- |
| URL Plugin 1.2.0.0 | Encode URL, Decode URL, undo | [Windows job 161790600313](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52313749648/job/161790600313) |
| NppConverter 4.7 | ASCII -> HEX, HEX -> ASCII, undo | [Windows job 161926436815](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52353328657/job/161926436815) |
| mimeTools 3.2 | Base64 Encode with padding, Base64 Decode, undo | [Windows job 161934350483](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52355619522/job/161934350483) |

## Explicit gaps

- Native notification and plugin-dialog UI fixtures are listed in
  `docs/acceptance-matrix.md` section 2: synchronous and GUI notification sequences,
  tokenized split-view frame parity, async callbacks, rich-control and modeless dialogs.
  Dockable panel registration and real visibility transitions (`dockvis=0,1,1,0,1,0`) are
  compared in the host metadata fixture; rendering a dockable panel inside the egui window
  (instead of a plugin-owned child window) remains outside the bridge model.
- The bridge now covers modeless-dialog registration, status bar text and buffer-ID metadata in
  addition to language, path and caret host messages. The expanded host metadata fixture
  compared those values with official Notepad++ v8.8.8 in [Windows job 162382451989](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52489081024/job/162382451989),
  including primary and active-secondary view documents; the probe writes its report through the
  primary view handle, matching the official host. The earlier metadata fixture remains
  [Windows job 162259688374](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52451868147/job/162259688374).
- Windows GUI split-view move, edit and save is covered in [Windows job 162563468334](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52542451867/job/162563468334).
- A delayed worker-thread `SendMessage` callback from a native plugin matched the official host
  append in [Windows job 162643354975](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52565445009/job/162643354975)
  (`Notepad++ v8.8.8 async plugin callback: delayed SendMessage append matches`).
- Split-view notification lifecycle comparison passed in the same job: official and bridge traces
  both keep READY before shutdown, exact zero-ID lifecycle events, main sender and repeated
  `BUFFERACTIVATED` view-switch notifications (`Notepad++ split-view notifications: 12 rows; rnotepad++ split-view notifications: 15 rows; lifecycle and view activations match structurally`).
- Buffer encoding and EOL metadata matched official v8.8.8 in [Windows job 162968787700](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52660889166/job/162968787700):
  `NPPM_GETBUFFERENCODING`, `NPPM_SETBUFFERENCODING`, `NPPM_GETBUFFERFORMAT` and
  `NPPM_SETBUFFERFORMAT` returned the same values for the mixed-EOL Unicode document, including
  rejecting encoding changes on a non-empty buffer and rejecting invalid mode/format values
  (`Notepad++ v8.8.8 plugin encoding: buffer encoding/EOL metadata and mutation rules match`).
- Document loading and saving in the editor now preserve UTF-8 BOM, UTF-16 LE BOM and UTF-16 BE
  BOM byte-for-byte in addition to BOM-less UTF-8 and Windows-1252; unit coverage is
  `editing_feature_matrix_round_trips_utf_boms_and_utf16`.
- Host metadata now also covers `NPPM_GETNPPVERSION` (2074), `NPPM_GETBOOKMARKID`
  (2135), `NPPM_GETCURRENTMACROSTATUS` (2130) and `NPPM_GETTABCOLORID` (2138);
  [Windows job 163344810263](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52773702689/job/163344810263)
  logged `Notepad++ v8.8.8 host metadata and language messages match in both hosts`.
- Buffer position metadata, invalid-ID behavior and the SCN_MODIFIED event mask were compared in
  [Windows job 164715927801](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53190945712/job/164715927801)
  (`1422f67`): per-tab positions, invalid/view/ID returns, unknown-path sentinel preservation,
  default mask `16483`, `NPPM_ADDSCNMODIFIEDFLAGS` OR semantics and `SCI_GETMODEVENTMASK` matched
  official v8.8.8 byte-for-byte; Linux/macOS of the same run also passed.
- Multi-tab state and Window/Settings menu commands were compared against official v8.8.8 in
  [Windows job 164695395346](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53184443957/job/164695395346)
  (`678bdbc`, `commands-multitab.bin` byte-for-byte in `notepadpp_plugin_commands_parity`), with
  Linux job `164695395356` and macOS job `164695394978` of the same run also green. The fixture
  covers per-view tab lists, stable buffer IDs, `NPPM_DOOPEN` new/duplicate paths,
  `NPPM_ACTIVATEDOC`, current-document-index and open-file counts, tab select/next/prev/move/
  start/end/goto, all ten natural numeric Window sorts (filename, path, language, size,
  timestamp, ascending/descending), Window copy/MRU no-ops and unbound Settings no-ops.
  Modal Settings/Run dialog commands (`IDM_SETTING_PREFERENCE`, shortcut mappers,
  `IDM_EXECUTE`) and `NPPM_LAUNCHFINDINFILESDLG` are oracle-compared through auto-closed
  dialogs; plugin/theme import file dialogs (`IDM_SETTING_IMPORTPLUGIN`,
  `IDM_SETTING_IMPORTSTYLETHEMES`) now match the cancel return/byte-preservation contract in run
  [53216133300](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53216133300) and
  `IDM_SETTING_PLUGINADM` matches return/doc invariance in run
  [53217879201](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53217879201).
  `IDM_SETTING_OPENPLUGINSDIR` and `IDM_SETTING_EDITCONTEXTMENU` remain untested, and the
  actual dialog contents/state opened by those dialogs are not compared.
  `NPPM_CREATESCINTILLAHANDLE` exposes a detached control over the bridge's Scintilla message
  subset (not a real Lexilla-configured Scintilla lexer control). Successful
  `NPPM_SAVECURRENTFILEAS` copy and `NPPM_SAVEFILE` writes are oracle-compared;
  `NPPM_DARKMODESUBCLASSANDTHEME` flag returns on real captioned/plain HWNDs are compared while
  actual subclass/theme side effects on plugin dialog controls are not;
  `NPPM_TRIGGERTABBARCONTEXTMENU` view/tab activation and return value are compared.
  `NPPM_ENCODESCI` covers UTF-16LE/BE BOM detection, 7-bit and non-ASCII UTF-8 detection;
  UTF-16 `DECODESCI` is avoided because official v8.8.8 reads past the conversion input (heap
  corruption), and lone-surrogate/trailing-multibyte conversions remain uncompared.
- The Scintilla document-model report (`commands-model.bin`) and the encoding reload/save report
  (`commands-encoding.bin`) matched official v8.8.8 byte-for-byte in [Windows job 164680075733](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/53179592801/job/164680075733)
  (`test notepadpp_plugin_commands_parity ... ok`); the report covers style/theme defaults,
  styled text, markers, indicators, line states/folds, multi-selection, target/search/replace,
  BOM and legacy encoding reloads, CONV2 conversions, format/EOL commands and save-without-BOM
  paths. Linux and macOS jobs of the same run also succeeded.
- Legacy encoding boundaries were compared against official v8.8.8 in
  [Windows job 163219894285](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52736815165/job/163219894285):
  a Windows-1252/ANSI document is exposed to Scintilla as the raw ANSI byte view and a
  UTF-16LE-without-BOM document is detected as UTF-16LE and normalized to the document EOL on save
  (`Notepad++ v8.8.8 encoding boundaries: Windows-1252 ANSI raw view and UTF-16LE no BOM detection/save match`).
- Plugin-rendered native dialog controls matched official v8.8.8 in [Windows job 162664108761](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52571384485/job/162664108761):
  the fixture created a plugin-owned window with an Edit control and button; the official run typed
  `hello-dialog` through `WM_SETTEXT` and clicked the button, and both hosts appended
  `<dialog result=hello-dialog>` (`Notepad++ v8.8.8 plugin dialog: native edit control text and append result match`).
- Plugins requiring unsupported Scintilla or Notepad++ messages are not covered. Split-view
  notification comparison is structural because official startup/tab buffering emits extra
  buffer-activation events relative to the synthetic bridge session.
  Inter-plugin `NPPM_MSGTOPLUGIN` delivery is covered in [Windows job 162591776851](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52550636189/job/162591776851):
  `Notepad++ v8.8.8 inter-plugin relay: messageProc delivery, internalMsg, source module and payload match`.
- The Windows GUI native-plugin scan, command invocation and Save-to-disk path now passes in
  [Windows job 162519672781](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52529694915/job/162519672781)
  (log: `win32 GUI (native-plugin): scanned DLL command and saved appended bytes`).
  Plugin-native dialogs/windows rendered by a DLL are exercised by the single-control,
  multi-control (edit + checkbox + Apply/Cancel), rich-control (edit + checkbox + radio +
  combo + list) and modeless (`NPPM_MODELESSDIALOG`) dialog fixtures; larger control sets
  beyond those remain uncovered.
- `NPPM_GETNPPDIRECTORY`, `NPPM_GETNPPFULLFILEPATH`, `NPPM_GETPLUGINHOMEPATH`,
  `NPPM_ALLOCATECMDID`, `NPPM_ALLOCATEMARKER`, `NPPM_ALLOCATEINDICATOR`,
  `NPPM_SETMENUITEMCHECK`, `NPPM_GETMENUHANDLE` and the unknown-module failure of
  `NPPM_MSGTOPLUGIN` matched official v8.8.8 in [Windows job 162489527663](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52520811766/job/162489527663)
  (log: `Notepad++ v8.8.8 plugin rights: NPP paths, command/marker/indicator allocators, menu handles and relay failure match`).
  Inter-plugin `NPPM_MSGTOPLUGIN` delivery to a second loaded plugin now matches official v8.8.8 in
  [Windows job 162591776851](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52550636189/job/162591776851).
- The host metadata fixture compares one mixed-EOL document with selection on Windows x64;
  primary and active-secondary view checks use synthetic document state in the bridge because
  the official probe always appends through the primary handle. `NPPM_GETNBOPENFILES` and
  `NPPM_GETCURRENTDOCINDEX` are compared on their view-independent fields (see
  [Windows job 163732102168](https://github.com/ChensirJ/rnotepad-plus-plus/actions/runs/52887777673/job/163732102168)).
- Deprecated open-filename host messages are covered for main-view ordering, truncation and the
  null-list contract; full `ALL`/secondary-view enumeration is not compared because the synthetic
  bridge startup has no hidden secondary document while the official harness allocates one.
- The bridge is Windows x64 Unicode only; ANSI plugins and other platforms are not claimed.
- Native GUI flows now exercise real OS input for typing, selection-case chords, Edit-menu trim
  commands, Find/Replace Enter, Cursors-menu multi-selection, gutter folding and mouse drag
  selection on Windows, Linux and macOS (`docs/acceptance-matrix.md` section 3).
