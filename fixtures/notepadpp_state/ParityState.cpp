#include <windows.h>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"
#include "Scintilla.h"

#ifndef IDM
#define IDM 40000
#endif
#define IDM_LANG (IDM + 6000)
#define IDM_LANG_CPP (IDM_LANG + 3)
#define IDM_LANG_PYTHON (IDM_LANG + 12)
#define IDM_LANG_YAML (IDM_LANG + 49)
#define IDM_LANG_RUST (IDM_LANG + 80)
#define IDM_LANG_TEXT (IDM_LANG + 16)

static NppData host;

static std::string hex(const std::string &bytes) {
    std::string out;
    for (unsigned char byte : bytes) {
        char pair[3];
        wsprintfA(pair, "%02x", byte);
        out += pair;
    }
    return out;
}

static std::string state(const char *label) {
    const auto view = host._scintillaMainHandle;
    const auto buffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto len = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    std::string text(static_cast<size_t>(len) + 1, '\0');
    const auto got = SendMessageW(view, SCI_GETTEXT, static_cast<WPARAM>(len + 1),
                                  reinterpret_cast<LPARAM>(text.data()));
    text.resize(static_cast<size_t>(got < 0 ? 0 : got));
    std::string shortText(5, '\0');
    const auto shortGot = SendMessageW(view, SCI_GETTEXT, 4,
                                       reinterpret_cast<LPARAM>(shortText.data()));
    shortText.resize(static_cast<size_t>(shortGot < 0 ? 0 : shortGot));
    const auto currentLineLen = SendMessageW(view, SCI_GETCURLINE, 0, 0);
    std::string currentLine(static_cast<size_t>(currentLineLen) + 1, '\0');
    const auto currentLinePos = SendMessageW(
        view, SCI_GETCURLINE, static_cast<WPARAM>(currentLineLen + 1),
        reinterpret_cast<LPARAM>(currentLine.data()));
    currentLine.resize(static_cast<size_t>(currentLineLen));
    const auto caret = SendMessageW(view, SCI_GETCURRENTPOS, 0, 0);
    return std::string("<state ") + label +
        " len=" + std::to_string(len) +
        " textlen=" + std::to_string(SendMessageW(view, SCI_GETTEXTLENGTH, 0, 0)) +
        " modify=" + std::to_string(SendMessageW(view, SCI_GETMODIFY, 0, 0)) +
        " canundo=" + std::to_string(SendMessageW(view, SCI_CANUNDO, 0, 0)) +
        " canredo=" + std::to_string(SendMessageW(view, SCI_CANREDO, 0, 0)) +
        " sel=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONSTART, 0, 0)) +
        ".." + std::to_string(SendMessageW(view, SCI_GETSELECTIONEND, 0, 0)) +
        " empty=" + std::to_string(SendMessageW(view, SCI_GETSELECTIONEMPTY, 0, 0)) +
        " caret=" + std::to_string(caret) +
        " readonly=" + std::to_string(SendMessageW(view, SCI_GETREADONLY, 0, 0)) +
        " curline=" + std::to_string(currentLinePos) + ":" + hex(currentLine) +
        " small=" + std::to_string(shortGot) + ":" + hex(shortText) +
        " text=" + hex(text) +
        " style=" + std::to_string(SendMessageW(view, SCI_GETSTYLEAT, 0, 0)) +
        " styleEnd=" + std::to_string(SendMessageW(view, SCI_GETSTYLEAT,
            static_cast<WPARAM>(len > 0 ? len - 1 : 0), 0)) +
        " buffer=" + std::to_string(buffer != 0) + ">";
}

