#include <windows.h>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"

static NppData host;

static void reportEncoding() {
    const auto view = host._scintillaMainHandle;
    const auto buffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto encoding = SendMessageW(host._nppHandle, NPPM_GETBUFFERENCODING, buffer, 0);
    const auto setEncoding = SendMessageW(host._nppHandle, NPPM_SETBUFFERENCODING, buffer, 0);
    const auto invalidEncoding = SendMessageW(host._nppHandle, NPPM_SETBUFFERENCODING, buffer, 99);
    const auto format = SendMessageW(host._nppHandle, NPPM_GETBUFFERFORMAT, buffer, 0);
    const auto setFormat = SendMessageW(host._nppHandle, NPPM_SETBUFFERFORMAT, buffer, 0);
    const auto invalidFormat = SendMessageW(host._nppHandle, NPPM_SETBUFFERFORMAT, buffer, 9);
    const auto formatAfter = SendMessageW(host._nppHandle, NPPM_GETBUFFERFORMAT, buffer, 0);
    int active = -2;
    SendMessageW(host._nppHandle, NPPM_GETCURRENTSCINTILLA, 0,
                 reinterpret_cast<LPARAM>(&active));
    std::string report =
        "\n<encoding buffer=" + std::to_string(buffer != 0) +
        " encoding=" + std::to_string(encoding) +
        " set=" + std::to_string(setEncoding) +
        " invalid=" + std::to_string(invalidEncoding) +
        " format=" + std::to_string(format) +
        " set_format=" + std::to_string(setFormat) +
        " invalid_format=" + std::to_string(invalidFormat) +
        " format_after=" + std::to_string(formatAfter) +
        " view=" + std::to_string(active) + ">\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Encoding"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Report parity encoding", reportEncoding}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
