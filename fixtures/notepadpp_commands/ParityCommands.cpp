#include <windows.h>
#include <string>
#include <vector>
#include <cstdio>
#include <cstring>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"
#include "Scintilla.h"
#ifndef SCI_GETSTYLEBITSNEEDED
#define SCI_GETSTYLEBITSNEEDED 4011
#endif

#ifndef IDM
#define IDM 40000
#endif
#define IDM_FORMAT (IDM + 5000)
#define IDM_FORMAT_ANSI (IDM_FORMAT + 4)
#define IDM_FORMAT_UTF_8 (IDM_FORMAT + 5)
#define IDM_FORMAT_UTF_16BE (IDM_FORMAT + 6)
#define IDM_FORMAT_UTF_16LE (IDM_FORMAT + 7)
#define IDM_FORMAT_AS_UTF_8 (IDM_FORMAT + 8)
#define IDM_TOOL (IDM + 8500)
#define IDM_TOOL_MD5_GENERATEINTOCLIPBOARD (IDM_TOOL + 3)
#define IDM_TOOL_SHA256_GENERATEINTOCLIPBOARD (IDM_TOOL + 6)
#define IDM_TOOL_SHA1_GENERATEINTOCLIPBOARD (IDM_TOOL + 9)
#define IDM_TOOL_SHA512_GENERATEINTOCLIPBOARD (IDM_TOOL + 12)
#define IDR_WINDOWS_MENU 11000
#define IDM_WINDOW_MRU_FIRST (IDR_WINDOWS_MENU + 20)
#define IDM_WINDOW_MRU_LIMIT (IDR_WINDOWS_MENU + 59)
#define IDM_WINDOW_COPY_NAME (IDM_WINDOW_MRU_LIMIT + 1)
#define IDM_WINDOW_COPY_PATH (IDM_WINDOW_MRU_LIMIT + 2)
#define IDM_WINDOW_SORT_FN_ASC (IDR_WINDOWS_MENU + 2)
#define IDM_WINDOW_SORT_FN_DSC (IDR_WINDOWS_MENU + 3)
#define IDM_WINDOW_SORT_FP_ASC (IDR_WINDOWS_MENU + 4)
#define IDM_WINDOW_SORT_FP_DSC (IDR_WINDOWS_MENU + 5)
#define IDM_WINDOW_SORT_FT_ASC (IDR_WINDOWS_MENU + 6)
#define IDM_WINDOW_SORT_FT_DSC (IDR_WINDOWS_MENU + 7)
#define IDM_WINDOW_SORT_FS_ASC (IDR_WINDOWS_MENU + 8)
#define IDM_WINDOW_SORT_FS_DSC (IDR_WINDOWS_MENU + 9)
#define IDM_WINDOW_SORT_FD_ASC (IDR_WINDOWS_MENU + 10)
#define IDM_WINDOW_SORT_FD_DSC (IDR_WINDOWS_MENU + 11)
#define IDM_VIEW_TAB1 (IDM + 4000 + 86)
#define IDM_VIEW_TAB9 (IDM + 4000 + 94)
#define IDM_VIEW_TAB_NEXT (IDM + 4000 + 95)
#define IDM_VIEW_TAB_PREV (IDM + 4000 + 96)
#define IDM_VIEW_TAB_MOVEFORWARD (IDM + 4000 + 98)
#define IDM_VIEW_TAB_MOVEBACKWARD (IDM + 4000 + 99)
#define IDM_VIEW_TAB_START (IDM + 4000 + 116)
#define IDM_VIEW_TAB_END (IDM + 4000 + 117)
#define IDM_VIEW_GOTO_START 10005
#define IDM_VIEW_GOTO_END 10006
#define IDM_SETTING_TRAYICON (IDM + 8000 + 8)
#define IDM_SETTING_REMEMBER_LAST_SESSION (IDM + 8000 + 10)
#ifndef NPPM_ACTIVATEDOC
#define NPPM_ACTIVATEDOC (NPPMSG + 28)
#endif
#ifndef NPPM_DOOPEN
#define NPPM_DOOPEN (NPPMSG + 77)
#endif
#ifndef NPPM_GETOPENFILENAMES_DEPRECATED
#define NPPM_GETOPENFILENAMES_DEPRECATED (NPPMSG + 8)
#endif
#ifndef NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED
#define NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED (NPPMSG + 17)
#endif
#ifndef NPPM_GETOPENFILENAMESSECOND_DEPRECATED
#define NPPM_GETOPENFILENAMESSECOND_DEPRECATED (NPPMSG + 18)
#endif
#ifndef NPPM_ALLOCATESUPPORTED_DEPRECATED
#define NPPM_ALLOCATESUPPORTED_DEPRECATED (NPPMSG + 80)
#endif
#ifndef NPPM_GETEXTERNALLEXERAUTOINDENTMODE
#define NPPM_GETEXTERNALLEXERAUTOINDENTMODE (NPPMSG + 103)
#endif
#ifndef NPPM_SETEXTERNALLEXERAUTOINDENTMODE
#define NPPM_SETEXTERNALLEXERAUTOINDENTMODE (NPPMSG + 104)
#endif
#ifndef NPPM_ADDSCNMODIFIEDFLAGS
#define NPPM_ADDSCNMODIFIEDFLAGS (NPPMSG + 117)
#endif
#ifndef NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED
#define NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED (NPPMSG + 21)
#endif
#ifndef NPPM_ADDTOOLBARICON_DEPRECATED
#define NPPM_ADDTOOLBARICON_DEPRECATED (NPPMSG + 41)
#endif
#ifndef NPPM_CREATELEXER
#define NPPM_CREATELEXER (NPPMSG + 110)
#endif
#ifndef NPPM_ADDTOOLBARICON_FORDARKMODE
#define NPPM_ADDTOOLBARICON_FORDARKMODE (NPPMSG + 101)
#endif
#ifndef NPPM_MAKECURRENTBUFFERDIRTY
#define NPPM_MAKECURRENTBUFFERDIRTY (NPPMSG + 44)
#endif
#ifndef NPPM_SAVECURRENTFILEAS
#define NPPM_SAVECURRENTFILEAS (NPPMSG + 78)
#endif
#ifndef NPPM_SAVEFILE
#define NPPM_SAVEFILE (NPPMSG + 94)
#endif
#ifndef NPPM_SETUNTITLEDNAME
#define NPPM_SETUNTITLEDNAME (NPPMSG + 115)
#endif
#ifndef IDM_FILE
#define IDM_FILE (IDM + 1000)
#define IDM_FILE_NEW (IDM_FILE + 1)
#define IDM_FILE_CLOSE (IDM_FILE + 3)
#endif
#ifndef NPPM_ENCODESCI
#define NPPM_ENCODESCI (NPPMSG + 26)
#endif
#ifndef NPPM_DECODESCI
#define NPPM_DECODESCI (NPPMSG + 27)
#endif
#ifndef NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED
#define NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED (NPPMSG + 45)
#endif
#ifndef NPPM_DARKMODESUBCLASSANDTHEME
#define NPPM_DARKMODESUBCLASSANDTHEME (NPPMSG + 112)
#endif
#ifndef IDM_SETTING_SHORTCUT_MAPPER
#define IDM_SETTING (IDM + 8000)
#define IDM_SETTING_IMPORTPLUGIN (IDM_SETTING + 5)
#define IDM_SETTING_IMPORTSTYLETHEMES (IDM_SETTING + 6)
#define IDM_SETTING_SHORTCUT_MAPPER (IDM_SETTING + 9)
#define IDM_SETTING_PREFERENCE (IDM_SETTING + 11)
#define IDM_SETTING_SHORTCUT_MAPPER_MACRO (IDM_SETTING + 16)
#define IDM_SETTING_SHORTCUT_MAPPER_RUN (IDM_SETTING + 17)
#define IDM_SETTING_PLUGINADM (IDM_SETTING + 15)
#endif
#ifndef IDM_EXECUTE
#define IDM_EXECUTE (IDM + 9000)
#endif

static NppData host;



static std::string utf8(const std::wstring &wide) {
    if (wide.empty()) return {};
    const int size = WideCharToMultiByte(CP_UTF8, 0, wide.data(),
        static_cast<int>(wide.size()), nullptr, 0, nullptr, nullptr);
    if (size <= 0) return {};
    std::string out(static_cast<size_t>(size), '\0');
    WideCharToMultiByte(CP_UTF8, 0, wide.data(), static_cast<int>(wide.size()),
        out.data(), size, nullptr, nullptr);
    return out;
}

static std::string clipboardText() {
    std::string out;
    if (!OpenClipboard(host._nppHandle)) return "<busy>";
    const HANDLE data = GetClipboardData(CF_UNICODETEXT);
    if (data) {
        const wchar_t *text = static_cast<const wchar_t *>(GlobalLock(data));
        if (text) {
            out = utf8(text);
            GlobalUnlock(data);
        }
    } else {
        const HANDLE ansi = GetClipboardData(CF_TEXT);
        if (ansi) {
            const char *text = static_cast<const char *>(GlobalLock(ansi));
            if (text) {
                out = text;
                GlobalUnlock(ansi);
            }
        }
    }
    CloseClipboard();
    return out;
}

static void seedClipboard(const wchar_t *text) {
    const size_t bytes = (wcslen(text) + 1) * sizeof(wchar_t);
    const HGLOBAL block = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if (!block) return;
    wchar_t *dest = static_cast<wchar_t *>(GlobalLock(block));
    if (!dest) {
        GlobalFree(block);
        return;
    }
    wcscpy_s(dest, bytes / sizeof(wchar_t), text);
    GlobalUnlock(block);
    if (OpenClipboard(host._nppHandle)) {
        EmptyClipboard();
        if (!SetClipboardData(CF_UNICODETEXT, block)) {
            GlobalFree(block);
        }
        CloseClipboard();
    } else {
        GlobalFree(block);
    }
}

static std::string getText() {
    const auto view = host._scintillaMainHandle;
    const auto len = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    std::string text(static_cast<size_t>(len) + 1, '\0');
    const auto got = SendMessageW(view, SCI_GETTEXT, static_cast<WPARAM>(len + 1),
                                  reinterpret_cast<LPARAM>(text.data()));
    text.resize(static_cast<size_t>(got < 0 ? 0 : got));
    return text;
}

