#include <windows.h>
#include <string>
#include "PluginInterface.h"

static NppData host;

static void wrapSelection() {
    const auto size = SendMessageW(host._scintillaMainHandle, SCI_GETSELTEXT, 0, 0);
    if (size <= 0) return;
    std::string selected(static_cast<size_t>(size) + 1, '\0');
    SendMessageW(host._scintillaMainHandle, SCI_GETSELTEXT, 0,
                 reinterpret_cast<LPARAM>(selected.data()));
    const std::string replacement = "[" + std::string(selected.c_str()) + "]";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>(replacement.c_str()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Selection"; }
static void insertAtCaret() {
    const auto caret = SendMessageW(host._scintillaMainHandle, SCI_GETCURRENTPOS, 0, 0);
    SendMessageW(host._scintillaMainHandle, SCI_INSERTTEXT, caret,
                 reinterpret_cast<LPARAM>("<caret>"));
}
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Wrap parity selection", wrapSelection},
        {L"Insert parity marker at caret", insertAtCaret},
    };
    *count = 2;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