static void reportScintillaState() {
    const auto view = host._scintillaMainHandle;
    std::string report;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    const auto setText = SendMessageW(view, SCI_SETTEXT, 0,
        reinterpret_cast<LPARAM>("alpha\r\nbeta\r\n"));
    report += "\n<settext result=" + std::to_string(setText) + ">";
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    report += "\n" + state("after_reset") +
        "\n<sizes " + std::to_string(SendMessageW(view, SCI_GETTEXT, 0, 0)) + "," +
        std::to_string(SendMessageW(view, SCI_GETTEXTLENGTH, 0, 0)) + ">";
    SendMessageW(view, SCI_SETSEL, 0, 5);
    SendMessageW(view, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>("ALPHA"));
    report += "\n" + state("after_replace");
    SendMessageW(view, SCI_UNDO, 0, 0);
    report += "\n" + state("after_undo");
    SendMessageW(view, SCI_REDO, 0, 0);
    report += "\n" + state("after_redo");
    SendMessageW(view, SCI_SETSAVEPOINT, 0, 0);
    report += "\n" + state("after_savepoint");
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("new\r\n"));
    report += "\n" + state("after_settext2");
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    report += "\n" + state("after_emptyundo");
    SendMessageW(view, SCI_SETREADONLY, 1, 0);
    const auto readOnlySetText = SendMessageW(view, SCI_SETTEXT, 0,
        reinterpret_cast<LPARAM>("blocked"));
    SendMessageW(view, SCI_SETSEL, 0, 3);
    SendMessageW(view, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>("X"));
    report += "\n<readonly settext=" + std::to_string(readOnlySetText) + ">\n" +
        state("readonly_blocked");
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("alpha\r\nbeta\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    SendMessageW(view, SCI_SETSEL, 7, 7);
    report += "\n" + state("caret_beta");
    SendMessageW(view, SCI_SETTABWIDTH, 8, 0);
    report += "\n<tabwidth changed=" + std::to_string(SendMessageW(view, SCI_GETTABWIDTH, 0, 0)) +
        " usetabs=" + std::to_string(SendMessageW(view, SCI_GETUSETABS, 0, 0)) + ">";
    SendMessageW(view, SCI_SETTABWIDTH, 4, 0);
    report += "\n<tabwidth restored=" + std::to_string(SendMessageW(view, SCI_GETTABWIDTH, 0, 0)) + ">";
    // Clear the appended report footprint from undo history so the final
    // append is not offered as an undoable user edit.
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

static std::string langState(const char *label) {
    const auto view = host._scintillaMainHandle;
    int lang = -2;
    SendMessageW(host._nppHandle, NPPM_GETCURRENTLANGTYPE, 0,
                 reinterpret_cast<LPARAM>(&lang));
    const auto buffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
    return std::string("<langstate ") + label +
        " lang=" + std::to_string(lang) +
        " bufferLang=" + std::to_string(
            SendMessageW(host._nppHandle, NPPM_GETBUFFERLANGTYPE, buffer, 0)) +
        " tabwidth=" + std::to_string(SendMessageW(view, SCI_GETTABWIDTH, 0, 0)) +
        " usetabs=" + std::to_string(SendMessageW(view, SCI_GETUSETABS, 0, 0)) +
        " indent=" + std::to_string(SendMessageW(view, SCI_GETINDENTATIONGUIDES, 0, 0)) +
        " len=" + std::to_string(SendMessageW(view, SCI_GETLENGTH, 0, 0)) +
        " modify=" + std::to_string(SendMessageW(view, SCI_GETMODIFY, 0, 0)) + ">";
}

static void menu(int id) {
    SendMessageW(host._nppHandle, NPPM_MENUCOMMAND, 0, id);
}

static void reportLanguageMenus() {
    const auto view = host._scintillaMainHandle;
    SendMessageW(view, SCI_SETREADONLY, 0, 0);
    SendMessageW(view, SCI_SETTEXT, 0, reinterpret_cast<LPARAM>("alpha\r\nbeta\r\n"));
    SendMessageW(view, SCI_EMPTYUNDOBUFFER, 0, 0);
    std::string report = "\n" + langState("initial");
    for (auto [id, label] : {std::pair{IDM_LANG_CPP, "cpp"},
                             std::pair{IDM_LANG_PYTHON, "python"},
                             std::pair{IDM_LANG_YAML, "yaml"},
                             std::pair{IDM_LANG_RUST, "rust"},
                             std::pair{IDM_LANG_TEXT, "text"}}) {
        const auto result = SendMessageW(host._nppHandle, NPPM_MENUCOMMAND, 0, id);
        report += "\n<menucmd result=" + std::to_string(result) + ">\n" +
            langState(label);
    }
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity State"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Report parity scintilla state", reportScintillaState},
        {L"Report parity language menus", reportLanguageMenus},
    };
    *count = sizeof(commands) / sizeof(commands[0]);
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