static void reportUnboundCommands() {
    const auto view = host._scintillaMainHandle;
    const auto frame = host._nppHandle;
    std::string report;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);

    // Tool hash commands write lowercase hex into the clipboard. Empty
    // selections leave the clipboard untouched.
    const std::string original = getText();
    const size_t alpha = original.find("keep");
    if (alpha == std::string::npos) {
        SendMessageW(view, SCI_APPENDTEXT, 15,
                     reinterpret_cast<LPARAM>("\n<missing keep>"));
        return;
    }
    SendMessageW(view, SCI_SETSEL, alpha, alpha + 4);
    const std::pair<int, const char *> hashes[] = {
        {IDM_TOOL_MD5_GENERATEINTOCLIPBOARD, "md5"},
        {IDM_TOOL_SHA1_GENERATEINTOCLIPBOARD, "sha1"},
        {IDM_TOOL_SHA256_GENERATEINTOCLIPBOARD, "sha256"},
        {IDM_TOOL_SHA512_GENERATEINTOCLIPBOARD, "sha512"},
    };
    for (const auto &entry : hashes) {
        seedClipboard(L"seed");
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<hash ") + entry.second +
            " result=" + std::to_string(result) +
            " clipboard=" + clipboardText() + ">";
    }
    SendMessageW(view, SCI_SETSEL, alpha, alpha);
    seedClipboard(L"seed");
    const auto emptyResult = SendMessageW(
        frame, NPPM_MENUCOMMAND, 0, IDM_TOOL_MD5_GENERATEINTOCLIPBOARD);
    report += "\n<hash empty result=" + std::to_string(emptyResult) +
        " clipboard=" + clipboardText() + ">";

    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));

    // Window MRU menu commands on a single-tab view keep the active buffer
    // and its bytes unchanged.
    report.clear();
    const auto bufferBefore = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    for (const auto &entry : {std::pair{IDM_WINDOW_MRU_FIRST, "mru_first"},
                              std::pair{IDM_WINDOW_MRU_LIMIT, "mru_limit"}}) {
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<window ") + entry.second +
            " result=" + std::to_string(result) +
            " bufferSame=" +
            std::to_string(SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0) == bufferBefore) +
            " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    }

    // Encoding menu mode switches and NPPM_GETBUFFERENCODING readback. The
    // document bytes stay unchanged for these no-BOM Unicode mode switches.
    const auto mode = [&]() {
        return std::to_string(SendMessageW(frame, NPPM_GETBUFFERENCODING, bufferBefore, 0));
    };
    report += "\n<encoding initial=" + mode() +
        " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    for (const auto &entry : {std::pair{IDM_FORMAT_AS_UTF_8, "as_utf8"},
                              std::pair{IDM_FORMAT_UTF_8, "utf8"},
                              std::pair{IDM_FORMAT_AS_UTF_8, "utf8_nobom"}}) {
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<encoding ") + entry.second +
            " result=" + std::to_string(result) +
            " mode=" + mode() +
            " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    }

    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

static std::string state(const char *label) {
    const auto view = host._scintillaMainHandle;
    return std::string("<options ") + label +
        " anchor=" + std::to_string(SendMessageW(view, SCI_GETANCHOR, 0, 0)) +
        " caret=" + std::to_string(SendMessageW(view, SCI_GETCURRENTPOS, 0, 0)) +
        " start=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) +
        " end=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0)) +
        " tabwidth=" + std::to_string(SendMessageW(view, SCI_GETTABWIDTH, 0, 0)) +
        " usetabs=" + std::to_string(SendMessageW(view, SCI_GETUSETABS, 0, 0)) +
        " indent=" + std::to_string(SendMessageW(view, SCI_GETINDENT, 0, 0)) +
        " tabindents=" + std::to_string(SendMessageW(view, SCI_GETTABINDENTS, 0, 0)) +
        " backspaceunindents=" + std::to_string(SendMessageW(view, SCI_GETBACKSPACEUNINDENTS, 0, 0)) +
        " lineindent=" + std::to_string(SendMessageW(view, SCI_GETLINEINDENTATION, 0, 0)) +
        " indentpos=" + std::to_string(SendMessageW(view, SCI_GETLINEINDENTPOSITION, 0, 0)) +
        " column3=" + std::to_string(SendMessageW(view, SCI_GETCOLUMN, 3, 0)) +
        " column6=" + std::to_string(SendMessageW(view, SCI_GETCOLUMN, 6, 0)) +
        " codepage=" + std::to_string(SendMessageW(view, SCI_GETCODEPAGE, 0, 0)) +
        " caretwidth=" + std::to_string(SendMessageW(view, SCI_GETCARETWIDTH, 0, 0)) +
        " caretperiod=" + std::to_string(SendMessageW(view, SCI_GETCARETPERIOD, 0, 0)) +
        " caretstyle=" + std::to_string(SendMessageW(view, SCI_GETCARETSTYLE, 0, 0)) +
        " caretlv=" + std::to_string(SendMessageW(view, SCI_GETCARETLINEVISIBLE, 0, 0)) +
        " caretlva=" + std::to_string(SendMessageW(view, SCI_GETCARETLINEVISIBLEALWAYS, 0, 0)) +
        " caretlframe=" + std::to_string(SendMessageW(view, SCI_GETCARETLINEFRAME, 0, 0)) +
        " sellayer=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONLAYER, 0, 0)) +
        " caretlinelayer=" + std::to_string(SendMessageW(view, SCI_GETCARETLINELAYER, 0, 0)) +
        " caretsticky=" + std::to_string(SendMessageW(view, SCI_GETCARETSTICKY, 0, 0)) +
        " edgecol=" + std::to_string(SendMessageW(view, SCI_GETEDGECOLUMN, 0, 0)) +
        " edgemode=" + std::to_string(SendMessageW(view, SCI_GETEDGEMODE, 0, 0)) +
        " status=" + std::to_string(SendMessageW(view, SCI_GETSTATUS, 0, 0)) +
        " indcurrent=" + std::to_string(SendMessageW(view, SCI_GETINDICATORCURRENT, 0, 0)) +
        " indvalue=" + std::to_string(SendMessageW(view, SCI_GETINDICATORVALUE, 0, 0)) +
        " selmode=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONMODE, 0, 0)) +
        " multisel=" + std::to_string(SendMessageW(view, SCI_GETMULTIPLESELECTION, 0, 0)) +
        " addtype=" + std::to_string(SendMessageW(view, SCI_GETADDITIONALSELECTIONTYPING, 0, 0)) +
        " rectswitch=" + std::to_string(SendMessageW(view, SCI_GETMOUSESELECTIONRECTANGULARSWITCH, 0, 0)) +
        " vsoptions=" + std::to_string(SendMessageW(view, SCI_GETVIRTUALSPACEOPTIONS, 0, 0)) +
        " multipaste=" + std::to_string(SendMessageW(view, SCI_GETMULTIPASTE, 0, 0)) +
        " poscache=" + std::to_string(SendMessageW(view, SCI_GETPOSITIONCACHE, 0, 0)) +
        " trackwidth=" + std::to_string(SendMessageW(view, SCI_GETSCROLLWIDTHTRACKING, 0, 0)) +
        " endatlast=" + std::to_string(SendMessageW(view, SCI_GETENDATLASTLINE, 0, 0)) +
        " linestate=" + std::to_string(SendMessageW(view, SCI_GETLINESTATE, 0, 0)) +
        " linevisible=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 0, 0)) + ">";
}

static void reportScintillaOptions() {
    const auto view = host._scintillaMainHandle;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    std::string report;
    // Known baseline independent of the preceding unbound-command probe:
    // empty selection at 0 and the default indicator 0 (Notepad++ may leave
    // URL_INDIC as current after updating clickable links).
    SendMessageW(view, SCI_SETSEL, 0, 0);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 0, 0);
    report += "\n" + state("defaults");

    // Anchor/caret and selection-setter matrix.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("0123456789"));
    SendMessageW(view, SCI_SETCURRENTPOS, 3, 0);
    SendMessageW(view, SCI_SETANCHOR, 1, 0);
    report += "\n" + state("anchor1_caret3");
    SendMessageW(view, SCI_SETSELECTIONSTART, 6, 0);
    report += "\n" + state("start6");
    SendMessageW(view, SCI_SETANCHOR, 2, 0);
    report += "\n" + state("anchor2");
    SendMessageW(view, SCI_SETSELECTIONEND, 5, 0);
    report += "\n" + state("end5");
    SendMessageW(view, SCI_SETCURRENTPOS, 3, 0);
    report += "\n" + state("caret3_moved");
    SendMessageW(view, SCI_SETSELECTIONSTART, 1, 0);
    report += "\n" + state("start1");
    SendMessageW(view, SCI_SETSELECTIONEND, 4, 0);
    report += "\n" + state("end4");

    // Indentation, tab settings, code page and the option setters. Text has
    // two leading spaces and a tab on line 0 and one tab on line 1.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("  \tfoo\r\n\tbar\n"));
    report += "\n" + state("text_indent");
    SendMessageW(view, SCI_SETTABWIDTH, 8, 0);
    SendMessageW(view, SCI_SETUSETABS, 0, 0);
    SendMessageW(view, SCI_SETINDENT, 3, 0);
    SendMessageW(view, SCI_SETTABINDENTS, 0, 0);
    SendMessageW(view, SCI_SETBACKSPACEUNINDENTS, 1, 0);
    SendMessageW(view, SCI_SETCODEPAGE, 932, 0);
    SendMessageW(view, SCI_SETCARETWIDTH, 3, 0);
    SendMessageW(view, SCI_SETCARETPERIOD, 250, 0);
    SendMessageW(view, SCI_SETCARETSTYLE, 2, 0);
    SendMessageW(view, SCI_SETCARETLINEVISIBLE, 0, 0);
    SendMessageW(view, SCI_SETCARETLINEVISIBLEALWAYS, 0, 0);
    SendMessageW(view, SCI_SETCARETLINEFRAME, 3, 0);
    SendMessageW(view, SCI_SETSELECTIONLAYER, 2, 0);
    SendMessageW(view, SCI_SETCARETLINELAYER, 1, 0);
    SendMessageW(view, SCI_SETCARETSTICKY, 2, 0);
    SendMessageW(view, SCI_SETEDGECOLUMN, 80, 0);
    SendMessageW(view, SCI_SETEDGEMODE, 2, 0);
    SendMessageW(view, SCI_SETSTATUS, 1, 0);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 7, 0);
    SendMessageW(view, SCI_SETINDICATORVALUE, 42, 0);
    SendMessageW(view, SCI_SETSELECTIONMODE, 1, 0);
    SendMessageW(view, SCI_SETMULTIPLESELECTION, 0, 0);
    SendMessageW(view, SCI_SETADDITIONALSELECTIONTYPING, 0, 0);
    SendMessageW(view, SCI_SETMOUSESELECTIONRECTANGULARSWITCH, 0, 0);
    SendMessageW(view, SCI_SETVIRTUALSPACEOPTIONS, 7, 0);
    SendMessageW(view, SCI_SETMULTIPASTE, 0, 0);
    SendMessageW(view, SCI_SETPOSITIONCACHE, 2048, 0);
    SendMessageW(view, SCI_SETSCROLLWIDTH, 300, 0);
    SendMessageW(view, SCI_SETSCROLLWIDTHTRACKING, 0, 0);
    SendMessageW(view, SCI_SETENDATLASTLINE, 0, 0);
    report += "\n" + state("setters");
    report += "\n<scrollwidth value=" +
        std::to_string(SendMessageW(view, SCI_GETSCROLLWIDTH, 0, 0)) + ">";

    // Invalid input handling: invalid code page, out-of-range widths/styles,
    // invalid sticky/layers, violating scroll-width and position-cache rules.
    SendMessageW(view, SCI_SETCODEPAGE, 1252, 0);
    SendMessageW(view, SCI_SETCARETWIDTH, 25, 0);
    SendMessageW(view, SCI_SETCARETSTYLE, 0x200, 0);
    SendMessageW(view, SCI_SETCARETSTICKY, 9, 0);
    SendMessageW(view, SCI_SETSELECTIONLAYER, 5, 0);
    SendMessageW(view, SCI_SETCARETLINELAYER, 5, 0);
    SendMessageW(view, SCI_SETSELECTIONMODE, 9, 0);
    SendMessageW(view, SCI_SETSCROLLWIDTH, 0, 0);
    SendMessageW(view, SCI_SETPOSITIONCACHE, 0, 0);
    SendMessageW(view, SCI_SETINDICATORVALUE, 0, 0);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 9, 0);
    report += "\n" + state("invalid");
    report += "\n<scrollwidth blocked=" +
        std::to_string(SendMessageW(view, SCI_GETSCROLLWIDTH, 0, 0)) + ">";

    // Restore main editor defaults for the shared harness document.
    SendMessageW(view, SCI_SETCODEPAGE, 65001, 0);
    SendMessageW(view, SCI_SETTABWIDTH, 4, 0);
    SendMessageW(view, SCI_SETUSETABS, 1, 0);
    SendMessageW(view, SCI_SETINDENT, 0, 0);
    SendMessageW(view, SCI_SETTABINDENTS, 1, 0);
    SendMessageW(view, SCI_SETBACKSPACEUNINDENTS, 0, 0);
    SendMessageW(view, SCI_SETCARETWIDTH, 1, 0);
    SendMessageW(view, SCI_SETCARETPERIOD, 600, 0);
    SendMessageW(view, SCI_SETCARETSTYLE, 1, 0);
    SendMessageW(view, SCI_SETCARETLINEVISIBLE, 1, 0);
    SendMessageW(view, SCI_SETCARETLINEVISIBLEALWAYS, 1, 0);
    SendMessageW(view, SCI_SETCARETLINEFRAME, 0, 0);
    SendMessageW(view, SCI_SETSELECTIONLAYER, 0, 0);
    SendMessageW(view, SCI_SETCARETLINELAYER, 0, 0);
    SendMessageW(view, SCI_SETCARETSTICKY, 0, 0);
    SendMessageW(view, SCI_SETEDGECOLUMN, 0, 0);
    SendMessageW(view, SCI_SETEDGEMODE, 0, 0);
    SendMessageW(view, SCI_SETSTATUS, 0, 0);
    SendMessageW(view, SCI_SETSELECTIONMODE, 0, 0);
    SendMessageW(view, SCI_SETMULTIPLESELECTION, 1, 0);
    SendMessageW(view, SCI_SETADDITIONALSELECTIONTYPING, 1, 0);
    SendMessageW(view, SCI_SETMOUSESELECTIONRECTANGULARSWITCH, 1, 0);
    SendMessageW(view, SCI_SETVIRTUALSPACEOPTIONS, 1, 0);
    SendMessageW(view, SCI_SETMULTIPASTE, 1, 0);
    SendMessageW(view, SCI_SETPOSITIONCACHE, 1024, 0);
    SendMessageW(view, SCI_SETSCROLLWIDTHTRACKING, 0, 0);
    SendMessageW(view, SCI_SETSCROLLWIDTH, 1, 0);
    report += "\n<scrollwidth restored=" +
        std::to_string(SendMessageW(view, SCI_GETSCROLLWIDTH, 0, 0)) + ">";
    report += "\n" + state("restored");
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}


