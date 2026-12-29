#include <windows.h>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"

struct Payload {
    wchar_t text[64];
};

static NppData host;

static std::string toUtf8(const wchar_t *text) {
    if (!text || !*text) return {};
    const int size = WideCharToMultiByte(CP_UTF8, 0, text, -1, nullptr, 0, nullptr, nullptr);
    if (size <= 1) return {};
    std::string result(static_cast<size_t>(size - 1), '\0');
    WideCharToMultiByte(CP_UTF8, 0, text, -1, result.data(), size, nullptr, nullptr);
    return result;
}

static void appendReport(const wchar_t *text) {
    const std::string utf8 = toUtf8(text);
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, utf8.size(),
                 reinterpret_cast<LPARAM>(utf8.data()));
}

static void relayCommand() {}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Relay Target"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Target idle", relayCommand}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT Message, WPARAM wParam, LPARAM lParam) {
    // Notepad++ forwards the host message id (NPPM_MSGTOPLUGIN 2071), while
    // CommunicationInfo carries the plugin-private internalMsg.
    if (Message != NPPM_MSGTOPLUGIN || !lParam) return TRUE;
    const auto *communication = reinterpret_cast<const CommunicationInfo *>(lParam);
    const auto *payload = reinterpret_cast<const Payload *>(communication->info);
    std::wstring report = L"\n<relay target msg=" + std::to_wstring(communication->internalMsg) +
                          L" src=" + (communication->srcModuleName ? communication->srcModuleName : L"") +
                          L" payload=" + (payload ? payload->text : L"") + L">";
    appendReport(report.c_str());
    return TRUE;
}
BOOL isUnicode() { return TRUE; }
