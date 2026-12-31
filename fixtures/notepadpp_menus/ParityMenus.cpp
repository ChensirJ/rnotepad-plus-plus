#include <windows.h>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"
#include "Scintilla.h"

#ifndef IDM
#define IDM 40000
#endif
#define IDM_VIEW (IDM + 4000)
#define IDM_VIEW_ALL_CHARACTERS (IDM_VIEW + 19)
#define IDM_VIEW_INDENT_GUIDE (IDM_VIEW + 20)
#define IDM_VIEW_WRAP (IDM_VIEW + 22)
#define IDM_VIEW_ZOOMIN (IDM_VIEW + 23)
#define IDM_VIEW_ZOOMOUT (IDM_VIEW + 24)
#define IDM_VIEW_TAB_SPACE (IDM_VIEW + 25)
#define IDM_VIEW_EOL (IDM_VIEW + 26)
#define IDM_VIEW_ZOOMRESTORE (IDM_VIEW + 33)
#define IDM_VIEW_WRAP_SYMBOL (IDM_VIEW + 41)
#define IDM_FORMAT (IDM + 5000)
#define IDM_FORMAT_TODOS (IDM_FORMAT + 1)
#define IDM_FORMAT_TOUNIX (IDM_FORMAT + 2)
#define IDM_FORMAT_TOMAC (IDM_FORMAT + 3)

static NppData host;

static std::string snapshot(const char *label) {
    const auto view = host._scintillaMainHandle;
    const auto buffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto wrap = SendMessageW(view, SCI_GETWRAPMODE, 0, 0);
    const auto zoom = SendMessageW(view, SCI_GETZOOM, 0, 0);
    const auto viewws = SendMessageW(view, SCI_GETVIEWWS, 0, 0);
    const auto wssize = SendMessageW(view, SCI_GETWHITESPACESIZE, 0, 0);
    const auto vieweol = SendMessageW(view, SCI_GETVIEWEOL, 0, 0);
    const auto indent = SendMessageW(view, SCI_GETINDENTATIONGUIDES, 0, 0);
    const auto wflags = SendMessageW(view, SCI_GETWRAPVISUALFLAGS, 0, 0);
    const auto wfloc = SendMessageW(view, SCI_GETWRAPVISUALFLAGSLOCATION, 0, 0);
    const auto eolmode = SendMessageW(view, SCI_GETEOLMODE, 0, 0);
    const auto format = SendMessageW(host._nppHandle, NPPM_GETBUFFERFORMAT, buffer, 0);
    const auto len = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto lines = SendMessageW(view, SCI_GETLINECOUNT, 0, 0);
    std::string ends;
    for (auto line = 0; line < lines; ++line) {
        if (line) ends += ",";
        ends += std::to_string(line) + ":" +
                std::to_string(SendMessageW(view, SCI_GETLINEENDPOSITION, line, 0));
    }
    return std::string("\n<state ") + label +
        " wrap=" + std::to_string(wrap) +
        " zoom=" + std::to_string(zoom) +
        " viewws=" + std::to_string(viewws) +
        " wssize=" + std::to_string(wssize) +
        " vieweol=" + std::to_string(vieweol) +
        " indent=" + std::to_string(indent) +
        " wflags=" + std::to_string(wflags) +
        " wfloc=" + std::to_string(wfloc) +
        " eolmode=" + std::to_string(eolmode) +
        " format=" + std::to_string(format) +
        " len=" + std::to_string(len) +
        " ends=" + ends +
        " bytes=" + [&] {
            std::string hex;
            for (auto i = 0; i < len; ++i) {
                const auto byte = SendMessageW(view, SCI_GETCHARAT, i, 0) & 0xff;
                char pair[3];
                wsprintfA(pair, "%02x", byte);
                hex += pair;
            }
            return hex;
        }() + ">";
}

static void command(int id) {
    SendMessageW(host._nppHandle, NPPM_MENUCOMMAND, 0, id);
}

static void reportMenuStates() {
    const auto view = host._scintillaMainHandle;
    std::string report = snapshot("initial");
    command(IDM_VIEW_WRAP);
    report += snapshot("wrap_on");
    command(IDM_VIEW_WRAP);
    report += snapshot("wrap_off");
    command(IDM_VIEW_ZOOMIN);
    command(IDM_VIEW_ZOOMIN);
    report += snapshot("zoom_in2");
    command(IDM_VIEW_ZOOMOUT);
    report += snapshot("zoom_out");
    command(IDM_VIEW_ZOOMRESTORE);
    report += snapshot("zoom_restore");
    command(IDM_VIEW_TAB_SPACE);
    report += snapshot("tabspace_on");
    command(IDM_VIEW_TAB_SPACE);
    report += snapshot("tabspace_off");
    command(IDM_VIEW_EOL);
    report += snapshot("eol_on");
    command(IDM_VIEW_EOL);
    report += snapshot("eol_off");
    command(IDM_VIEW_ALL_CHARACTERS);
    report += snapshot("allchars_on");
    command(IDM_VIEW_ALL_CHARACTERS);
    report += snapshot("allchars_off");
    command(IDM_VIEW_INDENT_GUIDE);
    report += snapshot("indent_off");
    command(IDM_VIEW_INDENT_GUIDE);
    report += snapshot("indent_on");
    command(IDM_VIEW_WRAP_SYMBOL);
    report += snapshot("wrapsymbol_on");
    command(IDM_VIEW_WRAP_SYMBOL);
    report += snapshot("wrapsymbol_off");
    command(IDM_FORMAT_TOUNIX);
    report += snapshot("tounix");
    command(IDM_FORMAT_TODOS);
    report += snapshot("todos");
    command(IDM_FORMAT_TOMAC);
    report += snapshot("tomac");
    command(IDM_FORMAT_TODOS);
    report += snapshot("todos_restored");
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Menus"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Report parity view and format menus", reportMenuStates}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
