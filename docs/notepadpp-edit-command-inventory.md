# Notepad++ v8.8.8 edit-command inventory

One row per `IDM_EDIT_*` command ID defined in the [v8.8.8 menu header](https://github.com/notepad-plus-plus/notepad-plus-plus/blob/v8.8.8/PowerEditor/src/menuCmdID.h), including commands from Edit submenus and the autocomplete command range. This inventory does not include other ID namespaces, Scintilla-only editor actions, or launcher and plug-in commands.

“Unverified” means no official-binary comparison has been recorded for that command; it does not imply the command is unimplemented. Fixture verification covers only the inputs documented in the [parity matrix](notepadpp-parity.md).

| ID | Upstream command (`IDM_EDIT_` suffix) | Official binary comparison |
|---:|---|---|
| 42001 | `CUT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42002 | `COPY` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42003 | `UNDO` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42004 | `REDO` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42005 | `PASTE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42006 | `DELETE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42007 | `SELECTALL` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42008 | `INS_TAB` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42009 | `RMV_TAB` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42010 | `DUP_LINE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42011 | `TRANSPOSE_LINE` | [Legacy menu dispatch is a no-op; Scintilla 2339 fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42012 | `SPLIT_LINES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42013 | `JOIN_LINES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42014 | `LINE_UP` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42015 | `LINE_DOWN` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42016 | `UPPERCASE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42017 | `LOWERCASE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42020 | `BEGINENDSELECT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42022 | `BLOCK_COMMENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42023 | `STREAM_COMMENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42024 | `TRIMTRAILING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42026 | `RTL` | Implemented; official-binary comparison pending |
| 42027 | `LTR` | Implemented; official-binary comparison pending |
| 42028 | `TOGGLEREADONLY` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42029 | `FULLPATHTOCLIP` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42030 | `FILENAMETOCLIP` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42031 | `CURRENTDIRTOCLIP` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42033 | `TOGGLESYSTEMREADONLY` | Implemented; official-binary comparison pending |
| 42034 | `COLUMNMODE` | Implemented; official-binary comparison pending |
| 42035 | `BLOCK_COMMENT_SET` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42036 | `BLOCK_UNCOMMENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42037 | `COLUMNMODETIP` | Implemented; official-binary comparison pending |
| 42038 | `PASTE_AS_HTML` | Implemented; official-binary comparison pending |
| 42039 | `PASTE_AS_RTF` | Implemented; official-binary comparison pending |
| 42042 | `TRIMLINEHEAD` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42043 | `TRIM_BOTH` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42044 | `EOL2WS` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42045 | `TRIMALL` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42046 | `TAB2SW` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42047 | `STREAM_UNCOMMENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42048 | `COPY_BINARY` | Implemented; official-binary comparison pending |
| 42049 | `CUT_BINARY` | Implemented; official-binary comparison pending |
| 42050 | `PASTE_BINARY` | Implemented; official-binary comparison pending |
| 42051 | `CHAR_PANEL` | Implemented; official-binary comparison pending |
| 42052 | `CLIPBOARDHISTORY_PANEL` | Implemented; official-binary comparison pending |
| 42053 | `SW2TAB_LEADING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42054 | `SW2TAB_ALL` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42055 | `REMOVEEMPTYLINES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42056 | `REMOVEEMPTYLINESWITHBLANK` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42057 | `BLANKLINEABOVECURRENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42058 | `BLANKLINEBELOWCURRENT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42059 | `SORTLINES_LEXICOGRAPHIC_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42060 | `SORTLINES_LEXICOGRAPHIC_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42061 | `SORTLINES_INTEGER_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42062 | `SORTLINES_INTEGER_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42063 | `SORTLINES_DECIMALCOMMA_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42064 | `SORTLINES_DECIMALCOMMA_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42065 | `SORTLINES_DECIMALDOT_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42066 | `SORTLINES_DECIMALDOT_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42067 | `PROPERCASE_FORCE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42068 | `PROPERCASE_BLEND` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42069 | `SENTENCECASE_FORCE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42070 | `SENTENCECASE_BLEND` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42071 | `INVERTCASE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42072 | `RANDOMCASE` | Implemented; official-binary comparison pending |
| 42073 | `OPENASFILE` | Implemented; official-binary comparison pending |
| 42074 | `OPENINFOLDER` | Implemented; official-binary comparison pending |
| 42075 | `SEARCHONINTERNET` | Implemented; official-binary comparison pending |
| 42076 | `CHANGESEARCHENGINE` | Implemented; official-binary comparison pending |
| 42077 | `REMOVE_CONSECUTIVE_DUP_LINES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42078 | `SORTLINES_RANDOMLY` | Implemented; official-binary comparison pending |
| 42079 | `REMOVE_ANY_DUP_LINES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42080 | `SORTLINES_LEXICO_CASE_INSENS_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42081 | `SORTLINES_LEXICO_CASE_INSENS_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42082 | `COPY_LINK` | Implemented; official-binary comparison pending |
| 42083 | `SORTLINES_REVERSE_ORDER` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42084 | `INSERT_DATETIME_SHORT` | Implemented; official-binary comparison pending |
| 42085 | `INSERT_DATETIME_LONG` | Implemented; official-binary comparison pending |
| 42086 | `INSERT_DATETIME_CUSTOMIZED` | Implemented; official-binary comparison pending |
| 42087 | `COPY_ALL_NAMES` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42088 | `COPY_ALL_PATHS` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42089 | `BEGINENDSELECT_COLUMNMODE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42090 | `MULTISELECTALL` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42091 | `MULTISELECTALLMATCHCASE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42092 | `MULTISELECTALLWHOLEWORD` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42093 | `MULTISELECTALLMATCHCASEWHOLEWORD` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42094 | `MULTISELECTNEXT` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42095 | `MULTISELECTNEXTMATCHCASE` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42096 | `MULTISELECTNEXTWHOLEWORD` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42097 | `MULTISELECTNEXTMATCHCASEWHOLEWORD` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42098 | `MULTISELECTUNDO` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42099 | `MULTISELECTSSKIP` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42100 | `SORTLINES_LOCALE_ASCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42101 | `SORTLINES_LOCALE_DESCENDING` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42102 | `SETREADONLYFORALLDOCS` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 42103 | `CLEARREADONLYFORALLDOCS` | [Fixture verified](notepadpp-parity.md#versioned-edit-command-comparison) |
| 50000 | `AUTOCOMPLETE` | Implemented; official-binary comparison pending |
| 50001 | `AUTOCOMPLETE_CURRENTFILE` | Implemented; official-binary comparison pending |
| 50002 | `FUNCCALLTIP` | Implemented; official-binary comparison pending |
| 50006 | `AUTOCOMPLETE_PATH` | Implemented; official-binary comparison pending |
| 50010 | `FUNCCALLTIP_PREVIOUS` | Implemented; official-binary comparison pending |
| 50011 | `FUNCCALLTIP_NEXT` | Implemented; official-binary comparison pending |
