#include <windows.h>
#include "PluginInterface.h"

static NppData host;

static DWORD WINAPI worker(LPVOID) {
    Sleep(200);
    constexpr char text[] = " [async]";
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, sizeof(text) - 1,
                 reinterpret_cast<LPARAM>(text));
    return 0;
}

static void startAsync() {
    HANDLE thread = CreateThread(nullptr, 0, worker, nullptr, 0, nullptr);
    if (thread) CloseHandle(thread);
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Async"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Start async append", startAsync}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