static std::string hexBytes(const std::string &bytes) {
    std::string out;
    for (unsigned char byte : bytes) {
        char pair[3];
        wsprintfA(pair, "%02x", byte);
        out += pair;
    }
    return out;
}

static std::string styleRow(const char *label, WPARAM style) {
    const auto view = host._scintillaMainHandle;
    char font[256] = {};
    char rep[64] = {};
    const auto fontLen = SendMessageW(view, SCI_STYLEGETFONT, style, reinterpret_cast<LPARAM>(font));
    const auto repLen = SendMessageW(view, SCI_STYLEGETINVISIBLEREPRESENTATION, style,
        reinterpret_cast<LPARAM>(rep));
    return std::string("<style ") + label +
        " fore=" + std::to_string(SendMessageW(view, SCI_STYLEGETFORE, style, 0)) +
        " back=" + std::to_string(SendMessageW(view, SCI_STYLEGETBACK, style, 0)) +
        " size=" + std::to_string(SendMessageW(view, SCI_STYLEGETSIZE, style, 0)) +
        " sizeF=" + std::to_string(SendMessageW(view, SCI_STYLEGETSIZEFRACTIONAL, style, 0)) +
        " bold=" + std::to_string(SendMessageW(view, SCI_STYLEGETBOLD, style, 0)) +
        " weight=" + std::to_string(SendMessageW(view, SCI_STYLEGETWEIGHT, style, 0)) +
        " italic=" + std::to_string(SendMessageW(view, SCI_STYLEGETITALIC, style, 0)) +
        " underline=" + std::to_string(SendMessageW(view, SCI_STYLEGETUNDERLINE, style, 0)) +
        " eolfilled=" + std::to_string(SendMessageW(view, SCI_STYLEGETEOLFILLED, style, 0)) +
        " case=" + std::to_string(SendMessageW(view, SCI_STYLEGETCASE, style, 0)) +
        " charset=" + std::to_string(SendMessageW(view, SCI_STYLEGETCHARACTERSET, style, 0)) +
        " visible=" + std::to_string(SendMessageW(view, SCI_STYLEGETVISIBLE, style, 0)) +
        " changeable=" + std::to_string(SendMessageW(view, SCI_STYLEGETCHANGEABLE, style, 0)) +
        " hotspot=" + std::to_string(SendMessageW(view, SCI_STYLEGETHOTSPOT, style, 0)) +
        " mono=" + std::to_string(SendMessageW(view, SCI_STYLEGETCHECKMONOSPACED, style, 0)) +
        " stretch=" + std::to_string(SendMessageW(view, SCI_STYLEGETSTRETCH, style, 0)) +
        " fontlen=" + std::to_string(fontLen) + ":" + std::string(font, fontLen > 0 ? fontLen : 0) +
        " replen=" + std::to_string(repLen) + ":" + hexBytes(std::string(rep, repLen > 0 ? repLen : 0)) + ">";
}

static std::string selectionSummary(const char *label) {
    const auto view = host._scintillaMainHandle;
    std::string row = std::string("<sel ") + label +
        " count=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONS, 0, 0)) +
        " main=" + std::to_string(SendMessageW(view, SCI_GETMAINSELECTION, 0, 0)) +
        " empty=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONEMPTY, 0, 0)) +
        " anchor=" + std::to_string(SendMessageW(view, SCI_GETANCHOR, 0, 0)) +
        " caret=" + std::to_string(SendMessageW(view, SCI_GETCURRENTPOS, 0, 0)) +
        " start=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) +
        " end=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0)) +
        " mode=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONMODE, 0, 0)) +
        " moveExt=" + std::to_string(SendMessageW(view, SCI_GETMOVEEXTENDSSELECTION, 0, 0));
    char serialized[1024] = {};
    const auto length = SendMessageW(view, SCI_GETSELECTIONSERIALIZED, 0,
        reinterpret_cast<LPARAM>(serialized));
    row += " serialized=" + std::to_string(length) + ":" + std::string(serialized, length > 0 ? length : 0);
    const auto count = SendMessageW(view, SCI_GETSELECTIONS, 0, 0);
    for (int index = 0; index < count && index < 6; index++) {
        row += " r" + std::to_string(index) +
            "=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONNANCHOR, index, 0)) +
            "-" + std::to_string(SendMessageW(view, SCI_GETSELECTIONNCARET, index, 0)) +
            "/" + std::to_string(SendMessageW(view, SCI_GETSELECTIONNSTART, index, 0)) +
            "-" + std::to_string(SendMessageW(view, SCI_GETSELECTIONNEND, index, 0));
    }
    row += ">";
    return row;
}

