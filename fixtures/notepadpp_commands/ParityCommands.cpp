#include <windows.h>
#include <cstdio>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"
#include "Scintilla.h"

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

static NppData host;

static void trace(const char *step) {
    wchar_t dir[MAX_PATH] = {};
    if (!GetEnvironmentVariableW(L"TEMP", dir, MAX_PATH)) return;
    std::wstring path = std::wstring(dir) + L"\\rnp-commands-trace.txt";
    FILE *file = _wfopen(path.c_str(), L"a");
    if (!file) return;
    fputs(step, file);
    fputc('\n', file);
    fclose(file);
}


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
    trace("begin");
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
        trace(entry.second);
        seedClipboard(L"seed");
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        trace("hash_done");
        report += std::string("\n<hash ") + entry.second +
            " result=" + std::to_string(result) +
            " clipboard=" + clipboardText() + ">";
    }
    SendMessageW(view, SCI_SETSEL, alpha, alpha);
    trace("empty_hash");
    seedClipboard(L"seed");
    const auto emptyResult = SendMessageW(
        frame, NPPM_MENUCOMMAND, 0, IDM_TOOL_MD5_GENERATEINTOCLIPBOARD);
    report += "\n<hash empty result=" + std::to_string(emptyResult) +
        " clipboard=" + clipboardText() + ">";

    trace("before_append1");
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
    trace("after_append1");

    // Window MRU menu commands on a single-tab view keep the active buffer
    // and its bytes unchanged.
    report.clear();
    trace("buffer_before");
    const auto bufferBefore = SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0);
    trace("buffer_after");
    for (const auto &entry : {std::pair{IDM_WINDOW_MRU_FIRST, "mru_first"},
                              std::pair{IDM_WINDOW_MRU_LIMIT, "mru_limit"}}) {
        trace(entry.second);
        const auto result = SendMessageW(frame, NPPM_MENUCOMMAND, 0, entry.first);
        trace("window_done");
        report += std::string("\n<window ") + entry.second +
            " result=" + std::to_string(result) +
            " bufferSame=" +
            std::to_string(SendMessageW(frame, NPPM_GETCURRENTBUFFERID, 0, 0) == bufferBefore) +
            " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    }

    // Encoding menu mode switches and NPPM_GETBUFFERENCODING readback. The
    // document bytes stay unchanged for these no-BOM Unicode mode switches.
    const auto mode = [&]() {
        return std::to_string(SendMessageW(frame, NPPM_GETBUFFERENCODING, 1, 0));
    };
    report += "\n<encoding initial=" + mode() +
        " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) + ">";
    trace("encoding_loop");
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
    trace("before_append2");
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
    trace("after_append2");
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

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Commands"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Report parity unbound commands", reportUnboundCommands},
        {L"Report parity scintilla options", reportScintillaOptions},
    };
    *count = sizeof(commands) / sizeof(commands[0]);
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
