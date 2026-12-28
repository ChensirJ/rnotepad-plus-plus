#include <windows.h>
#include "PluginInterface.h"

static NppData host;

static void append() {
    constexpr char text[] = " [native plugin]";
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, sizeof(text) - 1,
                 reinterpret_cast<LPARAM>(text));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Append"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Append parity marker", append}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