static void reportScintillaModel() {
    const auto view = host._scintillaMainHandle;
    const auto frame = host._nppHandle;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    SendMessageW(view, SCI_SETCHANGEHISTORY, 0, 0);
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("alpha\r\nbeta\r\ngamma\r\ndelta\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETSEL, 0, 0);
    std::string report;

    for (const char *label : {"style32", "style33", "style34", "style35", "style37", "style38", "style40"}) {
        int id = label[5] == '3' && label[6] == '2' ? 32 :
            label[5] == '3' && label[6] == '3' ? 33 :
            label[5] == '3' && label[6] == '4' ? 34 :
            label[5] == '3' && label[6] == '5' ? 35 :
            label[5] == '3' && label[6] == '7' ? 37 :
            label[5] == '3' && label[6] == '8' ? 38 : 40;
        report += "\n" + styleRow(label, id);
    }
    SendMessageW(view, SCI_STYLESETFORE, 40, 0x123456);
    SendMessageW(view, SCI_STYLESETBACK, 40, 0xABCDEF);
    SendMessageW(view, SCI_STYLESETBOLD, 40, 1);
    SendMessageW(view, SCI_STYLESETITALIC, 40, 1);
    SendMessageW(view, SCI_STYLESETUNDERLINE, 40, 1);
    SendMessageW(view, SCI_STYLESETEOLFILLED, 40, 1);
    SendMessageW(view, SCI_STYLESETSIZE, 40, 14);
    SendMessageW(view, SCI_STYLESETFONT, 40, reinterpret_cast<LPARAM>("Consolas"));
    SendMessageW(view, SCI_STYLESETCASE, 40, 2);
    SendMessageW(view, SCI_STYLESETCHARACTERSET, 40, 1);
    SendMessageW(view, SCI_STYLESETVISIBLE, 40, 1);
    SendMessageW(view, SCI_STYLESETCHANGEABLE, 40, 1);
    SendMessageW(view, SCI_STYLESETHOTSPOT, 40, 1);
    SendMessageW(view, SCI_STYLESETCHECKMONOSPACED, 40, 1);
    SendMessageW(view, SCI_STYLESETSTRETCH, 40, 7);
    SendMessageW(view, SCI_STYLESETINVISIBLEREPRESENTATION, 40,
        reinterpret_cast<LPARAM>("\xE2\x86\x92xyz"));
    report += "\n" + styleRow("set40", 40);
    SendMessageW(view, SCI_STYLESETWEIGHT, 40, 600);
    SendMessageW(view, SCI_STYLESETINVISIBLEREPRESENTATION, 40,
        reinterpret_cast<LPARAM>("\xFF" "bad"));
    SendMessageW(view, SCI_STYLESETSIZEFRACTIONAL, 40, 1550);
    report += "\n" + styleRow("set40b", 40);
    // EnsureStyle growth beyond 256.
    SendMessageW(view, SCI_STYLESETFORE, 300, 0x010203);
    SendMessageW(view, SCI_STYLESETSIZE, 300, 9);
    SendMessageW(view, SCI_STYLESETFONT, 300, reinterpret_cast<LPARAM>("Lucida Console"));
    report += "\n" + styleRow("style300", 300);
    SendMessageW(view, SCI_STYLERESETDEFAULT, 0, 0);
    report += "\n" + styleRow("default_reset32", 32);
    SendMessageW(view, SCI_STYLECLEARALL, 0, 0);
    report += "\n" + styleRow("clear32", 32) + "\n" + styleRow("clear33", 33) +
        "\n" + styleRow("clear38", 38) + "\n" + styleRow("clear300", 300);

    // Styling bytes.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("abcde"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETCHANGEHISTORY, 0, 0);
    report += "\n<styled endStyled0=" + std::to_string(SendMessageW(view, SCI_GETENDSTYLED, 0, 0));
    SendMessageW(view, SCI_STARTSTYLING, 0, 0);
    SendMessageW(view, SCI_SETSTYLING, 2, 5);
    SendMessageW(view, SCI_SETSTYLINGEX, 2, reinterpret_cast<LPARAM>("\x07\x09"));
    report += " endStyled1=" + std::to_string(SendMessageW(view, SCI_GETENDSTYLED, 0, 0));
    {
        char buffer[128] = {};
        // TextRange layout: cpMin (intptr), cpMax, lpstrText
        struct Range { ptrdiff_t start; ptrdiff_t end; char *out; } r{0, 5, buffer};
        const auto got = SendMessageW(view, SCI_GETSTYLEDTEXTFULL, 0, reinterpret_cast<LPARAM>(&r));
        report += " styled=" + std::to_string(got) + ":" +
            hexBytes(std::string(buffer, 12));
    }
    report += " style=";
    for (int i = 0; i < 5; i++) {
        report += std::to_string(SendMessageW(view, SCI_GETSTYLEAT, i, 0)) + "," +
            std::to_string(SendMessageW(view, SCI_GETSTYLEINDEXAT, i, 0)) + ";";
    }
    SendMessageW(view, SCI_INSERTTEXT, 1, reinterpret_cast<LPARAM>("XY"));
    report += " afterInsert=";
    for (int i = 0; i < 7; i++) {
        report += std::to_string(SendMessageW(view, SCI_GETSTYLEINDEXAT, i, 0)) + ",";
    }
    report += " endStyled2=" + std::to_string(SendMessageW(view, SCI_GETENDSTYLED, 0, 0));
    SendMessageW(view, SCI_DELETERANGE, 2, 3);
    report += " afterDelete=";
    for (int i = 0; i < 4; i++) {
        report += std::to_string(SendMessageW(view, SCI_GETSTYLEINDEXAT, i, 0)) + ",";
    }
    report += " endStyled3=" + std::to_string(SendMessageW(view, SCI_GETENDSTYLED, 0, 0)) + ">";
    SendMessageW(view, SCI_STARTSTYLING, 1, 0);
    SendMessageW(view, SCI_SETSTYLING, 3, 11);
    SendMessageW(view, SCI_CLEARDOCUMENTSTYLE, 0, 0);
    report += "\n<cldoc style=";
    for (int i = 0; i < 4; i++) report += std::to_string(SendMessageW(view, SCI_GETSTYLEINDEXAT, i, 0)) + ",";
    report += " endStyled=" + std::to_string(SendMessageW(view, SCI_GETENDSTYLED, 0, 0)) +
        " bits=" + std::to_string(SendMessageW(view, SCI_GETSTYLEBITSNEEDED, 0, 0)) + ">";

    // Markers.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("l0\r\nl1\r\nl2\r\nl3\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETCHANGEHISTORY, 0, 0);
    SendMessageW(view, SCI_MARKERDELETEALL, -1, 0);
    report += "\n<markers def=";
    for (int id : {0, 1, 18, 19, 20, 21, 23, 25, 29, 31, 40}) {
        report += std::to_string(id) + ":" +
            std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, id, 0)) + "," +
            std::to_string(SendMessageW(view, SCI_MARKERGETLAYER, id, 0)) + ";";
    }
    report += ">";
    SendMessageW(view, SCI_MARKERDEFINE, 2, 4);
    SendMessageW(view, SCI_MARKERSETFORE, 2, 0x112233);
    SendMessageW(view, SCI_MARKERSETBACK, 2, 0x445566);
    SendMessageW(view, SCI_MARKERSETBACKSELECTED, 2, 0x778899);
    SendMessageW(view, SCI_MARKERSETFORETRANSLUCENT, 3, 0x80402010);
    SendMessageW(view, SCI_MARKERSETBACKTRANSLUCENT, 3, 0x55667788);
    SendMessageW(view, SCI_MARKERSETBACKSELECTEDTRANSLUCENT, 3, 0x99AABBCC);
    SendMessageW(view, SCI_MARKERSETALPHA, 2, 70);
    SendMessageW(view, SCI_MARKERSETLAYER, 2, 1);
    SendMessageW(view, SCI_MARKERSETALPHA, 3, 256);
    SendMessageW(view, SCI_MARKERSETSTROKEWIDTH, 2, 250);
    unsigned char rgbaPixels[14 * 14 * 4] = {};
    for (size_t i = 0; i < sizeof(rgbaPixels); i++) rgbaPixels[i] = static_cast<unsigned char>(i);
    SendMessageW(view, SCI_RGBAIMAGESETWIDTH, 14, 0);
    SendMessageW(view, SCI_RGBAIMAGESETHEIGHT, 14, 0);
    SendMessageW(view, SCI_RGBAIMAGESETSCALE, 100, 0);
    SendMessageW(view, SCI_MARKERDEFINERGBAIMAGE, 4, reinterpret_cast<LPARAM>(rgbaPixels));
    SendMessageW(view, SCI_RGBAIMAGESETWIDTH, 18, 0);
    SendMessageW(view, SCI_RGBAIMAGESETHEIGHT, 18, 0);
    SendMessageW(view, SCI_RGBAIMAGESETSCALE, 150, 0);
    static const char xpm[] =
        "/* XPM */\nstatic char *x[] = {\n"
        "\"1 1 1 1\",\n"
        "\"a c #000000\",\n"
        "\"a\"\n"
        "};\nX";
    SendMessageW(view, SCI_MARKERDEFINEPIXMAP, 5, reinterpret_cast<LPARAM>(xpm));
    report += "\n<markerdefs "
        "s2=" + std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, 2, 0)) +
        " l2=" + std::to_string(SendMessageW(view, SCI_MARKERGETLAYER, 2, 0)) +
        " a2=" + std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, 2, 0)) +
        " s3=" + std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, 3, 0)) +
        " l3=" + std::to_string(SendMessageW(view, SCI_MARKERGETLAYER, 3, 0)) +
        " s4=" + std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, 4, 0)) +
        " s5=" + std::to_string(SendMessageW(view, SCI_MARKERSYMBOLDEFINED, 5, 0)) + ">";
    const auto h1 = SendMessageW(view, SCI_MARKERADD, 1, 3);
    const auto h2 = SendMessageW(view, SCI_MARKERADDSET, 2, (1 << 2) | (1 << 5));
    const auto bad = SendMessageW(view, SCI_MARKERADD, 99, 3);
    const auto h3 = SendMessageW(view, SCI_MARKERADD, 1, 7);
    report += "\n<markeradd h1=" + std::to_string(h1) + " set=" + std::to_string(h2) +
        " bad=" + std::to_string(bad) + " h3=" + std::to_string(h3) + ">";
    report += "\n<markerlines get1=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 1, 0)) +
        " get2=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 2, 0)) +
        " next=" + std::to_string(SendMessageW(view, SCI_MARKERNEXT, 0, (1 << 2) | (1 << 7))) +
        " prev=" + std::to_string(SendMessageW(view, SCI_MARKERPREVIOUS, 3, (1 << 7))) +
        " lineH1=" + std::to_string(SendMessageW(view, SCI_MARKERLINEFROMHANDLE, h1, 0)) +
        " lineH3=" + std::to_string(SendMessageW(view, SCI_MARKERLINEFROMHANDLE, h3, 0)) +
        " n0=" + std::to_string(SendMessageW(view, SCI_MARKERNUMBERFROMLINE, 1, 0)) +
        " n1=" + std::to_string(SendMessageW(view, SCI_MARKERNUMBERFROMLINE, 1, 1)) +
        " hFromL1=" + std::to_string(SendMessageW(view, SCI_MARKERHANDLEFROMLINE, 1, 0)) + ">";
    // Delete line 1 (remove CRLF before line 1) merges markers into line 0.
    SendMessageW(view, SCI_MARKERADD, 0, 9);
    SendMessageW(view, SCI_DELETERANGE, 2, 2);
    report += "\n<markermerge get0=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 0, 0)) +
        " h0=" + std::to_string(SendMessageW(view, SCI_MARKERHANDLEFROMLINE, 0, 0)) +
        " h1=" + std::to_string(SendMessageW(view, SCI_MARKERHANDLEFROMLINE, 0, 1)) +
        " n0=" + std::to_string(SendMessageW(view, SCI_MARKERNUMBERFROMLINE, 0, 0)) +
        " n1=" + std::to_string(SendMessageW(view, SCI_MARKERNUMBERFROMLINE, 0, 1)) + ">";
    SendMessageW(view, SCI_MARKERDELETEHANDLE, h2, 0);
    report += "\n<markerdel get0=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 0, 0)) +
        " get1=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 1, 0)) + ">";
    SendMessageW(view, SCI_MARKERDELETE, 0, 7);
    report += " afterDeleteOne=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 0, 0));
    SendMessageW(view, SCI_MARKERDELETEALL, 3, 0);
    report += " afterDeleteType=" + std::to_string(SendMessageW(view, SCI_MARKERGET, 0, 0)) + ">";

    // Indicators and decorations.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("0123456789\r\nabcdefghij\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_CLEARDOCUMENTSTYLE, 0, 0);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 0, 0);
    SendMessageW(view, SCI_SETINDICATORVALUE, 7, 0);
    SendMessageW(view, SCI_INDICATORFILLRANGE, 2, 4);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 5, 0);
    report += "\n<indics currentResets=" + std::to_string(SendMessageW(view, SCI_GETINDICATORVALUE, 0, 0));
    SendMessageW(view, SCI_SETINDICATORVALUE, 0, 0);
    report += " zeroValue=" + std::to_string(SendMessageW(view, SCI_GETINDICATORVALUE, 0, 0));
    SendMessageW(view, SCI_INDICATORFILLRANGE, 5, 4);
    SendMessageW(view, SCI_SETINDICATORCURRENT, 10, 0);
    SendMessageW(view, SCI_INDICATORFILLRANGE, 1, 2);
    report += " all3=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 3, 0)) +
        " all5=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 6, 0)) +
        " all13=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 13, 0)) +
        " v0=" + std::to_string(SendMessageW(view, SCI_INDICATORVALUEAT, 0, 3)) +
        " v5=" + std::to_string(SendMessageW(view, SCI_INDICATORVALUEAT, 5, 6)) +
        " v10=" + std::to_string(SendMessageW(view, SCI_INDICATORVALUEAT, 10, 2)) +
        " s0=" + std::to_string(SendMessageW(view, SCI_INDICATORSTART, 0, 4)) +
        " e0=" + std::to_string(SendMessageW(view, SCI_INDICATOREND, 0, 4)) +
        " s5=" + std::to_string(SendMessageW(view, SCI_INDICATORSTART, 5, 7)) +
        " e5=" + std::to_string(SendMessageW(view, SCI_INDICATOREND, 5, 7)) +
        " none=" + std::to_string(SendMessageW(view, SCI_INDICATORSTART, 30, 4)) + ">";
    SendMessageW(view, SCI_INSERTTEXT, 3, reinterpret_cast<LPARAM>("ZZ"));
    report += "\n<indicinsert all4=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 4, 0)) +
        " all6=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 6, 0)) +
        " e0=" + std::to_string(SendMessageW(view, SCI_INDICATOREND, 0, 2)) +
        " s0=" + std::to_string(SendMessageW(view, SCI_INDICATORSTART, 0, 9)) +
        " allEnd=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 26, 0)) + ">";
    SendMessageW(view, SCI_DELETERANGE, 1, 4);
    report += "\n<indicdelete all=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 2, 0)) +
        " v5=" + std::to_string(SendMessageW(view, SCI_INDICATORVALUEAT, 5, 3)) +
        " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    SendMessageW(view, SCI_CLEARDOCUMENTSTYLE, 0, 0);
    report += "\n<indicclear all0=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 2, 0)) +
        " all10=" + std::to_string(SendMessageW(view, SCI_INDICATORALLONFOR, 2, 0)) + ">";
    // line state and folds.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("a\r\nb\r\nc\r\nd\r\ne\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_CLEARDOCUMENTSTYLE, 0, 0);
    report += "\n<linestate old1=" + std::to_string(SendMessageW(view, SCI_SETLINESTATE, 1, 42)) +
        " get1=" + std::to_string(SendMessageW(view, SCI_GETLINESTATE, 1, 0)) +
        " old1b=" + std::to_string(SendMessageW(view, SCI_SETLINESTATE, 1, 43)) +
        " max=" + std::to_string(SendMessageW(view, SCI_GETMAXLINESTATE, 0, 0)) +
        " bad=" + std::to_string(SendMessageW(view, SCI_SETLINESTATE, 99, 9)) +
        " neg=" + std::to_string(SendMessageW(view, SCI_GETLINESTATE, -1, 0)) + ">";
    report += "\n<fold set=";
    const int level0 = SendMessageW(view, SCI_SETFOLDLEVEL, 0, 0x2001);
    const int level1 = SendMessageW(view, SCI_SETFOLDLEVEL, 1, 2);
    const int level2 = SendMessageW(view, SCI_SETFOLDLEVEL, 2, 0x2002);
    const int level3 = SendMessageW(view, SCI_SETFOLDLEVEL, 3, 3);
    report += std::to_string(level0) + "," + std::to_string(level1) + "," +
        std::to_string(level2) + "," + std::to_string(level3) +
        " levels=" + std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, 0, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, 1, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, 2, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, 3, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, 4, 0)) +
        " last0=" + std::to_string(SendMessageW(view, SCI_GETLASTCHILD, 0, -1)) +
        " last0L=" + std::to_string(SendMessageW(view, SCI_GETLASTCHILD, 0, 2)) +
        " last2=" + std::to_string(SendMessageW(view, SCI_GETLASTCHILD, 2, -1)) +
        " parent2=" + std::to_string(SendMessageW(view, SCI_GETFOLDPARENT, 2, 0)) +
        " parent1=" + std::to_string(SendMessageW(view, SCI_GETFOLDPARENT, 1, 0)) + ">";
    SendMessageW(view, SCI_FOLDLINE, 0, 0);
    report += "\n<foldcontract vis=" +
        std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 1, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 2, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 3, 0)) +
        " allvis=" + std::to_string(SendMessageW(view, SCI_GETALLLINESVISIBLE, 0, 0)) +
        " exp=" + std::to_string(SendMessageW(view, SCI_GETFOLDEXPANDED, 0, 0)) +
        " contractedNext=" + std::to_string(SendMessageW(view, SCI_CONTRACTEDFOLDNEXT, 0, 0)) + ">";
    SendMessageW(view, SCI_FOLDLINE, 1, 1);
    report += " expand=" + std::to_string(SendMessageW(view, SCI_GETFOLDEXPANDED, 0, 0)) +
        " vis=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 1, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 3, 0)) + ">";
    SendMessageW(view, SCI_HIDELINES, 1, 2);
    report += " hidden=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 1, 0)) +
        "," + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 3, 0));
    SendMessageW(view, SCI_SHOWLINES, 1, 2);
    report += " shown=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 1, 0));
    SendMessageW(view, SCI_FOLDALL, 1, 0);
    report += " expandAll=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 3, 0));
    SendMessageW(view, SCI_FOLDALL, 4, 0);
    report += " contractAll=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 3, 0)) +
        " expanded0=" + std::to_string(SendMessageW(view, SCI_GETFOLDEXPANDED, 0, 0)) + ">";
    SendMessageW(view, SCI_FOLDLINE, 0, 2);
    report += " toggle=" + std::to_string(SendMessageW(view, SCI_GETLINEVISIBLE, 1, 0)) + ">";
    // Insert line inside fold and delete line updates levels.
    SendMessageW(view, SCI_FOLDALL, 1, 0);
    SendMessageW(view, SCI_INSERTTEXT, 0, reinterpret_cast<LPARAM>("X\r\n"));
    report += "\n<foldedit count=" + std::to_string(SendMessageW(view, SCI_GETLINECOUNT, 0, 0)) +
        " lv=";
    for (int i = 0; i < 5; i++) report += std::to_string(SendMessageW(view, SCI_GETFOLDLEVEL, i, 0)) + ",";
    report += ">";
    // Multi-selection.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("Alpha alpha ALPHA\r\nbeta Alpha\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETCHANGEHISTORY, 0, 0);
    SendMessageW(view, SCI_SETMOVEEXTENDSSELECTION, 1, 0);
    SendMessageW(view, SCI_SETSELECTION, 5, 0);
    SendMessageW(view, SCI_ADDSELECTION, 17, 6);
    report += "\n" + selectionSummary("two");
    SendMessageW(view, SCI_SETSELECTION, 8, 0);
    SendMessageW(view, SCI_ADDSELECTION, 11, 6);
    report += "\n" + selectionSummary("trim");
    SendMessageW(view, SCI_SETMAINSELECTION, 0, 0);
    report += "\n" + selectionSummary("main0");
    SendMessageW(view, SCI_DROPSELECTIONN, 0, 0);
    report += "\n" + selectionSummary("drop0");
    SendMessageW(view, SCI_SETSELECTIONSERIALIZED, 0, reinterpret_cast<LPARAM>("1-4,6-10,20-25#1"));
    report += "\n" + selectionSummary("serialized");
    SendMessageW(view, SCI_SETSELECTIONMODE, 2, 0);
    report += "\n" + selectionSummary("linesmode");
    SendMessageW(view, SCI_SETSELECTIONMODE, 0, 0);
    SendMessageW(view, SCI_CLEARSELECTIONS, 0, 0);
    report += "\n" + selectionSummary("cleared");
    SendMessageW(view, SCI_SETSELECTION, 4, 1);
    SendMessageW(view, SCI_SETSEL, 1, 4);
    report += "\n" + selectionSummary("setsel");
    SendMessageW(view, SCI_SETSELECTIONNANCHOR, 0, 9);
    SendMessageW(view, SCI_SETSELECTIONNCARET, 0, 3);
    SendMessageW(view, SCI_SETSELECTIONNANCHORVIRTUALSPACE, 0, 2);
    SendMessageW(view, SCI_SETSELECTIONNCARETVIRTUALSPACE, 0, 4);
    report += "\n" + selectionSummary("rectspace");
    SendMessageW(view, SCI_SETVIRTUALSPACEOPTIONS, 1, 0);
    SendMessageW(view, SCI_SETSELECTIONNCARETVIRTUALSPACE, 0, 0);
    SendMessageW(view, SCI_SETSELECTIONNANCHORVIRTUALSPACE, 0, 0);
    SendMessageW(view, SCI_SWAPMAINANCHORCARET, 0, 0);
    report += "\n" + selectionSummary("swap");

    // Target, search and replace.
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("Alpha alpha ALPHA\r\nbeta Alpha tail\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETCHANGEHISTORY, 0, 0);
    SendMessageW(view, SCI_SETSELECTION, 7, 3);
    SendMessageW(view, SCI_TARGETFROMSELECTION, 0, 0);
    report += "\n<target sel=" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0));
    SendMessageW(view, SCI_TARGETWHOLEDOCUMENT, 0, 0);
    SendMessageW(view, SCI_SETSEARCHFLAGS, 0, 0);
    report += " whole=" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0)) +
        " find=" + std::to_string(SendMessageW(view, SCI_SEARCHINTARGET, 5, reinterpret_cast<LPARAM>("alpha"))) +
        " range=" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0));
    {
        char target[128] = {};
        const auto got = SendMessageW(view, SCI_GETTARGETTEXT, 0, reinterpret_cast<LPARAM>(target));
        report += " text=" + std::to_string(got) + ":" + std::string(target, got);
    }
    SendMessageW(view, SCI_SETTARGETRANGE, 0, 30);
    SendMessageW(view, SCI_SETSEARCHFLAGS, 4, 0);
    report += "\n<search case=" +
        std::to_string(SendMessageW(view, SCI_SEARCHINTARGET, 5, reinterpret_cast<LPARAM>("Alpha"))) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0));
    SendMessageW(view, SCI_SETSEARCHFLAGS, 4 | 2, 0);
    SendMessageW(view, SCI_SETTARGETRANGE, 0, 30);
    report += " wholeWord=" +
        std::to_string(SendMessageW(view, SCI_SEARCHINTARGET, 5, reinterpret_cast<LPARAM>("alpha"))) +
        " backward=";
    SendMessageW(view, SCI_SETSEARCHFLAGS, 0, 0);
    SendMessageW(view, SCI_SETTARGETRANGE, 30, 0);
    report += std::to_string(SendMessageW(view, SCI_SEARCHINTARGET, 5, reinterpret_cast<LPARAM>("alpha"))) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) + ">";
    report += "\n<searchanchor ";
    SendMessageW(view, SCI_SETSEL, 0, 5);
    SendMessageW(view, SCI_SEARCHANCHOR, 0, 0);
    const auto next1 = SendMessageW(view, SCI_SEARCHNEXT, 0, reinterpret_cast<LPARAM>("Alpha"));
    report += "next=" + std::to_string(next1) + "," +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) + "-" +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0));
    const auto next2 = SendMessageW(view, SCI_SEARCHNEXT, 0, reinterpret_cast<LPARAM>("alpha"));
    report += " next2=" + std::to_string(next2) + "," +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) + "-" +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0));
    SendMessageW(view, SCI_SETSEL, 20, 20);
    SendMessageW(view, SCI_SEARCHANCHOR, 0, 0);
    const auto prev = SendMessageW(view, SCI_SEARCHPREV, 0, reinterpret_cast<LPARAM>("alpha"));
    report += " prev=" + std::to_string(prev) + "," +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) + "-" +
        std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0)) + ">";
    SendMessageW(view, SCI_SETTARGETRANGE, 0, 30);
    SendMessageW(view, SCI_SETSEARCHFLAGS, 0, 0);
    SendMessageW(view, SCI_SEARCHINTARGET, 5, reinterpret_cast<LPARAM>("alpha"));
    const auto repl = SendMessageW(view, SCI_REPLACETARGET, 5, reinterpret_cast<LPARAM>("OMEGA"));
    report += "\n<replace result=" + std::to_string(repl) + " target=" +
        std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) + "-" +
        std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0)) +
        " text=" + hexBytes(getText()) + ">";
    SendMessageW(view, SCI_SETTARGETRANGE, 4, 9);
    SendMessageW(view, SCI_SETTARGETRANGE, 4, 14);
    const auto minimal = SendMessageW(view, SCI_REPLACETARGETMINIMAL, 2, reinterpret_cast<LPARAM>("XY"));
    report += "\n<replaceminimal result=" + std::to_string(minimal) + " target=" +
        std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) + "-" +
        std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0)) +
        " text=" + hexBytes(getText()) + ">";
    SendMessageW(view, SCI_SETTARGETRANGE, -1, 0);
    report += "\n<targetdefault=" + std::to_string(SendMessageW(view, SCI_GETTARGETSTART, 0, 0)) +
        "-" + std::to_string(SendMessageW(view, SCI_GETTARGETEND, 0, 0)) + ">";
    SendMessageW(view, SCI_SETCHANGEHISTORY, 3, 0);
    SendMessageW(view, SCI_SETMOVEEXTENDSSELECTION, 0, 0);
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(), reinterpret_cast<LPARAM>(report.data()));
}

