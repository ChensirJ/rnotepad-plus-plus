#include <windows.h>
#include <cstdio>
#include <string>
#include "PluginInterface.h"

static NppData host;

static std::string toUtf8(const wchar_t *text) {
    if (!text || !*text) return {};
    const int size = WideCharToMultiByte(CP_UTF8, 0, text, -1, nullptr, 0, nullptr, nullptr);
    if (size <= 1) return {};
    std::string result(static_cast<size_t>(size - 1), '\0');
    WideCharToMultiByte(CP_UTF8, 0, text, -1, result.data(), size, nullptr, nullptr);
    return result;
}

static std::string queryString(UINT message) {
    wchar_t buffer[32768] = {};
    if (!SendMessageW(host._nppHandle, message, ARRAYSIZE(buffer),
                      reinterpret_cast<LPARAM>(buffer))) {
        return "<failed>";
    }
    return toUtf8(buffer);
}

static void reportHostMetadata() {
    const auto view = host._scintillaMainHandle;
    int active = -2;
    const auto activeOk = SendMessageW(host._nppHandle, NPPM_GETCURRENTSCINTILLA, 0,
                                       reinterpret_cast<LPARAM>(&active));
    const auto currentView = SendMessageW(host._nppHandle, NPPM_GETCURRENTVIEW, 0, 0);
    int lang = -2;
    const auto langOk = SendMessageW(host._nppHandle, NPPM_GETCURRENTLANGTYPE, 0,
                                     reinterpret_cast<LPARAM>(&lang));
    const auto line = SendMessageW(host._nppHandle, NPPM_GETCURRENTLINE, 0, 0);
    const auto column = SendMessageW(host._nppHandle, NPPM_GETCURRENTCOLUMN, 0, 0);
    const auto allFiles = SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 0);
    const auto primaryFiles = SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 1);
    const auto secondaryFiles = SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 2);
    const auto mainIndex = SendMessageW(host._nppHandle, NPPM_GETCURRENTDOCINDEX, 0, 0);
    const auto subIndex = SendMessageW(host._nppHandle, NPPM_GETCURRENTDOCINDEX, 0, 1);

    std::string report =
        "\n<host active_ok=" + std::to_string(activeOk) +
        " active=" + std::to_string(active) +
        " view=" + std::to_string(currentView) +
        " lang_ok=" + std::to_string(langOk) +
        " lang=" + std::to_string(lang) +
        " line=" + std::to_string(line) +
        " column=" + std::to_string(column) +
        " files=" + std::to_string(allFiles) + "," + std::to_string(primaryFiles) + "," +
        std::to_string(secondaryFiles) +
        " index=" + std::to_string(mainIndex) + "," + std::to_string(subIndex) + ">";
    report += "\nword=" + queryString(NPPM_GETCURRENTWORD);
    report += "\nline_text=" + queryString(NPPM_GETCURRENTLINESTR);
    report += "\npath=" + queryString(NPPM_GETFULLCURRENTPATH);
    report += "\ndir=" + queryString(NPPM_GETCURRENTDIRECTORY);
    report += "\nfile=" + queryString(NPPM_GETFILENAME);
    report += "\nname=" + queryString(NPPM_GETNAMEPART);
    report += "\next=" + queryString(NPPM_GETEXTPART);
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

static void setLanguageRust() {
    const auto view = host._scintillaMainHandle;
    SendMessageW(host._nppHandle, NPPM_SETCURRENTLANGTYPE, 0, 81);
    int lang = -2;
    SendMessageW(host._nppHandle, NPPM_GETCURRENTLANGTYPE, 0,
                 reinterpret_cast<LPARAM>(&lang));
    const std::string report = "\n<lang_after_set=" + std::to_string(lang) + ">\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Host"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Report parity host metadata", reportHostMetadata},
        {L"Set parity language rust", setLanguageRust},
    };
    *count = sizeof(commands) / sizeof(commands[0]);
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
