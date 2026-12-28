#include <windows.h>
#include <cstdio>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"

static NppData host;

static void record(const char *name, const void *sender, UINT_PTR id) {
    wchar_t path[32768];
    const DWORD length = GetEnvironmentVariableW(L"RNP_NOTIFICATION_TRACE", path, ARRAYSIZE(path));
    if (!length || length >= ARRAYSIZE(path)) return;
    FILE *output = nullptr;
    if (_wfopen_s(&output, path, L"a") != 0) return;
    std::fprintf(output, "%s %d %llu\n", name, sender == host._nppHandle,
                 static_cast<unsigned long long>(id));
    std::fclose(output);
}

static void noOp() {}
void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Notifications"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Notification probe", noOp}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *event) {
    const char *name;
    switch (event->nmhdr.code) {
        case NPPN_READY: name = "READY"; break;
        case NPPN_FILEBEFOREOPEN: name = "FILEBEFOREOPEN"; break;
        case NPPN_FILEOPENED: name = "FILEOPENED"; break;
        case NPPN_BUFFERACTIVATED: name = "BUFFERACTIVATED"; break;
        case NPPN_FILEBEFORECLOSE: name = "FILEBEFORECLOSE"; break;
        case NPPN_FILECLOSED: name = "FILECLOSED"; break;
        case NPPN_BEFORESHUTDOWN: name = "BEFORESHUTDOWN"; break;
        case NPPN_SHUTDOWN: name = "SHUTDOWN"; break;
        default: return;
    }
    record(name, event->nmhdr.hwndFrom, event->nmhdr.idFrom);
}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
