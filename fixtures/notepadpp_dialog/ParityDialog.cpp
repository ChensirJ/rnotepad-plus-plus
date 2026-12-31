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

static HWND richEdit = nullptr;
static HWND richCheck = nullptr;
static HWND richRadio1 = nullptr;
static HWND richRadio2 = nullptr;
static HWND richCombo = nullptr;
static HWND richList = nullptr;
static int richAction = 0;

static LRESULT CALLBACK richProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
        case WM_CREATE: {
            richEdit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                10, 10, 240, 24, window, reinterpret_cast<HMENU>(101), nullptr, nullptr);
            richCheck = CreateWindowExW(0, L"BUTTON", L"Enabled",
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX,
                10, 40, 100, 24, window, reinterpret_cast<HMENU>(102), nullptr, nullptr);
            richRadio1 = CreateWindowExW(0, L"BUTTON", L"First",
                WS_CHILD | WS_VISIBLE | BS_AUTORADIOBUTTON | WS_GROUP,
                120, 40, 70, 24, window, reinterpret_cast<HMENU>(103), nullptr, nullptr);
            richRadio2 = CreateWindowExW(0, L"BUTTON", L"Second",
                WS_CHILD | WS_VISIBLE | BS_AUTORADIOBUTTON,
                195, 40, 70, 24, window, reinterpret_cast<HMENU>(104), nullptr, nullptr);
            richCombo = CreateWindowExW(0, L"COMBOBOX", L"",
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL,
                10, 72, 120, 100, window, reinterpret_cast<HMENU>(105), nullptr, nullptr);
            SendMessageW(richCombo, CB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"alpha"));
            SendMessageW(richCombo, CB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"beta"));
            SendMessageW(richCombo, CB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"gamma"));
            richList = CreateWindowExW(WS_EX_CLIENTEDGE, L"LISTBOX", L"",
                WS_CHILD | WS_VISIBLE | LBS_NOTIFY | WS_VSCROLL,
                140, 72, 120, 100, window, reinterpret_cast<HMENU>(106), nullptr, nullptr);
            SendMessageW(richList, LB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"one"));
            SendMessageW(richList, LB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"two"));
            SendMessageW(richList, LB_ADDSTRING, 0, reinterpret_cast<LPARAM>(L"three"));
            CreateWindowExW(0, L"BUTTON", L"Apply",
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                10, 180, 80, 28, window, reinterpret_cast<HMENU>(1), nullptr, nullptr);
            CreateWindowExW(0, L"BUTTON", L"Cancel",
                WS_CHILD | WS_VISIBLE,
                100, 180, 80, 28, window, reinterpret_cast<HMENU>(2), nullptr, nullptr);
            if (autoClose) SetTimer(window, 1, 50, nullptr);
            return 0;
        }
        case WM_TIMER:
            if (wParam == 1 && autoClose && richEdit) {
                wchar_t value[128] = {};
                const DWORD length = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT",
                    value, ARRAYSIZE(value));
                if (length && length < ARRAYSIZE(value)) {
                    SetWindowTextW(richEdit, value);
                }
                SendMessageW(richCheck, BM_SETCHECK, BST_CHECKED, 0);
                wchar_t radio[16] = {};
                const DWORD radioLength = GetEnvironmentVariableW(
                    L"RNP_PLUGIN_DIALOG_RICH_RADIO", radio, ARRAYSIZE(radio));
                const int radioIndex = (radioLength == 1 && radio[0] == L'2') ? 1 : 0;
                SendMessageW(radioIndex ? richRadio2 : richRadio1, BM_SETCHECK, BST_CHECKED, 0);
                wchar_t combo[16] = {};
                const DWORD comboLength = GetEnvironmentVariableW(
                    L"RNP_PLUGIN_DIALOG_RICH_COMBO", combo, ARRAYSIZE(combo));
                int comboIndex = 1;
                if (comboLength == 1 && combo[0] >= L'0' && combo[0] <= L'9') {
                    comboIndex = combo[0] - L'0';
                }
                SendMessageW(richCombo, CB_SETCURSEL, comboIndex, 0);
                wchar_t list[16] = {};
                const DWORD listLength = GetEnvironmentVariableW(
                    L"RNP_PLUGIN_DIALOG_RICH_LIST", list, ARRAYSIZE(list));
                int listIndex = 2;
                if (listLength == 1 && list[0] >= L'0' && list[0] <= L'9') {
                    listIndex = list[0] - L'0';
                }
                SendMessageW(richList, LB_SETCURSEL, listIndex, 0);
                wchar_t mode[16] = {};
                const DWORD modeLength = GetEnvironmentVariableW(
                    L"RNP_PLUGIN_DIALOG_RICH_MODE", mode, ARRAYSIZE(mode));
                const int action = (modeLength == 6 && wcscmp(mode, L"cancel") == 0) ? 2 : 1;
                KillTimer(window, 1);
                SendMessageW(window, WM_COMMAND, action, 0);
                return 0;
            }
            break;
        case WM_COMMAND:
            if (LOWORD(wParam) == 1 || LOWORD(wParam) == 2) {
                richAction = LOWORD(wParam);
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

static std::wstring comboSelection(HWND combo) {
    wchar_t buffer[128] = {};
    const int index = static_cast<int>(SendMessageW(combo, CB_GETCURSEL, 0, 0));
    if (index >= 0) {
        SendMessageW(combo, CB_GETLBTEXT, index, reinterpret_cast<LPARAM>(buffer));
    }
    return buffer;
}

static std::wstring listSelection(HWND list) {
    wchar_t buffer[128] = {};
    const int index = static_cast<int>(SendMessageW(list, LB_GETCURSEL, 0, 0));
    if (index >= 0) {
        SendMessageW(list, LB_GETTEXT, index, reinterpret_cast<LPARAM>(buffer));
    }
    return buffer;
}

static void showRichDialog() {
    WNDCLASSW cls{};
    cls.lpfnWndProc = richProc;
    cls.hInstance = GetModuleHandleW(nullptr);
    cls.lpszClassName = L"ParityPluginRichDialogClass";
    RegisterClassW(&cls);
    finished = false;
    richAction = 0;
    autoClose = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT", nullptr, 0) > 0;
    HWND window = CreateWindowExW(WS_EX_DLGMODALFRAME, L"ParityPluginRichDialogClass",
        L"Parity Plugin Rich Dialog", WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        180, 180, 300, 230, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    if (!window) return;
    MSG message{};
    while (!finished && GetMessageW(&message, nullptr, 0, 0) > 0) {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
    wchar_t text[128] = {};
    if (richEdit) GetWindowTextW(richEdit, text, 128);
    const int checked = richCheck ? (SendMessageW(richCheck, BM_GETCHECK, 0, 0) == BST_CHECKED ? 1 : 0) : 0;
    const int radio = (richRadio2 && SendMessageW(richRadio2, BM_GETCHECK, 0, 0) == BST_CHECKED) ? 2 : 1;
    const std::wstring combo = richCombo ? comboSelection(richCombo) : L"";
    const std::wstring list = richList ? listSelection(richList) : L"";
    std::wstring report = L"\n<dialog rich result=";
    report += text;
    report += L" checked=";
    report += std::to_wstring(checked);
    report += L" radio=";
    report += std::to_wstring(radio);
    report += L" combo=";
    report += combo;
    report += L" list=";
    report += list;
    report += L" action=";
    report += (richAction == 2 ? L"cancel" : L"apply");
    report += L">";
    appendDialogReport(report);
    DestroyWindow(window);
    richEdit = nullptr;
    richCheck = nullptr;
    richRadio1 = nullptr;
    richRadio2 = nullptr;
    richCombo = nullptr;
    richList = nullptr;
}

static HWND modelessEdit = nullptr;
static HWND modelessWindow = nullptr;
static bool modelessDone = false;
static int modelessAction = 0;

static LRESULT CALLBACK modelessProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    switch (message) {
        case WM_CREATE: {
            modelessEdit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                10, 10, 220, 24, window, reinterpret_cast<HMENU>(101), nullptr, nullptr);
            CreateWindowExW(0, L"BUTTON", L"OK",
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                10, 44, 80, 28, window, reinterpret_cast<HMENU>(1), nullptr, nullptr);
            CreateWindowExW(0, L"BUTTON", L"Cancel",
                WS_CHILD | WS_VISIBLE,
                100, 44, 80, 28, window, reinterpret_cast<HMENU>(2), nullptr, nullptr);
            if (GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT", nullptr, 0) > 0) {
                SetTimer(window, 1, 50, nullptr);
            }
            return 0;
        }
        case WM_TIMER:
            if (wParam == 1 && modelessEdit) {
                wchar_t value[128] = {};
                const DWORD length = GetEnvironmentVariableW(L"RNP_PLUGIN_DIALOG_RESULT",
                    value, ARRAYSIZE(value));
                if (length && length < ARRAYSIZE(value)) {
                    SetWindowTextW(modelessEdit, value);
                }
                wchar_t mode[16] = {};
                const DWORD modeLength = GetEnvironmentVariableW(
                    L"RNP_PLUGIN_DIALOG_MODELESS_MODE", mode, ARRAYSIZE(mode));
                const int action = (modeLength == 6 && wcscmp(mode, L"cancel") == 0) ? 2 : 1;
                KillTimer(window, 1);
                SendMessageW(window, WM_COMMAND, action, 0);
                return 0;
            }
            break;
        case WM_COMMAND:
            if (LOWORD(wParam) == 1 || LOWORD(wParam) == 2) {
                modelessAction = LOWORD(wParam);
                modelessDone = true;
                return 0;
            }
            break;
        case WM_CLOSE:
            modelessDone = true;
            return 0;
    }
    return DefWindowProcW(window, message, wParam, lParam);
}

static void showModelessDialog() {
    WNDCLASSW cls{};
    cls.lpfnWndProc = modelessProc;
    cls.hInstance = GetModuleHandleW(nullptr);
    cls.lpszClassName = L"ParityPluginModelessDialogClass";
    RegisterClassW(&cls);
    modelessDone = false;
    modelessAction = 0;
    modelessWindow = CreateWindowExW(WS_EX_TOOLWINDOW, L"ParityPluginModelessDialogClass",
        L"Parity Plugin Modeless Dialog", WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        200, 200, 260, 110, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    if (!modelessWindow) return;
    SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 0,
                 reinterpret_cast<LPARAM>(modelessWindow));
    const ULONGLONG deadline = GetTickCount64() + 4000;
    MSG message{};
    while (!modelessDone && GetTickCount64() < deadline) {
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {
            if (message.message == WM_QUIT) break;
            TranslateMessage(&message);
            DispatchMessageW(&message);
            if (modelessDone) break;
        }
        Sleep(10);
    }
    wchar_t text[128] = {};
    if (modelessEdit) GetWindowTextW(modelessEdit, text, 128);
    std::wstring report = L"\n<dialog modeless result=";
    report += text;
    report += L" action=";
    report += (modelessAction == 2 ? L"cancel" : L"ok");
    report += L">";
    SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 1,
                 reinterpret_cast<LPARAM>(modelessWindow));
    DestroyWindow(modelessWindow);
    modelessWindow = nullptr;
    modelessEdit = nullptr;
    appendDialogReport(report);
}

static void noOp() {}
void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Dialog"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Show dialog and append", showDialog},
                                  {L"Dialog idle", noOp},
                                  {L"Show multi-control dialog and append", showMultiDialog},
                                  {L"Show rich-control dialog and append", showRichDialog},
                                  {L"Show modeless dialog and append", showModelessDialog}};
    *count = 5;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