static bool writeBytes(const std::wstring &path, const std::string &bytes) {
    HANDLE file = CreateFileW(path.c_str(), GENERIC_WRITE,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, CREATE_ALWAYS,
        FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE) return false;
    DWORD written = 0;
    const bool ok = bytes.empty() ||
        (WriteFile(file, bytes.data(), static_cast<DWORD>(bytes.size()), &written, nullptr) &&
         written == bytes.size());
    CloseHandle(file);
    return ok;
}

static std::string readBytes(const std::wstring &path) {
    HANDLE file = CreateFileW(path.c_str(), GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE) return {};
    std::string out;
    char buffer[4096];
    DWORD got = 0;
    while (ReadFile(file, buffer, sizeof(buffer), &got, nullptr) && got > 0) {
        out.append(buffer, got);
    }
    CloseHandle(file);
    return out;
}

static std::string docState(const char *label) {
    const auto view = host._scintillaMainHandle;
    const auto frame = host._nppHandle;
    const auto buffer = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto len = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    std::string text(static_cast<size_t>(len > 0 ? len : 0), '\0');
    if (len > 0) {
        SendMessageW(view, SCI_GETTEXT, static_cast<WPARAM>(len + 1),
            reinterpret_cast<LPARAM>(text.data()));
    }
    wchar_t path[2048] = {};
    SendMessageW(frame, NPPM_GETFULLCURRENTPATH, ARRAYSIZE(path), reinterpret_cast<LPARAM>(path));
    return std::string("<doc ") + label +
        " mode=" + std::to_string(SendMessageW(frame, NPPM_GETBUFFERENCODING, buffer, 0)) +
        " format=" + std::to_string(SendMessageW(frame, NPPM_GETBUFFERFORMAT, buffer, 0)) +
        " eol=" + std::to_string(SendMessageW(view, SCI_GETEOLMODE, 0, 0)) +
        " len=" + std::to_string(len) +
        " modify=" + std::to_string(SendMessageW(view, SCI_GETMODIFY, 0, 0)) +
        " canundo=" + std::to_string(SendMessageW(view, SCI_CANUNDO, 0, 0)) +
        " hex=" + hexBytes(text) + ">";
}

static std::wstring directoryOfPath(const std::wstring &path) {
    const size_t slash = path.find_last_of(L"\\/");
    return slash == std::wstring::npos ? std::wstring() : path.substr(0, slash);
}

static bool writeTimedBytes(const std::wstring &path, const std::string &bytes, ULONGLONG fileTime) {
    if (!writeBytes(path, bytes)) return false;
    HANDLE file = CreateFileW(path.c_str(), FILE_WRITE_ATTRIBUTES,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE) return false;
    FILETIME ft{};
    ft.dwLowDateTime = static_cast<DWORD>(fileTime & 0xFFFFFFFFULL);
    ft.dwHighDateTime = static_cast<DWORD>(fileTime >> 32);
    const bool ok = SetFileTime(file, nullptr, nullptr, &ft) != 0;
    CloseHandle(file);
    return ok;
}

static std::string baseNameFromFullPath(const std::wstring &path) {
    const size_t slash = path.find_last_of(L"\\/");
    return utf8(slash == std::wstring::npos ? path : path.substr(slash + 1));
}

static std::string tabLabel(const std::wstring &path, const std::wstring &originalPath) {
    if (lstrcmpiW(path.c_str(), originalPath.c_str()) == 0) return "main";
    return baseNameFromFullPath(path);
}

static std::string tabOrderPrimary(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    const auto count = SendMessageW(frame, NPPM_GETNBOPENFILES, 0, 1);
    std::string out;
    for (int i = 0; i < count; ++i) {
        const auto id = SendMessageW(frame, NPPM_GETBUFFERIDFROMPOS, i, 0);
        wchar_t path[2048] = {};
        SendMessageW(frame, NPPM_GETFULLPATHFROMBUFFERID, id, reinterpret_cast<LPARAM>(path));
        if (i > 0) out += ",";
        out += tabLabel(path, originalPath);
    }
    return out;
}

static std::string activeTabName(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    const auto id = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    wchar_t path[2048] = {};
    SendMessageW(frame, NPPM_GETFULLPATHFROMBUFFERID, id, reinterpret_cast<LPARAM>(path));
    return tabLabel(path, originalPath);
}

static std::string tabIndex() {
    const auto frame = host._nppHandle;
    return std::to_string(SendMessageW(frame, NPPM_GETCURRENTDOCINDEX, 0, 0));
}

static std::string primaryCount() {
    return std::to_string(SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 1));
}

