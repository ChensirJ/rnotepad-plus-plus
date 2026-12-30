#include <windows.h>
#include <string>
#include "PluginInterface.h"

static NppData host;
static HWND editControl = nullptr;
static HWND okButton = nullptr;
static bool finished = false;
static bool autoClose = false;

static HWND multiEdit = nullptr;
static HWND multiCheck = nullptr;
static int lastAction = 0;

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
                lastAction = 1;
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

static LRESULT CALLBACK multiProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
        case WM_CREATE: {
            multiEdit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                10, 10, 240, 24, window, reinterpret_cast<HMENU>(101), nullptr, nullptr);
            multiCheck = CreateWindowExW(0, L"BUTTON", L"Enabled",
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX,
                10, 40, 100, 24, window, reinterpret_cast<HMENU>(102), nullptr, nullptr);
            CreateWindowExW(0, L"BUTTON", L"Apply",
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                10, 72, 80, 28, window, reinterpret_cast<HMENU>(1), nullptr, nullptr);
            CreateWindowExW(0, L"BUTTON", L"Cancel",
                WS_CHILD | WS_VISIBLE,
                100, 72, 80, 28, window, reinterpret_cast<HMENU>(2), nullptr, nullptr);
            if (autoClose) SetTimer(window, 1, 50, nullptr);
            return 0;
        }
        case WM_TIMER:
            if (wParam == 1 && autoClose && multiEdit && multiCheck) {
                wchar_t value[128] = {};
                const DWORD length = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT",
                    value, ARRAYSIZE(value));
                if (length && length < ARRAYSIZE(value)) {
                    SetWindowTextW(multiEdit, value);
                }
                SendMessageW(multiCheck, BM_SETCHECK, BST_CHECKED, 0);
                wchar_t mode[16] = {};
                const DWORD modeLength = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_MULTI_MODE",
                    mode, ARRAYSIZE(mode));
                const int action = (modeLength == 6 && wcscmp(mode, L"cancel") == 0) ? 2 : 1;
                KillTimer(window, 1);
                SendMessageW(window, WM_COMMAND, action, 0);
                return 0;
            }
            break;
        case WM_COMMAND:
            if (LOWORD(wParam) == 1 || LOWORD(wParam) == 2) {
                lastAction = LOWORD(wParam);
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

static void appendDialogReport(const std::wstring &report) {
    int length = WideCharToMultiByte(CP_UTF8, 0, report.c_str(), -1, nullptr, 0, nullptr, nullptr);
    std::string utf8(static_cast<size_t>(length > 0 ? length - 1 : 0), '\0');
    if (length > 0) WideCharToMultiByte(CP_UTF8, 0, report.c_str(), length, utf8.data(), length, nullptr, nullptr);
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, utf8.size(),
                 reinterpret_cast<LPARAM>(utf8.data()));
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
    appendDialogReport(report);
    DestroyWindow(window);
    editControl = nullptr;
    okButton = nullptr;
}

static void showMultiDialog() {
    WNDCLASSW cls{};
    cls.lpfnWndProc = multiProc;
    cls.hInstance = GetModuleHandleW(nullptr);
    cls.lpszClassName = L"ParityPluginMultiDialogClass";
    RegisterClassW(&cls);
    finished = false;
    lastAction = 0;
    autoClose = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT", nullptr, 0) > 0;
    HWND window = CreateWindowExW(WS_EX_DLGMODALFRAME, L"ParityPluginMultiDialogClass",
        L"Parity Plugin Multi Dialog", WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        160, 160, 280, 150, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    if (!window) return;
    MSG message{};
    while (!finished && GetMessageW(&message, nullptr, 0, 0) > 0) {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    wchar_t text[128] = {};
    if (multiEdit) GetWindowTextW(multiEdit, text, 128);
    const int checked = multiCheck ? (SendMessageW(multiCheck, BM_GETCHECK, 0, 0) == BST_CHECKED ? 1 : 0) : 0;
    std::wstring report = L"\n<dialog multi result=";
    report += text;
    report += L" checked=";
    report += std::to_wstring(checked);
    report += L" action=";
    report += (lastAction == 2 ? L"cancel" : L"apply");
    report += L">";
    appendDialogReport(report);
    DestroyWindow(window);
    multiEdit = nullptr;
    multiCheck = nullptr;
}

static void noOp() {}
void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Dialog"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Show dialog and append", showDialog},
                                  {L"Dialog idle", noOp},
                                  {L"Show multi-control dialog and append", showMultiDialog}};
    *count = 3;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
