#include <windows.h>
#include <string>
#include "PluginInterface.h"
#include "Notepad_plus_msgs.h"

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
    const auto result = SendMessageW(host._nppHandle, message, 0,
                                     reinterpret_cast<LPARAM>(buffer));
    if (!result) return "<failed>";
    return toUtf8(buffer);
}

static std::string querySized(UINT message) {
    wchar_t buffer[32768] = {};
    const auto length = SendMessageW(host._nppHandle, message, ARRAYSIZE(buffer),
                                     reinterpret_cast<LPARAM>(buffer));
    if (length <= 0) return "<failed:" + std::to_string(length) + ">";
    return toUtf8(buffer);
}

static void reportRights() {
    const auto view = host._scintillaMainHandle;
    std::string report;
    report += "\n<rights exe=" + queryString(NPPM_GETNPPFULLFILEPATH) +
              " dir=" + queryString(NPPM_GETNPPDIRECTORY) + ">";
    report += "\nhome=" + querySized(NPPM_GETPLUGINHOMEPATH);
    report += "\nconfig=" + querySized(NPPM_GETPLUGINSCONFIGDIR);

    int cmdStart = -1;
    const auto cmdOk = SendMessageW(host._nppHandle, NPPM_ALLOCATECMDID, 3,
                                    reinterpret_cast<LPARAM>(&cmdStart));
    int cmdNext = -1;
    const auto cmdNextOk = SendMessageW(host._nppHandle, NPPM_ALLOCATECMDID, 2,
                                        reinterpret_cast<LPARAM>(&cmdNext));
    const auto checkOn = SendMessageW(host._nppHandle, NPPM_SETMENUITEMCHECK,
                                      static_cast<WPARAM>(cmdStart), TRUE);
    const auto checkOff = SendMessageW(host._nppHandle, NPPM_SETMENUITEMCHECK,
                                       static_cast<WPARAM>(cmdStart), FALSE);
    report += "\ncmd=" + std::to_string(cmdOk) + "," + std::to_string(cmdStart) + "," +
              std::to_string(cmdNextOk) + "," + std::to_string(cmdNext) + "," +
              std::to_string(cmdNext == cmdStart + 3) + "," +
              std::to_string(checkOn != 0) + "," + std::to_string(checkOff != 0);

    int marker = -1;
    const auto markerOk = SendMessageW(host._nppHandle, NPPM_ALLOCATEMARKER, 2,
                                       reinterpret_cast<LPARAM>(&marker));
    int indicator = -1;
    const auto indicatorOk = SendMessageW(host._nppHandle, NPPM_ALLOCATEINDICATOR, 2,
                                          reinterpret_cast<LPARAM>(&indicator));
    int tooMany = -1;
    const auto tooManyOk = SendMessageW(host._nppHandle, NPPM_ALLOCATEMARKER, 64,
                                        reinterpret_cast<LPARAM>(&tooMany));
    report += "\nalloc=" + std::to_string(markerOk) + "," + std::to_string(marker) + "," +
              std::to_string(indicatorOk) + "," + std::to_string(indicator) + "," +
              std::to_string(tooManyOk) + "," + std::to_string(tooMany);

    const auto mainMenu = SendMessageW(host._nppHandle, NPPM_GETMENUHANDLE, NPPMAINMENU, 0);
    const auto pluginMenu = SendMessageW(host._nppHandle, NPPM_GETMENUHANDLE, NPPPLUGINMENU, 0);
    const auto badMenu = SendMessageW(host._nppHandle, NPPM_GETMENUHANDLE, 2, 0);
    report += "\nmenus=" + std::to_string(mainMenu != 0) + "," +
              std::to_string(pluginMenu != 0) + "," + std::to_string(badMenu != 0);

    const wchar_t missing[] = L"NoSuchPlugin.dll";
    const auto relay = SendMessageW(host._nppHandle, NPPM_MSGTOPLUGIN,
                                    reinterpret_cast<WPARAM>(missing), 0);
    report += "\nrelay_missing=" + std::to_string(relay != 0);
    report += "\n";
    SendMessageW(view, SCI_APPENDTEXT, report.size(),
                 reinterpret_cast<LPARAM>(report.data()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Rights"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Report parity rights", reportRights}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
