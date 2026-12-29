#include <windows.h>
#include <string>
#include "PluginInterface.h"

static NppData host;
static HWND editControl = nullptr;
static HWND okButton = nullptr;
static bool finished = false;
static bool autoClose = false;

static LRESULT CALLBACK proc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
        case WM_CREATE: {
            editControl = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                10, 10, 240, 24, window, reinterpret_cast<HMENU>(101), nullptr, nullptr);
            okButton = CreateWindowExW(0, L"BUTTON", L"OK",
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                10, 44, 80, 28, window, reinterpret_cast<HMENU>(1), nullptr, nullptr);
            if (autoClose) SetTimer(window, 1, 50, nullptr);
            return 0;
        }
        case WM_TIMER:
            if (wParam == 1 && autoClose && editControl) {
                wchar_t value[128] = {};
                const DWORD length = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT",
                    value, ARRAYSIZE(value));
                if (length && length < ARRAYSIZE(value)) {
                    SetWindowTextW(editControl, value);
                }
                KillTimer(window, 1);
                SendMessageW(window, WM_COMMAND, 1, 0);
                return 0;
            }
            break;
        case WM_COMMAND:
            if (LOWORD(wParam) == 1) {
                finished = true;
                return 0;
            }
            break;
        case WM_CLOSE:
            finished = true;
            return 0;
    }
    return DefWindowProcW(window, message, wParam, lParam);
}

static void showDialog() {
    WNDCLASSW cls{};
    cls.lpfnWndProc = proc;
    cls.hInstance = GetModuleHandleW(nullptr);
    cls.lpszClassName = L"ParityPluginDialogClass";
    RegisterClassW(&cls);
    finished = false;
    autoClose = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT", nullptr, 0) > 0;
    HWND window = CreateWindowExW(WS_EX_DLGMODALFRAME, L"ParityPluginDialogClass",
        L"Parity Plugin Dialog", WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        120, 120, 280, 120, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    if (!window) return;
    MSG message{};
    while (!finished && GetMessageW(&message, nullptr, 0, 0) > 0) {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    wchar_t text[128] = {};
    if (editControl) GetWindowTextW(editControl, text, 128);
    std::wstring report = L"\n<dialog result=";
    report += text;
    report += L">";
    int length = WideCharToMultiByte(CP_UTF8, 0, report.c_str(), -1, nullptr, 0, nullptr, nullptr);
    std::string utf8(static_cast<size_t>(length > 0 ? length - 1 : 0), '\0');
    if (length > 0) WideCharToMultiByte(CP_UTF8, 0, report.c_str(), length, utf8.data(), length, nullptr, nullptr);
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, utf8.size(),
                 reinterpret_cast<LPARAM>(utf8.data()));
    DestroyWindow(window);
    editControl = nullptr;
    okButton = nullptr;
}

static void noOp() {}
void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Dialog"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Show dialog and append", showDialog}, {L"Dialog idle", noOp}};
    *count = 2;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
