#include <windows.h>
#include <cstdio>
#include <string>
#include "PluginInterface.h"
#include "Docking.h"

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
    std::string report =
        "\n<host active_ok=" + std::to_string(activeOk) +
        " active=" + std::to_string(active) +
        " view=" + std::to_string(currentView) +
        " lang_ok=" + std::to_string(langOk) +
        " lang=" + std::to_string(lang) +
        " line=" + std::to_string(line) +
        " column=" + std::to_string(column) + ">";
    report += "\nword=" + queryString(NPPM_GETCURRENTWORD);
    report += "\nline_text=" + queryString(NPPM_GETCURRENTLINESTR);
    report += "\npath=" + queryString(NPPM_GETFULLCURRENTPATH);
    report += "\ndir=" + queryString(NPPM_GETCURRENTDIRECTORY);
    report += "\nfile=" + queryString(NPPM_GETFILENAME);
    report += "\nname=" + queryString(NPPM_GETNAMEPART);
    report += "\next=" + queryString(NPPM_GETEXTPART);
    const auto currentBuffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
    const auto bufferFromPos = SendMessageW(host._nppHandle, NPPM_GETBUFFERIDFROMPOS, 0, 0);
    const auto posFromBuffer = SendMessageW(host._nppHandle, NPPM_GETPOSFROMBUFFERID,
                                            currentBuffer, 0);
    wchar_t bufferPath[32768] = {};
    const auto bufferPathLength = SendMessageW(host._nppHandle, NPPM_GETFULLPATHFROMBUFFERID,
                                               currentBuffer,
                                               reinterpret_cast<LPARAM>(bufferPath));
    const auto fullPath = queryString(NPPM_GETFULLCURRENTPATH);
    const bool sameBuffer = currentBuffer != 0 && currentBuffer == bufferFromPos;
    const bool samePath = bufferPathLength > 0 &&
                          toUtf8(bufferPath) == fullPath;
    const HWND fakeDialog = reinterpret_cast<HWND>(static_cast<uintptr_t>(0x1234));
    const auto addOne = SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 0,
                                    reinterpret_cast<LPARAM>(fakeDialog)) != 0;
    const auto addAgain = SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 0,
                                       reinterpret_cast<LPARAM>(fakeDialog)) == 0;
    const auto removeOne = SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 1,
                                        reinterpret_cast<LPARAM>(fakeDialog)) == 0;
    const auto removeAgain = SendMessageW(host._nppHandle, NPPM_MODELESSDIALOG, 1,
                                          reinterpret_cast<LPARAM>(fakeDialog)) != 0;
    std::wstring statusText = L"probe";
    const auto statusSet = SendMessageW(host._nppHandle, NPPM_SETSTATUSBAR, 0,
                                        reinterpret_cast<LPARAM>(statusText.c_str())) != 0;
    report += "\nbuffer=" + std::to_string(sameBuffer) + "," + std::to_string(samePath) +
              "," + std::to_string(static_cast<long long>(posFromBuffer >> 30) & 1) + "," +
              std::to_string(static_cast<int>(posFromBuffer & 0x3fffffff));
    report += "\nmodeless=" + std::to_string(addOne) + "," + std::to_string(addAgain) + "," +
              std::to_string(removeOne) + "," + std::to_string(removeAgain);
    report += "\nstatus=" + std::to_string(statusSet);
    report += "\nversion=" + std::to_string(
        static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETNPPVERSION, 0, 0))) +
        "," + std::to_string(
        static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETNPPVERSION, 1, 0)));
    report += "\nbookmark=" + std::to_string(
        static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETBOOKMARKID, 0, 0)));
    report += "\nmacro=" + std::to_string(
        static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETCURRENTMACROSTATUS, 0, 0)));
    // Only report the view-independent parts: the official host allocates a
    // second view at startup, while the synthetic bridge models one view.
    report += "\nnbopen=" +
        std::to_string(static_cast<long long>(
            SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 1))) + "," +
        std::to_string(static_cast<long long>(
            SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 2))) + "," +
        std::to_string(static_cast<long long>(
            SendMessageW(host._nppHandle, NPPM_GETNBOPENFILES, 0, 3)));
    report += "\ndocindex=" +
        std::to_string(static_cast<long long>(
            SendMessageW(host._nppHandle, NPPM_GETCURRENTDOCINDEX, 0, 0)));
    {
        const auto cmdLineLength = static_cast<size_t>(
            SendMessageW(host._nppHandle, NPPM_GETCURRENTCMDLINE, 0, 0));
        wchar_t cmdLineBuffer[2048] = {};
        const auto copied = static_cast<size_t>(
            SendMessageW(host._nppHandle, NPPM_GETCURRENTCMDLINE,
                         ARRAYSIZE(cmdLineBuffer),
                         reinterpret_cast<LPARAM>(cmdLineBuffer)));
        const auto shortCopy =
            SendMessageW(host._nppHandle, NPPM_GETCURRENTCMDLINE, 0,
                         reinterpret_cast<LPARAM>(cmdLineBuffer));
        const bool contract = copied == cmdLineLength &&
                              wcslen(cmdLineBuffer) == cmdLineLength &&
                              shortCopy == 0;
        report += "\ncmdline=" + std::to_string(contract ? 1 : 0);
    }
    {
        // Language metadata: buffer lang type get/set, user-language count,
        // language name/description copy and Windows version.
        const auto buffer = SendMessageW(host._nppHandle, NPPM_GETCURRENTBUFFERID, 0, 0);
        const auto langBefore = SendMessageW(host._nppHandle, NPPM_GETBUFFERLANGTYPE, buffer, 0);
        const auto setOk = SendMessageW(host._nppHandle, NPPM_SETBUFFERLANGTYPE, buffer, 81);
        const auto langAfter = SendMessageW(host._nppHandle, NPPM_GETBUFFERLANGTYPE, buffer, 0);
        const auto setInvalid = SendMessageW(host._nppHandle, NPPM_SETBUFFERLANGTYPE, buffer, 15);
        const auto setZero = SendMessageW(host._nppHandle, NPPM_GETBUFFERLANGTYPE, 0, 0);
        SendMessageW(host._nppHandle, NPPM_SETBUFFERLANGTYPE, buffer, langBefore);
        int userLangBase = -1;
        const auto userLangCount = SendMessageW(host._nppHandle, NPPM_GETNBUSERLANG, 0,
                                                reinterpret_cast<LPARAM>(&userLangBase));
        wchar_t nameBuf[128] = {};
        const auto nameLen = SendMessageW(host._nppHandle, NPPM_GETLANGUAGENAME, 81,
                                          reinterpret_cast<LPARAM>(nameBuf));
        wchar_t descBuf[256] = {};
        const auto descLen = SendMessageW(host._nppHandle, NPPM_GETLANGUAGEDESC, 81,
                                          reinterpret_cast<LPARAM>(descBuf));
        report += "\nlangs=" + std::to_string(langBefore) + "," + std::to_string(setOk) +
                  "," + std::to_string(langAfter) + "," + std::to_string(setInvalid) +
                  "," + std::to_string(setZero) + "," + std::to_string(userLangCount) +
                  "," + std::to_string(userLangBase) + "," + std::to_string(nameLen) +
                  "," + toUtf8(nameBuf) + "," + std::to_string(descLen) + "," +
                  toUtf8(descBuf);
        report += "\nwinver=" + std::to_string(
            static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETWINDOWSVERSION, 0, 0)));
        const auto fg = SendMessageW(host._nppHandle,
                                     NPPM_GETEDITORDEFAULTFOREGROUNDCOLOR, 0, 0);
        const auto bg = SendMessageW(host._nppHandle,
                                     NPPM_GETEDITORDEFAULTBACKGROUNDCOLOR, 0, 0);
        unsigned char shortcut[16] = {};
        const auto scInvalid = SendMessageW(host._nppHandle, NPPM_GETSHORTCUTBYCMDID, 0,
                                            reinterpret_cast<LPARAM>(shortcut));
        const auto scUnknown = SendMessageW(host._nppHandle, NPPM_GETSHORTCUTBYCMDID,
                                            0x7fffffff, reinterpret_cast<LPARAM>(shortcut));
        int sessionValid = -1;
        const auto sessionFiles = SendMessageW(host._nppHandle, NPPM_GETNBSESSIONFILES,
                                               reinterpret_cast<WPARAM>(&sessionValid),
                                               reinterpret_cast<LPARAM>(L"Z:\\rnp-missing-session.xml"));
        report += "\ncolors=" + std::to_string(static_cast<long long>(fg)) + "," +
                  std::to_string(static_cast<long long>(bg));
        report += "\nshortcut=" + std::to_string(scInvalid) + "," + std::to_string(scUnknown);
        report += "\nsession=" + std::to_string(sessionFiles) + "," +
                  std::to_string(sessionValid);
        const auto appDataAllowed = SendMessageW(host._nppHandle,
                                                 NPPM_GETAPPDATAPLUGINSALLOWED, 0, 0);
        const auto langFileLength = static_cast<size_t>(
            SendMessageW(host._nppHandle, NPPM_GETNATIVELANGFILENAME, 0, 0));
        char langFile[64] = {};
        const auto langFileCopied = static_cast<size_t>(
            SendMessageW(host._nppHandle, NPPM_GETNATIVELANGFILENAME,
                         ARRAYSIZE(langFile), reinterpret_cast<LPARAM>(langFile)));
        const auto langFileShort = SendMessageW(host._nppHandle,
                                                NPPM_GETNATIVELANGFILENAME, 4,
                                                reinterpret_cast<LPARAM>(langFile));
        const bool langFileContract = langFileCopied == langFileLength &&
                                      strlen(langFile) == langFileLength &&
                                      langFileShort == 0;
        report += "\nappdata=" + std::to_string(appDataAllowed ? 1 : 0);
        report += "\nnativeLang=" + std::string(toUtf8(std::wstring(langFile, langFile + langFileLength).c_str()));
        report += "\nnativeLangContract=" + std::to_string(langFileContract ? 1 : 0);
        // Visual chrome state: hide/show each bar and check the matching
        // hidden/shown query plus the returned previous state.
        const auto tabHide1 = SendMessageW(host._nppHandle, NPPM_HIDETABBAR, 0, 1);
        const auto tabHidden = SendMessageW(host._nppHandle, NPPM_ISTABBARHIDDEN, 0, 0);
        const auto tabHide2 = SendMessageW(host._nppHandle, NPPM_HIDETABBAR, 0, 0);
        const auto tabShown = SendMessageW(host._nppHandle, NPPM_ISTABBARHIDDEN, 0, 0);
        const auto toolHide1 = SendMessageW(host._nppHandle, NPPM_HIDETOOLBAR, 0, 1);
        const auto toolHidden = SendMessageW(host._nppHandle, NPPM_ISTOOLBARHIDDEN, 0, 0);
        const auto toolHide2 = SendMessageW(host._nppHandle, NPPM_HIDETOOLBAR, 0, 0);
        const auto toolShown = SendMessageW(host._nppHandle, NPPM_ISTOOLBARHIDDEN, 0, 0);
        const auto menuHide1 = SendMessageW(host._nppHandle, NPPM_HIDEMENU, 0, 1);
        const auto menuHidden = SendMessageW(host._nppHandle, NPPM_ISMENUHIDDEN, 0, 0);
        const auto menuHide2 = SendMessageW(host._nppHandle, NPPM_HIDEMENU, 0, 0);
        const auto menuShown = SendMessageW(host._nppHandle, NPPM_ISMENUHIDDEN, 0, 0);
        const auto statusHide1 = SendMessageW(host._nppHandle, NPPM_HIDESTATUSBAR, 0, 1);
        const auto statusHidden = SendMessageW(host._nppHandle, NPPM_ISSTATUSBARHIDDEN, 0, 0);
        const auto statusHide2 = SendMessageW(host._nppHandle, NPPM_HIDESTATUSBAR, 0, 0);
        const auto statusShown = SendMessageW(host._nppHandle, NPPM_ISSTATUSBARHIDDEN, 0, 0);
        const auto docShow = SendMessageW(host._nppHandle, NPPM_SHOWDOCLIST, 0, 1);
        const auto docShown = SendMessageW(host._nppHandle, NPPM_ISDOCLISTSHOWN, 0, 0);
        const auto docHide = SendMessageW(host._nppHandle, NPPM_SHOWDOCLIST, 0, 0);
        const auto docHidden = SendMessageW(host._nppHandle, NPPM_ISDOCLISTSHOWN, 0, 0);
        report += "\nchrome=" + std::to_string(tabHide1) + "," + std::to_string(tabHidden) + "," +
                  std::to_string(tabHide2) + "," + std::to_string(tabShown) + "," +
                  std::to_string(toolHide1) + "," + std::to_string(toolHidden) + "," +
                  std::to_string(toolHide2) + "," + std::to_string(toolShown) + "," +
                  std::to_string(menuHide1) + "," + std::to_string(menuHidden) + "," +
                  std::to_string(menuHide2) + "," + std::to_string(menuShown) + "," +
                  std::to_string(statusHide1) + "," + std::to_string(statusHidden) + "," +
                  std::to_string(statusHide2) + "," + std::to_string(statusShown);
        // The hide transition of the official Document List panel is not
        // synchronous (ISDOCLISTSHOWN can still report visible right after
        // hiding), so only the deterministic show transition is compared.
        report += "\ndoclist=" + std::to_string(docShow) + "," + std::to_string(docShown) + "," +
                  std::to_string(docHide);
        const auto langEncoding = SendMessageW(host._nppHandle,
                                               NPPM_GETCURRENTNATIVELANGENCODING, 0, 0);
        const auto autoIndent = SendMessageW(host._nppHandle, NPPM_ISAUTOINDENTON, 0, 0);
        const auto widthSetOk = SendMessageW(host._nppHandle, NPPM_SETLINENUMBERWIDTHMODE, 0, 1);
        const auto widthConstant = SendMessageW(host._nppHandle, NPPM_GETLINENUMBERWIDTHMODE, 0, 0);
        const auto widthSetBad = SendMessageW(host._nppHandle, NPPM_SETLINENUMBERWIDTHMODE, 0, 2);
        const auto widthSetBack = SendMessageW(host._nppHandle, NPPM_SETLINENUMBERWIDTHMODE, 0, 0);
        const auto widthDynamic = SendMessageW(host._nppHandle, NPPM_GETLINENUMBERWIDTHMODE, 0, 0);
        const auto cloudLen = SendMessageW(host._nppHandle, NPPM_GETSETTINGSONCLOUDPATH, 0, 0);
        const auto toolbarChoice = SendMessageW(host._nppHandle,
                                                NPPM_GETTOOLBARICONSETCHOICE, 0, 0);
        const auto darkMode = SendMessageW(host._nppHandle, NPPM_ISDARKMODEENABLED, 0, 0);
        const auto qualityBefore = SendMessageW(view, 2612, 0, 0);  // SCI_GETFONTQUALITY
        const auto smoothSet = SendMessageW(host._nppHandle, NPPM_SETSMOOTHFONT, 0, 1);
        const auto qualityAfter = SendMessageW(view, 2612, 0, 0);
        SendMessageW(host._nppHandle, NPPM_SETSMOOTHFONT, 0, 0);
        const auto qualityReset = SendMessageW(view, 2612, 0, 0);
        const auto borderSet = SendMessageW(host._nppHandle, NPPM_SETEDITORBORDEREDGE, 0, 1);
        const auto autoUpdate = SendMessageW(host._nppHandle, NPPM_DISABLEAUTOUPDATE, 0, 0);
        const auto removeShortcut = SendMessageW(host._nppHandle,
                                                 NPPM_REMOVESHORTCUTBYCMDID, 0, 0);
        const auto docPathOff = SendMessageW(host._nppHandle,
                                             NPPM_DOCLISTDISABLEPATHCOLUMN, 0, 1);
        const auto docExtOff = SendMessageW(host._nppHandle,
                                            NPPM_DOCLISTDISABLEEXTCOLUMN, 0, 1);
        SendMessageW(host._nppHandle, NPPM_DOCLISTDISABLEPATHCOLUMN, 0, 0);
        SendMessageW(host._nppHandle, NPPM_DOCLISTDISABLEEXTCOLUMN, 0, 0);
        struct DarkColors {
            COLORREF background, softerBackground, hotBackground, pureBackground,
                errorBackground, text, darkerText, disabledText, linkText, edge,
                hotEdge, disabledEdge;
        } darkColors{};
        // File switch/save/reload and docking host messages. The active
        // buffer is queried after the plugin's own edits so the save path is
        // exercised on modified bytes; restore the original bytes afterwards.
        wchar_t docPath[2048] = {};
        DWORD docPathLen = GetEnvironmentVariableW(L"RNP_HOST_METADATA_DOCUMENT",
            docPath, ARRAYSIZE(docPath));
        if (!docPathLen) {
            // Official runs have no env var; use the active document path.
            SendMessageW(host._nppHandle, NPPM_GETFULLCURRENTPATH,
                         ARRAYSIZE(docPath), reinterpret_cast<LPARAM>(docPath));
            docPathLen = wcslen(docPath);
        }
        const auto switchSame = docPathLen
            ? SendMessageW(host._nppHandle, NPPM_SWITCHTOFILE, 0,
                           reinterpret_cast<LPARAM>(docPath)) : -1;
        const auto switchMissing = SendMessageW(host._nppHandle, NPPM_SWITCHTOFILE, 0,
            reinterpret_cast<LPARAM>(L"Z:\\rnp-missing-file.txt"));
        const auto reloadSame = docPathLen
            ? SendMessageW(host._nppHandle, NPPM_RELOADFILE, 0,
                           reinterpret_cast<LPARAM>(docPath)) : -1;
        const auto reloadMissing = SendMessageW(host._nppHandle, NPPM_RELOADFILE, 0,
            reinterpret_cast<LPARAM>(L"Z:\\rnp-missing-file.txt"));
        const auto saveCurrent = SendMessageW(host._nppHandle, NPPM_SAVECURRENTFILE, 0, 0);
        const auto saveAll = SendMessageW(host._nppHandle, NPPM_SAVEALLFILES, 0, 0);
        const auto loadSessionMissing = SendMessageW(host._nppHandle, NPPM_LOADSESSION, 0,
            reinterpret_cast<LPARAM>(L"Z:\\rnp-missing-session.xml"));
        HWND panel = CreateWindowExW(0, L"STATIC", L"Parity Panel",
            WS_OVERLAPPED, 0, 0, 100, 40, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
        tTbData data{};
        data.hClient = panel;
        data.pszName = L"Parity Panel";
        data.dlgID = 9001;
        data.uMask = DWS_DF_CONT_LEFT;
        data.pszModuleName = L"ParityHost.dll";
        const auto visBefore = IsWindowVisible(panel) ? 1 : 0;
        const auto dmmRegister = SendMessageW(host._nppHandle, NPPM_DMMREGASDCKDLG, 0,
                                              reinterpret_cast<LPARAM>(&data));
        const auto visRegistered = IsWindowVisible(panel) ? 1 : 0;
        const auto dmmByName = SendMessageW(host._nppHandle, NPPM_DMMGETPLUGINHWNDBYNAME,
            reinterpret_cast<WPARAM>(L"Parity Panel"),
            reinterpret_cast<LPARAM>(L"ParityHost.dll"));
        // Also probe by module name alone. RNP_HOST_METADATA_MODULE is set to
        // the DLL file name by the harness (GetModuleHandle(NULL) would return
        // the host EXE, not this plugin DLL).
        wchar_t moduleEnv[128] = {};
        const DWORD moduleEnvLen = GetEnvironmentVariableW(L"RNP_HOST_METADATA_MODULE",
            moduleEnv, ARRAYSIZE(moduleEnv));
        const wchar_t *moduleBase = moduleEnvLen ? moduleEnv : L"ParityHost.dll";
        const auto dmmByNameModuleOnly = SendMessageW(host._nppHandle,
            NPPM_DMMGETPLUGINHWNDBYNAME, 0, reinterpret_cast<LPARAM>(moduleBase));
        const auto dmmMissing = SendMessageW(host._nppHandle, NPPM_DMMGETPLUGINHWNDBYNAME,
            reinterpret_cast<WPARAM>(L"Other Panel"),
            reinterpret_cast<LPARAM>(L"ParityHost.dll"));
        const auto dmmShow = SendMessageW(host._nppHandle, NPPM_DMMSHOW, 0,
                                          reinterpret_cast<LPARAM>(panel));
        const auto visShown = IsWindowVisible(panel) ? 1 : 0;
        const auto dmmHide = SendMessageW(host._nppHandle, NPPM_DMMHIDE, 0,
                                          reinterpret_cast<LPARAM>(panel));
        const auto visHidden = IsWindowVisible(panel) ? 1 : 0;
        const auto dmmUpdate = SendMessageW(host._nppHandle, NPPM_DMMUPDATEDISPINFO, 0,
                                            reinterpret_cast<LPARAM>(panel));
        const auto dmmViewOther = SendMessageW(host._nppHandle, NPPM_DMMVIEWOTHERTAB, 0,
                                               reinterpret_cast<LPARAM>(L"Parity Panel"));
        const auto visViewOther = IsWindowVisible(panel) ? 1 : 0;
        SendMessageW(host._nppHandle, NPPM_DMMHIDE, 0, reinterpret_cast<LPARAM>(panel));
        const auto visFinalHide = IsWindowVisible(panel) ? 1 : 0;
        if (panel) DestroyWindow(panel);
        report += "\nfileops=" + std::to_string(switchSame) + "," +
                  std::to_string(switchMissing) + "," + std::to_string(reloadSame) + "," +
                  std::to_string(reloadMissing) + "," + std::to_string(saveCurrent) + "," +
                  std::to_string(saveAll) + "," + std::to_string(loadSessionMissing);
        report += "\ndocking=" + std::to_string(dmmRegister) + "," +
                  std::to_string(dmmByName != 0 ? 1 : 0) + "," +
                  std::to_string(dmmByNameModuleOnly != 0 ? 1 : 0) + "," +
                  std::to_string(dmmMissing != 0 ? 1 : 0) + "," + std::to_string(dmmShow) +
                  "," + std::to_string(dmmHide) + "," + std::to_string(dmmUpdate) + "," +
                  std::to_string(dmmViewOther);
        report += "\ndockvis=" + std::to_string(visBefore) + "," +
                  std::to_string(visRegistered) + "," + std::to_string(visShown) + "," +
                  std::to_string(visHidden) + "," + std::to_string(visViewOther) + "," +
                  std::to_string(visFinalHide);
        const auto darkOk = SendMessageW(host._nppHandle, NPPM_GETDARKMODECOLORS,
                                         sizeof(DarkColors),
                                         reinterpret_cast<LPARAM>(&darkColors));
        const auto darkNull = SendMessageW(host._nppHandle, NPPM_GETDARKMODECOLORS,
                                           sizeof(DarkColors), 0);
        const auto darkBadSize = SendMessageW(host._nppHandle, NPPM_GETDARKMODECOLORS,
                                              4, reinterpret_cast<LPARAM>(&darkColors));
        report += "\ndark=" + std::to_string(darkOk) + "," + std::to_string(darkNull) + "," +
                  std::to_string(darkBadSize) + "," + std::to_string(darkColors.background) +
                  "," + std::to_string(darkColors.softerBackground) + "," +
                  std::to_string(darkColors.hotBackground) + "," +
                  std::to_string(darkColors.pureBackground) + "," +
                  std::to_string(darkColors.errorBackground) + "," +
                  std::to_string(darkColors.text) + "," + std::to_string(darkColors.darkerText) +
                  "," + std::to_string(darkColors.disabledText) + "," +
                  std::to_string(darkColors.linkText) + "," + std::to_string(darkColors.edge) +
                  "," + std::to_string(darkColors.hotEdge) + "," +
                  std::to_string(darkColors.disabledEdge);
        wchar_t sessionProbe[2048];
        const auto sessionFromFile = SendMessageW(host._nppHandle, NPPM_GETSESSIONFILES,
                                                  reinterpret_cast<WPARAM>(&sessionProbe),
                                                  reinterpret_cast<LPARAM>(L"Z:\\rnp-missing-session.xml"));
        const auto sessionEmpty = SendMessageW(host._nppHandle, NPPM_GETSESSIONFILES, 0, 0);
        report += "\nsessionfiles=" + std::to_string(sessionFromFile) + "," +
                  std::to_string(sessionEmpty);

        // Session save/readback: write a session for the active document
        // through NPPM_SAVESESSION, then read it back with NPPM_GETNBSESSIONFILES
        // and NPPM_GETSESSIONFILES and report the file bytes as hex.
        {
            wchar_t sessionPath[2048] = {};
            const DWORD sessionPathLen = GetEnvironmentVariableW(L"RNP_HOST_SESSION_FILE",
                sessionPath, ARRAYSIZE(sessionPath));
            wchar_t docPath[2048] = {};
            DWORD docPathLen2 = GetEnvironmentVariableW(L"RNP_HOST_METADATA_DOCUMENT",
                docPath, ARRAYSIZE(docPath));
            if (!docPathLen2) {
                SendMessageW(host._nppHandle, NPPM_GETFULLCURRENTPATH,
                             ARRAYSIZE(docPath), reinterpret_cast<LPARAM>(docPath));
                docPathLen2 = wcslen(docPath);
            }
            if (sessionPathLen && docPathLen2) {
                wchar_t *files[1] = { docPath };
                sessionInfo si{};
                si.sessionFilePathName = sessionPath;
                si.nbFile = 1;
                si.files = files;
                const auto saved = SendMessageW(host._nppHandle, NPPM_SAVESESSION, 0,
                                                reinterpret_cast<LPARAM>(&si));
                BOOL valid = FALSE;
                const auto sessionCount = SendMessageW(host._nppHandle,
                    NPPM_GETNBSESSIONFILES, reinterpret_cast<WPARAM>(&valid),
                    reinterpret_cast<LPARAM>(sessionPath));
                std::wstring out0(2048, L'\0'), out1(2048, L'\0');
                wchar_t *outFiles[2] = { &out0[0], &out1[0] };
                const auto gotFiles = SendMessageW(host._nppHandle, NPPM_GETSESSIONFILES,
                    reinterpret_cast<WPARAM>(outFiles), reinterpret_cast<LPARAM>(sessionPath));
                out0.resize(wcslen(out0.c_str()));
                out1.resize(wcslen(out1.c_str()));
                std::string xml;
                {
                    const HANDLE handle = CreateFileW(sessionPath, GENERIC_READ,
                        FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
                    if (handle != INVALID_HANDLE_VALUE) {
                        char buffer[4096];
                        DWORD got = 0;
                        while (ReadFile(handle, buffer, sizeof(buffer), &got, nullptr) && got) {
                            xml.append(buffer, got);
                        }
                        CloseHandle(handle);
                    }
                }
                // Deterministic projection of the TinyXML session layout:
                // exact declaration, CRLF separators, element order and the
                // document's filename attribute.
                std::wstring escapedPath;
                for (const wchar_t *p = docPath; *p; ++p) {
                    const wchar_t c = *p;
                    if (c == L'&') escapedPath += L"&amp;";
                    else if (c == L'<') escapedPath += L"&lt;";
                    else if (c == L'>') escapedPath += L"&gt;";
                    else if (c == L'"') escapedPath += L"&quot;";
                    else if (c == L'\'') escapedPath += L"&apos;";
                    else if (c < 32 || c > 126) {
                        wchar_t buf[16] = {};
                        swprintf_s(buf, ARRAYSIZE(buf), L"&#x%04X;", static_cast<unsigned int>(c & 0xffff));
                        escapedPath += buf;
                    } else escapedPath.push_back(c);
                }
                const bool shape =
                    xml.rfind("<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\r\n<NotepadPlus>\r\n", 0) == 0 &&
                    xml.find("    <Session activeView=\"0\">\r\n") != std::string::npos &&
                    xml.find("        <mainView activeIndex=\"0\">\r\n") != std::string::npos &&
                    xml.find("        <subView activeIndex=\"0\" />\r\n") != std::string::npos &&
                    xml.find("    </Session>\r\n</NotepadPlus>\r\n") != std::string::npos &&
                    xml.find("filename=\"" + toUtf8(escapedPath.c_str()) + "\"") != std::string::npos &&
                    xml.find("<File firstVisibleLine=\"") != std::string::npos;
                report += "\nsessionwrite=" + std::to_string(saved != 0 ? 1 : 0) + "," +
                          std::to_string(sessionCount) + "," + std::to_string(valid ? 1 : 0) +
                          "," + std::to_string(gotFiles != 0 ? 1 : 0) + "," +
                          toUtf8(out0.c_str()) + "," + toUtf8(out1.c_str());
                report += "\nsessionshape=" + std::to_string(shape ? 1 : 0);
            }
        }
        {
            wchar_t currentSessionPath[2048] = {};
            const DWORD currentSessionLen = GetEnvironmentVariableW(
                L"RNP_HOST_CURRENT_SESSION_FILE", currentSessionPath,
                ARRAYSIZE(currentSessionPath));
            if (currentSessionLen) {
                const auto savedCurrent = SendMessageW(host._nppHandle,
                    NPPM_SAVECURRENTSESSION, 0, reinterpret_cast<LPARAM>(currentSessionPath));
                BOOL validCurrent = FALSE;
                const auto countCurrent = SendMessageW(host._nppHandle,
                    NPPM_GETNBSESSIONFILES, reinterpret_cast<WPARAM>(&validCurrent),
                    reinterpret_cast<LPARAM>(currentSessionPath));
                std::wstring firstOut(2048, L'\0'), secondOut(2048, L'\0');
                wchar_t *currentOut[4] = { &firstOut[0], &secondOut[0], &firstOut[0], &secondOut[0] };
                const auto gotCurrent = SendMessageW(host._nppHandle, NPPM_GETSESSIONFILES,
                    reinterpret_cast<WPARAM>(currentOut),
                    reinterpret_cast<LPARAM>(currentSessionPath));
                firstOut.resize(wcslen(firstOut.c_str()));
                secondOut.resize(wcslen(secondOut.c_str()));
                const bool hasDoc =
                    toUtf8(firstOut.c_str()).find("mixed-eol.txt") != std::string::npos ||
                    toUtf8(secondOut.c_str()).find("mixed-eol.txt") != std::string::npos;
                report += "\ncurrentsession=" + std::to_string(savedCurrent != 0 ? 1 : 0) +
                          "," + std::to_string(countCurrent) + "," +
                          std::to_string(validCurrent ? 1 : 0) + "," +
                          std::to_string(gotCurrent != 0 ? 1 : 0) + "," +
                          std::to_string(hasDoc ? 1 : 0);
            }
        }
        report += "\nconf2=" + std::to_string(qualityBefore) + "," + std::to_string(smoothSet) +
                  "," + std::to_string(qualityAfter) + "," + std::to_string(qualityReset) + "," +
                  std::to_string(borderSet) + "," + std::to_string(autoUpdate) + "," +
                  std::to_string(removeShortcut) + "," + std::to_string(docPathOff) + "," +
                  std::to_string(docExtOff);
        report += "\nconf=" + std::to_string(langEncoding) + "," + std::to_string(autoIndent) +
                  "," + std::to_string(widthSetOk) + "," + std::to_string(widthConstant) + "," +
                  std::to_string(widthSetBad) + "," + std::to_string(widthSetBack) + "," +
                  std::to_string(widthDynamic) + "," + std::to_string(cloudLen) + "," +
                  std::to_string(toolbarChoice) + "," + std::to_string(darkMode);
    }
    report += "\ntabcolor=" + std::to_string(
        static_cast<long long>(SendMessageW(host._nppHandle, NPPM_GETTABCOLORID, 0, 0)));
    report += "\nmodify=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETMODIFY, 0, 0)));
    report += "\ntabwidth=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETTABWIDTH, 0, 0)));
    report += "\nusetabs=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETUSETABS, 0, 0)));
    report += "\nindent=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETINDENT, 0, 0)));
    report += "\ncodepage=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETCODEPAGE, 0, 0)));
    report += "\nwrapmode=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETWRAPMODE, 0, 0)));
    report += "\nfirstline=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETFIRSTVISIBLELINE, 0, 0)));
    const auto caret = SendMessageW(view, SCI_GETCURRENTPOS, 0, 0);
    report += "\nlinepos=" + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_LINEFROMPOSITION, caret, 0))) +
        "," + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_POSITIONFROMLINE,
            SendMessageW(view, SCI_LINEFROMPOSITION, caret, 0), 0))) +
        "," + std::to_string(
        static_cast<long long>(SendMessageW(view, SCI_GETCHARAT, caret, 0)));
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