static std::string openFileNamesReport(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    std::string out;
    wchar_t storage[8][2048];
    wchar_t *names[8];
    auto row = [&](const char *label, int message, int bufferCount, bool nullNames) {
        for (auto &buffer : storage) buffer[0] = L'\0';
        for (int i = 0; i < 8; ++i) names[i] = storage[i];
        const auto result = SendMessageW(frame, message,
            nullNames ? 0 : reinterpret_cast<WPARAM>(names),
            static_cast<LPARAM>(bufferCount));
        out += std::string("\n<openfiles ") + label +
            " result=" + std::to_string(result) + " names=";
        for (int i = 0; i < result && i < 8; ++i) {
            if (i > 0) out += ",";
            out += tabLabel(storage[i], originalPath);
        }
        out += ">";
    };
    row("all5", NPPM_GETOPENFILENAMES_DEPRECATED, 5, false);
    row("all0", NPPM_GETOPENFILENAMES_DEPRECATED, 0, false);
    row("all3", NPPM_GETOPENFILENAMES_DEPRECATED, 3, false);
    row("primary8", NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED, 8, false);
    row("null", NPPM_GETOPENFILENAMES_DEPRECATED, 8, true);
    wchar_t nameBuffer[] = L"missing.lexer";
    int autoIndent = 0;
    const auto getMode = SendMessageW(frame, NPPM_GETEXTERNALLEXERAUTOINDENTMODE,
        reinterpret_cast<WPARAM>(nameBuffer), reinterpret_cast<LPARAM>(&autoIndent));
    const auto setMode = SendMessageW(frame, NPPM_SETEXTERNALLEXERAUTOINDENTMODE,
        reinterpret_cast<WPARAM>(nameBuffer), reinterpret_cast<LPARAM>(&autoIndent));
    const auto allocateSupported = SendMessageW(frame,
        NPPM_ALLOCATESUPPORTED_DEPRECATED, 0, 0);
    out += "\n<lexer getMode=" + std::to_string(getMode) +
        " setMode=" + std::to_string(setMode) +
        " allocateSupported=" + std::to_string(allocateSupported) + ">";
    return out;
}

static std::string bufferInfoReport() {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    std::string out;
    const auto count = SendMessageW(frame, NPPM_GETNBOPENFILES, 0, 1);
    for (int i = 0; i < count; ++i) {
        const auto id = SendMessageW(frame, NPPM_GETBUFFERIDFROMPOS, i, 0);
        const auto posMain = SendMessageW(frame, NPPM_GETPOSFROMBUFFERID, id, 0);
        const auto posSub = SendMessageW(frame, NPPM_GETPOSFROMBUFFERID, id, 1);
        out += "\n<bufferinfo index=" + std::to_string(i) +
            " posMain=" + std::to_string(posMain) +
            " posSub=" + std::to_string(posSub) + ">";
    }
    const auto badPos = SendMessageW(frame, NPPM_GETBUFFERIDFROMPOS, count, 0);
    const auto badView = SendMessageW(frame, NPPM_GETBUFFERIDFROMPOS, 0, 2);
    const auto unknownPosMain = SendMessageW(frame, NPPM_GETPOSFROMBUFFERID, 0, 0);
    const auto unknownPosSub = SendMessageW(frame, NPPM_GETPOSFROMBUFFERID, 0, 1);
    const auto unknownLang = SendMessageW(frame, NPPM_GETBUFFERLANGTYPE, 0, 0);
    wchar_t sentinel[16] = L"sentinel";
    const auto unknownPath = SendMessageW(frame, NPPM_GETFULLPATHFROMBUFFERID, 0,
        reinterpret_cast<LPARAM>(sentinel));
    out += "\n<bufferinfo invalid badPos=" + std::to_string(badPos) +
        " badView=" + std::to_string(badView) +
        " unknownPosMain=" + std::to_string(unknownPosMain) +
        " unknownPosSub=" + std::to_string(unknownPosSub) +
        " unknownLang=" + std::to_string(unknownLang) +
        " unknownPath=" + std::to_string(unknownPath) +
        " sentinel=" + utf8(sentinel) + ">";
    const auto initialMask = SendMessageW(view, SCI_GETMODEVENTMASK, 0, 0);
    const auto addFirst = SendMessageW(frame, NPPM_ADDSCNMODIFIEDFLAGS, 0, 0x800);
    const auto afterFirst = SendMessageW(view, SCI_GETMODEVENTMASK, 0, 0);
    const auto addAgain = SendMessageW(frame, NPPM_ADDSCNMODIFIEDFLAGS, 0, 0x800);
    const auto afterAgain = SendMessageW(view, SCI_GETMODEVENTMASK, 0, 0);
    out += "\n<scnmodified initial=" + std::to_string(initialMask) +
        " addFirst=" + std::to_string(addFirst) +
        " afterFirst=" + std::to_string(afterFirst) +
        " addAgain=" + std::to_string(addAgain) +
        " afterAgain=" + std::to_string(afterAgain) + ">";
    return out;
}

static std::string miscHostReport() {
    const auto frame = host._nppHandle;
    std::string out;
    const auto destroyScintilla = SendMessageW(frame,
        NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED, 0, 0);
    toolbarIcons icons{};
    const auto addIcon = SendMessageW(frame, NPPM_ADDTOOLBARICON_DEPRECATED,
        0, reinterpret_cast<LPARAM>(&icons));
    toolbarIconsWithDarkMode iconsDark{};
    const auto addIconDark = SendMessageW(frame, NPPM_ADDTOOLBARICON_FORDARKMODE,
        0, reinterpret_cast<LPARAM>(&iconsDark));
    const auto makeDirty = SendMessageW(frame, NPPM_MAKECURRENTBUFFERDIRTY, 0, 0);
    const auto saveAsNull = SendMessageW(frame, NPPM_SAVECURRENTFILEAS, 0, 0);
    wchar_t missingPath[] = L"rnp-missing-save.txt";
    const auto saveMissing = SendMessageW(frame, NPPM_SAVEFILE, 0,
        reinterpret_cast<LPARAM>(missingPath));
    wchar_t lexerName[] = L"missing.lexer";
    const auto lexer = SendMessageW(frame, NPPM_CREATELEXER, 0,
        reinterpret_cast<LPARAM>(lexerName));
    const auto currentId = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    wchar_t newName[] = L"renamed-untitled.txt";
    const auto setUntitled = SendMessageW(frame, NPPM_SETUNTITLEDNAME,
        static_cast<WPARAM>(currentId), reinterpret_cast<LPARAM>(newName));
    const auto themeFunc = SendMessageW(frame,
        NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED, 0, 0);
    const auto darkNull = SendMessageW(frame,
        NPPM_DARKMODESUBCLASSANDTHEME, 0x0B, 0);
    HWND captionWindow = CreateWindowExW(0, L"STATIC", L"rnp-dark-caption",
        WS_POPUP | WS_CAPTION | WS_VISIBLE, 0, 0, 80, 40, nullptr, nullptr, nullptr, nullptr);
    HWND plainWindow = CreateWindowExW(0, L"STATIC", L"rnp-dark-plain",
        WS_POPUP | WS_VISIBLE, 0, 0, 80, 40, nullptr, nullptr, nullptr, nullptr);
    const auto darkCaptioned = [&](ULONG flags) -> std::string {
        return std::to_string(SendMessageW(frame, NPPM_DARKMODESUBCLASSANDTHEME,
            flags, reinterpret_cast<LPARAM>(captionWindow)));
    };
    const auto cap1 = darkCaptioned(0x1);
    const auto cap2 = darkCaptioned(0x2);
    const auto cap4 = darkCaptioned(0x4);
    const auto cap8 = darkCaptioned(0x8);
    const auto cap16 = darkCaptioned(0x10);
    const auto capAll = darkCaptioned(0x1F);
    const auto noCap8 = SendMessageW(frame, NPPM_DARKMODESUBCLASSANDTHEME,
        0x8, reinterpret_cast<LPARAM>(plainWindow));
    if (captionWindow) DestroyWindow(captionWindow);
    if (plainWindow) DestroyWindow(plainWindow);
    HWND scratch = reinterpret_cast<HWND>(SendMessageW(frame, NPPM_CREATESCINTILLAHANDLE, 0, 0));
    const auto scratchBefore = scratch ? SendMessageW(scratch, SCI_GETLENGTH, 0, 0) : -1;
    const char scratchText[] = "scratch";
    if (scratch) SendMessageW(scratch, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>(scratchText));
    const auto scratchLen = scratch ? SendMessageW(scratch, SCI_GETLENGTH, 0, 0) : -1;
    char scratchBuf[32] = {};
    if (scratch) SendMessageW(scratch, SCI_GETTEXT, sizeof(scratchBuf),
        reinterpret_cast<LPARAM>(scratchBuf));
    out += "\n<mischi host destroyScintilla=" + std::to_string(destroyScintilla) +
        " addIcon=" + std::to_string(addIcon) +
        " addIconDark=" + std::to_string(addIconDark) +
        " makeDirty=" + std::to_string(makeDirty) +
        " saveAsNull=" + std::to_string(saveAsNull) +
        " saveMissing=" + std::to_string(saveMissing) +
        " lexerNull=" + std::to_string(lexer == 0 ? 1 : 0) +
        " setUntitled=" + std::to_string(setUntitled) +
        " themeFunc=" + std::to_string(themeFunc == 0 ? 0 : 1) +
        " darkNull=" + std::to_string(darkNull) +
        " darkCap=" + cap1 + "," + cap2 + "," + cap4 + "," + cap8 + "," +
        cap16 + "," + capAll +
        " darkNoCap8=" + std::to_string(noCap8) +
        " scratch=" + std::to_string(scratch ? 1 : 0) +
        " scratchBefore=" + std::to_string(scratchBefore) +
        " scratchLen=" + std::to_string(scratchLen) +
        " scratchText=" + scratchBuf + ">";
    return out;
}

static std::string untitledReport() {
    const auto frame = host._nppHandle;
    std::string out;
    const auto before = primaryCount();
    const auto newResult = SendMessageW(frame, NPPM_MENUCOMMAND, 0, IDM_FILE_NEW);
    const auto id = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto afterNew = primaryCount();
    const auto indexNew = SendMessageW(frame, NPPM_GETCURRENTDOCINDEX, 0, 0);
    wchar_t emptyName[] = L"   ";
    const auto emptyRename = SendMessageW(frame, NPPM_SETUNTITLEDNAME,
        static_cast<WPARAM>(id), reinterpret_cast<LPARAM>(emptyName));
    const auto nullRename = SendMessageW(frame, NPPM_SETUNTITLEDNAME,
        static_cast<WPARAM>(id), 0);
    wchar_t newName[] = L"  renamed-untitled.txt  ";
    const auto rename = SendMessageW(frame, NPPM_SETUNTITLEDNAME,
        static_cast<WPARAM>(id), reinterpret_cast<LPARAM>(newName));
    wchar_t path[2048] = {};
    SendMessageW(frame, NPPM_GETFULLPATHFROMBUFFERID, id,
        reinterpret_cast<LPARAM>(path));
    const auto closeResult = SendMessageW(frame, NPPM_MENUCOMMAND, 0, IDM_FILE_CLOSE);
    const auto afterClose = primaryCount();
    out += "\n<untitled before=" + before +
        " newResult=" + std::to_string(newResult) +
        " afterNew=" + afterNew +
        " indexNew=" + std::to_string(indexNew) +
        " emptyRename=" + std::to_string(emptyRename) +
        " nullRename=" + std::to_string(nullRename) +
        " rename=" + std::to_string(rename) +
        " name=" + utf8(path) +
        " closeResult=" + std::to_string(closeResult) +
        " afterClose=" + afterClose + ">";
    return out;
}

static std::string encodingSciReport() {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    const auto buffer = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto beforeMode = SendMessageW(frame, NPPM_GETBUFFERENCODING, buffer, 0);
    const auto beforeLength = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto encodeResult = SendMessageW(frame, NPPM_ENCODESCI, 0, 0);
    const auto afterEncodeMode = SendMessageW(frame, NPPM_GETBUFFERENCODING, buffer, 0);
    const auto afterEncodeLength = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto decodeResult = SendMessageW(frame, NPPM_DECODESCI, 0, 0);
    const auto afterDecodeMode = SendMessageW(frame, NPPM_GETBUFFERENCODING, buffer, 0);
    const auto afterDecodeLength = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto invalidEncode = SendMessageW(frame, NPPM_ENCODESCI, 5, 0);
    const auto invalidDecode = SendMessageW(frame, NPPM_DECODESCI, 5, 0);
    std::string out = "\n<encodesci beforeMode=" + std::to_string(beforeMode) +
        " encode=" + std::to_string(encodeResult) +
        " afterEncodeMode=" + std::to_string(afterEncodeMode) +
        " encodeLenSame=" + std::to_string(beforeLength == afterEncodeLength ? 1 : 0) +
        " decode=" + std::to_string(decodeResult) +
        " afterDecodeMode=" + std::to_string(afterDecodeMode) +
        " decodeLenSame=" + std::to_string(beforeLength == afterDecodeLength ? 1 : 0) +
        " invalidEncode=" + std::to_string(invalidEncode) +
        " invalidDecode=" + std::to_string(invalidDecode) + ">";
    return out;
}

