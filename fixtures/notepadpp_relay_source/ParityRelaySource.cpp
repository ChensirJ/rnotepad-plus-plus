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

static void appendReport(const std::string &text) {
    SendMessageW(host._scintillaMainHandle, SCI_APPENDTEXT, text.size(),
                 reinterpret_cast<LPARAM>(text.data()));
}

static void relayToTarget() {
    Payload payload{};
    wcscpy_s(payload.text, L"hello-relay");
    CommunicationInfo communication{};
    communication.internalMsg = 0x4321;
    communication.srcModuleName = L"ParityRelaySource.dll";
    communication.info = &payload;
    wchar_t destination[] = L"ParityRelay.dll";
    const auto ok = SendMessageW(host._nppHandle, NPPM_MSGTOPLUGIN,
                                 reinterpret_cast<WPARAM>(destination),
                                 reinterpret_cast<LPARAM>(&communication));
    wchar_t missing[] = L"MissingRelay.dll";
    const auto unknown = SendMessageW(host._nppHandle, NPPM_MSGTOPLUGIN,
                                      reinterpret_cast<WPARAM>(missing),
                                      reinterpret_cast<LPARAM>(&communication));
    const std::string report = "\n<relay-source ok=" + std::to_string(ok != 0) +
                               " unknown=" + std::to_string(unknown != 0) + ">";
    appendReport(report);
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Relay Source"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Relay to target plugin", relayToTarget}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
