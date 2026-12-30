#include <windows.h>
#include <string>
#include "PluginInterface.h"

static NppData host;

static void wrapSelection() {
    const auto size = SendMessageW(host._scintillaMainHandle, SCI_GETSELTEXT, 0, 0);
    if (size <= 0) return;
    std::string selected(static_cast<size_t>(size) + 1, '\0');
    SendMessageW(host._scintillaMainHandle, SCI_GETSELTEXT, 0,
                 reinterpret_cast<LPARAM>(selected.data()));
    const std::string replacement = "[" + std::string(selected.c_str()) + "]";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>(replacement.c_str()));
}

void setInfo(NppData data) { host = data; }
const wchar_t *getName() { return L"Parity Selection"; }
static void insertAtCaret() {
    const auto caret = SendMessageW(host._scintillaMainHandle, SCI_GETCURRENTPOS, 0, 0);
    SendMessageW(host._scintillaMainHandle, SCI_INSERTTEXT, caret,
                 reinterpret_cast<LPARAM>("<caret>"));
}
static void reportDocumentLines() {
    const auto view = host._scintillaMainHandle;
    const auto bytes = SendMessageW(view, SCI_GETLENGTH, 0, 0);
    const auto lines = SendMessageW(view, SCI_GETLINECOUNT, 0, 0);
    std::string report = "\n<lines " + std::to_string(bytes) + " " + std::to_string(lines) + ">";
    for (WPARAM line = 0; line < 3; ++line) {
        const auto size = SendMessageW(view, SCI_GETLINE, line, 0);
        if (size < 0 || size > 4096) return;
        std::string buffer(static_cast<size_t>(size) + 1, '\0');
        if (SendMessageW(view, SCI_GETLINE, line, reinterpret_cast<LPARAM>(buffer.data())) != size) return;
        report.append(buffer.data(), static_cast<size_t>(size));
    }
    SendMessageW(view, SCI_APPENDTEXT, report.size(), reinterpret_cast<LPARAM>(report.data()));
}

static void seedCaseSort() {
    // ASCII initials distinguish the sort orders independently of CRT locale.
    const char text[] = "Beta \xCE\x92\r\nalpha \xCE\xB1";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}

static void seedCaseSortDescending() {
    const char text[] = "alpha \xCE\xB1\r\nBeta \xCE\x92";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}

static void seedIntegerSort() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("10\r\n-2\r\n2\r\n-12\r\n100"));
}

static void seedDecimalSort() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("10.5\r\n-2.5\r\n2.05\r\n-10.25\r\n0.125"));
}

static void seedDecimalCommaSort() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("10,5\r\n-2,5\r\n2,05\r\n-10,25\r\n0,125"));
}

static void seedProperCase() {
    const char text[] = "mIXed dON\xE2\x80\x99" "T \xCE\xB1" "LPHA";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}

static void seedSentenceCase() {
    const char text[] = "hELLO. \xCE\xB1" "LPHA and i aRE HERE.\r\n\r\nnEXT lINE";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}

static void seedStreamUncomment() {
    const char text[] = "/* \xCE\xB1" "lpha */";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}

static void seedLineComment() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("  // keep"));
}
static void seedLocaleSort() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("b\r\nA\r\nitem10\r\nitem2"));
}
static void seedLocaleBoundary() {
    // Case, symbols, diacritics and digit runs exercise the real locale
    // collation path (LINGUISTIC_IGNORECASE + SORT_DIGITSASNUMBERS).
    const char text[] = "item2\r\nitem10\r\nA\r\n_under\r\n\xC3\xA9" "clair\r\neclair\r\n09\r\n9";
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0, reinterpret_cast<LPARAM>(text));
}
static void seedColumnMode() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("abcd\r\nefgh\r\nijkl"));
}
static void seedColumnBoundary() {
    SendMessageW(host._scintillaMainHandle, SCI_REPLACESEL, 0,
                 reinterpret_cast<LPARAM>("abcdef\r\nxy\r\n\r\nklmnop"));
}

FuncItem *getFuncsArray(int *count) {
    static FuncItem commands[] = {
        {L"Wrap parity selection", wrapSelection},
        {L"Insert parity marker at caret", insertAtCaret},
        {L"Report parity document lines", reportDocumentLines},
        {L"Seed parity case sort", seedCaseSort},
        {L"Seed parity descending case sort", seedCaseSortDescending},
        {L"Seed parity integer sort", seedIntegerSort},
        {L"Seed parity decimal sort", seedDecimalSort},
        {L"Seed parity comma decimal sort", seedDecimalCommaSort},
        {L"Seed parity proper case", seedProperCase},
        {L"Seed parity sentence case", seedSentenceCase},
        {L"Seed parity stream uncomment", seedStreamUncomment},
        {L"Seed parity line comment", seedLineComment},
        {L"Seed parity locale sort", seedLocaleSort},
        {L"Seed parity locale boundary", seedLocaleBoundary},
        {L"Seed parity column mode", seedColumnMode},
        {L"Seed parity column boundary", seedColumnBoundary},
    };
    *count = sizeof(commands) / sizeof(commands[0]);
    return commands;
}
void beNotified(SCNotification *) {}
LRESULT messageProc(UINT, WPARAM, LPARAM) { return TRUE; }
BOOL isUnicode() { return TRUE; }