static std::string savePathReport(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    const std::wstring copyPath = originalPath + L".copy";
    DeleteFileW(copyPath.c_str());
    const auto docLen = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto copyResult = SendMessageW(frame, NPPM_SAVECURRENTFILEAS, 1,
        reinterpret_cast<LPARAM>(copyPath.c_str()));
    const std::string copied = readBytes(copyPath);
    wchar_t currentPath[2048] = {};
    SendMessageW(frame, NPPM_GETFULLCURRENTPATH, ARRAYSIZE(currentPath),
        reinterpret_cast<LPARAM>(currentPath));
    const bool pathSame = lstrcmpiW(currentPath, originalPath.c_str()) == 0;
    DeleteFileW(copyPath.c_str());
    const auto saveResult = SendMessageW(frame, NPPM_SAVEFILE, 0,
        reinterpret_cast<LPARAM>(originalPath.c_str()));
    const auto modifyAfterSave = SendMessageW(view, SCI_GETMODIFY, 0, 0);
    const std::string saved = readBytes(originalPath);
    std::string out = "\n<savepath copyResult=" + std::to_string(copyResult) +
        " copyDelta=" + std::to_string(static_cast<long long>(copied.size()) - docLen) +
        " copyPrefix=" + hexBytes(copied.substr(0, 3)) +
        " pathSame=" + std::to_string(pathSame ? 1 : 0) +
        " saveResult=" + std::to_string(saveResult) +
        " savedDelta=" + std::to_string(static_cast<long long>(saved.size()) - docLen) +
        " savedPrefix=" + hexBytes(saved.substr(0, 3)) +
        " modifyAfterSave=" + std::to_string(modifyAfterSave) + ">";
    return out;
}

static std::string dialogCommandsReport() {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    const auto modifyBefore = SendMessageW(view, SCI_GETMODIFY, 0, 0);
    std::string out;
    auto row = [&](const char *label, int command) {
        const auto lengthBefore = SendMessageW(view, SCI_GETLENGTH, 0, 0);
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, command);
        Sleep(400);
        const auto lengthAfter = SendMessageW(view, SCI_GETLENGTH, 0, 0);
        const auto modifyAfter = SendMessageW(view, SCI_GETMODIFY, 0, 0);
        out += std::string("\n<dialogs ") + label +
            " result=" + std::to_string(result) +
            " lenSame=" + std::to_string(lengthBefore == lengthAfter ? 1 : 0) +
            " modifySame=" + std::to_string(modifyBefore == modifyAfter ? 1 : 0) + ">";
    };
    row("preference", IDM_SETTING_PREFERENCE);
    row("shortcutMapper", IDM_SETTING_SHORTCUT_MAPPER);
    row("shortcutMacro", IDM_SETTING_SHORTCUT_MAPPER_MACRO);
    row("shortcutRun", IDM_SETTING_SHORTCUT_MAPPER_RUN);
    row("execute", IDM_EXECUTE);
    wchar_t searchDir[] = L"rnp-missing-folder";
    wchar_t searchFilter[] = L"*.txt";
    const auto findLengthBefore = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto findModifyBefore = SendMessageW(view, SCI_GETMODIFY, 0, 0);
    const auto findResult = SendMessageW(frame, NPPM_LAUNCHFINDINFILESDLG,
        reinterpret_cast<WPARAM>(searchDir), reinterpret_cast<LPARAM>(searchFilter));
    Sleep(400);
    const auto findNull = SendMessageW(frame, NPPM_LAUNCHFINDINFILESDLG, 0, 0);
    Sleep(400);
    const auto findLengthAfter = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto findModifyAfter = SendMessageW(view, SCI_GETMODIFY, 0, 0);
    out += "\n<findinfiles result=" + std::to_string(findResult) +
        " nullResult=" + std::to_string(findNull) +
        " lenSame=" + std::to_string(findLengthBefore == findLengthAfter ? 1 : 0) +
        " modifySame=" + std::to_string(findModifyBefore == findModifyAfter ? 1 : 0) + ">";
    auto fileDialogRow = [&](const char *label, int command) {
        const auto lenBefore = SendMessageW(view, SCI_GETLENGTH, 0, 0);
        const auto modBefore = SendMessageW(view, SCI_GETMODIFY, 0, 0);
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, command);
        Sleep(800);
        const auto lenAfter = SendMessageW(view, SCI_GETLENGTH, 0, 0);
        const auto modAfter = SendMessageW(view, SCI_GETMODIFY, 0, 0);
        out += std::string("\n<dialogs ") + label +
            " result=" + std::to_string(result) +
            " lenSame=" + std::to_string(lenBefore == lenAfter ? 1 : 0) +
            " modifySame=" + std::to_string(modBefore == modAfter ? 1 : 0) + ">";
    };
    fileDialogRow("importPlugin", IDM_SETTING_IMPORTPLUGIN);
    fileDialogRow("importThemes", IDM_SETTING_IMPORTSTYLETHEMES);
    fileDialogRow("pluginsAdmin", IDM_SETTING_PLUGINADM);
    return out;
}

static void enc16Mark(const std::wstring &path, const char *stage) {
    const std::wstring file = path + L".enc16";
    FILE *fp = _wfopen(file.c_str(), L"ab");
    if (fp) {
        fputs(stage, fp);
        fputc('\n', fp);
        fclose(fp);
    }
}

static std::string encodingSciUtf16Report(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    enc16Mark(originalPath, "new");
    const auto newResult = SendMessageW(frame, NPPM_MENUCOMMAND, 0, IDM_FILE_NEW);
    enc16Mark(originalPath, "settext");
    // UTF-16LE BOM + "h\r\n". Keep the encoded text ASCII-terminated so
    // Notepad++ v8.8.8's UTF-8 -> UTF-16 conversion loop exits before its
    // one-past-the-end iterator read on a trailing multibyte sequence.
    const char rawUtf16[] = "\xFF\xFE\x68\x00\x0D\x00\x0A\x00";
    SendMessageW(view, SCI_CLEARALL, 0, 0);
    SendMessageW(view, SCI_ADDTEXT, sizeof(rawUtf16) - 1, reinterpret_cast<LPARAM>(rawUtf16));
    enc16Mark(originalPath, "encode");
    const auto encodeResult = SendMessageW(frame, NPPM_ENCODESCI, 0, 0);
    enc16Mark(originalPath, "gettext1");
    const std::string encodedText = getText();
    enc16Mark(originalPath, "restore");
    const auto restoreResult = SendMessageW(frame, NPPM_SWITCHTOFILE, 0,
        reinterpret_cast<LPARAM>(originalPath.c_str()));
    enc16Mark(originalPath, "done");
    // NPPM_DECODESCI in UTF-16 modes triggers an upstream Utf8_16_Write
    // one-past-end iterator read/heap corruption in v8.8.8, so only the
    // deterministic ENCODESCI BOM-detection path is compared here.
    std::string out = "\n<encodesci16 newResult=" + std::to_string(newResult) +
        " encode=" + std::to_string(encodeResult) +
        " encoded=" + hexBytes(encodedText) + ":" + std::to_string(encodedText.size()) +
        " restore=" + std::to_string(restoreResult) + ">";
    return out;
}

static std::string encodingSciSequenceReport(const std::wstring &originalPath,
        const char *label, const char *raw, size_t rawLen) {
    const auto frame = host._nppHandle;
    const auto view = host._scintillaMainHandle;
    const auto newResult = SendMessageW(frame, NPPM_MENUCOMMAND, 0, IDM_FILE_NEW);
    SendMessageW(view, SCI_CLEARALL, 0, 0);
    SendMessageW(view, SCI_ADDTEXT, rawLen, reinterpret_cast<LPARAM>(raw));
    const auto encodeResult = SendMessageW(frame, NPPM_ENCODESCI, 0, 0);
    const std::string encodedText = getText();
    const auto restoreResult = SendMessageW(frame, NPPM_SWITCHTOFILE, 0,
        reinterpret_cast<LPARAM>(originalPath.c_str()));
    return std::string("\n<") + label +
        " newResult=" + std::to_string(newResult) +
        " encode=" + std::to_string(encodeResult) +
        " encoded=" + hexBytes(encodedText) + ":" + std::to_string(encodedText.size()) +
        " restore=" + std::to_string(restoreResult) + ">";
}

static std::string tabContextMenuReport(const std::wstring &originalPath) {
    const auto frame = host._nppHandle;
    const auto result = SendMessageW(frame, NPPM_TRIGGERTABBARCONTEXTMENU, 0, 2);
    const auto index = tabIndex();
    const auto active = activeTabName(originalPath);
    const auto restore = SendMessageW(frame, NPPM_SWITCHTOFILE, 0,
        reinterpret_cast<LPARAM>(originalPath.c_str()));
    return "\n<tabmenu result=" + std::to_string(result) +
        " index=" + index +
        " active=" + active +
        " restore=" + std::to_string(restore) + ">";
}

