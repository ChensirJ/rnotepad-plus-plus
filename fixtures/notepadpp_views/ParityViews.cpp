#include <windows.h>
#include <cstdio>
#include <string>
#include "PluginInterface.h"

static NppData host;

static bool readView(HWND view, std::string &bytes) {
    if (!view) return false;
    const auto length = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    if (length <= 0 || length > 4096) return false;
    bytes.resize(static_cast<size_t>(length) + 1);
    Sci_TextRangeFull range{{0, length}, bytes.data()};
    if (SendMessageW(view, SCI_GETTEXTRANGEFULL, 0, reinterpret_cast<LPARAM>(&range)) != length) return false;
    bytes.resize(static_cast<size_t>(length));
    return true;
}

static void reportViews() {
    int active = -1;
    if (!SendMessageW(host._nppHandle, NPPM_GETCURRENTSCINTILLA, 0, reinterpret_cast<LPARAM>(&active))) return;
    std::string primary, secondary;
    if (host._scintillaMainHandle == host._scintillaSecondHandle ||
        !readView(host._scintillaMainHandle, primary) || !readView(host._scintillaSecondHandle, secondary)) return;
    wchar_t path[32768];
    const auto length = GetEnvironmentVariableW(L"RNP_VIEW_TRACE", path, ARRAYSIZE(path));
    if (!length || length >= ARRAYSIZE(path)) return;
    FILE *output = nullptr;
    if (_wfopen_s(&output, path, L"ab") != 0) return;
    std::fprintf(output, "%d %zu %zu\n", active, primary.size(), secondary.size());
    std::fwrite(primary.data(), 1, primary.size(), output);
    std::fwrite(secondary.data(), 1, secondary.size(), output);
    std::fclose(output);
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Views"; }
FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {{L"Report parity views", reportViews}};
    *count = 1;
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