static void reportMultiTab() {
    const auto view = host._scintillaMainHandle;
    const auto frame = host._nppHandle;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    wchar_t currentPathW[2048] = {};
    SendMessageW(frame, NPPM_GETFULLCURRENTPATH, ARRAYSIZE(currentPathW),
                 reinterpret_cast<LPARAM>(currentPathW));
    const std::wstring originalPath(currentPathW);
    const std::wstring dir = directoryOfPath(originalPath);
    const ULONGLONG ft2019 = 132223104000000000ULL;
    const ULONGLONG ft2020 = 132537600000000000ULL;
    const ULONGLONG ft2021 = 132852672000000000ULL;
    const ULONGLONG ft2022 = 133167744000000000ULL;
    const std::pair<const wchar_t *, std::pair<std::string, ULONGLONG>> peers[] = {
        {L"mtab-2.py", {"python!", ft2022}},
        {L"mtab-10.json", {"json-data!", ft2020}},
        {L"mtab-1.txt", {"one", ft2021}},
        {L"mtab-3.c", {"c", ft2019}},
    };
    std::string report;
    report += "\n<mtab start count=" + primaryCount() +
        " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
        " order=" + tabOrderPrimary(originalPath) + ">";
    std::wstring peerPaths[4];
    for (int i = 0; i < 4; ++i) {
        peerPaths[i] = dir + L"\\" + peers[i].first;
        const bool wrote = writeTimedBytes(peerPaths[i], peers[i].second.first,
                                           peers[i].second.second);
        const auto result = SendMessageW(frame, NPPM_DOOPEN, 0,
            reinterpret_cast<LPARAM>(peerPaths[i].c_str()));
        report += std::string("\n<mtab open ") + utf8(peers[i].first) +
            " wrote=" + std::to_string(wrote) +
            " result=" + std::to_string(result) +
            " count=" + primaryCount() +
            " index=" + tabIndex() + " active=" + activeTabName(originalPath) + ">";
    }
    const auto duplicate = SendMessageW(frame, NPPM_DOOPEN, 0,
        reinterpret_cast<LPARAM>(peerPaths[0].c_str()));
    report += "\n<mtab duplicate result=" + std::to_string(duplicate) +
        " count=" + primaryCount() + " index=" + tabIndex() +
        " active=" + activeTabName(originalPath) + " order=" + tabOrderPrimary(originalPath) + ">";

    auto activated = [&](const char *label, int viewIndex, int index) {
        const auto result = SendMessageW(frame, NPPM_ACTIVATEDOC,
            static_cast<WPARAM>(viewIndex), static_cast<LPARAM>(index));
        report += std::string("\n<mtab activate ") + label +
            " result=" + std::to_string(result) +
            " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
            " order=" + tabOrderPrimary(originalPath) + ">";
    };
    activated("zero", 0, 0);
    activated("two", 0, 2);
    activated("invalidIndex", 0, 99);
    activated("invalidView", 5, 1);

    auto menu = [&](const char *label, int command) {
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, command);
        report += std::string("\n<mtab menu ") + label +
            " result=" + std::to_string(result) +
            " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
            " order=" + tabOrderPrimary(originalPath) + ">";
    };
    menu("tab3", IDM_VIEW_TAB1 + 2);
    menu("tab9", IDM_VIEW_TAB9);
    menu("tabNext", IDM_VIEW_TAB_NEXT);
    menu("tabPrev", IDM_VIEW_TAB_PREV);
    menu("gotoStart", IDM_VIEW_GOTO_START);
    menu("gotoEnd", IDM_VIEW_GOTO_END);
    menu("tabEnd", IDM_VIEW_TAB_END);
    menu("tabStart", IDM_VIEW_TAB_START);
    menu("moveForward", IDM_VIEW_TAB_MOVEFORWARD);
    menu("moveBackward", IDM_VIEW_TAB_MOVEBACKWARD);
    menu("mru3", IDM_WINDOW_MRU_FIRST + 3);
    menu("mruLimit", IDM_WINDOW_MRU_LIMIT);
    menu("mruFirst", IDM_WINDOW_MRU_FIRST);

    for (const auto &entry : {std::pair{IDM_WINDOW_COPY_NAME, "copyName"},
                              std::pair{IDM_WINDOW_COPY_PATH, "copyPath"}}) {
        seedClipboard(L"seed");
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<windowcopy ") + entry.second +
            " result=" + std::to_string(result) +
            " clipboard=" + clipboardText() + ">";
    }

    const std::pair<int, const char *> sorts[] = {
        {IDM_WINDOW_SORT_FN_ASC, "fnAsc"}, {IDM_WINDOW_SORT_FN_DSC, "fnDsc"},
        {IDM_WINDOW_SORT_FP_ASC, "fpAsc"}, {IDM_WINDOW_SORT_FP_DSC, "fpDsc"},
        {IDM_WINDOW_SORT_FT_ASC, "ftAsc"}, {IDM_WINDOW_SORT_FT_DSC, "ftDsc"},
        {IDM_WINDOW_SORT_FS_ASC, "fsAsc"}, {IDM_WINDOW_SORT_FS_DSC, "fsDsc"},
        {IDM_WINDOW_SORT_FD_ASC, "fdAsc"}, {IDM_WINDOW_SORT_FD_DSC, "fdDsc"},
    };
    for (const auto &entry : sorts) {
        const auto restore = SendMessageW(frame, NPPM_SWITCHTOFILE, 0,
            reinterpret_cast<LPARAM>(originalPath.c_str()));
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<windowsort ") + entry.second +
            " restore=" + std::to_string(restore) +
            " result=" + std::to_string(result) +
            " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
            " order=" + tabOrderPrimary(originalPath) + ">";
    }
    for (const auto &entry : {std::pair{IDM_SETTING_TRAYICON, "trayIcon"},
                              std::pair{IDM_SETTING_REMEMBER_LAST_SESSION, "rememberSession"}}) {
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        report += std::string("\n<setting ") + entry.second +
            " result=" + std::to_string(result) +
            " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
            " order=" + tabOrderPrimary(originalPath) + ">";
    }
    report += openFileNamesReport(originalPath);
    report += bufferInfoReport();
    report += miscHostReport();
    report += savePathReport(originalPath);
    report += dialogCommandsReport();
    report += untitledReport();
    const auto restored = SendMessageW(frame, NPPM_SWITCHTOFILE, 0,
        reinterpret_cast<LPARAM>(originalPath.c_str()));
    report += "\n<mtab restored result=" + std::to_string(restored) +
        " index=" + tabIndex() + " active=" + activeTabName(originalPath) +
        " order=" + tabOrderPrimary(originalPath) + ">";
    report += encodingSciReport();
    report += encodingSciUtf16Report(originalPath);
    const char rawUtf16Be[] = "\xFE\xFF\x00\x68\x00\x0D\x00\x0A";
    report += encodingSciSequenceReport(originalPath, "encodesci16be", rawUtf16Be,
        sizeof(rawUtf16Be) - 1);
    const char rawUtf8NonAscii[] = "\xC3\xA9";
    report += encodingSciSequenceReport(originalPath, "encodesci8", rawUtf8NonAscii,
        sizeof(rawUtf8NonAscii) - 1);
    report += tabContextMenuReport(originalPath);
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

static void reportEncodingReload() {
    const auto view = host._scintillaMainHandle;
    const auto frame = host._nppHandle;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    wchar_t pathW[2048] = {};
    SendMessageW(frame, NPPM_GETFULLCURRENTPATH, ARRAYSIZE(pathW), reinterpret_cast<LPARAM>(pathW));
    const std::wstring path(pathW);
    const std::wstring progressPath = path + L".progress";
    auto mark = [&](const char *step) {
        FILE *file = _wfopen(progressPath.c_str(), L"ab");
        if (file) {
            fputs(step, file);
            fputc('\n', file);
            fclose(file);
        }
    };
    mark("encoding:start");
    std::string report;
    auto reload = [&](const std::string &bytes) {
        mark("reload:write-before");
        const bool wrote = writeBytes(path, bytes);
        mark(wrote ? "reload:write-ok" : "reload:write-fail");
        mark("reload:send-before");
        const auto result = SendMessageW(frame, NPPM_RELOADFILE, 0,
            reinterpret_cast<LPARAM>(pathW));
        mark("reload:send-after");
        return result;
    };
    auto reportReload = [&](const char *label, const std::string &bytes) {
        mark(label);
        const auto result = reload(bytes);
        mark("docstate-before");
        const auto state = docState(label);
        mark("docstate-after");
        report += "\n<reload " + std::string(label) +
            " result=" + std::to_string(result) + ">\n" + state;
    };
    auto reportSave = [&](const char *label) {
        mark(label);
        const auto result = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += std::string("\n<save ") + label +
            " result=" + std::to_string(result) +
            " file=" + hexBytes(readBytes(path)) + ">\n" + docState(label);
    };

    // Start from a clean ASCII/UTF-8 no-BOM document so later reloads are
    // independent of the probes executed before this command.
    reportReload("reset", "reset\r\n");

    std::string bomUtf8("\xEF\xBB\xBF", 3);
    bomUtf8 += "caf\xC3\xA9\r\nline2";
    reportReload("utf8bom", bomUtf8);
    std::string leBom("\xFF\xFEh\0i\0\r\0\n\0", 10);
    reportReload("utf16le_bom", leBom);
    std::string beBom("\xFE\xFF\0h\0i\0\r\0\n", 10);
    reportReload("utf16be_bom", beBom);
    std::string leNoBom("H\0e\0l\0l\0o\0\r\0\n\0", 14);
    reportReload("utf16le_nobom", leNoBom);
    reportReload("ascii", "ascii\r\n");

    // UTF-8 without BOM reloads as mode 4 with no legacy codepage. The
    // explicit Windows-1252 command then re-reads the same raw bytes through
    // codepage 1252 and saving converts the document back to 1252 bytes.
    reportReload("utf8_nobom_reload", "caf\xC3\xA9\r\ntail\r\n");
    mark("menu:1:45022");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45022); // IDM_FORMAT_WIN_1252
    report += "\n" + docState("win1252_encode") +
        " file=" + hexBytes(readBytes(path));
    SendMessageW(view, SCI_APPENDTEXT, 1, reinterpret_cast<LPARAM>("!"));
    reportSave("saved1252");

    // Reload still carries the legacy encoding (1252). A clean base format
    // command on the document clears it and re-detects UTF-8 from the file.
    reportReload("legacy_carry_reload", "caf\xC3\xA9\r\ntail\r\n");
    mark("menu:2:45005");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45005); // IDM_FORMAT_UTF_8
    report += "\n" + docState("legacy_reset_utf8");

    // CONV2 to UTF-8 with BOM only switches the buffer mode (setDirty),
    // leaves bytes untouched, clears undo and leaves the buffer savable.
    mark("menu:3:45011");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45011); // CONV2_UTF_8
    report += "\n" + docState("conv2_utf8");
    reportSave("savedUtf8");
    {
        const auto result = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += "\n<save savedUtf8Again result=" +
            std::to_string(result) + " file=" + hexBytes(readBytes(path)) + ">";
    }

    // UTF-8 -> ANSI clipboard roundtrip converts document bytes to CP_ACP.
    reportReload("utf8_before_ansi", "caf\xC3\xA9\r\n");
    mark("menu:4:45009");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45009); // CONV2_ANSI
    report += "\n" + docState("conv2_ansi");
    reportSave("savedAnsi");
    {
        const auto result = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += "\n<save savedAnsiAgain result=" +
            std::to_string(result) + " file=" + hexBytes(readBytes(path)) + ">";
    }
    // ANSI -> UTF-8 with BOM clipboard roundtrip converts back to UTF-8.
    mark("menu:5:45011");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45011); // CONV2_UTF_8
    report += "\n" + docState("conv2_utf8_back");

    // UTF-16LE with BOM mode switch then save writes BOM + UTF-16LE.
    mark("menu:6:45007");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45007); // IDM_FORMAT_UTF_16LE
    report += "\n" + docState("utf16le_mode");
    reportSave("savedUtf16le");
    {
        const auto result = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += "\n<save savedUtf16leAgain result=" +
            std::to_string(result) + " file=" + hexBytes(readBytes(path)) + ">";
    }

    // UTF-16LE without BOM detected on reload saves without a BOM.
    reportReload("utf16le_nobom_save", leNoBom);
    SendMessageW(view, SCI_APPENDTEXT, 1, reinterpret_cast<LPARAM>("!"));
    reportSave("savedUtf16leNobom");

    // UTF-8 BOM reload, direct Scintilla EOL conversion, then mode switches.
    std::string bom("\xEF\xBB\xBF", 3);
    bom += "bom\r\n";
    reportReload("utf8bom_before_unix", bom);
    SendMessageW(view, SCI_SETEOLMODE, 2, 0);
    SendMessageW(view, SCI_CONVERTEOLS, 2, 0);
    report += "\n" + docState("unix_eol");
    mark("menu:7:45006");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45006); // UTF_16BE mode switch
    report += "\n" + docState("utf16be_mode");

    // EOL menu commands update format and convert document bytes.
    reportReload("reset_before_conv", "reset\r\n");
    mark("menu:8:45001");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45001); // IDM_FORMAT_TODOS
    report += "\n" + docState("dos_eol");
    mark("menu:9:45002");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45002); // IDM_FORMAT_TOUNIX
    report += "\n" + docState("unix_eol2");
    mark("menu:10:45003");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45003); // IDM_FORMAT_TOMAC
    report += "\n" + docState("mac_eol");

    // Mode switches with no legacy encoding do not prompt; AS_UTF_8 and ANSI
    // dirty rules depend on the previous mode.
    reportReload("plain_reload", "plain\r\n");
    mark("menu:11:45004");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45004); // IDM_FORMAT_ANSI
    report += "\n" + docState("ansi_mode_clean");
    mark("menu:12:45008");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45008); // IDM_FORMAT_AS_UTF_8
    report += "\n" + docState("as_utf8_clean");
    mark("menu:13:45005");
    SendMessageW(frame, NPPM_MENUCOMMAND, 0, 45005); // IDM_FORMAT_UTF_8
    report += "\n" + docState("utf8_mode_dirty");
    reportSave("savedModeSwitch");
    {
        const auto result = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += "\n<save savedModeSwitchAgain result=" +
            std::to_string(result) + " file=" + hexBytes(readBytes(path)) + ">";
    }

    // Exhaustive legacy-encoding menu table: IDs 45020..45068 cover the 49
    // EncodingMapper slots (including the four omitted slots). Reload a UTF-8
    // no-BOM document, select each encoding, then append and save to exercise
    // both decode and encode paths for every codepage.
    for (int index = 0; index < 49; ++index) {
        const int command = 45020 + index;
        const std::string label = "enc" + std::to_string(command);
        reportReload((label + "_reload").c_str(), "caf\xC3\xA9\r\n");
        mark((std::string("menu:enc:") + std::to_string(command)).c_str());
        SendMessageW(frame, NPPM_MENUCOMMAND, 0, command);
        report += "\n" + docState((label + "_state").c_str());
        SendMessageW(view, SCI_APPENDTEXT, 1, reinterpret_cast<LPARAM>("!"));
        const auto saveResult = SendMessageW(frame, NPPM_SAVECURRENTFILE, 0, 0);
        report += "\n<save " + label + " result=" +
            std::to_string(saveResult) + " file=" + hexBytes(readBytes(path)) + ">";
    }
    mark("encoding:done");
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(), reinterpret_cast<LPARAM>(report.data()));
}
void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Commands"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Report parity unbound commands", reportUnboundCommands},
        {L"Report parity scintilla options", reportScintillaOptions},
        {L"Report parity scintilla model", reportScintillaModel},
        {L"Report parity encoding reload", reportEncodingReload},
        {L"Report parity multi-tab", reportMultiTab},
    };
    *count = sizeof(commands) / sizeof(commands[0]);
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
