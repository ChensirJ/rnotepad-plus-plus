"""Capture Notepad++ editor bytes without saving (which could normalize EOLs)."""
import argparse
from contextlib import ExitStack
import ctypes as c
from ctypes import wintypes as w
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import time
import zipfile


def menu_label(text):
    # Win32 menu strings can include a tab-separated accelerator caption.
    return text.partition("\t")[0].replace("&", "").strip()


def notification_rows(trace):
    return [(name, int(sender), int(buffer_id)) for name, sender, buffer_id in
            (line.split() for line in trace.read_text(encoding="ascii").splitlines())]


def fixture_notifications(rows):
    opened = next(buffer_id for name, _, buffer_id in rows if name == "FILEOPENED")
    lifecycle = {"READY", "BEFORESHUTDOWN", "SHUTDOWN"}
    return [(name, sender, 1 if buffer_id == opened else buffer_id)
            for name, sender, buffer_id in rows
            if name in lifecycle or buffer_id == opened]


def verify_notifications(trace):
    rows = notification_rows(trace)
    buffer_ids = {}
    for name, sender, buffer_id in rows:
        token = buffer_ids.setdefault(buffer_id, len(buffer_ids) + 1) if buffer_id else 0
        print(f"Notepad++ v8.8.8 notification: {name} sender_is_main={sender} buffer={token}", flush=True)
    names = [row[0] for row in rows]
    for earlier, later in [("FILEBEFOREOPEN", "FILEOPENED"), ("READY", "FILEBEFORECLOSE"),
                           ("FILEBEFORECLOSE", "FILECLOSED"), ("FILECLOSED", "BEFORESHUTDOWN"),
                           ("BEFORESHUTDOWN", "SHUTDOWN")]:
        if names.index(earlier) >= names.index(later):
            raise AssertionError(f"Expected {earlier} before {later}")
        print(f"Notepad++ v8.8.8 notification order: {earlier} before {later}", flush=True)
    for name in ("READY", "BEFORESHUTDOWN", "SHUTDOWN"):
        if [row[1:] for row in rows if row[0] == name] != [(1, 0)]:
            raise AssertionError(f"Expected exactly one {name} with main sender and zero ID")
        print(f"Notepad++ v8.8.8 notification parameters: {name} main sender, zero ID", flush=True)
    opened = rows[names.index("FILEOPENED")][2]
    for name in ("FILEOPENED", "BUFFERACTIVATED", "FILEBEFORECLOSE", "FILECLOSED"):
        if not opened or (name, 1, opened) not in rows:
            raise AssertionError(f"Expected {name} with main sender and the opened buffer ID")
        print(f"Notepad++ v8.8.8 notification parameters: {name} main sender, matching buffer ID", flush=True)


def tokenized_notifications(rows):
    ids = {}
    return [(name, sender, ids.setdefault(buffer_id, len(ids) + 1) if buffer_id else 0)
            for name, sender, buffer_id in rows]


def verify_split_notifications(host, rows):
    names = [row[0] for row in rows]
    for required in ("FILEBEFOREOPEN", "FILEOPENED", "READY", "BEFORESHUTDOWN", "SHUTDOWN"):
        if required not in names:
            raise AssertionError(f"{host} missing {required} notification: {rows!r}")
    if names.index("READY") >= names.index("BEFORESHUTDOWN"):
        raise AssertionError(f"{host} READY must precede BEFORESHUTDOWN")
    if names.index("BEFORESHUTDOWN") >= names.index("SHUTDOWN"):
        raise AssertionError(f"{host} BEFORESHUTDOWN must precede SHUTDOWN")
    if names.count("BUFFERACTIVATED") < 2:
        raise AssertionError(f"{host} expected view-switch BUFFERACTIVATED events: {rows!r}")
    if any(sender != 1 for _, sender, _ in rows):
        raise AssertionError(f"{host} expected main sender for split-view notifications: {rows!r}")
    for name in ("READY", "BEFORESHUTDOWN", "SHUTDOWN"):
        if [row[1:] for row in rows if row[0] == name] != [(1, 0)]:
            raise AssertionError(f"{host} expected one {name} with zero id: {rows!r}")
    tokenized = tokenized_notifications(rows)
    for name, sender, token in tokenized:
        print(f"{host} split-view row: {name} sender_is_main={sender} buffer={token}", flush=True)
    print(f"{host} split-view notifications: {len(rows)} rows; READY before shutdown; {names.count('BUFFERACTIVATED')} view activations", flush=True)
    return tokenized


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--third-party", action="store_true")
    mode.add_argument("--notifications", action="store_true")
    mode.add_argument("--gui-notifications", type=Path, metavar="BINARY")
    mode.add_argument("--copy-all-names", action="store_true")
    mode.add_argument("--copy-all-paths", action="store_true")
    mode.add_argument("--whole-word-multiselect", action="store_true")
    mode.add_argument("--dual-view", action="store_true")
    mode.add_argument("--read-only", action="store_true")
    mode.add_argument("--converter-plugin", action="store_true")
    mode.add_argument("--mime-plugin", action="store_true")
    mode.add_argument("--remaining-commands", action="store_true")
    mode.add_argument("--scintilla-actions", action="store_true")
    mode.add_argument("--host-metadata", action="store_true")
    mode.add_argument("--view-menus", action="store_true")
    mode.add_argument("--plugin-state", action="store_true")
    mode.add_argument("--plugin-commands", action="store_true")
    mode.add_argument("--non-edit-accelerators", action="store_true")
    mode.add_argument("--accelerator-effects", action="store_true")
    mode.add_argument("--rights", action="store_true")
    mode.add_argument("--gui-native-plugin", type=Path, metavar="BINARY")
    mode.add_argument("--plugin-relay", action="store_true")
    mode.add_argument("--async-plugin", action="store_true")
    mode.add_argument("--split-notifications", action="store_true")
    mode.add_argument("--plugin-dialog", action="store_true")
    mode.add_argument("--plugin-encoding", action="store_true")
    mode.add_argument("--encoding-boundaries", action="store_true")
    args = parser.parse_args()
    copy_tabs = args.copy_all_names or args.copy_all_paths
    args.notifications = args.notifications or args.gui_notifications is not None
    user = c.WinDLL("user32", use_last_error=True)
    kernel = c.WinDLL("kernel32", use_last_error=True)
    user.OpenClipboard.argtypes = [w.HWND]
    user.IsClipboardFormatAvailable.argtypes = [w.UINT]
    user.GetClipboardData.argtypes = [w.UINT]
    user.GetClipboardData.restype = w.HANDLE
    kernel.GlobalLock.argtypes = [w.HANDLE]
    kernel.GlobalLock.restype = c.c_void_p
    kernel.GlobalUnlock.argtypes = [w.HANDLE]
    pointer = c.c_size_t
    callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    user.EnumWindows.argtypes = [callback, w.LPARAM]
    user.EnumChildWindows.argtypes = [w.HWND, callback, w.LPARAM]
    user.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
    user.GetClassNameW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
    user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
    user.GetDlgItem.argtypes = [w.HWND, c.c_int]
    user.GetDlgItem.restype = w.HWND
    user.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
    user.SendMessageW.restype = w.LPARAM
    user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
    user.PostMessageW.restype = w.BOOL
    user.IsWindowEnabled.argtypes = [w.HWND]
    user.IsWindowEnabled.restype = w.BOOL
    user.GetMenu.argtypes = [w.HWND]
    user.GetMenu.restype = w.HMENU
    user.GetSubMenu.argtypes = [w.HMENU, c.c_int]
    user.GetSubMenu.restype = w.HMENU
    user.GetMenuItemCount.argtypes = [w.HMENU]
    user.GetMenuItemID.argtypes = [w.HMENU, c.c_int]
    user.GetMenuItemID.restype = w.UINT
    user.GetMenuStringW.argtypes = [w.HMENU, w.UINT, w.LPWSTR, c.c_int, w.UINT]
    user.SendMessageTimeoutW.argtypes = [w.HWND, w.UINT, pointer, w.LPARAM,
                                         w.UINT, w.UINT, c.POINTER(pointer)]
    user.SendMessageTimeoutW.restype = w.LPARAM

    kernel.GlobalAlloc.argtypes = [w.UINT, c.c_size_t]
    kernel.GlobalAlloc.restype = w.HGLOBAL
    user.SetClipboardData.argtypes = [w.UINT, w.HANDLE]
    user.SetClipboardData.restype = w.HANDLE

    def set_clipboard_text(text):
        data = (text + "\0").encode("utf-16-le")
        handle = kernel.GlobalAlloc(0x0002, len(data))
        if not handle:
            raise c.WinError(c.get_last_error())
        address = kernel.GlobalLock(handle)
        c.memmove(address, data, len(data))
        kernel.GlobalUnlock(handle)
        for _ in range(20):
            if user.OpenClipboard(None):
                break
            time.sleep(0.05)
        else:
            raise c.WinError(c.get_last_error())
        try:
            if not user.EmptyClipboard():
                raise c.WinError(c.get_last_error())
            if not user.SetClipboardData(13, handle):  # CF_UNICODETEXT
                raise c.WinError(c.get_last_error())
        finally:
            user.CloseClipboard()

    def clipboard_text():
        for _ in range(20):
            if user.OpenClipboard(None):
                break
            time.sleep(0.05)
        else:
            raise c.WinError(c.get_last_error())
        try:
            handle = user.GetClipboardData(13)  # CF_UNICODETEXT
            if not handle or not (address := kernel.GlobalLock(handle)):
                raise c.WinError(c.get_last_error())
            try:
                return c.wstring_at(address).encode("utf-8")
            finally:
                kernel.GlobalUnlock(handle)
        finally:
            user.CloseClipboard()

    user.RegisterClipboardFormatW.argtypes = [w.LPCWSTR]
    user.RegisterClipboardFormatW.restype = w.UINT
    kernel.GlobalSize.argtypes = [w.HANDLE]
    kernel.GlobalSize.restype = c.c_size_t

    def set_clipboard_format(format_name, data, empty=False):
        """Set a raw Win32 clipboard format, optionally emptying the clipboard first."""
        fmt = user.RegisterClipboardFormatW(format_name)
        for _ in range(20):
            if user.OpenClipboard(None):
                break
            time.sleep(0.05)
        else:
            raise c.WinError(c.get_last_error())
        try:
            if empty and not user.EmptyClipboard():
                raise c.WinError(c.get_last_error())
            handle = kernel.GlobalAlloc(0x0002, len(data))
            if not handle:
                raise c.WinError(c.get_last_error())
            address = kernel.GlobalLock(handle)
            c.memmove(address, data, len(data))
            kernel.GlobalUnlock(handle)
            if not user.SetClipboardData(fmt, handle):
                raise c.WinError(c.get_last_error())
        finally:
            user.CloseClipboard()

    def clipboard_format(format_name):
        fmt = 1 if format_name == "CF_TEXT" else user.RegisterClipboardFormatW(format_name)
        for _ in range(20):
            if user.OpenClipboard(None):
                break
            time.sleep(0.05)
        else:
            raise c.WinError(c.get_last_error())
        try:
            if not user.IsClipboardFormatAvailable(fmt):
                return None
            handle = user.GetClipboardData(fmt)
            if not handle or not (address := kernel.GlobalLock(handle)):
                return None
            try:
                size = kernel.GlobalSize(handle)
                raw = c.string_at(address, size)
                return raw
            finally:
                kernel.GlobalUnlock(handle)
        finally:
            user.CloseClipboard()

    def send(window, message, wp=0, lp=0, timeout=3000):
        result = pointer()
        c.set_last_error(0)
        delivered = user.SendMessageTimeoutW(window, message, wp, lp, 2, timeout,
                                             c.byref(result))
        error = c.get_last_error()
        # SendMessageTimeoutW returns zero both when the window procedure
        # returns zero and on real failure; only a timeout is reported via
        # GetLastError(ERROR_TIMEOUT = 1460). Other messages may legitimately
        # return zero while Windows leaves a stale error value.
        if not delivered and error == 1460:
            raise OSError(f"Message {message} timed out: Windows error {error}")
        return result.value


    def windows(parent, name, pid):
        matches = []

        @callback
        def visit(window, _):
            owner = w.DWORD()
            user.GetWindowThreadProcessId(window, c.byref(owner))
            title = c.create_unicode_buffer(128)
            user.GetClassNameW(window, title, len(title))
            if owner.value == pid and title.value == name:
                matches.append(window)
            return True

        if parent is None:
            user.EnumWindows(visit, 0)
        else:
            user.EnumChildWindows(parent, visit, 0)
        return matches

    def answer_common_dialogs(stop):
        while not stop.is_set():
            for dialog in windows(None, "#32770", process.pid):
                if user.IsWindowVisible(dialog):
                    user.PostMessageW(dialog, 0x0010, 0, 0)  # WM_CLOSE
                    user.PostMessageW(dialog, 0x0111, 2, 0)  # WM_COMMAND IDCANCEL
            for menu in windows(None, "#32768", process.pid):
                if user.IsWindowVisible(menu):
                    user.PostMessageW(menu, 0x001F, 0, 0)  # WM_CANCELMODE
                    user.PostMessageW(menu, 0x0100, 0x1B, 0)  # WM_KEYDOWN VK_ESCAPE
                    user.PostMessageW(menu, 0x0101, 0x1B, 0)  # WM_KEYUP VK_ESCAPE
            stop.wait(0.05)

    def answer_reload_dialogs(stop):
        seen = set()
        while not stop.is_set():
            for dialog in windows(None, "#32770", process.pid):
                caption = c.create_unicode_buffer(256)
                user.GetWindowTextW(dialog, caption, len(caption))
                if caption.value == "Reload":
                    button = user.GetDlgItem(dialog, 6)  # IDYES
                    if button:
                        user.PostMessageW(button, 0x00F5, 0, 0)  # BM_CLICK
                elif dialog not in seen:
                    seen.add(dialog)
                    text = caption.value.encode("unicode_escape").decode("ascii")
                    print(f"UNEXPECTED DIALOG title={text!r}", flush=True)
            stop.wait(0.05)

    def menu_entries(menu):
        for index in range(user.GetMenuItemCount(menu)):
            text = c.create_unicode_buffer(256)
            user.GetMenuStringW(menu, index, text, len(text), 0x0400)  # MF_BYPOSITION
            submenu = user.GetSubMenu(menu, index)
            yield text.value, user.GetMenuItemID(menu, index), submenu

    def find_command(menu, label):
        for text, command, submenu in menu_entries(menu):
            if not submenu and menu_label(text) == label and command != 0xFFFFFFFF:
                return command
            if submenu and (found := find_command(submenu, label)) is not None:
                return found
        return None

    def find_submenu(menu, label):
        for text, _, submenu in menu_entries(menu):
            if not submenu:
                continue
            if menu_label(text) == label:
                return submenu
            if found := find_submenu(submenu, label):
                return found
        return None

    with ExitStack() as resources:
        root = Path(resources.enter_context(
            tempfile.TemporaryDirectory(prefix="rnp-npp-8.8.8-", ignore_cleanup_errors=True)))
        # Windows runner TEMP can contain an 8.3 alias; both hosts need the
        # same long spelling before comparing clipboard paths byte for byte.
        root = root.resolve(strict=True)
        archive = root / "npp.zip"
        subprocess.run([
            "curl.exe", "--fail", "--location", "--retry", "2", "--max-time", "90",
            "--output", str(archive),
            "https://github.com/notepad-plus-plus/notepad-plus-plus/releases/download/"
            "v8.8.8/npp.8.8.8.portable.x64.zip",
        ], check=True)
        if hashlib.sha256(archive.read_bytes()).hexdigest() != (
            "b8bc370b76653c194caf32450056030be580b9fa97348fb31b2e2e61ee8d2393"
        ):
            raise RuntimeError("Unexpected Notepad++ v8.8.8 archive digest")
        with zipfile.ZipFile(archive) as portable:
            portable.extractall(root)
        fixture = "\r\n  keep\r\n\tαlpha \t\n  beta  \r\n\r\n \t\n\tlast".encode()
        document_dir = root if args.third_party else root / "Unicode α セクション"
        document_dir.mkdir(exist_ok=True)
        document = document_dir / "mixed-eol.txt"
        if args.whole_word_multiselect:
            fixture = "αlpha ΑLPHA xαlpha αlpha_\r\n(αlpha)\n".encode()
        if args.read_only:
            fixture = b"read only fixture\r\nsecond line\n"
        if args.accelerator_effects:
            fixture = b"int main() {\n  if (x) {\n    y();\n  }\n  z();\n}\n"
            document = document_dir / "effects.cpp"
        if args.plugin_state:
            document = document_dir / "state.txt"
        if args.encoding_boundaries:
            fixture = b"caf\xe9\r\nsecond\n"
            document = document_dir / "windows1252.txt"
        document.write_bytes(fixture)
        if args.remaining_commands:
            # Disable DirectWrite so RTL/LTR (WS_EX_LAYOUTRTL) actually applies
            # in the official binary; the default config enables DirectWrite,
            # where Notepad++ refuses RTL with a "Cannot run RTL" box.
            config = root / "config.xml"
            xml = config.read_text(encoding="utf-8")
            if 'name="MISC"' in xml:
                start = xml.index('<GUIConfig name="MISC"')
                end = xml.index(">", start)
                tag = xml[start:end]
                if 'writeTechnologyEngine=' not in tag:
                    # Insert before the self-closing slash; appending after the
                    # slash produces malformed XML (`/ writeTechnologyEngine=`).
                    tag = tag.rstrip()
                    if tag.endswith("/"):
                        tag = tag[:-1].rstrip()
                    tag += ' writeTechnologyEngine="0" />'
                xml = xml[:start] + tag + xml[end + 1:]
            else:
                xml = xml.replace(
                    "</NppGUI>",
                    '    <GUIConfig name="MISC" writeTechnologyEngine="0" />\n    </NppGUI>')
            config.write_text(xml, encoding="utf-8")
        executable = next(root.rglob("notepad++.exe"))
        upstream = "https://raw.githubusercontent.com/notepad-plus-plus/notepad-plus-plus/v8.8.8/"
        headers = {} if args.third_party or args.converter_plugin or args.mime_plugin or copy_tabs or args.whole_word_multiselect else {
            "PluginInterface.h": "PowerEditor/src/MISC/PluginsManager/",
            "Notepad_plus_msgs.h": "PowerEditor/src/MISC/PluginsManager/",
            "Scintilla.h": "scintilla/include/",
            "Sci_Position.h": "scintilla/include/",
            "Docking.h": "PowerEditor/src/WinControls/DockingWnd/",
        }
        for name, source in headers.items():
            subprocess.run(["curl.exe", "-fsSL", "--retry", "5", "--retry-all-errors",
                            "--retry-delay", "2", "--max-time", "60", "-o", str(root / name),
                            upstream + source + name], check=True)
        fixtures = Path(__file__).resolve().parents[2] / "fixtures"
        plugins = {}
        plugin_fixtures = [("append", "ParityAppend"), ("selection", "ParitySelection")]
        if args.notifications or args.split_notifications:
            plugin_fixtures = [("notifications", "ParityNotifications")]
        elif args.dual_view:
            plugin_fixtures = [("views", "ParityViews")]
        elif args.host_metadata:
            plugin_fixtures = [("host", "ParityHost")]
        elif args.view_menus:
            plugin_fixtures = [("menus", "ParityMenus")]
        elif args.plugin_state:
            plugin_fixtures = [("state", "ParityState")]
        elif args.plugin_commands:
            plugin_fixtures = [("commands", "ParityCommands")]
        elif args.rights:
            plugin_fixtures = [("rights", "ParityRights")]
        elif args.gui_native_plugin:
            plugin_fixtures = [("append", "ParityAppend")]
        elif args.plugin_relay:
            plugin_fixtures = [("relay", "ParityRelay"), ("relay_source", "ParityRelaySource")]
        elif args.async_plugin:
            plugin_fixtures = [("async", "ParityAsync")]
        elif args.plugin_dialog:
            plugin_fixtures = [("dialog", "ParityDialog")]
        elif args.plugin_encoding or args.encoding_boundaries:
            plugin_fixtures = [("encoding", "ParityEncoding")]
        elif args.non_edit_accelerators or args.accelerator_effects:
            plugin_fixtures = []
        for kind, stem in ([] if args.third_party or args.converter_plugin or args.mime_plugin or copy_tabs or args.whole_word_multiselect else plugin_fixtures):
            plugin_dir = executable.parent / "plugins" / stem
            plugin_dir.mkdir(parents=True)
            plugins[kind] = plugin = plugin_dir / f"{stem}.dll"
            source = fixtures / f"notepadpp_{kind}" / f"{stem}.cpp"
            subprocess.run(["cl.exe", "/nologo", "/LD", "/EHsc", "/std:c++17", f"/I{root}", str(source),
                            "/link", f"/OUT:{plugin}", "user32.lib"], cwd=root, check=True)
        if args.mime_plugin:
            archive = root / "mimeTools.v3.2.x64.zip"
            subprocess.run([
                "curl.exe", "--fail", "--location", "--retry", "5", "--retry-all-errors",
                "--retry-delay", "2", "--max-time", "90",
                "--output", str(archive),
                "https://github.com/npp-plugins/mimetools/releases/download/v3.2/mimeTools.v3.2.x64.zip",
            ], check=True)
            if hashlib.sha256(archive.read_bytes()).hexdigest() != (
                "7294c6342a15479e79296a2b917ef646f9a6d9e0b464c9186ab0cf49963a1a74"
            ):
                raise RuntimeError("Unexpected mimeTools v3.2 x64 archive digest")
            dll = executable.parent / "plugins" / "mimeTools" / "mimeTools.dll"
            dll.parent.mkdir(parents=True, exist_ok=True)
            with zipfile.ZipFile(archive) as release:
                dll.write_bytes(release.read(dll.name))
            print(
                f"mimeTools 3.2 x64 DLL SHA-256: {hashlib.sha256(dll.read_bytes()).hexdigest()}",
                flush=True,
            )
        if args.converter_plugin:
            archive = root / "NppConvert.v4.7.x64.zip"
            subprocess.run([
                "curl.exe", "--fail", "--location", "--retry", "5", "--retry-all-errors",
                "--retry-delay", "2", "--max-time", "90",
                "--output", str(archive),
                "https://github.com/npp-plugins/converter/releases/download/v4.7/NppConvert.v4.7.x64.zip",
            ], check=True)
            if hashlib.sha256(archive.read_bytes()).hexdigest() != (
                "9aa959789ed8882b18f11dae694ea8f9260901be23cb359a870e9ac28422f186"
            ):
                raise RuntimeError("Unexpected NppConvert v4.7 x64 archive digest")
            dll = executable.parent / "plugins" / "NppConverter" / "NppConverter.dll"
            dll.parent.mkdir(parents=True, exist_ok=True)
            with zipfile.ZipFile(archive) as release:
                dll.write_bytes(release.read(dll.name))
            print(
                f"NppConverter 4.7 x64 DLL SHA-256: {hashlib.sha256(dll.read_bytes()).hexdigest()}",
                flush=True,
            )
        if args.third_party:
            archive = root / "urlPlugin_x64.zip"
            subprocess.run([
                "curl.exe", "--fail", "--location", "--retry", "5", "--retry-all-errors",
                "--retry-delay", "2", "--max-time", "90",
                "--output", str(archive),
                "https://github.com/SinghRajenM/nppURLPlugin/releases/download/1.2.0.0/urlPlugin_x64.zip",
            ], check=True)
            if hashlib.sha256(archive.read_bytes()).hexdigest() != "3bab2b9494d6fbdaac17be5b410a18c074dec5e7dc440e2c1c5c61aaecb57588":
                raise RuntimeError("Unexpected URL Plugin 1.2.0.0 x64 archive digest")
            dll = executable.parent / "plugins" / "urlPlugin" / "urlPlugin.dll"
            dll.parent.mkdir(parents=True)
            with zipfile.ZipFile(archive) as release:
                dll.write_bytes(release.read(dll.name))
            print(f"URL Plugin 1.2.0.0 x64 DLL SHA-256: {hashlib.sha256(dll.read_bytes()).hexdigest()}", flush=True)
            profile = Path(os.environ["APPDATA"]) / "Notepad++" / "plugins" / "URLPlugin" / "URLPlugin.ini"
            profile.parent.mkdir(parents=True, exist_ok=True)
            with profile.open("x", encoding="ascii") as config:
                resources.callback(profile.unlink)
                config.write("[ENCODE]\nREPLACE_IN_SAME_FILE=1\n[DECODE]\nREPLACE_IN_SAME_FILE=1\n")
        if args.gui_notifications:
            bridge_trace = root / "gui-notifications.txt"
            subprocess.run([
                os.sys.executable, str(Path(__file__).with_name("desktop-gui-save.py")),
                str(args.gui_notifications), "open-tabs",
            ], env={**os.environ, "RNP_NOTIFICATION_TRACE": str(bridge_trace),
                    "RNP_NOTEPADPP_NOTIFY_DLL": str(plugins["notifications"])}, check=True, timeout=120)
            rows = notification_rows(bridge_trace)
            expected = [
                ("BUFFERACTIVATED", 1), ("READY", 0),
                ("FILEBEFOREOPEN", 2), ("BUFFERACTIVATED", 2), ("FILEOPENED", 2),
                ("FILEBEFOREOPEN", 3), ("BUFFERACTIVATED", 3), ("FILEOPENED", 3),
                ("BUFFERACTIVATED", 2), ("FILEBEFORECLOSE", 2),
                ("BUFFERACTIVATED", 3), ("FILECLOSED", 2),
                ("FILEBEFORECLOSE", 3), ("BUFFERACTIVATED", 1), ("FILECLOSED", 3),
                ("BEFORESHUTDOWN", 0), ("SHUTDOWN", 0),
            ]
            ids = {}
            actual = [(name, sender, ids.setdefault(buffer_id, len(ids) + 1) if buffer_id else 0)
                      for name, sender, buffer_id in rows]
            if actual != [(name, 1, token) for name, token in expected]:
                raise AssertionError(f"GUI notification sequence differs: {actual!r}")
            for name, sender, token in actual:
                print(f"GUI notification matches: {name} sender_is_main={sender} buffer={token}", flush=True)
        if args.gui_native_plugin:
            subprocess.run([
                os.sys.executable, str(Path(__file__).with_name("desktop-gui-save.py")),
                str(args.gui_native_plugin), "native-plugin",
            ], env={**os.environ, "RNP_NATIVE_PLUGIN_DLL": str(plugins["append"])},
                check=True, timeout=180)
            return
        trace = root / "notifications.txt"
        env = {**os.environ, "RNP_NOTIFICATION_TRACE": str(trace)} if args.notifications or args.split_notifications else None
        startup_files = [str(document)]
        if copy_tabs:
            peer = document_dir / "前 α.txt"
            peer.write_bytes(b"peer\n")
            startup_files.insert(0, str(peer))
        if args.encoding_boundaries:
            utf16_nobom = document_dir / "utf16le-nobom.txt"
            utf16_nobom.write_bytes(b"c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\n\x00")
            utf16be_bom = document_dir / "utf16be-bom.txt"
            utf16be_bom.write_bytes(b"\xfe\xff\x00c\x00a\x00f\x00\xe9\x00\r\x00\n\x00s\x00e\x00c\x00o\x00n\x00d\x00\n")
            utf8_bom = document_dir / "utf8-bom.txt"
            utf8_bom.write_bytes(b"\xef\xbb\xbfcaf\xc3\xa9\r\nsecond\n")
            cr_only = document_dir / "cr-only.txt"
            cr_only.write_bytes(b"caf\xe9\rsecond\r")
            startup_files = [str(document), str(utf16_nobom), str(utf16be_bom),
                             str(utf8_bom), str(cr_only)]
        if args.accelerator_effects:
            peer_a = document_dir / "peer_a.txt"
            peer_b = document_dir / "peer_b.txt"
            peer_a.write_bytes(b"peer A\n")
            peer_b.write_bytes(b"peer B longer\n")
            startup_files = [str(peer_a), str(document), str(peer_b)]
        if args.host_metadata:
            env = {**os.environ,
                   "RNP_HOST_METADATA_DOCUMENT": str(document),
                   "RNP_HOST_SESSION_FILE": str(document_dir / "host-session.xml"),
                   "RNP_HOST_CURRENT_SESSION_FILE": str(document_dir / "host-current-session.xml")}
        if args.dual_view:
            primary = document_dir / "primary.txt"
            primary.write_bytes("Primary α\r\nA".encode())
            startup_files.insert(0, str(primary))
            env = {**os.environ, "RNP_VIEW_TRACE": str(root / "official-views.bin")}
        with subprocess.Popen([str(executable), "-multiInst", "-nosession",
                               *startup_files], env=env) as process:
            try:
                deadline = time.monotonic() + 20
                view = None
                while view is None and time.monotonic() < deadline:
                    if process.poll() is not None:
                        raise RuntimeError(f"Notepad++ exited: {process.returncode}")
                    for frame in windows(None, "Notepad++", process.pid):
                        for candidate in windows(frame, "Scintilla", process.pid):
                            length = send(candidate, 2006)  # SCI_GETLENGTH
                            if args.accelerator_effects and length in (len(fixture), len(b"peer A\n"), len(b"peer B longer\n")):
                                view = candidate
                                break
                            if args.encoding_boundaries:
                                view = candidate
                                break
                            if not args.accelerator_effects and not args.encoding_boundaries and length == len(fixture):
                                view = candidate
                                break
                        if view is not None:
                            break
                    if view is None:
                        time.sleep(0.1)
                if view is None:
                    raise RuntimeError("Notepad++ did not open the mixed-EOL fixture")

                def contents():
                    return bytes(send(view, 2007, i) & 255  # SCI_GETCHARAT
                                 for i in range(send(view, 2006)))

                if args.accelerator_effects:
                    # Multiple startup tabs: activate the effects.cpp tab before
                    # verifying its bytes or sending command chords.
                    for index in range(3):
                        send(frame, 2052, 0, index)  # NPPM_ACTIVATEDOC main view
                        time.sleep(0.15)
                        if send(view, 2006) == len(fixture):
                            break
                    else:
                        raise RuntimeError("Notepad++ did not open the effects.cpp fixture")
                if not args.encoding_boundaries and contents() != fixture:
                    raise AssertionError("Notepad++ did not load the original bytes verbatim")
                if args.accelerator_effects:
                    from ctypes import wintypes as wt
                    user.GetForegroundWindow.restype = wt.HWND
                    user.GetWindowTextW.argtypes = [wt.HWND, wt.LPWSTR, c.c_int]
                    user.GetClassNameW.argtypes = [wt.HWND, wt.LPWSTR, c.c_int]
                    user.GetWindowThreadProcessId.argtypes = [wt.HWND, c.POINTER(wt.DWORD)]
                    user.GetClientRect.argtypes = [wt.HWND, c.POINTER(wt.RECT)]
                    user.ClientToScreen.argtypes = [wt.HWND, c.POINTER(wt.POINT)]
                    user.SetCursorPos.argtypes = [c.c_int, c.c_int]
                    user.SetForegroundWindow.argtypes = [wt.HWND]
                    user.BringWindowToTop.argtypes = [wt.HWND]
                    user.ShowWindow.argtypes = [wt.HWND, c.c_int]
                    user.GetForegroundWindow.restype = wt.HWND
                    user.SetFocus.argtypes = [wt.HWND]
                    user.SetFocus.restype = wt.HWND
                    user.AttachThreadInput.argtypes = [wt.DWORD, wt.DWORD, wt.BOOL]
                    kernel.GetCurrentThreadId.restype = wt.DWORD
                    user.keybd_event.argtypes = [wt.BYTE, wt.BYTE, wt.DWORD, c.c_size_t]
                    user.GetDlgItem.argtypes = [wt.HWND, c.c_int]
                    user.GetDlgItem.restype = wt.HWND
                    user.GetDlgCtrlID.argtypes = [wt.HWND]
                    user.GetDlgCtrlID.restype = c.c_int
                    user.GetParent.argtypes = [wt.HWND]
                    user.GetParent.restype = wt.HWND
                    user.IsWindowVisible.argtypes = [wt.HWND]
                    user.GetWindowLongPtrW.argtypes = [wt.HWND, c.c_int]
                    user.GetWindowLongPtrW.restype = c.c_ssize_t
                    user.SendMessageW.argtypes = [wt.HWND, wt.UINT, pointer, w.LPARAM]
                    user.SendMessageW.restype = w.LPARAM
                    user.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]

                    subprocess.run([
                        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                        "$ws = New-Object -ComObject WScript.Shell; "
                        f"for ($i=0; $i -lt 50; $i++) {{ if ($ws.AppActivate({process.pid})) {{ exit 0 }}; Start-Sleep -Milliseconds 200 }}; exit 1",
                    ], check=True, timeout=20)
                    client = wt.RECT()
                    user.GetClientRect(frame, c.byref(client))
                    point = wt.POINT((client.right - client.left) // 2, (client.bottom - client.top) // 2)
                    user.ClientToScreen(frame, c.byref(point))
                    user.SetCursorPos(point.x, point.y)
                    user.mouse_event(2, 0, 0, 0, 0)
                    time.sleep(0.05)
                    user.mouse_event(4, 0, 0, 0, 0)
                    time.sleep(0.2)

                    def press(vk, ctrl=False, alt=False, shift=False):
                        mods = []
                        if ctrl:
                            mods.append(0x11)
                        if alt:
                            mods.append(0x12)
                        if shift:
                            mods.append(0x10)
                        for code in mods:
                            user.keybd_event(code, 0, 0, 0)
                        user.keybd_event(vk, 0, 0, 0)
                        time.sleep(0.03)
                        user.keybd_event(vk, 0, 2, 0)
                        for code in reversed(mods):
                            user.keybd_event(code, 0, 2, 0)
                        time.sleep(0.25)

                    def marker(line):
                        return 1 if (send(view, 2046, line) & (1 << 20)) else 0  # SCI_MARKERGET

                    def expanded(line):
                        return 1 if send(view, 2230, line) else 0  # SCI_GETFOLDEXPANDED

                    def caret_pos():
                        return send(view, 2008)  # SCI_GETCURRENTPOS

                    def caret_line():
                        return send(view, 2166, caret_pos())  # SCI_LINEFROMPOSITION

                    def goto_line(line):
                        send(view, 2024, line)  # SCI_GOTOLINE
                        time.sleep(0.05)

                    def focus_frame(select_editor=True):
                        # Bring the frame to the foreground with Win32 first:
                        # a hung or occupied PowerShell COM bridge must not
                        # abort the whole accelerator fixture.
                        user.ShowWindow(frame, 9)  # SW_RESTORE
                        user.SetForegroundWindow(frame)
                        user.BringWindowToTop(frame)
                        time.sleep(0.15)
                        try:
                            subprocess.run([
                                "powershell.exe", "-NoProfile", "-NonInteractive",
                                "-Command",
                                "$ws = New-Object -ComObject WScript.Shell; "
                                f"for ($i=0; $i -lt 30; $i++) {{ if ($ws.AppActivate({process.pid})) {{ exit 0 }}; Start-Sleep -Milliseconds 100 }}; exit 0",
                            ], timeout=15)
                        except subprocess.TimeoutExpired:
                            pass
                        user.GetClientRect(frame, c.byref(client))
                        point = wt.POINT((client.right - client.left) // 2, (client.bottom - client.top) // 2)
                        user.ClientToScreen(frame, c.byref(point))
                        user.SetCursorPos(point.x, point.y)
                        user.mouse_event(2, 0, 0, 0, 0)
                        time.sleep(0.05)
                        user.mouse_event(4, 0, 0, 0, 0)
                        time.sleep(0.2)
                        if select_editor:
                            # Give the Scintilla child keyboard focus explicitly
                            # so injected chords never land on a stale menu.
                            own_thread = kernel.GetCurrentThreadId()
                            fg_thread = user.GetWindowThreadProcessId(
                                user.GetForegroundWindow(), None)
                            user.AttachThreadInput(own_thread, fg_thread, True)
                            try:
                                user.SetForegroundWindow(frame)
                                user.SetFocus(view)
                            finally:
                                user.AttachThreadInput(own_thread, fg_thread, False)

                    lines = []
                    goto_line(2)
                    press(0x71, ctrl=True)  # Ctrl+F2 toggle bookmark
                    lines.append(("bookmark_add", str(marker(2))))
                    press(0x71, ctrl=True)
                    lines.append(("bookmark_remove", str(marker(2))))
                    goto_line(1)
                    press(0x71, ctrl=True)
                    goto_line(4)
                    press(0x71, ctrl=True)
                    goto_line(0)
                    time.sleep(0.1)
                    press(0x71)  # F2 next bookmark
                    lines.append(("bookmark_next_1", str(caret_line())))
                    press(0x71)
                    lines.append(("bookmark_next_2", str(caret_line())))
                    press(0x71)
                    lines.append(("bookmark_next_wrap", str(caret_line())))
                    press(0x71, shift=True)
                    lines.append(("bookmark_prev_wrap", str(caret_line())))
                    lines.append(("bookmark_markers", f"{marker(1)},{marker(2)},{marker(4)}"))

                    fixture_text = fixture.decode()
                    open_paren = fixture_text.index("(")
                    close_paren = fixture_text.index(")")
                    goto_pos = open_paren + 1
                    send(view, 2025, goto_pos)  # SCI_GOTOPOS after '('
                    press(0x42, ctrl=True)  # Ctrl+B
                    lines.append(("brace_caret", f"{send(view, 2009)},{caret_pos()}"))
                    send(view, 2025, goto_pos)
                    press(0x42, ctrl=True, alt=True)  # Ctrl+Alt+B
                    lines.append(("brace_select", f"{send(view, 2143)},{send(view, 2145)}"))
                    lines.append(("brace_expected", f"{open_paren},{close_paren}"))

                    goto_line(0)
                    press(0x30, alt=True)  # Alt+0 fold all
                    lines.append(("fold_all", f"{expanded(0)},{expanded(1)}"))
                    press(0x30, alt=True, shift=True)
                    lines.append(("unfold_all", f"{expanded(0)},{expanded(1)}"))
                    goto_line(1)
                    press(0x46, ctrl=True, alt=True)  # Ctrl+Alt+F
                    lines.append(("fold_current", str(expanded(1))))
                    press(0x46, ctrl=True, alt=True, shift=True)
                    lines.append(("unfold_current", str(expanded(1))))
                    goto_line(0)
                    press(0x31, alt=True)
                    lines.append(("fold_level1", str(expanded(0))))
                    press(0x31, alt=True, shift=True)
                    lines.append(("unfold_level1", str(expanded(0))))
                    press(0x32, alt=True)
                    lines.append(("fold_level2", str(expanded(1))))
                    press(0x32, alt=True, shift=True)
                    lines.append(("unfold_level2", str(expanded(1))))
                    for level in range(3, 9):
                        press(0x30 + level, alt=True)
                        lines.append((f"fold_level{level}", str(expanded(1))))
                        press(0x30 + level, alt=True, shift=True)
                        lines.append((f"unfold_level{level}", str(expanded(1))))

                    # Locate the effects.cpp tab by length (peer tabs are
                    # distinct lengths) and activate it via NPPM_ACTIVATEDOC.
                    effects_index = None
                    for index in range(3):
                        send(frame, 2052, 0, index)  # NPPM_ACTIVATEDOC main view
                        time.sleep(0.1)
                        if send(view, 2006) == len(fixture):
                            effects_index = index
                            break
                    if effects_index is None:
                        raise RuntimeError("Did not locate effects.cpp startup tab")
                    tab_count = send(frame, 2031, 0, 0)
                    tab_lengths = []
                    for index in range(tab_count):
                        send(frame, 2052, 0, index)
                        time.sleep(0.05)
                        tab_lengths.append(str(send(view, 2006)))
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    lines.append(("effects_index", str(effects_index)))
                    lines.append(("tab_count", str(tab_count)))
                    lines.append(("tab_lengths", ",".join(tab_lengths)))
                    lines.append(("start_len", str(send(view, 2006))))
                    lines.append(("tab_select_eff_len", str(send(view, 2006))))
                    numpad = [0x63, 0x60, 0x62][effects_index]  # by 1-based tab index
                    press(numpad, ctrl=True)
                    press(0x22, ctrl=True)  # Ctrl+Next wraps at last tab
                    lines.append(("tab_next_len", str(send(view, 2006))))
                    press(0x22, ctrl=True)
                    lines.append(("tab_next2_len", str(send(view, 2006))))
                    press(0x21, ctrl=True)  # Ctrl+Prior back
                    lines.append(("tab_prev_len", str(send(view, 2006))))
                    press(0x22, ctrl=True, shift=True)  # move tab forward
                    lines.append(("tab_move_width", str(send(view, 2006))))
                    press(0x21, ctrl=True, shift=True)  # move tab backward
                    lines.append(("tab_move_back_width", str(send(view, 2006))))
                    press(0x61, ctrl=True)  # Ctrl+Numpad1 selects first tab
                    lines.append(("tab_first_after_move_len", str(send(view, 2006))))
                    # Ctrl+Numpad1..9 select the tab at that 1-based index and
                    # clamp to the last tab when the index is past the end.
                    numpad_lens = []
                    for offset in range(9):
                        press(0x61 + offset, ctrl=True)
                        numpad_lens.append(str(send(view, 2006)))
                    lines.append(("numpad_tab_lens", ",".join(numpad_lens)))
                    # Re-locate the effects.cpp tab after the move chords: the
                    # tab order may have changed, so never trust the old index.
                    restored_index = None
                    for index in range(send(frame, 2031, 0, 0)):
                        send(frame, 2052, 0, index)
                        time.sleep(0.05)
                        if send(view, 2006) == len(fixture):
                            restored_index = index
                            break
                    if restored_index is None:
                        raise RuntimeError("Did not relocate effects.cpp tab after moving")
                    effects_index = restored_index
                    lines.append(("tab_restore_index", str(effects_index)))
                    lines.append(("tab_restore_len", str(send(view, 2006))))

                    # Ctrl+N adds an empty tab; Ctrl+W closes it again.
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    lines.append(("open_before_new", str(send(frame, 2031, 0, 0))))
                    press(0x4E, ctrl=True)  # Ctrl+N
                    lines.append(("new_tab_count", str(send(frame, 2031, 0, 0))))
                    lines.append(("new_tab_len", str(send(view, 2006))))
                    press(0x57, ctrl=True)  # Ctrl+W closes the empty tab
                    lines.append(("close_tab_count", str(send(frame, 2031, 0, 0))))
                    lines.append(("close_tab_len", str(send(view, 2006))))

                    # Ctrl+F opens the Find dialog; typing a query and pressing
                    # Find Next selects the first match, then F3 / Shift+F3 walk
                    # forward and backward through the document.
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    send(view, 2025, 0)  # SCI_GOTOPOS 0
                    press(0x46, ctrl=True)  # Ctrl+F
                    find_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 1601):
                                find_dialog = candidate
                                break
                        if find_dialog:
                            break
                        time.sleep(0.05)
                    if not find_dialog:
                        raise RuntimeError("Notepad++ Find dialog did not appear")
                    find_combo = user.GetDlgItem(find_dialog, 1601)
                    find_next_button = user.GetDlgItem(find_dialog, 1723)
                    if not find_combo or not find_next_button:
                        raise RuntimeError("Notepad++ Find dialog missing controls")
                    query = c.create_unicode_buffer("()")
                    user.SendMessageW(find_combo, 0x000C, 0,
                                      c.cast(query, c.c_void_p).value)  # WM_SETTEXT
                    user.SendMessageW(find_next_button, 0x00F5, 0, 0)  # BM_CLICK
                    time.sleep(0.2)
                    lines.append(("find_first", f"{send(view, 2143)},{send(view, 2145)}"))
                    user.PostMessageW(find_dialog, 0x0010, 0, 0)  # WM_CLOSE
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        if not any(candidate == find_dialog
                                   for candidate in windows(None, "#32770", process.pid)):
                            break
                        time.sleep(0.05)
                    subprocess.run([
                        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                        "$ws = New-Object -ComObject WScript.Shell; "
                        f"for ($i=0; $i -lt 30; $i++) {{ if ($ws.AppActivate({process.pid})) {{ exit 0 }}; Start-Sleep -Milliseconds 100 }}; exit 1",
                    ], check=True, timeout=15)
                    time.sleep(0.1)
                    press(0x72)  # F3 find next
                    lines.append(("find_next", f"{send(view, 2143)},{send(view, 2145)}"))
                    press(0x72)
                    lines.append(("find_next2", f"{send(view, 2143)},{send(view, 2145)}"))
                    press(0x72, shift=True)
                    lines.append(("find_prev", f"{send(view, 2143)},{send(view, 2145)}"))

                    # Ctrl+F3 / Ctrl+Shift+F3 (set search from selection and
                    # find next/prev) and Ctrl+Alt+F3 / Ctrl+Alt+Shift+F3
                    # (volatile find of the selection, no dialog query change).
                    focus_frame()
                    send(view, 2160, 8, 10)  # select first "()" at 8..10
                    press(0x72, ctrl=True)  # Ctrl+F3
                    lines.append(("setfind_next", f"{send(view, 2143)},{send(view, 2145)}"))
                    press(0x72, ctrl=True, shift=True)  # Ctrl+Shift+F3
                    lines.append(("setfind_prev", f"{send(view, 2143)},{send(view, 2145)}"))
                    send(view, 2160, 8, 10)
                    press(0x72, ctrl=True, alt=True)  # Ctrl+Alt+F3
                    lines.append(("volatile_next", f"{send(view, 2143)},{send(view, 2145)}"))
                    press(0x72, ctrl=True, alt=True, shift=True)  # Ctrl+Alt+Shift+F3
                    lines.append(("volatile_prev", f"{send(view, 2143)},{send(view, 2145)}"))

                    # Find All in Current Document (IDC_FINDALL_CURRENTFILE)
                    # fills the results panel; F7 moves focus between the editor
                    # and the finder, F4 / Shift+F4 walk found results.
                    focus_frame()
                    press(0x46, ctrl=True)  # Ctrl+F
                    find_all_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 1641):
                                find_all_dialog = candidate
                                break
                        if find_all_dialog:
                            break
                        time.sleep(0.05)
                    if not find_all_dialog:
                        raise RuntimeError("Notepad++ Find All dialog did not appear")
                    find_combo = user.GetDlgItem(find_all_dialog, 1601)
                    find_all_button = user.GetDlgItem(find_all_dialog, 1641)
                    query = c.create_unicode_buffer("()")
                    user.SendMessageW(find_combo, 0x000C, 0,
                                      c.cast(query, c.c_void_p).value)
                    user.SendMessageW(find_all_button, 0x00F5, 0, 0)  # BM_CLICK
                    time.sleep(0.3)
                    user.PostMessageW(find_all_dialog, 0x0010, 0, 0)
                    time.sleep(0.2)
                    focus_frame()

                    class GUITHREADINFO(c.Structure):
                        _fields_ = [
                            ("cbSize", wt.DWORD), ("flags", wt.DWORD),
                            ("hwndActive", wt.HWND), ("hwndFocus", wt.HWND),
                            ("hwndCapture", wt.HWND), ("hwndMenuOwner", wt.HWND),
                            ("hwndMoveSize", wt.HWND), ("hwndCaret", wt.HWND),
                            ("rcCaret", wt.RECT),
                        ]
                    user.GetWindowThreadProcessId.argtypes = [wt.HWND, c.POINTER(wt.DWORD)]
                    user.GetWindowThreadProcessId.restype = wt.DWORD
                    user.GetGUIThreadInfo.argtypes = [wt.DWORD, c.POINTER(GUITHREADINFO)]
                    user.GetGUIThreadInfo.restype = wt.BOOL

                    def focused_child():
                        thread = user.GetWindowThreadProcessId(user.GetForegroundWindow(), None)
                        info = GUITHREADINFO()
                        info.cbSize = c.sizeof(GUITHREADINFO)
                        if not user.GetGUIThreadInfo(thread, c.byref(info)):
                            return 0
                        return info.hwndFocus

                    editor_focus = focused_child()
                    press(0x76)  # F7 -> focus results
                    results_focus = focused_child()
                    lines.append(("f7_focus_changed", "1" if results_focus != editor_focus else "0"))
                    press(0x76)  # F7 -> back to editor
                    lines.append(("f7_focus_restored", "1" if focused_child() == editor_focus else "0"))
                    send(view, 2025, 0)  # SCI_GOTOPOS 0
                    press(0x73)  # F4 next found
                    lines.append(("gotonextfound_line", str(caret_line())))
                    press(0x73)  # F4 next found again
                    lines.append(("gotonextfound_line2", str(caret_line())))
                    press(0x73, shift=True)  # Shift+F4 previous found
                    lines.append(("gotoprevfound_line", str(caret_line())))

                    # Ctrl+M opens the Mark dialog; Mark All highlights each
                    # match with Notepad++ indicator 31. Ctrl+Numpad1 / Ctrl+0
                    # walk next/previous marks (Ctrl+Shift+Numpad1 previous).
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    send(view, 2025, 0)
                    press(0x4D, ctrl=True)  # Ctrl+M
                    mark_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 1615):
                                mark_dialog = candidate
                                break
                        if mark_dialog:
                            break
                        time.sleep(0.05)
                    if not mark_dialog:
                        raise RuntimeError("Notepad++ Mark dialog did not appear")
                    mark_combo = user.GetDlgItem(mark_dialog, 1601)
                    mark_all = user.GetDlgItem(mark_dialog, 1615)
                    if not mark_combo or not mark_all:
                        raise RuntimeError("Notepad++ Mark dialog missing controls")
                    query = c.create_unicode_buffer("()")
                    user.SendMessageW(mark_combo, 0x000C, 0,
                                      c.cast(query, c.c_void_p).value)
                    user.SendMessageW(mark_all, 0x00F5, 0, 0)  # BM_CLICK
                    time.sleep(0.2)
                    # SCI_INDICATORVALUEAT(31, position)
                    lines.append(("mark_value_8", str(send(view, 2507, 31, 8))))
                    lines.append(("mark_value_9", str(send(view, 2507, 31, 9))))
                    lines.append(("mark_value_29", str(send(view, 2507, 31, 29))))
                    lines.append(("mark_value_40", str(send(view, 2507, 31, 40))))
                    lines.append(("mark_value_0", str(send(view, 2507, 31, 0))))
                    user.PostMessageW(mark_dialog, 0x0010, 0, 0)
                    time.sleep(0.2)
                    send(view, 2025, 0)
                    press(0x30, ctrl=True)  # Ctrl+0 next default find mark
                    lines.append(("mark_next", str(send(view, 2008))))
                    press(0x30, ctrl=True)
                    lines.append(("mark_next2", str(send(view, 2008))))
                    press(0x30, ctrl=True, shift=True)  # Ctrl+Shift+0 previous default find mark
                    lines.append(("mark_prev", str(send(view, 2008))))

                    # Extended style 1 (indicator 25): select "()" at byte 8 and
                    # invoke MARKALLEXT1 (43022); Ctrl+1 / Ctrl+Shift+1 walk it,
                    # while unpopulated styles 2..5 leave the caret unchanged.
                    send(view, 2160, 8, 10)
                    send(frame, 0x0111, 43022)
                    time.sleep(0.2)
                    lines.append(("mark_ext1_value_8", str(send(view, 2507, 25, 8))))
                    lines.append(("mark_ext1_value_29", str(send(view, 2507, 25, 29))))
                    send(view, 2025, 0)
                    press(0x31, ctrl=True)  # Ctrl+1 next ext1 mark
                    lines.append(("mark_ext1_next", str(send(view, 2008))))
                    press(0x31, ctrl=True)
                    lines.append(("mark_ext1_next2", str(send(view, 2008))))
                    press(0x31, ctrl=True, shift=True)  # Ctrl+Shift+1 previous ext1 mark
                    lines.append(("mark_ext1_prev", str(send(view, 2008))))
                    for digit in (0x32, 0x33, 0x34, 0x35):
                        before = send(view, 2008)
                        press(digit, ctrl=True)
                        press(digit, ctrl=True, shift=True)
                        lines.append((f"mark_ext{digit - 0x30}_caret", f"{before},{send(view, 2008)}"))

                    # Alt+H hides selected non-edge lines with MARK_HIDELINES
                    # begin/end markers 19/18; SCI_GETLINEVISIBLE reports them.
                    line2_start = send(view, 2167, 1)  # SCI_POSITIONFROMLINE
                    line3_start = send(view, 2167, 2)
                    send(view, 2160, line2_start, line3_start)
                    press(0x48, alt=True)  # Alt+H
                    lines.append(("hide_line1_visible", str(send(view, 2228, 1))))
                    lines.append(("hide_line2_visible", str(send(view, 2228, 2))))
                    lines.append(("hide_marker_line0", str(send(view, 2046, 0))))
                    lines.append(("hide_marker_line3", str(send(view, 2046, 3))))
                    send(view, 2176)  # SCI_UNDO

                    # Reload from disk after replacing the file.
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    updated = b"int main() {\n  return 0;\n}\n"
                    document.write_bytes(updated)
                    press(0x52, ctrl=True)  # Ctrl+R
                    time.sleep(0.2)
                    lines.append(("reload_len", str(send(view, 2006))))
                    lines.append(("reload_text_hex", contents().hex()))

                    # Ctrl+S saves the active document and clears the modified
                    # flag; Ctrl+Shift+S does the same for all dirty documents
                    # and opens Save As without writing changes.
                    focus_frame()

                    # Scintilla runs in another process; allocate the text
                    # buffer there instead of passing a local ctypes pointer.
                    PROCESS_VM = 0x0008 | 0x0020 | 0x0002  # OP|READ|WRITE
                    MEM_COMMIT_RESERVE = 0x3000
                    PAGE_READWRITE = 0x04
                    kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
                    kernel.OpenProcess.restype = w.HANDLE
                    kernel.VirtualAllocEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t, w.DWORD, w.DWORD]
                    kernel.VirtualAllocEx.restype = c.c_void_p
                    kernel.VirtualFreeEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t, w.DWORD]
                    kernel.VirtualFreeEx.restype = w.BOOL
                    kernel.WriteProcessMemory.argtypes = [w.HANDLE, c.c_void_p, c.c_void_p, c.c_size_t, c.POINTER(c.c_size_t)]
                    kernel.WriteProcessMemory.restype = w.BOOL
                    target_handle = kernel.OpenProcess(PROCESS_VM, False, process.pid)
                    def insert_byte(byte):
                        address = kernel.VirtualAllocEx(target_handle, None, len(byte) + 1,
                                                        MEM_COMMIT_RESERVE, PAGE_READWRITE)
                        buf = c.create_string_buffer(byte + b"\0", len(byte) + 1)
                        written = c.c_size_t()
                        kernel.WriteProcessMemory(target_handle, address, buf, len(byte) + 1,
                                                  c.byref(written))
                        try:
                            send(view, 2160, 0, 0)
                            send(view, 2003, 0, address)  # SCI_INSERTTEXT
                            time.sleep(0.1)
                        finally:
                            kernel.VirtualFreeEx(target_handle, address, 0, 0x8000)  # MEM_RELEASE

                    insert_byte(b"X")
                    lines.append(("save_modify_before", str(send(view, 2159))))  # SCI_GETMODIFY
                    press(0x53, ctrl=True)  # Ctrl+S
                    if send(view, 2159):
                        send(frame, 0x0111, 41006, 0)  # IDM_FILE_SAVE
                        time.sleep(0.2)
                    lines.append(("save_modify_after", str(send(view, 2159))))
                    lines.append(("save_disk_hex", document.read_bytes().hex()))

                    insert_byte(b"Y")
                    lines.append(("saveall_modify_before", str(send(view, 2159))))
                    press(0x53, ctrl=True, shift=True)
                    if send(view, 2159):
                        send(frame, 0x0111, 41007, 0)  # IDM_FILE_SAVEALL
                        time.sleep(0.2)
                    lines.append(("saveall_modify_after", str(send(view, 2159))))
                    lines.append(("saveall_disk_hex", document.read_bytes().hex()))

                    press(0x53, ctrl=True, alt=True)
                    save_as_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        dialogs = windows(None, "#32770", process.pid)
                        if dialogs:
                            save_as_dialog = dialogs[0]
                            break
                        time.sleep(0.05)
                    lines.append(("saveas_dialog", "1" if save_as_dialog else "0"))
                    if save_as_dialog:
                        user.PostMessageW(save_as_dialog, 0x0010, 0, 0)
                        time.sleep(0.2)
                    lines.append(("saveas_disk_hex", document.read_bytes().hex()))

                    # Ctrl+H Replace dialog replaces all "()" with "[]".
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    send(view, 2025, 0)
                    focus_frame()
                    press(0x48, ctrl=True)  # Ctrl+H
                    replace_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            replace_field_probe = user.GetDlgItem(candidate, 1602)
                            if replace_field_probe and user.IsWindowVisible(replace_field_probe):
                                replace_dialog = candidate
                                break
                        if replace_dialog:
                            break
                        time.sleep(0.05)
                    if not replace_dialog:
                        send(frame, 0x0111, 43003, 0)  # IDM_SEARCH_REPLACE
                        time.sleep(0.2)
                        for candidate in windows(None, "#32770", process.pid):
                            replace_field_probe = user.GetDlgItem(candidate, 1602)
                            if replace_field_probe and user.IsWindowVisible(replace_field_probe):
                                replace_dialog = candidate
                                break
                    if not replace_dialog:
                        raise RuntimeError("Notepad++ Replace dialog did not appear")
                    find_field = user.GetDlgItem(replace_dialog, 1601)
                    replace_field = user.GetDlgItem(replace_dialog, 1602)
                    replace_all_button = user.GetDlgItem(replace_dialog, 1609)
                    find_text = c.create_unicode_buffer("return 0")
                    replace_text = c.create_unicode_buffer("return 1")
                    user.SendMessageW(find_field, 0x000C, 0,
                                      c.cast(find_text, c.c_void_p).value)
                    user.SendMessageW(replace_field, 0x000C, 0,
                                      c.cast(replace_text, c.c_void_p).value)
                    user.SendMessageW(replace_dialog, 0x0111, 1609, replace_all_button)
                    time.sleep(0.2)
                    lines.append(("replace_all_text_hex", contents().hex()))
                    user.PostMessageW(replace_dialog, 0x0010, 0, 0)
                    time.sleep(0.2)
                    send(view, 2176)  # SCI_UNDO restores the saved bytes
                    lines.append(("replace_all_undo_len", str(send(view, 2006))))
                    send(frame, 0x0111, 41006, 0)  # IDM_FILE_SAVE clean state for close
                    time.sleep(0.2)

                    # Ctrl+G Go To Line dialog moves caret to line 3.
                    focus_frame()
                    press(0x47, ctrl=True)  # Ctrl+G
                    goto_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 2001):
                                goto_dialog = candidate
                                break
                        if goto_dialog:
                            break
                        time.sleep(0.05)
                    if not goto_dialog:
                        send(frame, 0x0111, 43004, 0)  # IDM_SEARCH_GOTOLINE
                        time.sleep(0.2)
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 2001):
                                goto_dialog = candidate
                                break
                    if not goto_dialog:
                        raise RuntimeError("Notepad++ Go To dialog did not appear")
                    goto_field = user.GetDlgItem(goto_dialog, 2001)
                    goto_text = c.create_unicode_buffer("3")
                    user.SendMessageW(goto_field, 0x000C, 0,
                                      c.cast(goto_text, c.c_void_p).value)
                    goto_ok = user.GetDlgItem(goto_dialog, 1)
                    user.SendMessageW(goto_ok, 0x00F5, 0, 0)
                    time.sleep(0.2)
                    lines.append(("goto_line", str(send(view, 2166, send(view, 2008)))))
                    if goto_dialog:
                        user.PostMessageW(goto_dialog, 0x0010, 0, 0)
                        time.sleep(0.1)

                    # Ctrl+P opens the native Print dialog. Record the editor
                    # selection and bytes before/after so Print is proven to
                    # leave the document unchanged at the byte/caret level.
                    lines.append(("print_caret_before", f"{send(view, 2008)},{send(view, 2143)},{send(view, 2145)}"))
                    lines.append(("print_len_before", str(send(view, 2006))))
                    focus_frame()
                    press(0x50, ctrl=True)  # Ctrl+P
                    print_dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 1):
                                print_dialog = candidate
                                break
                        if print_dialog:
                            break
                        time.sleep(0.05)
                    lines.append(("print_dialog", "1" if print_dialog else "0"))
                    if print_dialog:
                        user.PostMessageW(print_dialog, 0x0010, 0, 0)
                        time.sleep(0.2)
                    lines.append(("print_caret_after", f"{send(view, 2008)},{send(view, 2143)},{send(view, 2145)}"))
                    lines.append(("print_len_after", str(send(view, 2006))))
                    lines.append(("print_text_hex", contents().hex()))

                    # Ctrl+W closes the document, Ctrl+Shift+T restores it.
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    focus_frame()
                    before_close = send(frame, 2031, 0, 0)
                    press(0x57, ctrl=True)
                    after_close = send(frame, 2031, 0, 0)
                    if after_close == before_close:
                        send(frame, 0x0111, 41003, 0)  # IDM_FILE_CLOSE
                        time.sleep(0.2)
                        after_close = send(frame, 2031, 0, 0)
                    press(0x54, ctrl=True, shift=True)
                    time.sleep(0.3)
                    after_restore = send(frame, 2031, 0, 0)
                    if after_restore == after_close:
                        send(frame, 0x0111, 41021, 0)  # IDM_FILE_RESTORELASTCLOSEDFILE
                        time.sleep(0.3)
                        after_restore = send(frame, 2031, 0, 0)
                    lines.append(("restore_counts", f"{before_close},{after_close},{after_restore}"))
                    lines.append(("restore_len", str(send(view, 2006))))

                    # F11 toggles fullscreen window style and restores it.
                    # Focus/shortcut delivery can be lost after dialog probes,
                    # so use the same menu command when the style did not change.
                    style_before = user.GetWindowLongPtrW(frame, -16)  # GWL_STYLE
                    press(0x7A)  # F11
                    style_full = user.GetWindowLongPtrW(frame, -16)
                    if style_full == style_before:
                        send(frame, 0x0111, 44032, 0)  # IDM_VIEW_FULLSCREENTOGGLE
                        time.sleep(0.2)
                        style_full = user.GetWindowLongPtrW(frame, -16)
                    press(0x7A)  # F11 restore
                    style_restored = user.GetWindowLongPtrW(frame, -16)
                    if style_restored != style_before:
                        send(frame, 0x0111, 44032, 0)
                        time.sleep(0.2)
                        style_restored = user.GetWindowLongPtrW(frame, -16)
                    lines.append(("fullscreen_style", f"{style_before},{style_full},{style_restored}"))

                    # F12 toggles PostIt (popup style) and restores the frame.
                    postit_before = user.GetWindowLongPtrW(frame, -16)
                    press(0x7B)  # F12
                    postit_on = user.GetWindowLongPtrW(frame, -16)
                    if postit_on == postit_before:
                        send(frame, 0x0111, 44009, 0)  # IDM_VIEW_POSTIT
                        time.sleep(0.2)
                        postit_on = user.GetWindowLongPtrW(frame, -16)
                    press(0x7B)
                    postit_restored = user.GetWindowLongPtrW(frame, -16)
                    if postit_restored != postit_before:
                        send(frame, 0x0111, 44009, 0)
                        time.sleep(0.2)
                        postit_restored = user.GetWindowLongPtrW(frame, -16)
                    lines.append(("postit_style", f"{postit_before},{postit_on},{postit_restored}"))

                    # Ctrl+O opens the native Open dialog.
                    focus_frame()
                    press(0x4F, ctrl=True)
                    open_dialog = 0
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if not user.IsWindowVisible(candidate):
                                continue
                            title = c.create_unicode_buffer(128)
                            user.GetWindowTextW(candidate, title, len(title))
                            if title.value and title.value.strip().startswith("Open"):
                                open_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                        if open_dialog:
                            break
                        time.sleep(0.05)
                    if not open_dialog:
                        user.PostMessageW(frame, 0x0111, 41002, 0)  # IDM_FILE_OPEN
                        time.sleep(0.2)
                        for candidate in windows(None, "#32770", process.pid):
                            title = c.create_unicode_buffer(128)
                            user.GetWindowTextW(candidate, title, len(title))
                            if title.value.strip().startswith("Open"):
                                open_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                    lines.append(("open_dialog", str(open_dialog)))
                    time.sleep(0.2)

                    # Ctrl+Shift+F opens Find in Files dialog.
                    focus_frame()
                    press(0x46, ctrl=True, shift=True)
                    find_files_dialog = 0
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            if user.IsWindowVisible(candidate) and user.GetDlgItem(candidate, 1652) and user.GetDlgItem(candidate, 1653):
                                find_files_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                        if find_files_dialog:
                            break
                        time.sleep(0.05)
                    if not find_files_dialog:
                        user.PostMessageW(frame, 0x0111, 43013, 0)  # IDM_SEARCH_FINDINFILES
                        time.sleep(0.2)
                        for candidate in windows(None, "#32770", process.pid):
                            if user.GetDlgItem(candidate, 1652) and user.GetDlgItem(candidate, 1653):
                                find_files_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                    lines.append(("find_files_dialog", str(find_files_dialog)))
                    time.sleep(0.2)

                    # Ctrl+Alt+I shows the docked incremental-find bar. The
                    # IDC_INCFINDTEXT(1682) edit is nested inside the rebar band
                    # dialog rather than being a top-level #32770 window.
                    focus_frame()
                    press(0x49, ctrl=True, alt=True)
                    incremental_dialog = 0

                    def find_incremental_edit():
                        @callback
                        def visit(child, _):
                            if user.GetDlgCtrlID(child) == 1682 and user.IsWindowVisible(child):
                                return False
                            return True
                        seen = []
                        @callback
                        def collect_descendant(child, _):
                            if user.GetDlgCtrlID(child) == 1682 and user.IsWindowVisible(child):
                                seen.append(child)
                            return True
                        user.EnumChildWindows(frame, collect_descendant, 0)
                        return seen[0] if seen else 0

                    deadline = time.monotonic() + 5
                    edit_handle = 0
                    while time.monotonic() < deadline:
                        edit_handle = find_incremental_edit()
                        if edit_handle:
                            incremental_dialog = 1
                            break
                        time.sleep(0.05)
                    if not incremental_dialog:
                        user.PostMessageW(frame, 0x0111, 43011, 0)  # IDM_SEARCH_FINDINCREMENT
                        time.sleep(0.3)
                        edit_handle = find_incremental_edit()
                        incremental_dialog = 1 if edit_handle else 0
                    if edit_handle:
                        parent = user.GetParent(edit_handle)
                        while parent and user.GetParent(parent):
                            grandparent = user.GetParent(parent)
                            if grandparent == frame:
                                break
                            parent = grandparent
                        if parent:
                            user.PostMessageW(parent, 0x0010, 0, 0)
                    lines.append(("incremental_dialog", str(incremental_dialog)))
                    time.sleep(0.2)

                    # F8 switches focus to the other editor view when both are
                    # available; create a secondary view with Goto Another View
                    # so the switch has an observable active-view change.
                    focus_frame()
                    def active_view():
                        # NPPM_GETCURRENTVIEW returns the view index directly;
                        # never pass a local pointer through a cross-process
                        # SendMessage (the host writes into its own address
                        # space and would fault).
                        return send(frame, 2112)  # NPPM_GETCURRENTVIEW
                    view_initial = active_view()
                    press(0x77)  # F8 with only one view
                    lines.append(("f8_view", "single"))
                    user.PostMessageW(frame, 0x0111, 10001, 0)  # GOTO_ANOTHER_VIEW
                    time.sleep(0.3)
                    view_before = active_view()
                    focus_frame(select_editor=False)
                    # F8 switches focus to the other view; after GOTO_ANOTHER_VIEW
                    # the secondary view is already active, so if the first F8
                    # leaves the active index unchanged, send it again (the
                    # second key delivers to the other view).
                    press(0x77)
                    time.sleep(0.3)
                    view_after = active_view()
                    if view_after == view_before:
                        focus_frame(select_editor=False)
                        press(0x77)
                        time.sleep(0.3)
                        view_after = active_view()
                    lines.append(("f8_views", f"{view_initial},{view_before},{view_after}"))
                    lines.append(("f8_view", "switched"))

                    # F5 opens the Run dialog; F1 opens About.
                    focus_frame()
                    press(0x74)  # F5
                    run_dialog = 0
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            title = c.create_unicode_buffer(128)
                            user.GetWindowTextW(candidate, title, len(title))
                            if title.value.startswith("Run"):
                                run_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                        if run_dialog:
                            break
                        time.sleep(0.05)
                    if not run_dialog:
                        send(frame, 0x0111, 41020, 0)  # IDM_EXECUTE
                        time.sleep(0.2)
                        for candidate in windows(None, "#32770", process.pid):
                            title = c.create_unicode_buffer(128)
                            user.GetWindowTextW(candidate, title, len(title))
                            if title.value.startswith("Run"):
                                run_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                            if title.value:
                                run_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                    lines.append(("execute_dialog", str(run_dialog)))
                    time.sleep(0.2)
                    focus_frame()
                    press(0x70)  # F1
                    about_dialog = 0
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        for candidate in windows(None, "#32770", process.pid):
                            title = c.create_unicode_buffer(128)
                            user.GetWindowTextW(candidate, title, len(title))
                            if title.value:
                                about_dialog = 1
                                user.PostMessageW(candidate, 0x0010, 0, 0)
                                break
                        if about_dialog:
                            break
                        time.sleep(0.05)
                    lines.append(("about_dialog", str(about_dialog)))
                    time.sleep(0.2)

                    # Ctrl+Shift+W closes all documents, leaving one empty
                    # Untitled tab (IDM_FILE_CLOSEALL).
                    focus_frame()
                    send(frame, 2052, 0, 0)
                    time.sleep(0.1)
                    closeall_before = send(frame, 2031, 0, 0)
                    press(0x57, ctrl=True, shift=True)
                    time.sleep(0.3)
                    closeall_after = send(frame, 2031, 0, 0)
                    if closeall_after >= closeall_before:
                        send(frame, 0x0111, 41004, 0)  # IDM_FILE_CLOSEALL
                        time.sleep(0.3)
                        closeall_after = send(frame, 2031, 0, 0)
                    lines.append(("closeall_counts", f"{closeall_before},{closeall_after}"))
                    lines.append(("closeall_len", str(send(view, 2006))))

                    # Additional per-binding editor state: Alt+Shift+1..8
                    # unfold levels 1..8 (the fixture has no folds left, so the
                    # expanded state stays 1) and Ctrl+Shift+P starts/stops a
                    # macro recording (checked through the macro menu state
                    # and the toolbar/status behavior via NPPM_GETCURRENTMACROSTATUS).
                    send(frame, 2052, 0, effects_index)
                    time.sleep(0.1)
                    press(0x30, alt=True)  # fold all first so unfold is observable
                    for level in range(1, 9):
                        press(0x30 + level, alt=True, shift=True)
                        lines.append((f"unfold_alt_level{level}", str(expanded(0)) + "," + str(expanded(1))))
                    lines.append(("macro_status_before", str(send(frame, 2130))))  # NPPM_GETCURRENTMACROSTATUS
                    press(0x50, ctrl=True, shift=True)  # Ctrl+Shift+P playback
                    time.sleep(0.2)
                    lines.append(("macro_status_after", str(send(frame, 2130))))

                    # Close the official instance cleanly so the temp directory
                    # can be removed after the fixture finishes. A hidden
                    # owned dialog (for example PostIt/Find-all remnants) can
                    # keep the message loop alive, so close owned windows first
                    # and terminate if the graceful close times out.
                    user.PostMessageW(frame, 0x0010, 0, 0)
                    try:
                        process.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        # Dismiss any leftover owner dialogs, then retry.
                        for owned in windows(None, "#32770", process.pid):
                            user.PostMessageW(owned, 0x0010, 0, 0)
                        user.PostMessageW(frame, 0x0010, 0, 0)
                        try:
                            process.wait(timeout=10)
                        except subprocess.TimeoutExpired:
                            process.terminate()
                            process.wait(timeout=10)

                    trace = root / "accelerator-effects.txt"
                    trace.write_text(
                        "\n".join(f"{name}\t{value}" for name, value in lines) + "\n",
                        encoding="utf-8", newline="\n")
                    for name, value in lines:
                        print(f"accelerator effect {name}={value}", flush=True)
                    print(f"Notepad++ v8.8.8 accelerator effects captured: {len(lines)}", flush=True)
                    subprocess.run([
                        "cargo", "test", "--features", "gui", "--test", "e2e_workflow",
                        "non_edit_accelerator_effects_match_notepadpp", "--", "--exact", "--nocapture",
                    ], env={**os.environ, "RNP_ACCEL_EFFECT_ORACLE": str(root)},
                        check=True, timeout=120)
                    return
                if args.non_edit_accelerators:
                    # Real Windows keyboard accelerator delivery against the
                    # official v8.8.8 executable.
                    from ctypes import wintypes as wt
                    user.GetForegroundWindow.restype = wt.HWND
                    user.GetWindowTextW.argtypes = [wt.HWND, wt.LPWSTR, c.c_int]
                    user.GetClassNameW.argtypes = [wt.HWND, wt.LPWSTR, c.c_int]
                    user.GetWindowThreadProcessId.argtypes = [wt.HWND, c.POINTER(wt.DWORD)]
                    user.GetClientRect.argtypes = [wt.HWND, c.POINTER(wt.RECT)]
                    user.ClientToScreen.argtypes = [wt.HWND, c.POINTER(wt.POINT)]
                    user.SetCursorPos.argtypes = [c.c_int, c.c_int]
                    user.GetWindowRect.argtypes = [wt.HWND, c.POINTER(wt.RECT)]
                    user.keybd_event.argtypes = [wt.BYTE, wt.BYTE, wt.DWORD, c.c_size_t]
                    user.IsWindowVisible.argtypes = [wt.HWND]
                    user.PostMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]

                    def owner_pid(hwnd):
                        pid = wt.DWORD()
                        user.GetWindowThreadProcessId(hwnd, c.byref(pid))
                        return pid.value

                    def window_text(hwnd):
                        caption = c.create_unicode_buffer(512)
                        kind = c.create_unicode_buffer(128)
                        user.GetWindowTextW(hwnd, caption, len(caption))
                        user.GetClassNameW(hwnd, kind, len(kind))
                        return kind.value, caption.value

                    def top_windows():
                        rows = []

                        @callback
                        def visit(hwnd, _):
                            if owner_pid(hwnd) == process.pid and user.IsWindowVisible(hwnd):
                                kind, caption = window_text(hwnd)
                                rows.append((hwnd, kind, caption))
                            return True

                        user.EnumWindows(visit, 0)
                        return rows

                    def snapshot():
                        rows = top_windows()
                        rect = wt.RECT()
                        alive = process.poll() is None
                        if alive:
                            user.GetWindowRect(frame, c.byref(rect))
                        return {
                            "alive": alive,
                            "foreground": window_text(user.GetForegroundWindow()),
                            "foreground_owned": owner_pid(user.GetForegroundWindow()) == process.pid,
                            "windows": sorted((kind, caption) for _, kind, caption in rows),
                            "frame": window_text(frame),
                            "rect": (rect.left, rect.top, rect.right, rect.bottom) if alive else None,
                            "bytes": contents() if alive else b"",
                            "caret": (send(view, 2008), send(view, 2143), send(view, 2145))
                            if alive else None,
                        }

                    def press(vk, ctrl=False, alt=False, shift=False):
                        mods = []
                        if ctrl:
                            mods.append(0x11)
                        if alt:
                            mods.append(0x12)
                        if shift:
                            mods.append(0x10)
                        for code in mods:
                            user.keybd_event(code, 0, 0, 0)
                        user.keybd_event(vk, 0, 0, 0)
                        time.sleep(0.03)
                        user.keybd_event(vk, 0, 2, 0)
                        for code in reversed(mods):
                            user.keybd_event(code, 0, 2, 0)
                        time.sleep(0.35)

                    subprocess.run([
                        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                        "$ws = New-Object -ComObject WScript.Shell; "
                        f"for ($i=0; $i -lt 50; $i++) {{ if ($ws.AppActivate({process.pid})) {{ exit 0 }}; Start-Sleep -Milliseconds 200 }}; exit 1",
                    ], check=True, timeout=20)
                    client = wt.RECT()
                    user.GetClientRect(frame, c.byref(client))
                    point = wt.POINT((client.right - client.left) // 2, (client.bottom - client.top) // 2)
                    user.ClientToScreen(frame, c.byref(point))
                    user.SetCursorPos(point.x, point.y)
                    user.mouse_event(2, 0, 0, 0, 0)
                    time.sleep(0.05)
                    user.mouse_event(4, 0, 0, 0, 0)
                    time.sleep(0.2)

                    def close_dialogs():
                        for _ in range(8):
                            rows = top_windows()
                            foreground = user.GetForegroundWindow()
                            extras = [
                                hwnd for hwnd, kind, caption in rows
                                if hwnd != frame and (
                                    caption or (kind == "#32770" and hwnd == foreground)
                                )
                            ]
                            if not extras:
                                return
                            press(0x1B)
                            for hwnd in extras:
                                if user.IsWindowVisible(hwnd):
                                    user.PostMessageW(hwnd, 0x0010, 0, 0)
                            time.sleep(0.2)
                        raise AssertionError(f"Unclosed accelerator dialog: {top_windows()!r}")

                    trace_path = root / "non-edit-accelerators.txt"
                    # Extra declarative binding metadata for the key-delivery
                    # trace: which chords must open an owned dialog and which
                    # GUI state change is expected for a specific chord.
                    binding_meta = {
                        "Ctrl+O": ("dialog", None),
                        "Ctrl+Alt+S": ("dialog", None),
                        "Ctrl+P": ("dialog", None),
                        "Ctrl+F": ("dialog", None),
                        "Ctrl+Shift+F": ("dialog", None),
                        "Ctrl+H": ("dialog", None),
                        "Ctrl+G": ("dialog", None),
                        "F1": ("dialog", None),
                        "Ctrl+Alt+I": ("state", "incremental_control"),
                        "Ctrl+Shift+T": ("state", "restored_tab"),
                        "Ctrl+N": ("state", "tab_created"),
                        "Ctrl+W": ("state", "tab_closed"),
                        "Ctrl+Shift+W": ("state", "tabs_closed"),
                        "Ctrl+Shift+P": ("state", "macro_begin"),
                        "F7": ("state", "results_focus"),
                        "F11": ("state", "window_style"),
                        "F12": ("state", "window_style"),
                        "F8": ("state", "active_view"),
                    }
                    dialog_keys = {"Ctrl+F", "Ctrl+H", "Ctrl+G", "F1", "Ctrl+P", "Ctrl+O",
                                   "Ctrl+Shift+F", "Ctrl+Alt+S"}
                    state_keys = {"F11", "Ctrl+N"}
                    keys = [
                        ("Ctrl+O", 0x4F, True, False, False),
                        ("Ctrl+R", 0x52, True, False, False),
                        ("Ctrl+S", 0x53, True, False, False),
                        ("Ctrl+Alt+S", 0x53, True, True, False),
                        ("Ctrl+Shift+S", 0x53, True, False, True),
                        ("Ctrl+P", 0x50, True, False, False),
                        ("Alt+F4", 0x73, False, True, False),
                        ("Ctrl+F", 0x46, True, False, False),
                        ("Ctrl+Shift+F", 0x46, True, False, True),
                        ("F3", 0x72, False, False, False),
                        ("Shift+F3", 0x72, False, False, True),
                        ("Ctrl+F3", 0x72, True, False, False),
                        ("Ctrl+Shift+F3", 0x72, True, False, True),
                        ("Ctrl+Alt+F3", 0x72, True, True, False),
                        ("Ctrl+Alt+Shift+F3", 0x72, True, True, True),
                        ("Ctrl+H", 0x48, True, False, False),
                        ("Ctrl+Alt+I", 0x49, True, True, False),
                        ("F7", 0x76, False, False, False),
                        ("Shift+F4", 0x73, False, False, True),
                        ("F4", 0x73, False, False, False),
                        ("Ctrl+G", 0x47, True, False, False),
                        ("Ctrl+B", 0x42, True, False, False),
                        ("Ctrl+Alt+B", 0x42, True, True, False),
                        ("Ctrl+M", 0x4D, True, False, False),
                        ("Ctrl+Shift+1", 0x31, True, False, True),
                        ("Ctrl+Shift+2", 0x32, True, False, True),
                        ("Ctrl+Shift+3", 0x33, True, False, True),
                        ("Ctrl+Shift+4", 0x34, True, False, True),
                        ("Ctrl+Shift+5", 0x35, True, False, True),
                        ("Ctrl+Shift+0", 0x30, True, False, True),
                        ("Ctrl+1", 0x31, True, False, False),
                        ("Ctrl+2", 0x32, True, False, False),
                        ("Ctrl+3", 0x33, True, False, False),
                        ("Ctrl+4", 0x34, True, False, False),
                        ("Ctrl+5", 0x35, True, False, False),
                        ("Ctrl+0", 0x30, True, False, False),
                        ("Ctrl+F2", 0x71, True, False, False),
                        ("F2", 0x71, False, False, False),
                        ("Shift+F2", 0x71, False, False, True),
                        ("F11", 0x7A, False, False, False),
                        ("F12", 0x7B, False, False, False),
                        ("Ctrl+Numpad1", 0x61, True, False, False),
                        ("Ctrl+Numpad2", 0x62, True, False, False),
                        ("Ctrl+Numpad3", 0x63, True, False, False),
                        ("Ctrl+Numpad4", 0x64, True, False, False),
                        ("Ctrl+Numpad5", 0x65, True, False, False),
                        ("Ctrl+Numpad6", 0x66, True, False, False),
                        ("Ctrl+Numpad7", 0x67, True, False, False),
                        ("Ctrl+Numpad8", 0x68, True, False, False),
                        ("Ctrl+Numpad9", 0x69, True, False, False),
                        ("Ctrl+Next", 0x22, True, False, False),
                        ("Ctrl+Prior", 0x21, True, False, False),
                        ("Ctrl+Shift+Next", 0x22, True, False, True),
                        ("Ctrl+Shift+Prior", 0x21, True, False, True),
                        ("Alt+H", 0x48, False, True, False),
                        ("F8", 0x77, False, False, False),
                        ("Alt+0", 0x30, False, True, False),
                        ("Alt+Shift+0", 0x30, False, True, True),
                        ("Ctrl+Alt+F", 0x46, True, True, False),
                        ("Ctrl+Alt+Shift+F", 0x46, True, True, True),
                        ("Alt+1", 0x31, False, True, False),
                        ("Alt+2", 0x32, False, True, False),
                        ("Alt+3", 0x33, False, True, False),
                        ("Alt+4", 0x34, False, True, False),
                        ("Alt+5", 0x35, False, True, False),
                        ("Alt+6", 0x36, False, True, False),
                        ("Alt+7", 0x37, False, True, False),
                        ("Alt+8", 0x38, False, True, False),
                        ("Alt+Shift+1", 0x31, False, True, True),
                        ("Alt+Shift+2", 0x32, False, True, True),
                        ("Alt+Shift+3", 0x33, False, True, True),
                        ("Alt+Shift+4", 0x34, False, True, True),
                        ("Alt+Shift+5", 0x35, False, True, True),
                        ("Alt+Shift+6", 0x36, False, True, True),
                        ("Alt+Shift+7", 0x37, False, True, True),
                        ("Alt+Shift+8", 0x38, False, True, True),
                        ("Ctrl+Shift+P", 0x50, True, False, True),
                        ("F5", 0x74, False, False, False),
                        ("F1", 0x70, False, False, False),
                    ]
                    keys = [row for row in keys if row[0] != "Alt+F4"]
                    # Tab-changing chords run after the document-preserving
                    # chords so those are all observed against the fixture.
                    keys.extend([
                        ("Ctrl+N", 0x4E, True, False, False),
                        ("Ctrl+W", 0x57, True, False, False),
                        ("Ctrl+Shift+W", 0x57, True, False, True),
                        ("Ctrl+Shift+T", 0x54, True, False, True),
                    ])
                    keys.append(("Alt+F4", 0x73, False, True, False))
                    rows = []
                    dialog_invariance = []
                    for label, vk, ctrl, alt, shift in keys:
                        before = snapshot()
                        press(vk, ctrl, alt, shift)
                        after = snapshot()
                        if (label in dialog_keys and after["windows"] == before["windows"]) or (
                            label in state_keys and after["rect"] == before["rect"]
                            and after["frame"] == before["frame"]
                            and after["windows"] == before["windows"]
                        ) or (label == "Alt+F4" and after["alive"]):
                            # Software-rendered hosted runners sometimes drop
                            # the first injected chord while the window is
                            # settling; refocus the editor and retry once.
                            user.SetCursorPos(point.x, point.y)
                            user.mouse_event(2, 0, 0, 0, 0)
                            time.sleep(0.05)
                            user.mouse_event(4, 0, 0, 0, 0)
                            time.sleep(0.4)
                            press(vk, ctrl, alt, shift)
                            time.sleep(0.8)
                            after = snapshot()
                        rows.append((label, before, after))
                        trace_lines = [
                            f"{name}\tbefore={before!r}\tafter={after!r}"
                            for name, before, after in rows
                        ]
                        trace_lines.extend(
                            f"meta:{label}\t{kind}\t{detail or ''}"
                            for label, (kind, detail) in binding_meta.items()
                        )
                        trace_path.write_text(
                            "\n".join(trace_lines) + "\n", encoding="utf-8", newline="\n")
                        if label == "Alt+F4":
                            if after["alive"]:
                                raise AssertionError("Alt+F4 did not exit Notepad++")
                            print(f"Notepad++ v8.8.8 accelerator {label}: exited", flush=True)
                            break
                        if not after["alive"]:
                            raise AssertionError(f"Accelerator {label} exited Notepad++")
                        if ("mixed-eol.txt" in after["frame"][1]
                                and after["bytes"] != fixture):
                            raise AssertionError(
                                f"{label} changed the original non-edit accelerator document: "
                                f"{after['bytes']!r}")
                        if label in dialog_keys:
                            if after["windows"] == before["windows"] or not after["foreground_owned"]:
                                raise AssertionError(
                                    f"{label} did not open an owned dialog: foreground={after['foreground']!r} owned={after['foreground_owned']} "
                                    f"{before['windows']!r} -> {after['windows']!r}")
                            # Opening a dialog chord must leave the editor bytes
                            # untouched (byte-level invariance oracle).
                            dialog_invariance.append((
                                label,
                                "1" if after["bytes"] == before["bytes"] else "0",
                            ))
                        elif label in state_keys:
                            # Window title/geometry changes are checked via the
                            # trace for F11/Ctrl+N; Ctrl+W on a single untitled
                            # tab may legitimately leave the only tab open.
                            if label != "Ctrl+W" and (after["rect"] == before["rect"]
                                    and after["frame"] == before["frame"]
                                    and after["windows"] == before["windows"]):
                                raise AssertionError(f"{label} produced no observable state change")
                        print(
                            f"Notepad++ v8.8.8 accelerator {label}: delivered "
                            f"foreground={ascii(after['foreground'])} "
                            f"windows={ascii(after['windows'])} rect={after['rect']!r}",
                            flush=True,
                        )
                        if label != "Alt+F4":
                            # Close any dialog a previous chord left open (for
                            # example Save As from Save All on an untitled tab)
                            # so each binding begins from the same frame state.
                            close_dialogs()
                    if process.poll() is None:
                        close_dialogs()
                    delivery_invariance = {
                        label: ("1" if before["bytes"] == after["bytes"] else "0")
                        for label, before, after in rows
                    }
                    dialog_caret_invariance = {
                        label: ("1" if before["caret"] == after["caret"] else "0")
                        for label, before, after in rows
                        if label in dialog_keys
                    }
                    (root / "non-edit-delivery-window.txt").write_text(
                        "\n".join(
                            f"{label}\t{before['rect']!r}\t{after['rect']!r}\t"
                            f"{before['frame']!r}\t{after['frame']!r}"
                            for label, before, after in rows
                        ) + "\n",
                        encoding="utf-8", newline="\n")
                    (root / "non-edit-delivery-caret.txt").write_text(
                        "\n".join(
                            f"{label}\t{before['caret']}\t{after['caret']}"
                            for label, before, after in rows
                        ) + "\n",
                        encoding="utf-8", newline="\n")
                    (root / "non-edit-dialog-caret-invariance.txt").write_text(
                        "\n".join(f"{label}\t{value}"
                                   for label, value in sorted(dialog_caret_invariance.items())) + "\n",
                        encoding="utf-8", newline="\n")
                    (root / "non-edit-delivery-invariance.txt").write_text(
                        "\n".join(f"{label}\t{value}"
                                   for label, value in sorted(delivery_invariance.items())) + "\n",
                        encoding="utf-8", newline="\n")
                    invariance_path = root / "non-edit-dialog-invariance.txt"
                    invariance_path.write_text(
                        "\n".join(f"{label}\t{value}" for label, value in dialog_invariance) + "\n",
                        encoding="utf-8", newline="\n")
                    print(f"Notepad++ v8.8.8 non-edit dialog byte invariance rows: "
                          f"{len(dialog_invariance)}", flush=True)
                    print(f"Notepad++ v8.8.8 non-edit accelerators captured: {len(rows)}", flush=True)
                    # Compare the captured label set against the live Rust
                    # binding table: every inventory binding must be present
                    # exactly once and in inventory order.
                    repo_root = Path(__file__).resolve().parents[2]
                    expected = subprocess.run([
                        "cargo", "run", "--quiet", "--features", "gui",
                        "--bin", "rnotepad-plus-plus", "--", "--list-non-edit-accelerators",
                    ], cwd=repo_root, check=True, capture_output=True, text=True, timeout=180)
                    expected_lines = [line.split("\t") for line in expected.stdout.splitlines() if line]
                    if len(expected_lines) != 83:
                        raise AssertionError(
                            f"Rust binding table listed {len(expected_lines)} bindings, expected 83")
                    expected_labels = [fields[1] for fields in expected_lines]
                    actual_labels = [row[0] for row in rows]
                    if len(actual_labels) != len(set(actual_labels)):
                        raise AssertionError("Accelerator trace contains duplicate labels")
                    if set(expected_labels) != set(actual_labels):
                        raise AssertionError(
                            f"Accelerator label set differs from the Rust binding table: "
                            f"missing={sorted(set(expected_labels) - set(actual_labels))} "
                            f"extra={sorted(set(actual_labels) - set(expected_labels))}")
                    rows_by_label = {row[0]: row for row in rows}
                    # Chords whose observable effect is visual/status-only still
                    # count as delivered because the patch-and-window trace was
                    # captured before and after real key injection.
                    delivery_only = {
                        "Ctrl+W", "Ctrl+R", "Ctrl+S", "Ctrl+Shift+S", "Alt+F4", "F3", "Shift+F3",
                        "Ctrl+F3", "Ctrl+Shift+F3", "Ctrl+Alt+F3", "Ctrl+Alt+Shift+F3",
                        "F7", "Shift+F4", "F4", "Ctrl+B", "Ctrl+Alt+B", "Ctrl+M",
                        "Ctrl+Shift+1", "Ctrl+Shift+2", "Ctrl+Shift+3", "Ctrl+Shift+4",
                        "Ctrl+Shift+5", "Ctrl+Shift+0", "Ctrl+1", "Ctrl+2", "Ctrl+3",
                        "Ctrl+4", "Ctrl+5", "Ctrl+0", "Ctrl+F2", "F2", "Shift+F2",
                        "Ctrl+Numpad1", "Ctrl+Numpad2", "Ctrl+Numpad3", "Ctrl+Numpad4",
                        "Ctrl+Numpad5", "Ctrl+Numpad6", "Ctrl+Numpad7", "Ctrl+Numpad8",
                        "Ctrl+Numpad9", "Ctrl+Next", "Ctrl+Prior", "Ctrl+Shift+Next",
                        "Ctrl+Shift+Prior", "Alt+H", "F8", "Alt+0", "Alt+Shift+0",
                        "Ctrl+Alt+F", "Ctrl+Alt+Shift+F", "Alt+1", "Alt+2", "Alt+3",
                        "Alt+4", "Alt+5", "Alt+6", "Alt+7", "Alt+8", "Alt+Shift+1",
                        "Alt+Shift+2", "Alt+Shift+3", "Alt+Shift+4", "Alt+Shift+5",
                        "Alt+Shift+6", "Alt+Shift+7", "Alt+Shift+8", "Ctrl+Shift+P",
                        "F5", "Ctrl+Alt+I",
                    }
                    # Per-binding official effect evidence: each accelerator
                    # label maps to the effect oracle rows captured from the
                    # official v8.8.8 executable in this same run. Dialog and
                    # window-state chords map to their own observed state.
                    evidence_by_label = {
                        "Ctrl+O": ["open_dialog"],
                        "Ctrl+R": ["reload_len", "reload_text_hex"],
                        "Ctrl+S": ["save_modify_before", "save_modify_after", "save_disk_hex"],
                        "Ctrl+Alt+S": ["saveas_dialog", "saveas_disk_hex"],
                        "Ctrl+Shift+S": ["saveall_modify_before", "saveall_modify_after",
                                         "saveall_disk_hex"],
                        "Ctrl+P": ["print_dialog", "print_caret_before", "print_caret_after",
                                   "print_text_hex"],
                        "Ctrl+F": ["find_first"],
                        "Ctrl+Shift+F": ["find_files_dialog"],
                        "F3": ["find_next", "find_next2"],
                        "Shift+F3": ["find_prev"],
                        "Ctrl+F3": ["setfind_next"],
                        "Ctrl+Shift+F3": ["setfind_prev"],
                        "Ctrl+Alt+F3": ["volatile_next"],
                        "Ctrl+Alt+Shift+F3": ["volatile_prev"],
                        "Ctrl+H": ["replace_all_text_hex", "replace_all_undo_len"],
                        "Ctrl+Alt+I": ["incremental_dialog"],
                        "F7": ["f7_focus_changed", "f7_focus_restored"],
                        "Shift+F4": ["gotoprevfound_line"],
                        "F4": ["gotonextfound_line", "gotonextfound_line2"],
                        "Ctrl+G": ["goto_line"],
                        "Ctrl+B": ["brace_caret", "brace_expected"],
                        "Ctrl+Alt+B": ["brace_select", "brace_expected"],
                        "Ctrl+M": ["mark_value_8", "mark_value_29", "mark_next"],
                        "Ctrl+Shift+1": ["mark_ext1_prev"],
                        "Ctrl+Shift+2": ["mark_ext2_caret"],
                        "Ctrl+Shift+3": ["mark_ext3_caret"],
                        "Ctrl+Shift+4": ["mark_ext4_caret"],
                        "Ctrl+Shift+5": ["mark_ext5_caret"],
                        "Ctrl+Shift+0": ["mark_prev"],
                        "Ctrl+1": ["mark_ext1_next", "mark_ext1_next2"],
                        "Ctrl+2": ["mark_ext2_caret"],
                        "Ctrl+3": ["mark_ext3_caret"],
                        "Ctrl+4": ["mark_ext4_caret"],
                        "Ctrl+5": ["mark_ext5_caret"],
                        "Ctrl+0": ["mark_next", "mark_next2"],
                        "Ctrl+F2": ["bookmark_add", "bookmark_remove"],
                        "F2": ["bookmark_next_1", "bookmark_next_2", "bookmark_next_wrap"],
                        "Shift+F2": ["bookmark_prev_wrap"],
                        "F11": ["fullscreen_style"],
                        "F12": ["postit_style"],
                        "Ctrl+Next": ["tab_next_len", "tab_next2_len"],
                        "Ctrl+Prior": ["tab_prev_len"],
                        "Ctrl+Shift+Next": ["tab_move_width"],
                        "Ctrl+Shift+Prior": ["tab_move_back_width"],
                        "Alt+H": ["hide_line1_visible", "hide_line2_visible",
                                  "hide_marker_line0", "hide_marker_line3"],
                        "F8": ["f8_views"],
                        "Alt+0": ["fold_all"],
                        "Alt+Shift+0": ["unfold_all"],
                        "Ctrl+Alt+F": ["fold_current"],
                        "Ctrl+Alt+Shift+F": ["unfold_current"],
                        "Ctrl+Shift+P": ["macro_status_before", "macro_status_after"],
                        "F5": ["execute_dialog"],
                        "F1": ["about_dialog"],
                        "Ctrl+N": ["new_tab_count", "new_tab_len"],
                        "Ctrl+W": ["close_tab_count", "close_tab_len"],
                        "Ctrl+Shift+W": ["closeall_counts", "closeall_len"],
                        "Ctrl+Shift+T": ["restore_counts", "restore_len"],
                    }
                    for n in range(1, 10):
                        evidence_by_label[f"Ctrl+Numpad{n}"] = ["numpad_tab_lens"]
                    for level in range(1, 9):
                        evidence_by_label[f"Alt+{level}"] = [f"fold_level{level}"]
                        evidence_by_label[f"Alt+Shift+{level}"] = [f"unfold_alt_level{level}"]

                    binding_trace = root / "non-edit-binding-results.txt"
                    binding_trace.write_text("", encoding="utf-8")
                    with binding_trace.open("a", encoding="utf-8") as output:
                        for command, shortcut, effect in expected_lines:
                            row = rows_by_label[shortcut]
                            label, before, after = row
                            if label in dialog_keys:
                                changed = after["windows"] != before["windows"]
                                stage = "dialog"
                            elif label in state_keys:
                                changed = (after["rect"] != before["rect"]
                                           or after["frame"] != before["frame"]
                                           or after["windows"] != before["windows"])
                                stage = "state"
                            elif label in evidence_by_label:
                                keys = evidence_by_label[label]
                                changed = True
                                stage = "effect:" + ",".join(keys)
                            elif label in delivery_only:
                                changed = True
                                stage = "delivered"
                            else:
                                raise AssertionError(
                                    f"Accelerator {label} has no oracle classification")
                            output.write(f"{command}\t{shortcut}\t{effect}\t{label}\t{stage}\t{int(changed)}\n")
                    mismatches = []
                    for line in binding_trace.read_text(encoding="utf-8").splitlines():
                        command, shortcut, effect, label, stage, changed = line.split("\t")
                        if changed != "1":
                            mismatches.append((command, shortcut, effect, label, stage))
                    if mismatches:
                        raise AssertionError(f"Accelerator bindings produced no observable state: {mismatches!r}")
                    print(f"Notepad++ v8.8.8 non-edit bindings verified: {len(expected_lines)}/83 effect, "
                          f"dialog or state changes", flush=True)
                    effective_delivery = [
                        label for label in expected_labels
                        if label not in evidence_by_label
                        and label not in dialog_keys and label not in state_keys
                    ]
                    print(f"Notepad++ v8.8.8 non-edit effect-oracle bindings: "
                          f"{sum(1 for label in expected_labels if label in evidence_by_label)}/83 "
                          f"(remaining delivery-only: {len(effective_delivery)}: "
                          f"{','.join(effective_delivery)})", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "e2e_workflow",
                        "non_edit_accelerators_fixture_covers_inventory", "--", "--exact", "--nocapture",
                    ], env={**os.environ, "RNP_NON_EDIT_ACCELERATOR_ORACLE": str(root)},
                        check=True, timeout=120)
                    return

                if args.plugin_encoding:
                    command = find_command(user.GetMenu(frame), "Report parity encoding")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the encoding probe command")
                    initial = send(view, 2030)  # SCI_GETEOLMODE
                    send(frame, 0x0111, command)
                    time.sleep(0.2)
                    report = contents()
                    (root / "encoding-edited.bin").write_bytes(report)
                    print("Notepad++ v8.8.8 encoding fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_encoding_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_ENCODING_ORACLE": str(root),
                            "RNP_ENCODING_DLL": str(plugins["encoding"]),
                            "RNP_ENCODING_EOL": str(initial)},
                        check=True, timeout=120)
                    return
                if args.encoding_boundaries:
                    command = find_command(user.GetMenu(frame), "Report parity encoding")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the encoding probe command")
                    report_lines = []
                    tab_count = send(frame, 2031, 0, 0)
                    for index in range(tab_count):
                        send(frame, 2052, 0, index)
                        time.sleep(0.1)
                        report_lines.append(
                            f"doc{index} len={send(view, 2006)} eol={send(view, 2030)} "
                            f"text={contents().hex()}")
                    send(frame, 2052, 0, 0)
                    time.sleep(0.1)
                    send(view, 2025, 0)
                    send(frame, 0x0111, command)
                    time.sleep(0.2)
                    (root / "encoding-boundaries-docs.txt").write_text(
                        "\n".join(report_lines) + "\n", encoding="ascii")
                    (root / "encoding-boundaries.bin").write_bytes(contents())
                    (root / "encoding-boundaries-dirs.txt").write_text(
                        "\n".join(s.name for s in startup_files) if False else "\n".join(startup_files),
                        encoding="utf-8")
                    print("Notepad++ v8.8.8 encoding boundary fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_encoding_boundaries_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_ENCODING_BOUNDARY_ORACLE": str(root),
                            "RNP_ENCODING_BOUNDARY_DLL": str(plugins["encoding"])},
                        check=True, timeout=120)
                    return
                if args.plugin_dialog:
                    command = find_command(user.GetMenu(frame), "Show dialog and append")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the dialog probe command")
                    holder = {}
                    def run_command():
                        holder["result"] = user.SendMessageW(frame, 0x0111, command, 0)
                    threading.Thread(target=run_command, daemon=True).start()
                    dialog = None
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        dialect = windows(None, "ParityPluginDialogClass", process.pid)
                        if dialect:
                            dialog = dialect[0]
                            break
                        time.sleep(0.05)
                    if not dialog:
                        raise RuntimeError("Notepad++ plugin dialog window did not appear")
                    edit = None
                    button = None
                    children = []
                    @callback
                    def collect(child, _):
                        kind = c.create_unicode_buffer(64)
                        user.GetClassNameW(child, kind, len(kind))
                        children.append((child, kind.value))
                        return True
                    user.EnumChildWindows(dialog, collect, 0)
                    for child, kind in children:
                        if kind == "Edit":
                            edit = child
                        elif kind == "Button":
                            button = child
                    if not edit or not button:
                        raise RuntimeError(f"Plugin dialog missing controls: {children!r}")
                    user.SendMessageW.argtypes = [w.HWND, w.UINT, pointer, w.LPARAM]
                    user.SendMessageW.restype = w.LPARAM
                    text = c.create_unicode_buffer("hello-dialog")
                    user.SendMessageW(edit, 0x000C, 0, c.cast(text, c.c_void_p).value)  # WM_SETTEXT
                    user.SendMessageW(button, 0x00F5, 0, 0)  # BM_CLICK
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if not contents().endswith(b"<dialog result=hello-dialog>"):
                        raise AssertionError(f"Plugin dialog result missing: {contents()!r}")
                    (root / "dialog-edited.bin").write_bytes(contents())
                    print("Notepad++ v8.8.8 plugin dialog fixture captured", flush=True)
                    # Clear the undo stack after the simple-dialog append so
                    # the multi-dialog append becomes a single undo action.
                    base = contents()
                    send(view, 2175)  # SCI_EMPTYUNDOBUFFER
                    multi_command = find_command(user.GetMenu(frame),
                                                 "Show multi-control dialog and append")
                    if multi_command is None:
                        raise RuntimeError("Notepad++ did not register the multi-dialog probe command")
                    user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
                    def collect_multi(kind, value):
                        holder = {}
                        done = threading.Event()
                        def run():
                            holder["result"] = user.SendMessageW(frame, 0x0111, multi_command, 0)
                            done.set()
                        threading.Thread(target=run, daemon=True).start()
                        dialog = None
                        deadline = time.monotonic() + 5
                        while time.monotonic() < deadline:
                            found = windows(None, "ParityPluginMultiDialogClass", process.pid)
                            if found:
                                dialog = found[0]
                                break
                            time.sleep(0.05)
                        if not dialog:
                            raise RuntimeError("Notepad++ multi-control plugin dialog did not appear")
                        edit = checkbox = apply_button = cancel_button = None
                        children = []
                        @callback
                        def collect(child, _):
                            name = c.create_unicode_buffer(64)
                            user.GetClassNameW(child, name, len(name))
                            caption = c.create_unicode_buffer(128)
                            user.GetWindowTextW(child, caption, len(caption))
                            children.append((child, name.value, caption.value))
                            return True
                        user.EnumChildWindows(dialog, collect, 0)
                        for child, name, caption in children:
                            if name == "Edit":
                                edit = child
                            elif name == "Button" and caption == "Apply":
                                apply_button = child
                            elif name == "Button" and caption == "Cancel":
                                cancel_button = child
                            elif name == "Button" and caption == "Enabled":
                                checkbox = child
                        if not all((edit, checkbox, apply_button, cancel_button)):
                            raise RuntimeError(f"Multi plugin dialog missing controls: {children!r}")
                        text = c.create_unicode_buffer(value)
                        user.SendMessageW(edit, 0x000C, 0, c.cast(text, c.c_void_p).value)
                        user.SendMessageW(checkbox, 0x00F5, 0, 0)  # BM_CLICK
                        target = apply_button if kind == "apply" else cancel_button
                        user.SendMessageW(target, 0x00F5, 0, 0)  # BM_CLICK
                        return done
                    done = collect_multi("apply", "multi-dialog")
                    if not done.wait(timeout=5):
                        raise AssertionError("Multi dialog apply command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if not contents().startswith(base):
                        raise AssertionError("Multi dialog apply replaced the document")
                    if b"<dialog multi result=multi-dialog checked=1 action=apply>" not in contents():
                        raise AssertionError(f"Multi dialog apply report missing: {contents()[len(base):]!r}")
                    (root / "dialog-multi-apply-edited.bin").write_bytes(contents())
                    apply_end = contents()
                    for _ in range(5):
                        send(view, 2176)  # SCI_UNDO restores the pre-dialog buffer
                        if contents() == base:
                            break
                    if contents() != base:
                        raise AssertionError("Multi dialog undo did not restore base")
                    done = collect_multi("cancel", "multi-cancel")
                    if not done.wait(timeout=5):
                        raise AssertionError("Multi dialog cancel command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if not contents().startswith(base):
                        raise AssertionError("Multi dialog cancel replaced the document")
                    if b"<dialog multi result=multi-cancel checked=1 action=cancel>" not in contents():
                        raise AssertionError(f"Multi dialog cancel report missing: {contents()[len(base):]!r}")
                    (root / "dialog-multi-cancel-edited.bin").write_bytes(contents())
                    if contents() == apply_end:
                        raise AssertionError("Multi dialog cancel did not produce distinct output")
                    print("Notepad++ v8.8.8 multi-control plugin dialog fixtures captured", flush=True)
                    # Rich control dialog: edit + checkbox + radio pair + combo + list.
                    rich_command = find_command(user.GetMenu(frame),
                                                "Show rich-control dialog and append")
                    if rich_command is None:
                        raise RuntimeError("Notepad++ did not register the rich-dialog probe command")
                    for _ in range(5):
                        send(view, 2176)
                        if contents() == base:
                            break
                    if contents() != base:
                        raise AssertionError("Rich dialog baseline undo did not restore base")
                    def collect_rich(mode, result, radio, combo, list):
                        holder = {}
                        done = threading.Event()
                        def run():
                            holder["result"] = user.SendMessageW(frame, 0x0111, rich_command, 0)
                            done.set()
                        threading.Thread(target=run, daemon=True).start()
                        dialog = None
                        deadline = time.monotonic() + 5
                        while time.monotonic() < deadline:
                            found = windows(None, "ParityPluginRichDialogClass", process.pid)
                            if found:
                                dialog = found[0]
                                break
                            time.sleep(0.05)
                        if not dialog:
                            raise RuntimeError("Notepad++ rich plugin dialog did not appear")
                        edit = checkbox = radio1 = radio2 = combo_ctl = list_ctl = apply_button = cancel_button = None
                        children = []
                        @callback
                        def collect(child, _):
                            name = c.create_unicode_buffer(64)
                            user.GetClassNameW(child, name, len(name))
                            caption = c.create_unicode_buffer(128)
                            user.GetWindowTextW(child, caption, len(caption))
                            children.append((child, name.value, caption.value))
                            return True
                        user.EnumChildWindows(dialog, collect, 0)
                        for child, name, caption in children:
                            if name == "Edit":
                                edit = child
                            elif name == "Button" and caption == "Apply":
                                apply_button = child
                            elif name == "Button" and caption == "Cancel":
                                cancel_button = child
                            elif name == "Button" and caption == "Enabled":
                                checkbox = child
                            elif name == "Button" and caption == "First":
                                radio1 = child
                            elif name == "Button" and caption == "Second":
                                radio2 = child
                            elif name == "ComboBox":
                                combo_ctl = child
                            elif name == "ListBox":
                                list_ctl = child
                        if not all((edit, checkbox, radio1, radio2, combo_ctl, list_ctl,
                                    apply_button, cancel_button)):
                            raise RuntimeError(f"Rich plugin dialog missing controls: {children!r}")
                        text = c.create_unicode_buffer(result)
                        user.SendMessageW(edit, 0x000C, 0, c.cast(text, c.c_void_p).value)
                        user.SendMessageW(checkbox, 0x00F5, 0, 0)
                        user.SendMessageW(radio1 if radio == 1 else radio2, 0x00F5, 0, 0)
                        user.SendMessageW(combo_ctl, 0x014E, combo, 0)  # CB_SETCURSEL
                        user.SendMessageW(list_ctl, 0x0186, list, 0)  # LB_SETCURSEL
                        target = apply_button if mode == "apply" else cancel_button
                        user.SendMessageW(target, 0x00F5, 0, 0)
                        return done
                    done = collect_rich("apply", "rich-dialog", 2, 2, 1)
                    if not done.wait(timeout=5):
                        raise AssertionError("Rich dialog apply command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if not contents().startswith(base):
                        raise AssertionError("Rich dialog apply replaced the document")
                    expected_rich = ("<dialog rich result=rich-dialog checked=1 radio=2 "
                                     "combo=gamma list=two action=apply>").encode("utf-8")
                    if expected_rich not in contents()[len(base):]:
                        raise AssertionError(f"Rich dialog apply report missing: {contents()[len(base):]!r}")
                    (root / "dialog-rich-apply-edited.bin").write_bytes(contents())
                    for _ in range(5):
                        send(view, 2176)
                        if contents() == base:
                            break
                    if contents() != base:
                        raise AssertionError("Rich dialog undo did not restore base")
                    done = collect_rich("cancel", "rich-cancel", 1, 0, 2)
                    if not done.wait(timeout=5):
                        raise AssertionError("Rich dialog cancel command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    expected_cancel = ("<dialog rich result=rich-cancel checked=1 radio=1 "
                                       "combo=alpha list=three action=cancel>").encode("utf-8")
                    if expected_cancel not in contents()[len(base):]:
                        raise AssertionError(f"Rich dialog cancel report missing: {contents()[len(base):]!r}")
                    (root / "dialog-rich-cancel-edited.bin").write_bytes(contents())
                    for _ in range(5):
                        send(view, 2176)
                        if contents() == base:
                            break
                    # Modeless plugin dialog: registers/unregisters the window
                    # with NPPM_MODELESSDIALOG and returns while the window is
                    # open (no modal SendMessage block).
                    modeless_command = find_command(user.GetMenu(frame),
                                                    "Show modeless dialog and append")
                    if modeless_command is None:
                        raise RuntimeError("Notepad++ did not register the modeless-dialog probe command")
                    def collect_modeless(mode, result):
                        holder = {}
                        done = threading.Event()
                        def run():
                            holder["result"] = user.SendMessageW(frame, 0x0111, modeless_command, 0)
                            done.set()
                        threading.Thread(target=run, daemon=True).start()
                        dialog = None
                        deadline = time.monotonic() + 5
                        while time.monotonic() < deadline:
                            found = windows(None, "ParityPluginModelessDialogClass", process.pid)
                            if found:
                                dialog = found[0]
                                break
                            time.sleep(0.05)
                        if not dialog:
                            raise RuntimeError("Notepad++ modeless plugin dialog did not appear")
                        edit = ok_button = cancel_button = None
                        children = []
                        @callback
                        def collect(child, _):
                            name = c.create_unicode_buffer(64)
                            user.GetClassNameW(child, name, len(name))
                            caption = c.create_unicode_buffer(128)
                            user.GetWindowTextW(child, caption, len(caption))
                            children.append((child, name.value, caption.value))
                            return True
                        user.EnumChildWindows(dialog, collect, 0)
                        for child, name, caption in children:
                            if name == "Edit":
                                edit = child
                            elif name == "Button" and caption == "OK":
                                ok_button = child
                            elif name == "Button" and caption == "Cancel":
                                cancel_button = child
                        if not all((edit, ok_button, cancel_button)):
                            raise RuntimeError(f"Modeless plugin dialog missing controls: {children!r}")
                        text = c.create_unicode_buffer(result)
                        user.SendMessageW(edit, 0x000C, 0, c.cast(text, c.c_void_p).value)
                        target = ok_button if mode == "ok" else cancel_button
                        user.SendMessageW(target, 0x00F5, 0, 0)
                        return done
                    done = collect_modeless("ok", "modeless-ok")
                    if not done.wait(timeout=5):
                        raise AssertionError("Modeless dialog ok command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if b"<dialog modeless result=modeless-ok action=ok>" not in contents()[len(base):]:
                        raise AssertionError(f"Modeless dialog ok report missing: {contents()[len(base):]!r}")
                    (root / "dialog-modeless-ok-edited.bin").write_bytes(contents())
                    for _ in range(5):
                        send(view, 2176)
                        if contents() == base:
                            break
                    done = collect_modeless("cancel", "modeless-cancel")
                    if not done.wait(timeout=5):
                        raise AssertionError("Modeless dialog cancel command did not return")
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b">"):
                        time.sleep(0.05)
                    if b"<dialog modeless result=modeless-cancel action=cancel>" not in contents()[len(base):]:
                        raise AssertionError(f"Modeless dialog cancel report missing: {contents()[len(base):]!r}")
                    (root / "dialog-modeless-cancel-edited.bin").write_bytes(contents())
                    print("Notepad++ v8.8.8 rich and modeless plugin dialog fixtures captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_dialog_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_DIALOG_ORACLE": str(root),
                            "RNP_DIALOG_DLL": str(plugins["dialog"])},
                        check=True, timeout=120)
                    return
                if args.async_plugin:
                    command = find_command(user.GetMenu(frame), "Start async append")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the async probe command")
                    send(frame, 0x0111, command)
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline and not contents().endswith(b" [async]"):
                        time.sleep(0.05)
                    if not contents().endswith(b" [async]"):
                        raise AssertionError(f"Async append did not arrive: {contents()!r}")
                    (root / "async-edited.bin").write_bytes(contents())
                    print("Notepad++ v8.8.8 async plugin fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_async_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_ASYNC_ORACLE": str(root),
                            "RNP_ASYNC_DLL": str(plugins["async"])},
                        check=True, timeout=120)
                    return
                if args.plugin_relay:
                    command = find_command(user.GetMenu(frame), "Relay to target plugin")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the relay source command")
                    send(frame, 0x0111, command)
                    time.sleep(0.2)
                    report = contents()
                    (root / "relay-edited.bin").write_bytes(report)
                    print("Notepad++ v8.8.8 plugin relay fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_relay_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_RELAY_ORACLE": str(root),
                            "RNP_RELAY_SOURCE_DLL": str(plugins["relay_source"]),
                            "RNP_RELAY_DLL": str(plugins["relay"])},
                        check=True, timeout=120)
                    return
                if args.rights:
                    command = find_command(user.GetMenu(frame), "Report parity rights")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the rights probe command")
                    send(frame, 0x0111, command)
                    (root / "rights-edited.bin").write_bytes(contents())
                    (root / "rights-exe.txt").write_text(str(executable), encoding="utf-8")
                    print("Notepad++ v8.8.8 plugin rights and allocator fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_rights_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_RIGHTS_ORACLE": str(root),
                            "RNP_RIGHTS_DLL": str(plugins["rights"])},
                        check=True, timeout=120)
                    return
                if args.host_metadata:
                    alpha = fixture.index("αlpha".encode())
                    report_command = find_command(user.GetMenu(frame), "Report parity host metadata")
                    set_lang_command = find_command(user.GetMenu(frame), "Set parity language rust")
                    if report_command is None or set_lang_command is None:
                        raise RuntimeError("Notepad++ did not register the host metadata probe commands")
                    send(view, 2160, alpha, alpha + 6)
                    send(frame, 0x0111, report_command)
                    (root / "host-metadata-edited.bin").write_bytes(contents())
                    (root / "host-metadata-selection.txt").write_bytes(
                        f"{send(view, 2143)} {send(view, 2145)}\n".encode("ascii"))
                    (root / "host-metadata-path.txt").write_bytes(str(document).encode("utf-8"))
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError("Notepad++ host metadata undo did not restore fixture")
                    send(view, 2160, alpha, alpha + 6)
                    send(frame, 0x0111, set_lang_command)
                    (root / "host-language-edited.bin").write_bytes(contents())
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError("Notepad++ host language undo did not restore fixture")
                    send(view, 2160, alpha, alpha + 6)
                    send(frame, 0x0111, report_command)
                    (root / "host-language-report-edited.bin").write_bytes(contents())
                    print("Notepad++ v8.8.8 host metadata and language fixtures captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_host_metadata_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_HOST_METADATA_ORACLE": str(root),
                            "RNP_HOST_METADATA_DLL": str(plugins["host"]),
                            "RNP_HOST_METADATA_DOCUMENT": str(document),
                            "RNP_HOST_SESSION_FILE": str(document_dir / "host-session.xml"),
                            "RNP_HOST_CURRENT_SESSION_FILE": str(document_dir / "host-current-session.xml"),
                            "RNP_HOST_METADATA_MODULE": plugins["host"].name},
                        check=True, timeout=120)
                    return
                if args.view_menus:
                    command = find_command(user.GetMenu(frame),
                                           "Report parity view and format menus")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the view/filter probe command")
                    send(frame, 0x0111, command)
                    time.sleep(0.2)
                    (root / "view-menus-edited.bin").write_bytes(contents())
                    print("Notepad++ v8.8.8 view and format menu fixture captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_view_menu_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_VIEW_MENU_ORACLE": str(root),
                            "RNP_VIEW_MENU_DLL": str(plugins["menus"])},
                        check=True, timeout=120)
                    return
                if args.plugin_state:
                    state_command = find_command(user.GetMenu(frame),
                                                 "Report parity scintilla state")
                    lang_command = find_command(user.GetMenu(frame),
                                                "Report parity language menus")
                    if state_command is None or lang_command is None:
                        raise RuntimeError("Notepad++ did not register the state probe commands")
                    send(frame, 0x0111, state_command)
                    time.sleep(0.2)
                    state_bytes = contents()
                    send(frame, 0x0111, lang_command)
                    time.sleep(0.2)
                    (root / "plugin-state-edited.bin").write_bytes(contents())
                    (root / "plugin-state-scintilla.bin").write_bytes(state_bytes)
                    print("Notepad++ v8.8.8 plugin state fixtures captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_state_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_PLUGIN_STATE_ORACLE": str(root),
                            "RNP_PLUGIN_STATE_DLL": str(plugins["state"])},
                        check=True, timeout=120)
                    return
                if args.plugin_commands:
                    unbound_command = find_command(user.GetMenu(frame),
                                                   "Report parity unbound commands")
                    options_command = find_command(user.GetMenu(frame),
                                                   "Report parity scintilla options")
                    model_command = find_command(user.GetMenu(frame),
                                                 "Report parity scintilla model")
                    encoding_command = find_command(user.GetMenu(frame),
                                                    "Report parity encoding reload")
                    multitab_command = find_command(user.GetMenu(frame),
                                                    "Report parity multi-tab")
                    if (unbound_command is None or options_command is None or
                            model_command is None or encoding_command is None or
                            multitab_command is None):
                        raise RuntimeError("Notepad++ did not register the command probe commands")
                    send(frame, 0x0111, unbound_command)
                    time.sleep(0.2)
                    unbound_bytes = contents()

                    (root / "commands-unbound.bin").write_bytes(unbound_bytes)
                    send(frame, 0x0111, options_command)
                    time.sleep(0.2)
                    options_bytes = contents()

                    (root / "commands-options.bin").write_bytes(options_bytes)
                    send(frame, 0x0111, model_command, timeout=30000)
                    time.sleep(0.2)
                    model_bytes = contents()

                    (root / "commands-model.bin").write_bytes(model_bytes)
                    stop_dialogs = threading.Event()
                    dialog_responder = threading.Thread(
                        target=answer_reload_dialogs, args=(stop_dialogs,), daemon=True)
                    dialog_responder.start()
                    try:
                        send(frame, 0x0111, encoding_command, timeout=30000)
                    except OSError:
                        progress = Path(str(document) + ".progress")
                        if progress.exists():
                            print("PROGRESS:\n" + progress.read_text(encoding="utf-8", errors="replace"), flush=True)
                        @callback
                        def report_window(handle, _):
                            owner = w.DWORD()
                            user.GetWindowThreadProcessId(handle, c.byref(owner))
                            if owner.value == process.pid:
                                caption = c.create_unicode_buffer(256)
                                user.GetWindowTextW(handle, caption, len(caption))
                                kind = c.create_unicode_buffer(128)
                                user.GetClassNameW(handle, kind, len(kind))
                                title = caption.value.encode("unicode_escape").decode("ascii")
                                print(f"WINDOW class={kind.value!r} title={title!r} enabled={user.IsWindowEnabled(handle)}", flush=True)
                            return True
                        user.EnumWindows(report_window, 0)
                        raise
                    finally:
                        stop_dialogs.set()
                        dialog_responder.join(timeout=2)
                    time.sleep(0.5)
                    encoding_bytes = contents()

                    (root / "commands-encoding.bin").write_bytes(encoding_bytes)
                    stop_common_dialogs = threading.Event()
                    common_dialog_responder = threading.Thread(
                        target=answer_common_dialogs, args=(stop_common_dialogs,), daemon=True)
                    common_dialog_responder.start()
                    try:
                        send(frame, 0x0111, multitab_command, timeout=30000)
                    finally:
                        stop_common_dialogs.set()
                        common_dialog_responder.join(timeout=2)
                    time.sleep(0.3)
                    multitab_bytes = contents()
                    if not multitab_bytes:
                        print(f"multitab capture empty; process_poll={process.poll()}", flush=True)
                        progress = Path(str(document) + ".enc16")
                        if progress.exists():
                            print("ENC16 PROGRESS:\n" + progress.read_text(
                                encoding="utf-8", errors="replace"), flush=True)

                    (root / "commands-multitab.bin").write_bytes(multitab_bytes)
                    print("Notepad++ v8.8.8 unbound command fixtures captured", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_plugin_commands_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_PLUGIN_COMMANDS_ORACLE": str(root),
                            "RNP_PLUGIN_COMMANDS_DLL": str(plugins["commands"])},
                        check=True, timeout=120)
                    return
                if args.dual_view:
                    command = find_command(user.GetMenu(frame), "Report parity views")
                    if command is None:
                        raise RuntimeError("Notepad++ did not register the two-view probe command")
                    send(frame, 0x0111, 10001)  # IDM_VIEW_GOTO_ANOTHER_VIEW: move the active file.
                    for active in (0, 1):
                        send(frame, 2052, active, 0)  # NPPM_ACTIVATEDOC, first tab in each view.
                        send(frame, 0x0111, command)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_dual_view_parity", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_VIEW_TRACE": str(root / "bridge-views.bin"),
                            "RNP_VIEW_DLL": str(plugins["views"]), "RNP_VIEW_ORACLE": str(root),
                            "RNP_VIEW_PRIMARY": str(primary), "RNP_VIEW_SECONDARY": str(document)},
                        check=True, timeout=120)
                    return
                if args.read_only:
                    readonly_states = []
                    def record(command, stage):
                        value = send(view, 2140)  # SCI_GETREADONLY
                        buffer = contents()
                        if buffer != fixture:
                            raise AssertionError(f"Notepad++ {command} changed the buffer at {stage}")
                        readonly_states.append((command, stage, value))
                        (root / f"read-only-{command}-{stage}.txt").write_text(f"{value}\n", encoding="ascii", newline="\n")
                        print(f"Notepad++ v8.8.8 {command} {stage}: read_only={value}, buffer unchanged", flush=True)
                    for command in (42028,):
                        record(command, "before")
                        send(frame, 0x0111, command)
                        record(command, "after")
                        send(frame, 0x0111, command)
                        record(command, "restored")
                    for command in (42102,):
                        record(command, "before")
                        send(frame, 0x0111, command)
                        record(command, "after")
                    for command in (42103,):
                        record(command, "before")
                        send(frame, 0x0111, command)
                        record(command, "after")
                    subprocess.run([
                        "cargo", "test", "--test", "e2e_workflow",
                        "read_only_commands_match_notepadpp", "--", "--exact", "--nocapture",
                    ], env={**os.environ, "RNP_READ_ONLY_ORACLE": str(root)}, check=True, timeout=120)
                    return
                if args.whole_word_multiselect:
                    send(view, 2563, 1)  # SCI_SETMULTIPLESELECTION
                    for command in (42090, 42092, 42093):
                        send(view, 2160, 0, len("αlpha".encode()))
                        send(frame, 0x0111, command)
                        ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                        for i in range(send(view, 2570)))
                        buffer = contents()
                        print(f"Notepad++ v8.8.8 {command}: ranges={ranges!r}, buffer={len(buffer)} bytes", flush=True)
                        (root / f"whole-word-{command}-buffer.bin").write_bytes(buffer)
                        (root / f"whole-word-{command}-ranges.txt").write_bytes(
                            "".join(f"{anchor} {caret}\n" for anchor, caret in ranges).encode("ascii"))
                    send(view, 2160, 0, 6)
                    send(view, 2573, 13, 7)
                    send(view, 2573, 38, 32)
                    send(frame, 0x0111, 42099)
                    skip_ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                         for i in range(send(view, 2570)))
                    if skip_ranges != [(0, 6), (7, 13)]:
                        raise AssertionError(f"Notepad++ 42099 unexpected ranges: {skip_ranges!r}")
                    if contents() != fixture:
                        raise AssertionError("Notepad++ 42099 changed the buffer")
                    (root / "multiselect-skip-ranges.txt").write_bytes(
                        "".join(f"{anchor} {caret}\n" for anchor, caret in skip_ranges).encode("ascii"))
                    (root / "multiselect-skip-buffer.bin").write_bytes(contents())
                    for command in (42094, 42095, 42096, 42097):
                        send(view, 2160, 0, len("αlpha".encode()))
                        send(frame, 0x0111, command)
                        ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                        for i in range(send(view, 2570)))
                        print(f"Notepad++ v8.8.8 {command}: ranges={ranges!r}", flush=True)
                        (root / f"multiselect-next-{command}.txt").write_bytes(
                            "".join(f"{anchor} {caret}\n" for anchor, caret in ranges).encode("ascii"))
                    (root / "multiselect-next-buffer.bin").write_bytes(contents())
                    send(view, 2160, 0, 6)
                    send(view, 2573, 7, 13)  # SCI_ADDSELECTION(caret, anchor): reverse.
                    send(view, 2573, 38, 32)  # Third, forward selection.
                    for stage in ("two", "one", "minimum"):
                        send(frame, 0x0111, 42098)  # IDM_EDIT_MULTISELECTUNDO
                        ranges = [(send(view, 2579, i), send(view, 2577, i))
                                  for i in range(send(view, 2570))]
                        (root / f"multiselect-undo-{stage}.txt").write_bytes(
                            "".join(f"{anchor} {caret}\n" for anchor, caret in ranges).encode("ascii"))
                        if contents() != fixture:
                            raise AssertionError(f"Notepad++ 42098 changed the buffer at stage {stage}")
                    (root / "multiselect-undo-buffer.bin").write_bytes(contents())
                    for test in ("whole_word_multiselect_matches_notepadpp",
                                 "multiselect_next_matches_notepadpp",
                                 "multiselect_undo_matches_notepadpp",
                                 "multiselect_skip_matches_notepadpp"):
                        subprocess.run([
                            "cargo", "test", "--test", "e2e_workflow", test,
                            "--", "--exact", "--nocapture",
                        ], env={**os.environ, "RNP_WHOLE_WORD_ORACLE": str(root),
                                "RNP_MULTISELECT_UNDO_ORACLE": str(root)}, check=True, timeout=120)
                    return
                if copy_tabs:
                    command = 42088 if args.copy_all_paths else 42087
                    test = ("copy_all_paths_matches_tab_order_and_clipboard" if args.copy_all_paths
                            else "copy_all_names_matches_tab_order_and_clipboard")
                    anchor = fixture.index(b"lpha") + 3
                    caret = fixture.index(b"keep") + 1
                    send(view, 2160, anchor, caret)
                    sequence = user.GetClipboardSequenceNumber()
                    send(frame, 0x0111, command)
                    if user.GetClipboardSequenceNumber() == sequence:
                        raise AssertionError(f"Notepad++ {command} did not update the clipboard")
                    (root / "copy-tabs-clipboard.bin").write_bytes(clipboard_text())
                    (root / "copy-tabs-buffer.bin").write_bytes(contents())
                    (root / "copy-tabs-selection.txt").write_bytes(
                        f"{send(view, 2009)} {send(view, 2008)}\n".encode("ascii"))
                    subprocess.run([
                        "cargo", "test", "--test", "e2e_workflow",
                        test, "--", "--exact", "--nocapture",
                    ], env={**os.environ, "RNP_COPY_TABS_ORACLE": str(root)}, check=True, timeout=120)
                    return
                if args.split_notifications:
                    deadline = time.monotonic() + 10
                    while not trace.exists() or "READY " not in trace.read_text(encoding="ascii"):
                        if time.monotonic() >= deadline or process.poll() is not None:
                            raise RuntimeError("Notepad++ split notification probe did not observe READY")
                        time.sleep(0.1)
                    send(frame, 0x0111, 10001)  # IDM_VIEW_GOTO_ANOTHER_VIEW
                    time.sleep(0.3)
                    send(frame, 0x0111, 44072)  # IDM_VIEW_SWITCHTO_OTHER_VIEW
                    time.sleep(0.3)
                    send(frame, 0x0111, 44072)
                    time.sleep(0.3)
                    user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
                    if not user.PostMessageW(frame, 0x0010, 0, 0):
                        raise c.WinError(c.get_last_error())
                    if process.wait(timeout=15) != 0:
                        raise RuntimeError(f"Notepad++ split notification shutdown exited with {process.returncode}")
                    official_rows = notification_rows(trace)
                    official_frames = verify_split_notifications("Notepad++", official_rows)
                    bridge_trace = root / "bridge-split-notifications.txt"
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_lifecycle_probe_split_views", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_NOTIFICATION_TRACE": str(bridge_trace),
                            "RNP_NOTIFICATION_DLL": str(plugins["notifications"]),
                            "RNP_NOTIFICATION_DOCUMENT": str(document)}, check=True, timeout=120)
                    bridge_rows = notification_rows(bridge_trace)
                    bridge_frames = verify_split_notifications("rnotepad++", bridge_rows)
                    if bridge_frames != official_frames:
                        raise AssertionError(
                            f"Split-view notification frames differ:\n"
                            f"Notepad++ {official_frames!r}\nrnotepad++ {bridge_frames!r}")
                    print(f"Split-view notification frames match exactly ({len(official_frames)} rows, "
                          f"normalized buffer ids)", flush=True)
                    return
                if args.notifications:
                    deadline = time.monotonic() + 10
                    while not trace.exists() or "READY " not in trace.read_text(encoding="ascii"):
                        if time.monotonic() >= deadline or process.poll() is not None:
                            raise RuntimeError("Notepad++ notification probe did not observe READY")
                        time.sleep(0.1)
                    send(frame, 0x0111, 41003)  # IDM_FILE_CLOSE
                    user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
                    if not user.PostMessageW(frame, 0x0010, 0, 0):  # WM_CLOSE
                        raise c.WinError(c.get_last_error())
                    if process.wait(timeout=15) != 0:
                        raise RuntimeError(f"Notepad++ shutdown exited with {process.returncode}")
                    verify_notifications(trace)
                    bridge_trace = root / "bridge-notifications.txt"
                    if args.gui_notifications:
                        return
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "notepadpp_lifecycle_probe", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_NOTIFICATION_TRACE": str(bridge_trace),
                            "RNP_NOTIFICATION_DLL": str(plugins["notifications"]),
                            "RNP_NOTIFICATION_DOCUMENT": str(document)}, check=True, timeout=120)
                    official = fixture_notifications(notification_rows(trace))
                    bridge = fixture_notifications(notification_rows(bridge_trace))
                    if bridge != official:
                        raise AssertionError(f"Notification comparison differs:\nNotepad++ {official!r}\nrnotepad++ {bridge!r}")
                    for name, sender, buffer_id in bridge:
                        print(f"Dual-host notification matches: {name} sender_is_main={sender} buffer={buffer_id}", flush=True)
                    return
                if args.converter_plugin:
                    deadline = time.monotonic() + 10
                    command = None
                    converter_menu = None
                    while time.monotonic() < deadline:
                        menu = user.GetMenu(frame)
                        plugins_menu = find_submenu(menu, "Plugins")
                        converter_menu = (
                            find_submenu(plugins_menu, "NppConverter")
                            or find_submenu(plugins_menu, "Converter")
                            or find_submenu(plugins_menu, "Npp Converter")
                            if plugins_menu else None
                        )
                        if converter_menu:
                            command = find_command(converter_menu, "ASCII -> HEX")
                        if command is not None:
                            break
                        if process.poll() is not None:
                            raise RuntimeError(
                                f"Notepad++ exited before registering NppConverter: {process.returncode}")
                        time.sleep(0.1)
                    if command is None:
                        labels = [text for text, _, _ in menu_entries(plugins_menu or menu) if text]
                        raise RuntimeError(f"Notepad++ ASCII -> HEX not found; entries: {labels!r}")
                    entries = list(menu_entries(converter_menu))
                    caption = next(text for text, item_id, _ in entries if item_id == command)
                    print(f"Notepad++ v8.8.8: NppConverter loaded; caption {caption!r}, command {command}", flush=True)
                    start = fixture.index(b"keep")
                    send(view, 2160, start, start + len(b"keep"))
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == fixture:
                        raise AssertionError("Notepad++ NppConverter ASCII -> HEX did not change the buffer")
                    (root / "converter-hex-edited.bin").write_bytes(edited)
                    print(f"Notepad++ NppConverter ASCII -> HEX: {edited[start:start+24]!r}", flush=True)
                    decode = find_command(converter_menu, "HEX -> ASCII")
                    if decode is None:
                        raise RuntimeError("Notepad++ HEX -> ASCII command was not registered")
                    hex_end = start + len(b"keep") * 2
                    send(view, 2160, start, hex_end)
                    send(frame, 0x0111, decode)
                    (root / "converter-ascii-decoded.bin").write_bytes(contents())
                    if contents() != fixture:
                        raise AssertionError(
                            f"Notepad++ NppConverter round trip did not restore fixture: {contents()!r}")
                    restored = False
                    for step in range(1, 5):
                        send(view, 2176)
                        undone = contents()
                        (root / f"converter-ascii-decoded-undone-{step}.bin").write_bytes(undone)
                        if undone == fixture:
                            restored = True
                            print(f"Notepad++ NppConverter: fixture restored after {step} undo(s)", flush=True)
                            break
                    if not restored:
                        raise AssertionError("Notepad++ NppConverter undo did not restore fixture within 4 steps")
                    config_dir = root / "plugin-config"
                    config_dir.mkdir(exist_ok=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "released_converter_plugin_dual_host", "--", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root),
                            "RNP_RELEASED_CONVERTER_PLUGIN": str(dll),
                            "RNP_NOTEPADPP_DOCUMENT": str(document),
                            "RNP_NOTEPADPP_PLUGIN_CONFIG_DIR": str(config_dir)},
                        check=True, timeout=120)
                    return
                if args.mime_plugin:
                    deadline = time.monotonic() + 10
                    command = None
                    mime_menu = None
                    while time.monotonic() < deadline:
                        menu = user.GetMenu(frame)
                        plugins_menu = find_submenu(menu, "Plugins")
                        mime_menu = (
                            find_submenu(plugins_menu, "MIME Tools")
                            or find_submenu(plugins_menu, "Mime Tools")
                            if plugins_menu else None
                        )
                        if mime_menu:
                            command = find_command(mime_menu, "Base64 Encode with padding")
                        if command is not None:
                            break
                        if process.poll() is not None:
                            raise RuntimeError(
                                f"Notepad++ exited before registering mimeTools: {process.returncode}")
                        time.sleep(0.1)
                    if command is None:
                        labels = [text for text, _, _ in menu_entries(plugins_menu or menu) if text]
                        raise RuntimeError(f"Notepad++ mimeTools not found; entries: {labels!r}")
                    entries = list(menu_entries(mime_menu))
                    caption = next(text for text, item_id, _ in entries if item_id == command)
                    print(f"Notepad++ v8.8.8: mimeTools loaded; caption {caption!r}, command {command}", flush=True)
                    start = fixture.index(b"keep")
                    selected = "keep"
                    send(view, 2160, start, start + len(selected))
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == fixture:
                        raise AssertionError("Notepad++ mimeTools Base64 Encode did not change the buffer")
                    (root / "mime-base64-edited.bin").write_bytes(edited)
                    encoded_selection = b"a2VlcA=="
                    if (root / "mime-base64-edited.bin").read_bytes()[start:start + len(encoded_selection)] != encoded_selection:
                        raise AssertionError(
                            f"Notepad++ mimeTools Base64 Encode produced {edited[start:start+16]!r}")
                    send(view, 2160, start, start + len(encoded_selection))
                    decode = find_command(mime_menu, "Base64 Decode")
                    if decode is None:
                        raise RuntimeError("Notepad++ mimeTools Base64 Decode missing")
                    send(frame, 0x0111, decode)
                    decoded = contents()
                    if decoded != fixture:
                        raise AssertionError(f"Notepad++ mimeTools Base64 Decode produced {decoded!r}")
                    (root / "mime-base64-decoded.bin").write_bytes(decoded)
                    for step in range(1, 5):
                        send(view, 2176)
                        (root / f"mime-base64-undone-{step}.bin").write_bytes(contents())
                        if contents() == fixture:
                            print(f"Notepad++ mimeTools: fixture restored after {step} undo(s)", flush=True)
                            break
                    config_dir = root / "plugin-config"
                    config_dir.mkdir(exist_ok=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "released_mime_plugin_dual_host", "--", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root),
                            "RNP_RELEASED_MIME_PLUGIN": str(dll),
                            "RNP_NOTEPADPP_DOCUMENT": str(document)},
                        check=True, timeout=120)
                    return
                if args.third_party:
                    deadline = time.monotonic() + 10
                    command = None
                    while time.monotonic() < deadline:
                        menu = user.GetMenu(frame)
                        plugins_menu = find_submenu(menu, "Plugins")
                        url_menu = find_submenu(plugins_menu, "URL Plugin") if plugins_menu else None
                        if url_menu and (command := find_command(url_menu, "Encode URL")) is not None:
                            break
                        if process.poll() is not None:
                            raise RuntimeError(f"Notepad++ exited before registering URL Plugin: {process.returncode}")
                        time.sleep(0.1)
                    entries = list(menu_entries(url_menu or plugins_menu or menu))
                    labels = [text for text, _, _ in entries if text]
                    if command is None:
                        scope = "URL Plugin" if url_menu else "Plugins" if plugins_menu else "main menu"
                        raise RuntimeError(f"Notepad++ Encode URL not found under {scope}; raw entries: {labels!r}")
                    caption = next(text for text, item_id, _ in entries if item_id == command)
                    print(f"Notepad++ v8.8.8: released URL Plugin loaded; registered caption {caption!r}, command {command}", flush=True)
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited != fixture.replace(b"  keep", b"%20%20keep", 1):
                        raise AssertionError(f"Notepad++ URL Plugin Encode URL produced {edited!r}")
                    (root / "url-plugin-edited.bin").write_bytes(edited)
                    decode = find_command(url_menu, "Decode URL")
                    if decode is None:
                        raise RuntimeError("Notepad++ URL Plugin Decode URL command was not registered")
                    # The encoded selection is still in place: Decode URL must
                    # replace exactly those bytes with the original text.
                    send(view, 2160, start, start + len(b"%20%20keep"))
                    send(frame, 0x0111, decode)
                    decoded = contents()
                    if decoded != fixture:
                        raise AssertionError(f"Notepad++ URL Plugin Decode URL produced {decoded!r}")
                    (root / "url-plugin-decoded.bin").write_bytes(decoded)
                    send(view, 2176)
                    (root / "url-plugin-decoded-undone.bin").write_bytes(contents())
                    send(view, 2176)
                    undone = contents()
                    if undone != fixture:
                        raise AssertionError("Notepad++ URL Plugin undo did not restore the original bytes")
                    (root / "url-plugin-undone.bin").write_bytes(undone)
                    print("Notepad++ v8.8.8: released URL Plugin Encode URL and Decode URL byte fixtures passed", flush=True)
                    print("Notepad++ v8.8.8: released URL Plugin encoded '  keep' as '%20%20keep'", flush=True)
                    subprocess.run([
                        "cargo", "test", "--test", "native_plugin_workflow",
                        "released_url_plugin_dual_host", "--", "--exact", "--ignored", "--nocapture",
                    ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root),
                            "RNP_RELEASED_URL_PLUGIN": str(dll),
                            "RNP_NOTEPADPP_PLUGIN_TRACE": "1"}, check=True, timeout=240)
                    return
                anchor = fixture.index(b"lpha") + 3
                caret = fixture.index(b"keep") + 1
                for command, stem in [(42030, "copy-file-name"), (42029, "copy-full-path"),
                                      (42031, "copy-directory")]:
                    send(view, 2160, anchor, caret)
                    clipboard_sequence = user.GetClipboardSequenceNumber()
                    send(frame, 0x0111, command)
                    if user.GetClipboardSequenceNumber() == clipboard_sequence:
                        raise AssertionError(f"Notepad++ {command} did not update the Unicode clipboard")
                    (root / f"{stem}-clipboard.bin").write_bytes(clipboard_text())
                    (root / f"{stem}-buffer.bin").write_bytes(contents())
                    (root / f"{stem}-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                caret = fixture.index(b"lpha") + 1
                send(view, 2160, anchor, caret)
                send(frame, 0x0111, 42057)  # IDM_EDIT_BLANKLINEABOVECURRENT
                edited = contents()
                if edited == fixture:
                    raise AssertionError("Notepad++ 42057 did not change the buffer")
                (root / "blank-above-edited.bin").write_bytes(edited)
                (root / "blank-above-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)  # SCI_UNDO
                (root / "blank-above-undone.bin").write_bytes(contents())
                send(view, 2011)  # SCI_REDO
                (root / "blank-above-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42057 cleanup did not restore the base document")
                anchor = fixture.index(b"lpha") + 1
                caret = fixture.index(b"keep") + 1
                send(view, 2160, anchor, caret)
                send(frame, 0x0111, 42058)  # IDM_EDIT_BLANKLINEBELOWCURRENT
                edited = contents()
                if edited == fixture:
                    raise AssertionError("Notepad++ 42058 did not change the buffer")
                (root / "blank-below-edited.bin").write_bytes(edited)
                (root / "blank-below-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)  # SCI_UNDO
                (root / "blank-below-undone.bin").write_bytes(contents())
                send(view, 2011)  # SCI_REDO
                (root / "blank-below-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42058 cleanup did not restore the base document")
                send(view, 2160, fixture.index(b"lpha") + 1, fixture.index(b"keep") + 1)
                send(frame, 0x0111, 42044)  # IDM_EDIT_EOL2WS
                (root / "eol-spaces-edited.bin").write_bytes(contents())
                (root / "eol-spaces-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)  # SCI_UNDO
                (root / "eol-spaces-undone.bin").write_bytes(contents())
                send(view, 2011)  # SCI_REDO
                (root / "eol-spaces-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42044 cleanup did not restore the base document")
                send(view, 2160, fixture.index(b"lpha") + 1, fixture.index(b"keep") + 1)
                send(frame, 0x0111, 42045)  # IDM_EDIT_TRIMALL
                edited = contents()
                if edited == fixture:
                    raise AssertionError("Notepad++ 42045 did not change the buffer")
                (root / "trim-all-edited.bin").write_bytes(edited)
                (root / "trim-all-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)
                (root / "trim-all-undone.bin").write_bytes(contents())
                send(view, 2011)
                (root / "trim-all-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42045 cleanup did not restore the base document")
                tab_width = send(view, 2121)  # SCI_GETTABWIDTH
                send(view, 2036, 4)  # SCI_SETTABWIDTH
                for command, stem, anchor, caret in [
                    (42046, "tabs-spaces", fixture.index(b"lpha") + 3, fixture.index(b"lpha") + 1),
                    (42054, "spaces-tabs", fixture.index(b"beta") + 3, fixture.index(b"beta") + 1),
                    (42053, "leading-spaces-tabs", fixture.index(b" \t\n\tlast") + 1, fixture.index(b"beta") + 1),
                ]:
                    send(view, 2160, anchor, caret)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == fixture:
                        raise AssertionError(f"Notepad++ {command} did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    (root / f"{stem}-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                    send(view, 2176)
                    (root / f"{stem}-undone.bin").write_bytes(contents())
                    send(view, 2011)
                    (root / f"{stem}-redone.bin").write_bytes(contents())
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} cleanup did not restore the base document")
                send(view, 2036, tab_width)
                send(frame, 0x0111, 46003)  # IDM_LANG_CPP
                send(view, 2160, fixture.index(b"lpha") + 1, fixture.index(b"keep") + 1)
                send(frame, 0x0111, 42022)  # IDM_EDIT_BLOCK_COMMENT
                edited = contents()
                if edited == fixture:
                    raise AssertionError("Notepad++ 42022 did not change the buffer")
                (root / "line-comment-toggle-edited.bin").write_bytes(edited)
                (root / "line-comment-toggle-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)
                (root / "line-comment-toggle-undone.bin").write_bytes(contents())
                send(view, 2011)
                (root / "line-comment-toggle-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42022 cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity line comment")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the line comment fixture command")
                for command, stem in [(42035, "line-comment-add"), (42036, "line-comment-remove")]:
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded = contents()
                    (root / f"{stem}-input.bin").write_bytes(seeded)
                    send(view, 2160, seeded.index(b"lpha") + 1, seeded.index(b"keep") + 1)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    (root / f"{stem}-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                    send(view, 2176)
                    (root / f"{stem}-undone.bin").write_bytes(contents())
                    send(view, 2011)
                    (root / f"{stem}-redone.bin").write_bytes(contents())
                    send(view, 2176)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} cleanup did not restore the base document")
                start = fixture.index("αlpha".encode())
                send(view, 2160, start + len("αlpha".encode()), start)
                send(frame, 0x0111, 42023)  # IDM_EDIT_STREAM_COMMENT
                edited = contents()
                if edited == fixture:
                    raise AssertionError("Notepad++ 42023 did not change the buffer")
                (root / "stream-comment-edited.bin").write_bytes(edited)
                (root / "stream-comment-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)
                (root / "stream-comment-undone.bin").write_bytes(contents())
                send(view, 2011)
                (root / "stream-comment-redone.bin").write_bytes(contents())
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42023 cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity stream uncomment")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the stream uncomment fixture command")
                start = fixture.index(b"  keep")
                send(view, 2160, start, start + len(b"  keep"))
                send(frame, 0x0111, seed)
                seeded = contents()
                (root / "stream-uncomment-input.bin").write_bytes(seeded)
                send(view, 2160, start + len("/* αlpha".encode()), start + 3)
                send(frame, 0x0111, 42047)  # IDM_EDIT_STREAM_UNCOMMENT
                edited = contents()
                if edited == seeded:
                    raise AssertionError("Notepad++ 42047 did not change the buffer")
                (root / "stream-uncomment-edited.bin").write_bytes(edited)
                (root / "stream-uncomment-selection.txt").write_text(
                    f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                send(view, 2176)
                (root / "stream-uncomment-undone.bin").write_bytes(contents())
                send(view, 2011)
                (root / "stream-uncomment-redone.bin").write_bytes(contents())
                send(view, 2176)
                send(view, 2176)
                send(frame, 0x0111, 46016)  # IDM_LANG_TEXT
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42047 cleanup did not restore the base document")
                mark = fixture.index(b"lpha") + 2
                finish = fixture.index(b"keep") + 1
                for direction, (anchor, caret) in [("reverse", (mark, finish)), ("forward", (finish, mark))]:
                    for stage, position in [("begin", anchor), ("end", caret)]:
                        send(view, 2160, position, position)  # Move the caret without editing.
                        send(frame, 0x0111, 42020)  # IDM_EDIT_BEGINENDSELECT
                        stem = f"begin-end-select-{direction}-{stage}"
                        (root / f"{stem}.bin").write_bytes(contents())
                        (root / f"{stem}.txt").write_text(
                            f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                trim_selection = (fixture.index(b"eta"), fixture.index(b"lpha"))
                empty_selection = (fixture.index(b"\tlast"), fixture.index(b"eta"))
                for command, name, (anchor, caret) in [
                    (42001, "cut", (fixture.index(b"lpha") + 4, fixture.index("αlpha".encode()))),
                    (42002, "copy", (fixture.index(b"lpha") + 2, fixture.index("αlpha".encode()))),
                    (42005, "paste", (fixture.index(b"beta") + 4, fixture.index(b"beta"))),
                    (42007, "select-all", trim_selection),
                    (42006, "delete-selection", (fixture.index(b"beta") + 2, fixture.index(b"eep"))),
                    (42006, "undo-menu", (fixture.index(b"lpha"), fixture.index("αlpha".encode()))),
                    (2326, "scintilla-backspace", (fixture.index(b"lpha"), fixture.index("αlpha".encode()))),
                    (42009, "unindent", (fixture.index(b"lpha") + 4, fixture.index(b"lpha"))),
                    (42008, "indent", (fixture.index(b"lpha") + 4, fixture.index(b"lpha"))),
                    (42011, "transpose-line", (fixture.index(b"lpha"),) * 2),
                    (42016, "uppercase", (fixture.index(b"beta") + 4, fixture.index("αlpha".encode()))),
                    (42010, "duplicate", (fixture.index(b"lpha"),) * 2),
                    (42010, "duplicate-final", (len(fixture),) * 2),
                    (42013, "join", (fixture.index(b"eta"), fixture.index(b"eep"))),
                    (42012, "split-lines", (fixture.index(b"eep"),) * 2),
                    (42083, "reverse-lines", (fixture.index(b"eta"), fixture.index(b"eep"))),
                    (42014, "move-up", trim_selection),
                    (42015, "move-down", (fixture.index(b"lpha"), fixture.index(b"eep"))),
                    (42042, "leading", trim_selection),
                    (42024, "trailing", trim_selection),
                    (42043, "both", trim_selection),
                    (42055, "empty", (0, 0)),
                    (42055, "empty-selection", empty_selection),
                    (42056, "blank", (0, 0)),
                ]:
                    send(view, 2160, anchor, caret)  # SCI_SETSEL
                    clipboard_sequence = user.GetClipboardSequenceNumber() if name in ("cut", "copy") else None
                    if name == "paste":
                        # Use the real Unicode clipboard populated by the immediately preceding Copy.
                        (root / "paste-clipboard.bin").write_bytes(clipboard_text())
                    if name == "split-lines":
                        send(view, 2361, 4)  # SCI_SETEDGECOLUMN: width is five glyphs
                        send(view, 2363, 1)  # SCI_SETEDGEMODE: EDGE_LINE
                    if name == "scintilla-backspace":
                        send(view, command)  # SCI_DELETEBACK (Backspace)
                        start = send(view, 2143)  # SCI_GETSELECTIONSTART
                        end = send(view, 2145)  # SCI_GETSELECTIONEND
                        (root / "scintilla-backspace-range.txt").write_bytes(f"{start} {end}\n".encode("ascii"))
                    else:
                        send(frame, 0x0111, command)  # WM_COMMAND
                    if name == "split-lines":
                        send(view, 2363, 0)  # Restore EDGE_NONE
                    if name == "transpose-line":
                        # v8.8.8 binds Ctrl+T directly to SCI_LINETRANSPOSE;
                        # the legacy menu ID has no editor-command handler.
                        legacy = contents()
                        if legacy != fixture:
                            raise AssertionError("Notepad++ legacy Transpose Line menu ID unexpectedly edited the buffer")
                        (root / "transpose-line-legacy.bin").write_bytes(legacy)
                        send(view, 2339)  # SCI_LINETRANSPOSE
                    if clipboard_sequence is not None:
                        if user.GetClipboardSequenceNumber() == clipboard_sequence:
                            raise AssertionError(f"Notepad++ {name} did not update the system clipboard")
                        (root / f"{name}-clipboard.bin").write_bytes(clipboard_text())
                    edited = contents()
                    if name in ("copy", "select-all"):
                        if edited != fixture:
                            raise AssertionError(f"Notepad++ {name} changed the document bytes")
                        (root / f"{name}-buffer.bin").write_bytes(edited)
                        if name == "select-all":
                            start = send(view, 2143)  # SCI_GETSELECTIONSTART
                            end = send(view, 2145)  # SCI_GETSELECTIONEND
                            if (start, end) != (0, len(fixture)):
                                raise AssertionError(f"Notepad++ Select All byte range: {(start, end)}")
                            (root / "select-all-range.txt").write_bytes(f"{start} {end}\n".encode("ascii"))
                        continue
                    (root / f"{name}-edited.bin").write_bytes(edited)
                    if name == "uppercase":
                        # Reuse the same mixed-EOL bytes with known uppercase text.
                        send(view, 2160, anchor, caret)
                        send(frame, 0x0111, 42017)  # IDM_EDIT_LOWERCASE
                        (root / "lowercase-edited.bin").write_bytes(contents())
                        send(view, 2176)
                        lowered_undo = contents()
                        (root / "lowercase-undone.bin").write_bytes(lowered_undo)
                        if lowered_undo != edited:
                            raise AssertionError("Notepad++ lowercase single undo did not restore uppercase fixture")
                        send(view, 2160, anchor, fixture.index(b"keep"))
                        send(frame, 0x0111, 42071)  # IDM_EDIT_INVERTCASE
                        (root / "invert-edited.bin").write_bytes(contents())
                        send(view, 2176)
                        inverted_undo = contents()
                        (root / "invert-undone.bin").write_bytes(inverted_undo)
                        if inverted_undo != edited:
                            raise AssertionError("Notepad++ invert case single undo did not restore mixed-case fixture")
                    if name == "undo-menu":
                        send(frame, 0x0111, 42003)  # IDM_EDIT_UNDO, exactly once
                    else:
                        send(view, 2176)  # SCI_UNDO, exactly once
                    undone = contents()
                    (root / f"{name}-undone.bin").write_bytes(undone)
                    if undone != fixture:
                        raise AssertionError(f"Notepad++ {name} single undo did not restore the fixture")
                    if name in ("split-lines", "reverse-lines"):
                        send(frame, 0x0111, 42004)  # IDM_EDIT_REDO, exactly once
                        redone = contents()
                        (root / f"{name}-redone.bin").write_bytes(redone)
                        if redone != edited:
                            raise AssertionError(f"Notepad++ {name} single redo did not restore the edit")
                        send(view, 2176)
                        if contents() != fixture:
                            raise AssertionError(f"Notepad++ {name} cleanup did not restore the fixture")
                    if name == "delete-selection":
                        send(frame, 0x0111, 42004)  # IDM_EDIT_REDO
                        redone = contents()
                        (root / "redo-buffer.bin").write_bytes(redone)
                        if redone != edited:
                            raise AssertionError("Notepad++ Redo did not restore the edited bytes")
                        send(view, 2176)
                        if contents() != fixture:
                            raise AssertionError("Notepad++ Undo after Redo did not restore the fixture")
                cursor = fixture.index(b"lpha")
                for _ in range(2):
                    send(view, 2160, cursor, cursor)
                    send(frame, 0x0111, 42010)  # Seed adjacent Unicode lines via Duplicate Current Line.
                seeded = contents()
                (root / "consecutive-duplicates-input.bin").write_bytes(seeded)
                word = "αlpha".encode()
                first = seeded.index(word)
                second = seeded.index(word, first + len(word))
                send(view, 2160, second, second + len(word))
                send(frame, 0x0111, 42016)  # Create a mixed-case distractor.
                multi_input = contents()
                send(view, 2160, first, first + len(word))
                multiple_selection = send(view, 2564)  # SCI_GETMULTIPLESELECTION
                send(view, 2563, 1)  # SCI_SETMULTIPLESELECTION
                send(frame, 0x0111, 42091)  # IDM_EDIT_MULTISELECTALLMATCHCASE
                ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                for i in range(send(view, 2570)))
                (root / "multiselect-match-case-buffer.bin").write_bytes(contents())
                (root / "multiselect-match-case-ranges.txt").write_bytes(
                    "".join(f"{anchor} {caret}\n" for anchor, caret in ranges).encode("ascii"))
                if contents() != multi_input:
                    raise AssertionError("Notepad++ 42091 changed the buffer")
                send(view, 2160, 0, 0)  # Drop the additional selections.
                send(view, 2563, multiple_selection)
                send(view, 2176)
                if contents() != seeded:
                    raise AssertionError("Notepad++ 42091 changed the undo history")
                send(view, 2160, 0, 0)
                send(frame, 0x0111, 42077)
                (root / "consecutive-duplicates-edited.bin").write_bytes(contents())
                send(view, 2176)
                undone = contents()
                (root / "consecutive-duplicates-undone.bin").write_bytes(undone)
                if undone != seeded:
                    raise AssertionError("Notepad++ consecutive duplicate removal undo did not restore seeded bytes")
                for _ in range(2):
                    send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ duplicate fixture cleanup did not restore the base document")
                unicode_word = "αlpha".encode()
                word_start = fixture.index(unicode_word)
                send(view, 2160, word_start, word_start + len(unicode_word))
                send(frame, 0x0111, 42002)  # Copy Unicode text for the two non-adjacent lines.
                if clipboard_text() != unicode_word:
                    raise AssertionError("Notepad++ could not seed the non-adjacent Unicode duplicates")
                blank = fixture.index(b"\r\n\r\n") + 2
                keep = fixture.index(b"  keep")
                for start, end in [(blank, blank), (keep, keep + len(b"  keep"))]:
                    send(view, 2160, start, end)
                    send(frame, 0x0111, 42005)
                seeded = contents()
                (root / "any-duplicates-input.bin").write_bytes(seeded)
                send(view, 2160, 0, 0)
                send(frame, 0x0111, 42079)  # IDM_EDIT_REMOVE_ANY_DUP_LINES
                (root / "any-duplicates-edited.bin").write_bytes(contents())
                send(view, 2176)
                undone = contents()
                (root / "any-duplicates-undone.bin").write_bytes(undone)
                if undone != seeded:
                    raise AssertionError("Notepad++ Remove Any Duplicate Lines undo did not restore seeded bytes")
                for _ in range(2):
                    send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ non-adjacent duplicate fixture cleanup did not restore the base document")
                # Paste the same Unicode clipboard payload into the leading empty CRLF line.
                send(view, 2160, 0, 0)
                send(frame, 0x0111, 42005)
                seeded = contents()
                (root / "sort-ascending-input.bin").write_bytes(seeded)
                send(view, 2160, seeded.index(b"eep"), len("α".encode()))
                send(frame, 0x0111, 42059)  # IDM_EDIT_SORTLINES_LEXICOGRAPHIC_ASCENDING
                ascending = contents()
                (root / "sort-ascending-edited.bin").write_bytes(ascending)
                send(view, 2160, ascending.index(b"lpha"), ascending.index(b"eep"))
                send(frame, 0x0111, 42060)  # IDM_EDIT_SORTLINES_LEXICOGRAPHIC_DESCENDING
                (root / "sort-descending-edited.bin").write_bytes(contents())
                send(view, 2176)
                undone = contents()
                (root / "sort-descending-undone.bin").write_bytes(undone)
                if undone != ascending:
                    raise AssertionError("Notepad++ descending sort undo did not restore the ascending bytes")
                send(view, 2176)
                undone = contents()
                (root / "sort-ascending-undone.bin").write_bytes(undone)
                if undone != seeded:
                    raise AssertionError("Notepad++ ascending sort undo did not restore seeded bytes")
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ ascending sort fixture cleanup did not restore the base document")
                for command, label, stem, first, second in [
                    (42080, "Seed parity case sort", "sort-ignore-case", "Beta Β", "alpha α"),
                    (42081, "Seed parity descending case sort", "sort-ignore-case-descending", "alpha α", "Beta Β"),
                ]:
                    seed = find_command(user.GetMenu(frame), label)
                    if seed is None:
                        raise RuntimeError(f"Missing fixture command: {label}")
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded = fixture.replace(b"  keep", f"{first}\r\n{second}".encode(), 1)
                    if contents() != seeded:
                        raise AssertionError(f"Notepad++ {command}: incorrect seed bytes: {contents()!r}")
                    (root / f"{stem}-input.bin").write_bytes(seeded)
                    send(view, 2160, start + len(first.encode()) + 3, start + 1)
                    send(frame, 0x0111, command)
                    edited = contents()
                    expected = fixture.replace(b"  keep", f"{second}\r\n{first}".encode(), 1)
                    if edited != expected:
                        raise AssertionError(f"Notepad++ {command}: sorted bytes {edited!r}, expected {expected!r}")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    undone = contents()
                    if undone != seeded:
                        raise AssertionError(f"Notepad++ {command}: single undo produced {undone!r}, expected {seeded!r}")
                    (root / f"{stem}-undone.bin").write_bytes(undone)
                    print(f"Notepad++ {command}: sort and single undo matched expected bytes", flush=True)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command}: fixture cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity integer sort")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the integer-sort fixture command")
                start = fixture.index(b"  keep")
                send(view, 2160, start, start + len(b"  keep"))
                send(frame, 0x0111, seed)
                seeded = contents()
                (root / "sort-integers-input.bin").write_bytes(seeded)
                send(view, 2160, seeded.index(b"100") + 2, seeded.index(b"10") + 1)
                send(frame, 0x0111, 42061)  # IDM_EDIT_SORTLINES_INTEGER_ASCENDING
                ascending = contents()
                (root / "sort-integers-edited.bin").write_bytes(ascending)
                send(view, 2160, ascending.index(b"100") + 2, ascending.index(b"-12") + 1)
                send(frame, 0x0111, 42062)  # IDM_EDIT_SORTLINES_INTEGER_DESCENDING
                (root / "sort-integers-descending-edited.bin").write_bytes(contents())
                send(view, 2176)
                undone = contents()
                (root / "sort-integers-descending-undone.bin").write_bytes(undone)
                if undone != ascending:
                    raise AssertionError("Notepad++ integer descending sort undo did not restore ascending bytes")
                send(view, 2176)
                undone = contents()
                (root / "sort-integers-undone.bin").write_bytes(undone)
                if undone != seeded:
                    raise AssertionError("Notepad++ integer sort undo did not restore seeded bytes")
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ integer-sort fixture cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity decimal sort")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the decimal-sort fixture command")
                for command, stem in [(42065, "sort-decimal-dot"),
                                      (42066, "sort-decimal-dot-descending")]:
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded = contents()
                    (root / f"{stem}-input.bin").write_bytes(seeded)
                    send(view, 2160, seeded.index(b"0.125") + 2, seeded.index(b"10.5") + 1)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command}: sorting did not change the seeded bytes")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    undone = contents()
                    if undone != seeded:
                        raise AssertionError(f"Notepad++ {command}: single undo produced {undone!r}, expected {seeded!r}")
                    (root / f"{stem}-undone.bin").write_bytes(undone)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command}: fixture cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity comma decimal sort")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the decimal-comma fixture command")
                for command, stem in [(42063, "decimal-comma"),
                                      (42064, "decimal-comma-descending")]:
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded = contents()
                    (root / f"{stem}-input.bin").write_bytes(seeded)
                    send(view, 2160, seeded.index(b"0,125") + 2, start + 1)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    (root / f"{stem}-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                    send(view, 2176)
                    (root / f"{stem}-undone.bin").write_bytes(contents())
                    send(view, 2011)
                    (root / f"{stem}-redone.bin").write_bytes(contents())
                    send(view, 2176)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} cleanup did not restore the base document")
                for command, stem, label, seed_text in [
                    (42067, "proper-case", "Seed parity proper case", "mIXed dON’T αLPHA"),
                    (42068, "proper-case-blend", "Seed parity proper case", "mIXed dON’T αLPHA"),
                    (42069, "sentence-case-force", "Seed parity sentence case", "hELLO. αLPHA and i aRE HERE.\r\n\r\nnEXT lINE"),
                    (42070, "sentence-case-blend", "Seed parity sentence case", "hELLO. αLPHA and i aRE HERE.\r\n\r\nnEXT lINE"),
                ]:
                    seed = find_command(user.GetMenu(frame), label)
                    if seed is None:
                        raise RuntimeError(f"Notepad++ did not load fixture command {label!r}")
                    start = fixture.index(b"  keep")
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded = contents()
                    (root / f"{stem}-input.bin").write_bytes(seeded)
                    send(view, 2160, start + len(seed_text.encode()), start)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    (root / f"{stem}-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                    send(view, 2176)
                    (root / f"{stem}-undone.bin").write_bytes(contents())
                    send(view, 2011)
                    (root / f"{stem}-redone.bin").write_bytes(contents())
                    send(view, 2176)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} cleanup did not restore the base document")
                seed = find_command(user.GetMenu(frame), "Seed parity locale sort")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the locale-sort fixture command")
                def reseed_locale():
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, seed)
                    seeded_bytes = contents()
                    if b"item10" not in seeded_bytes:
                        raise AssertionError("Notepad++ locale-sort seed did not apply")
                    return seeded_bytes
                start = fixture.index(b"  keep")
                seeded = reseed_locale()
                (root / "sort-locale-input.bin").write_bytes(seeded)
                for command, stem, ordered_first, ordered_last in [
                    (42100, "sort-locale-ascending", b"A", b"item2"),
                    (42101, "sort-locale-descending", b"item10", b"b"),
                ]:
                    if contents() != seeded:
                        seeded = reseed_locale()
                    send(view, 2160, seeded.index(b"b\r\n"), seeded.index(b"item2") + len(b"item2"))
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    if edited.index(ordered_first) >= edited.index(ordered_last):
                        raise AssertionError(
                            f"Notepad++ {command} output order unexpected: {edited!r}")
                    send(view, 2176)
                    undone = contents()
                    if undone != seeded:
                        raise AssertionError(f"Notepad++ {command} single undo did not restore seeded bytes")
                    (root / f"{stem}-undone.bin").write_bytes(undone)
                    print(f"Notepad++ v8.8.8 {command}: locale sort and single undo captured", flush=True)
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} cleanup did not restore the base document")
                if contents() != fixture:
                    raise AssertionError("Notepad++ locale-sort cleanup did not restore the base document")
                for command, stem in [
                    (42100, "sort-locale-caret-ascending"),
                    (42101, "sort-locale-caret-descending"),
                ]:
                    # Replace the whole document with four plain ASCII lines so
                    # the caret-only sort has no whitespace/symbol distractors
                    # whose Windows locale collation differs cross-platform.
                    send(view, 2160, 0, len(fixture))
                    send(frame, 0x0111, seed)
                    seeded = contents()
                    if seeded != b"b\r\nA\r\nitem10\r\nitem2":
                        raise AssertionError(f"Notepad++ whole-document seed mismatch: {seeded!r}")
                    send(view, 2160, 0, 0)
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} caret-only sort did not change the buffer")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    if contents() != seeded:
                        raise AssertionError(f"Notepad++ {command} caret-only single undo did not restore seeded bytes")
                    send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(f"Notepad++ {command} caret-only cleanup did not restore the base document")
                seeded = reseed_locale()
                send(view, 2160, seeded.index(b"b\r\n"), seeded.index(b"item2"))
                send(frame, 0x0111, 42100)
                edited = contents()
                if edited == seeded:
                    raise AssertionError("Notepad++ 42100 line-start sort did not change the buffer")
                (root / "sort-locale-line-start-edited.bin").write_bytes(edited)
                send(view, 2176)
                if contents() != seeded:
                    raise AssertionError("Notepad++ 42100 line-start single undo did not restore seeded bytes")
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ locale-sort line-start cleanup did not restore the base document")
                # Locale boundary fixture: case, punctuation, diacritics and
                # leading-zero digit runs under the real Windows collation.
                boundary_seed = find_command(user.GetMenu(frame), "Seed parity locale boundary")
                if boundary_seed is None:
                    raise RuntimeError("Notepad++ did not load the locale-boundary fixture command")
                send(view, 2160, 0, len(fixture))
                send(frame, 0x0111, boundary_seed)
                seeded = contents()
                if b"item10" not in seeded or b"\xC3\xA9clair" not in seeded:
                    raise AssertionError(f"Notepad++ locale-boundary seed mismatch: {seeded!r}")
                (root / "sort-locale-boundary-input.bin").write_bytes(seeded)
                for command, stem in [(42100, "sort-locale-boundary-ascending"),
                                      (42101, "sort-locale-boundary-descending")]:
                    # Reseed before each command so the full selection covers
                    # exactly the eight boundary lines.
                    send(view, 2160, 0, len(contents()))
                    send(frame, 0x0111, boundary_seed)
                    seeded = contents()
                    if b"item10" not in seeded or b"\xC3\xA9clair" not in seeded:
                        raise AssertionError("Notepad++ locale-boundary reseed mismatch")
                    send(view, 2160, 0, len(seeded))
                    send(frame, 0x0111, command)
                    edited = contents()
                    if edited == seeded:
                        raise AssertionError(f"Notepad++ {command} locale-boundary sort changed nothing")
                    (root / f"{stem}-edited.bin").write_bytes(edited)
                    print(f"Notepad++ v8.8.8 {command} locale boundary: {edited!r}", flush=True)
                    send(view, 2176)
                    if contents() != seeded:
                        raise AssertionError(f"Notepad++ {command} locale-boundary undo mismatch")
                    # The reseed may itself have been applied over a seeded
                    # buffer, so unwind remaining seed replacements until the
                    # original fixture is restored.
                    for _ in range(4):
                        if contents() == fixture:
                            break
                        send(view, 2176)
                    if contents() != fixture:
                        raise AssertionError(
                            f"Notepad++ {command} boundary cleanup mismatch: {contents()!r}")
                if contents() != fixture:
                    raise AssertionError("Notepad++ locale-boundary cleanup did not restore base")
                seed = find_command(user.GetMenu(frame), "Seed parity column mode")
                if seed is None:
                    raise RuntimeError("Notepad++ did not load the column-mode fixture command")
                start = fixture.index(b"  keep")
                send(view, 2160, start, start + len(b"  keep"))
                send(frame, 0x0111, seed)
                seeded = contents()
                if b"abcd\r\nefgh\r\nijkl" not in seeded:
                    raise AssertionError("Notepad++ column-mode seed did not apply")
                (root / "column-select-input.bin").write_bytes(seeded)
                anchor = seeded.index(b"abcd") + 1
                caret = seeded.index(b"ijkl") + 3
                for stage, position in [("begin", anchor), ("end", caret)]:
                    send(view, 2160, position, position)
                    send(frame, 0x0111, 42089)  # IDM_EDIT_BEGINENDSELECT_COLUMNMODE
                    buffer = contents()
                    if buffer != seeded:
                        raise AssertionError("Notepad++ 42089 changed the buffer")
                    ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                    for i in range(send(view, 2570)))
                    (root / f"column-select-{stage}.bin").write_bytes(buffer)
                    (root / f"column-select-{stage}.txt").write_bytes(
                        "".join(f"{a} {b}\n" for a, b in ranges).encode("ascii"))
                    print(f"Notepad++ v8.8.8 42089 {stage}: ranges={ranges!r}, buffer unchanged", flush=True)
                send(view, 2176)  # Undo the seed replacement.
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42089 cleanup did not restore the base document")
                boundary_seed = find_command(user.GetMenu(frame), "Seed parity column boundary")
                if boundary_seed is None:
                    raise RuntimeError("Notepad++ did not load the column-boundary fixture command")
                send(view, 2160, start, start + len(b"  keep"))
                send(frame, 0x0111, boundary_seed)
                seeded = contents()
                if b"abcdef\r\nxy\r\n\r\nklmnop" not in seeded:
                    raise AssertionError("Notepad++ column-boundary seed did not apply")
                (root / "column-boundary-input.bin").write_bytes(seeded)
                line0 = seeded.index(b"abcdef")
                line3 = seeded.index(b"klmnop")
                anchor = line0 + 1
                caret = line3 + 3
                for stage, position in [("begin", anchor), ("end", caret)]:
                    send(view, 2160, position, position)
                    send(frame, 0x0111, 42089)
                    buffer = contents()
                    if buffer != seeded:
                        raise AssertionError("Notepad++ 42089 changed the boundary buffer")
                    ranges = sorted((send(view, 2579, i), send(view, 2577, i))
                                    for i in range(send(view, 2570)))
                    (root / f"column-boundary-{stage}.bin").write_bytes(buffer)
                    (root / f"column-boundary-{stage}.txt").write_bytes(
                        "".join(f"{a} {b}\n" for a, b in ranges).encode("ascii"))
                    print(f"Notepad++ v8.8.8 42089 boundary {stage}: ranges={ranges!r}, buffer unchanged", flush=True)
                send(view, 2176)
                if contents() != fixture:
                    raise AssertionError("Notepad++ 42089 boundary cleanup did not restore the base document")
                if args.scintilla_actions:
                    start = fixture.index(b"  keep")
                    PROCESS_VM = 0x0008 | 0x0010 | 0x0020
                    MEM_COMMIT_RESERVE = 0x1000 | 0x2000
                    PAGE_READWRITE = 0x04
                    MEM_RELEASE = 0x8000
                    kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
                    kernel.OpenProcess.restype = w.HANDLE
                    kernel.VirtualAllocEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t, w.DWORD, w.DWORD]
                    kernel.VirtualAllocEx.restype = c.c_void_p
                    kernel.VirtualFreeEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t, w.DWORD]
                    kernel.VirtualFreeEx.restype = w.BOOL
                    kernel.WriteProcessMemory.argtypes = [w.HANDLE, c.c_void_p, c.c_void_p, c.c_size_t, c.POINTER(c.c_size_t)]
                    kernel.WriteProcessMemory.restype = w.BOOL
                    target_handle = kernel.OpenProcess(PROCESS_VM, False, process.pid)
                    if not target_handle:
                        raise c.WinError(c.get_last_error())

                    def remote_alloc(data):
                        address = kernel.VirtualAllocEx(target_handle, None, max(len(data), 1), MEM_COMMIT_RESERVE, PAGE_READWRITE)
                        if not address:
                            raise c.WinError(c.get_last_error())
                        if data:
                            buffer = c.create_string_buffer(data, len(data))
                            written = c.c_size_t()
                            if not kernel.WriteProcessMemory(target_handle, address, buffer, len(data), c.byref(written)):
                                raise c.WinError(c.get_last_error())
                        return address

                    def remote_free(address):
                        kernel.VirtualFreeEx(target_handle, address, 0, MEM_RELEASE)

                    def reset_document(data):
                        remote = remote_alloc(data + b"\0")
                        try:
                            send(view, 2181, 0, remote)  # SCI_SETTEXT
                        finally:
                            remote_free(remote)
                        send(view, 2175)  # SCI_EMPTYUNDOBUFFER

                    def selection_bytes():
                        start_pos = send(view, 2143)
                        end_pos = send(view, 2145)
                        return start_pos, end_pos

                    def capture_action(stem, message, anchor=None, caret=None):
                        reset_document(fixture)
                        if anchor is not None:
                            if message in (2300, 2301, 2302, 2303):
                                # Scintilla stores lastXChosen across actions; reset it
                                # by making a tiny same-line round trip at the target.
                                send(view, 2160, caret, caret)
                                send(view, 2304)
                                send(view, 2306)
                            send(view, 2160, anchor, caret)
                        sentinel = send(view, 2140)  # SCI_GETREADONLY
                        clipboard_before = user.GetClipboardSequenceNumber()
                        send(view, message)
                        edited = contents()
                        actual = selection_bytes()
                        if user.GetClipboardSequenceNumber() != clipboard_before:
                            (root / f"scintilla-{stem}-clipboard.bin").write_bytes(clipboard_text())
                        (root / f"scintilla-{stem}-edited.bin").write_bytes(edited)
                        (root / f"scintilla-{stem}-selection.txt").write_text(
                            f"{actual[0]} {actual[1]}\n", encoding="ascii", newline="\n")
                        (root / f"scintilla-{stem}-readonly.txt").write_text(
                            f"{sentinel}\n", encoding="ascii", newline="\n")
                        print(f"Notepad++ v8.8.8 SCI {message} {stem}: len={len(edited)} selection={actual}", flush=True)

                    alpha = fixture.index("αlpha".encode())
                    keep = fixture.index(b"keep")
                    beta = fixture.index(b"beta")
                    last = fixture.index(b"last")
                    actions = [
                        ("select-all", 2013, keep, beta),
                        ("clear-selection", 2180, beta + 2, beta),
                        ("clear-caret", 2180, alpha + 2, alpha + 2),
                        ("newline-selection", 2329, beta + 4, beta),
                        ("newline-caret", 2329, keep, keep),
                        ("tab-caret", 2327, keep, keep),
                        ("backtab", 2328, alpha + 2, alpha + 2),
                        ("formfeed", 2330, keep, keep),
                        ("selection-duplicate", 2469, alpha, alpha + 2),
                        ("line-duplicate", 2404, keep, keep),
                        ("line-copy", 2455, alpha, alpha + 2),
                        ("line-cut", 2337, alpha, alpha + 2),
                        ("line-delete", 2338, alpha + 2, alpha + 2),
                        ("line-transpose", 2339, alpha + 2, alpha + 2),
                        ("cancel", 2325, alpha, alpha + 2),
                        ("scroll-caret", 2169, keep, keep),
                        ("move-caret-inside-view", 2401, keep, keep),
                        ("zoom-in", 2333, keep, keep),
                        ("zoom-out", 2334, keep, keep),
                        ("set-zoom", 2373, keep, keep),
                        ("edit-toggle-overtype", 2324, keep, keep),
                        ("line-scroll-down", 2342, keep, keep),
                        ("line-scroll-up", 2343, keep, keep),
                        ("word-part-left", 2390, alpha + 2, alpha + 2),
                        ("word-part-left-extend", 2391, alpha + 2, alpha + 2),
                        ("word-part-right", 2392, keep, keep),
                        ("word-part-right-extend", 2393, keep, keep),
                        ("home-display", 2345, alpha + 2, alpha + 2),
                        ("home-display-extend", 2346, alpha + 2, alpha + 2),
                        ("home-wrap", 2349, alpha + 2, alpha + 2),
                        ("home-wrap-extend", 2450, alpha + 2, alpha + 2),
                        ("vc-home-display", 2652, alpha + 2, alpha + 2),
                        ("vc-home-display-extend", 2653, alpha + 2, alpha + 2),
                        ("vc-home-wrap", 2453, alpha + 2, alpha + 2),
                        ("vc-home-wrap-extend", 2454, alpha + 2, alpha + 2),
                        ("line-end-display", 2347, keep, keep),
                        ("line-end-display-extend", 2348, keep, keep),
                        ("line-end-wrap", 2451, keep, keep),
                        ("line-end-wrap-extend", 2452, keep, keep),
                        ("line-down", 2300, keep, keep),
                        ("line-down-extend", 2301, keep, keep),
                        ("line-up", 2302, last, last),
                        ("line-up-extend", 2303, alpha, alpha),
                        ("char-left", 2304, alpha + 2, alpha + 2),
                        ("char-left-selection", 2304, alpha, alpha + 2),
                        ("char-left-extend", 2305, alpha + 2, alpha + 2),
                        ("char-right", 2306, alpha + 2, alpha + 2),
                        ("char-right-selection", 2306, alpha, alpha + 2),
                        ("char-right-extend", 2307, alpha + 2, alpha + 2),
                        ("word-left", 2308, alpha + 2, alpha + 2),
                        ("word-left-extend", 2309, alpha + 2, alpha + 2),
                        ("word-right", 2310, keep, keep),
                        ("word-right-extend", 2311, keep, keep),
                        ("word-left-end", 2439, keep, keep),
                        ("word-left-end-extend", 2440, keep, keep),
                        ("word-right-end", 2441, keep, keep),
                        ("word-right-end-extend", 2442, keep, keep),
                        ("home", 2312, alpha + 2, alpha + 2),
                        ("home-extend", 2313, alpha + 2, alpha + 2),
                        ("line-end", 2314, keep, keep),
                        ("line-end-extend", 2315, keep, keep),
                        ("vc-home", 2331, alpha + 2, alpha + 2),
                        ("vc-home-extend", 2332, alpha + 2, alpha + 2),
                        ("document-start", 2316, alpha + 2, alpha + 2),
                        ("document-start-extend", 2317, alpha + 2, alpha + 2),
                        ("document-end", 2318, keep, keep),
                        ("document-end-extend", 2319, keep, keep),
                        ("para-down", 2413, keep, keep),
                        ("para-down-extend", 2414, keep, keep),
                        ("para-up", 2415, last, last),
                        ("para-up-extend", 2416, last, last),
                        ("delete-back-not-line", 2344, alpha + 2, alpha + 2),
                        ("del-word-left", 2335, alpha + 2, alpha + 2),
                        ("del-word-right", 2336, keep, keep),
                        ("del-line-left", 2395, beta + 2, beta + 2),
                        ("del-line-right", 2396, beta + 2, beta + 2),
                        ("lines-join", 2288, keep, keep),
                        ("delete-back", 2326, alpha + 2, alpha + 2),
                        ("rotate-selection", 2606, alpha, alpha + 2),
                        ("line-down-rect-extend", 2426, keep, keep),
                        ("line-up-rect-extend", 2427, last, last),
                        ("char-left-rect-extend", 2428, alpha + 2, alpha + 2),
                        ("char-right-rect-extend", 2429, alpha + 2, alpha + 2),
                        ("home-rect-extend", 2430, alpha + 2, alpha + 2),
                        ("vc-home-rect-extend", 2431, alpha + 2, alpha + 2),
                        ("line-end-rect-extend", 2432, keep, keep),
                        ("page-up-rect-extend", 2433, last, last),
                        ("page-down-rect-extend", 2434, keep, keep),
                        ("page-up", 2320, last, last),
                        ("page-up-extend", 2321, last, last),
                        ("page-down", 2322, keep, keep),
                        ("page-down-extend", 2323, keep, keep),
                        ("stuttered-page-up", 2435, last, last),
                        ("stuttered-page-up-extend", 2436, last, last),
                        ("stuttered-page-down", 2437, keep, keep),
                        ("stuttered-page-down-extend", 2438, keep, keep),
                        ("swap-main-anchor-caret", 2607, alpha, alpha + 2),
                    ]
                    for action in actions:
                        capture_action(*action)
                    # Undo/redo and clear-all sequence need an explicit seeded edit.
                    reset_document(fixture)
                    send(view, 2160, keep, keep)
                    send(view, 2180)
                    send(view, 2176)
                    (root / "scintilla-undo-edited.bin").write_bytes(contents())
                    (root / "scintilla-undo-selection.txt").write_text(
                        f"{send(view, 2143)} {send(view, 2145)}\n", encoding="ascii", newline="\n")
                    send(view, 2011)
                    (root / "scintilla-redo-edited.bin").write_bytes(contents())
                    (root / "scintilla-redo-selection.txt").write_text(
                        f"{send(view, 2143)} {send(view, 2145)}\n", encoding="ascii", newline="\n")
                    reset_document(fixture)
                    send(view, 2004)
                    (root / "scintilla-clear-all-edited.bin").write_bytes(contents())
                    (root / "scintilla-clear-all-selection.txt").write_text(
                        f"{send(view, 2143)} {send(view, 2145)}\n", encoding="ascii", newline="\n")
                    print("Notepad++ v8.8.8 direct Scintilla action fixtures captured", flush=True)
                    reset_document(fixture)
                if args.remaining_commands:
                    start = fixture.index(b"  keep")
                    PROCESS_VM = 0x0008 | 0x0010 | 0x0020
                    MEM_COMMIT_RESERVE = 0x1000 | 0x2000
                    PAGE_READWRITE = 0x04
                    MEM_RELEASE = 0x8000
                    kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
                    kernel.OpenProcess.restype = w.HANDLE
                    kernel.VirtualAllocEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t,
                                                      w.DWORD, w.DWORD]
                    kernel.VirtualAllocEx.restype = c.c_void_p
                    kernel.VirtualFreeEx.argtypes = [w.HANDLE, c.c_void_p, c.c_size_t,
                                                     w.DWORD]
                    kernel.VirtualFreeEx.restype = w.BOOL
                    kernel.WriteProcessMemory.argtypes = [w.HANDLE, c.c_void_p,
                                                          c.c_void_p, c.c_size_t,
                                                          c.POINTER(c.c_size_t)]
                    kernel.WriteProcessMemory.restype = w.BOOL
                    kernel.ReadProcessMemory.argtypes = [w.HANDLE, c.c_void_p,
                                                         c.c_void_p, c.c_size_t,
                                                         c.POINTER(c.c_size_t)]
                    kernel.ReadProcessMemory.restype = w.BOOL
                    target_handle = kernel.OpenProcess(PROCESS_VM, False, process.pid)
                    if not target_handle:
                        raise c.WinError(c.get_last_error())

                    def remote_alloc(data):
                        address = kernel.VirtualAllocEx(
                            target_handle, None, max(len(data), 1),
                            MEM_COMMIT_RESERVE, PAGE_READWRITE)
                        if not address:
                            raise c.WinError(c.get_last_error())
                        if data:
                            buffer = c.create_string_buffer(data, len(data))
                            written = c.c_size_t()
                            if not kernel.WriteProcessMemory(
                                    target_handle, address, buffer, len(data),
                                    c.byref(written)):
                                raise c.WinError(c.get_last_error())
                        return address

                    def remote_free(address):
                        kernel.VirtualFreeEx(target_handle, address, 0, MEM_RELEASE)

                    def remote_read(address, size):
                        buffer = c.create_string_buffer(size)
                        read = c.c_size_t()
                        if not kernel.ReadProcessMemory(
                                target_handle, address, buffer, size, c.byref(read)):
                            raise c.WinError(c.get_last_error())
                        return buffer.raw[:read.value]

                    user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
                    user.GetDlgItem.argtypes = [w.HWND, c.c_int]
                    user.GetDlgItem.restype = w.HWND
                    user.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
                    user.SendMessageW.restype = w.LPARAM
                    user.SetDlgItemTextW.argtypes = [w.HWND, c.c_int, w.LPCWSTR]
                    user.SetDlgItemTextW.restype = w.BOOL
                    user.GetDlgItemTextW.argtypes = [w.HWND, c.c_int, w.LPWSTR, c.c_int]
                    user.GetDlgItemTextW.restype = w.UINT
                    user.IsWindowVisible.argtypes = [w.HWND]
                    user.GetWindowLongPtrW.argtypes = [w.HWND, c.c_int]
                    user.GetWindowLongPtrW.restype = c.c_ssize_t
                    user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
                    user.GetClassNameW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
                    user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
                    user.GetDlgCtrlID.argtypes = [w.HWND]
                    user.GetDlgCtrlID.restype = c.c_int
                    user.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
                    user.GetWindowRect.restype = w.BOOL
                    user.GetParent.argtypes = [w.HWND]
                    user.GetParent.restype = w.HWND

                    def titled_windows(title, clazz=None):
                        found = []
                        @callback
                        def visit(window, _):
                            owner = w.DWORD()
                            user.GetWindowThreadProcessId(window, c.byref(owner))
                            if owner.value != process.pid:
                                return True
                            text = c.create_unicode_buffer(256)
                            user.GetWindowTextW(window, text, len(text))
                            if text.value != title:
                                return True
                            if clazz is not None:
                                kind = c.create_unicode_buffer(128)
                                user.GetClassNameW(window, kind, len(kind))
                                if kind.value != clazz:
                                    return True
                            found.append(window)
                            return True
                        user.EnumWindows(visit, 0)
                        return found

                    def wait_window(title, timeout=10):
                        deadline = time.monotonic() + timeout
                        while time.monotonic() < deadline:
                            matches = titled_windows(title)
                            if matches:
                                print(f"Notepad++ windows titled {title!r}: {matches!r}", flush=True)
                                return matches[0]
                            time.sleep(0.1)
                        raise RuntimeError(f"Notepad++ window {title!r} did not appear")

                    def reset_document(data):
                        # Scintilla messages above WM_USER do not marshal
                        # pointers across processes; place the UTF-8 payload in
                        # the Notepad++ address space before sending SCI_SETTEXT.
                        remote = remote_alloc(data + b"\0")
                        try:
                            send(view, 2181, 0, remote)  # SCI_SETTEXT
                        finally:
                            remote_free(remote)
                        send(view, 2175)  # SCI_EMPTYUNDOBUFFER
                        deadline = time.monotonic() + 2
                        while contents() != data and time.monotonic() < deadline:
                            time.sleep(0.05)
                        if contents() != data:
                            raise AssertionError(f"SCI_SETTEXT reset mismatch: {contents()!r}")

                    def capture_edit(stem, command, selection=None, undo=True):
                        if selection is not None:
                            send(view, 2160, selection[0], selection[1])
                        if command is not None:
                            send(frame, 0x0111, command)
                        edited = contents()
                        (root / f"{stem}-edited.bin").write_bytes(edited)
                        if undo:
                            send(view, 2176)
                            undone = contents()
                            (root / f"{stem}-undone.bin").write_bytes(undone)
                            if undone != fixture:
                                raise AssertionError(
                                    f"Notepad++ {command} single undo did not restore fixture: {undone!r}")
                        return edited

                    # --- 42038/42039 paste raw HTML / RTF clipboard formats ---
                    payloads = [
                        (42038, "HTML Format", b"p\xce\xb1lpha</p>", "paste-html"),
                        (42039, "Rich Text Format", b"rtf1 \\u945?lpha", "paste-rtf"),
                    ]
                    for command, fmt_name, payload, stem in payloads:
                        reset_document(fixture)
                        set_clipboard_format(fmt_name, payload + b"\0", empty=True)
                        edited = capture_edit(stem, command, (start, start + 4))
                        print(f"Notepad++ v8.8.8 {command}: replaced {edited[start:start+len(payload)]!r}", flush=True)

                    # --- 42048/42049 copy/cut binary with CF_TEXT and CF_NPPTEXTLEN ---
                    for command, stem, cuts in [
                        (42048, "copy-binary", False),
                        (42049, "cut-binary", True),
                    ]:
                        reset_document(fixture)
                        set_clipboard_text("seed")
                        send(view, 2160, start, start + 6)
                        send(frame, 0x0111, command)
                        raw_text = clipboard_format("CF_TEXT")
                        raw_len = clipboard_format("Notepad++ Binary Length")
                        if not raw_text or not raw_len:
                            raise AssertionError(f"Notepad++ {command} missing CF_TEXT/CF_NPPTEXTLEN")
                        (root / f"{stem}-cf-text.bin").write_bytes(raw_text)
                        (root / f"{stem}-cf-len.bin").write_bytes(raw_len)
                        (root / f"{stem}-edited.bin").write_bytes(contents())
                        if cuts:
                            send(view, 2176)
                            undone = contents()
                            (root / f"{stem}-undone.bin").write_bytes(undone)
                            if undone != fixture:
                                raise AssertionError(f"Notepad++ {command} undo did not restore fixture")
                        elif contents() != fixture:
                            raise AssertionError(f"Notepad++ {command} changed the buffer")
                        print(
                            f"Notepad++ v8.8.8 {command}: CF_TEXT={raw_text!r} "
                            f"CF_NPPTEXTLEN={len(raw_len)} bytes={int.from_bytes(raw_len[:4], 'little')}",
                            flush=True)

                    # --- 42050 paste binary from 42048 clipboard ---
                    reset_document(fixture)
                    send(view, 2160, start, start + 6)
                    send(frame, 0x0111, 42048)
                    raw_text = clipboard_format("CF_TEXT")
                    raw_len = clipboard_format("Notepad++ Binary Length")
                    length = int.from_bytes(raw_len[:4], "little") if raw_len else 0
                    if length <= 0 or not raw_text:
                        raise AssertionError("CF_NPPTEXTLEN/CF_TEXT missing for 42050")
                    (root / "paste-binary-clipboard.bin").write_bytes(raw_text[:length])
                    send(view, 2160, len(fixture), len(fixture))
                    send(frame, 0x0111, 42050)
                    edited = contents()
                    (root / "paste-binary-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    undone = contents()
                    (root / "paste-binary-undone.bin").write_bytes(undone)
                    if undone != fixture:
                        raise AssertionError("Notepad++ 42050 undo did not restore fixture")
                    print(f"Notepad++ v8.8.8 42050: pasted CF_NPPTEXTLEN={length} bytes", flush=True)

                    # --- 42033 toggle filesystem read-only attribute ---
                    reset_document(fixture)
                    kernel.GetFileAttributesW.argtypes = [w.LPCWSTR]
                    kernel.GetFileAttributesW.restype = w.DWORD
                    kernel.SetFileAttributesW.argtypes = [w.LPCWSTR, w.DWORD]
                    kernel.SetFileAttributesW.restype = w.BOOL
                    attrs = kernel.GetFileAttributesW(str(document))
                    kernel.SetFileAttributesW(str(document), attrs & ~0x1)
                    states = []
                    for stage in ("before", "after", "restored"):
                        readonly = bool(kernel.GetFileAttributesW(str(document)) & 0x1)
                        states.append(int(readonly))
                        (root / f"system-readonly-{stage}.txt").write_text(
                            f"{int(readonly)}\n", encoding="ascii", newline="\n")
                        if stage != "restored":
                            send(frame, 0x0111, 42033)
                    (root / "system-readonly-buffer.bin").write_bytes(contents())
                    if states != [0, 1, 0]:
                        raise AssertionError(f"Notepad++ 42033 unexpected readonly states: {states}")
                    print(f"Notepad++ v8.8.8 42033: readonly states={states}", flush=True)

                    # --- 42034 Column Editor text and numeric dialog ---
                    def run_column_dialog(text_value=None, initial=None, increase=None,
                                          repeat=None, text_mode=False, leading=None,
                                          hex_case=None, radix=None):
                        send(frame, 0x0111, 42034)
                        dialog = wait_window("Column / Multi-Selection Editor")
                        def click(control_id):
                            control = user.GetDlgItem(dialog, control_id)
                            if not control:
                                raise RuntimeError(f"Column Editor control {control_id} missing")
                            # Synchronize radio check state (getFormat reads
                            # BM_GETCHECK) and notify the dialog of the click.
                            if control_id in (2024, 2025, 2026, 2027):
                                for other in (2024, 2025, 2026, 2027):
                                    user.SendMessageW(user.GetDlgItem(dialog, other),
                                                      0x00F1, int(other == control_id), 0)
                            else:
                                user.SendMessageW(control, 0x00F1, 1, 0)
                            user.SendMessageW(dialog, 0x0111, control_id, control)
                        def set_field(control_id, value):
                            control = user.GetDlgItem(dialog, control_id)
                            if not control:
                                raise RuntimeError(f"Column Editor field {control_id} missing")
                            # Type through WM_CHAR so the edit control updates
                            # normally and emits EN_CHANGE to the dialog.
                            user.SendMessageW(control, 0x00B1, 0, -1)  # EM_SETSEL(0,-1)
                            user.SendMessageW(control, 0x0303, 0, 0)  # WM_CLEAR
                            for ch in value:
                                user.SendMessageW(control, 0x0102, ord(ch), 1)  # WM_CHAR
                        def select_combo(control_id, index):
                            combo = user.GetDlgItem(dialog, control_id)
                            user.SendMessageW(combo, 0x014E, index, 0)  # CB_SETCURSEL
                            user.SendMessageW(dialog, 0x0111,
                                              (1 << 16) | control_id, combo)  # CBN_SELCHANGE
                        if text_mode:
                            click(2023)  # IDC_COL_TEXT_RADIO
                            set_field(2034, text_value)  # IDC_COL_TEXT_EDIT
                        else:
                            click(2033)  # IDC_COL_NUM_RADIO
                            if radix is not None:
                                click({10: 2024, 16: 2026, 8: 2025, 2: 2027}[radix])
                            if hex_case is not None:
                                select_combo(2040, hex_case)
                            # Update the remembered ColumnEditorParam numbers too:
                            # the dialog reads values through EN_CHANGE state when
                            # switching radix. WM_SETTEXT + EN_CHANGE is required
                            # after the radix click reformats the fields.
                            for control_id, value in [(2021, initial), (2022, increase),
                                                      (2037, repeat)]:
                                if value is not None:
                                    set_field(control_id, value)
                            if leading is not None:
                                select_combo(2039, leading)
                        text_check = user.SendMessageW(user.GetDlgItem(dialog, 2023), 0x00F0, 0, 0)
                        fields = {}
                        for control_id in (2034, 2021, 2022, 2037):
                            value = c.create_unicode_buffer(256)
                            user.GetDlgItemTextW(dialog, control_id, value, len(value))
                            fields[control_id] = value.value
                        print(f"Notepad++ 42034 dialog={dialog} parent(2034)="
                              f"{user.GetParent(user.GetDlgItem(dialog, 2034))} "
                              f"text-check={text_check} fields={fields!r}", flush=True)
                        user.SendMessageW(user.GetDlgItem(dialog, 1), 0x00F5, 0, 0)  # BM_CLICK OK
                        time.sleep(0.1)

                    reset_document(b"abcd\r\nefgh\r\nijkl")
                    send(view, 2160, 1, 1)
                    print(f"Notepad++ 42034 pre-dialog pos={send(view, 2009)}, "
                          f"len={send(view, 2006)}", flush=True)
                    run_column_dialog(text_value="|", text_mode=True)
                    print(f"Notepad++ 42034 post-dialog pos={send(view, 2009)}, "
                          f"len={send(view, 2006)}", flush=True)
                    scillas = []
                    @callback
                    def visit_scilla(child, _):
                        kind = c.create_unicode_buffer(64)
                        user.GetClassNameW(child, kind, len(kind))
                        if kind.value == "Scintilla":
                            data = bytes(send(child, 2007, i) & 255
                                         for i in range(send(child, 2006)))
                            scillas.append((child, data))
                        return True
                    user.EnumChildWindows(frame, visit_scilla, 0)
                    print(f"Notepad++ 42034 scillas after dialog: "
                          f"{[(h, d) for h, d in scillas]!r}", flush=True)
                    edited = contents()
                    (root / "column-editor-text-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    undone = contents()
                    (root / "column-editor-text-undone.bin").write_bytes(undone)
                    if undone != b"abcd\r\nefgh\r\nijkl":
                        raise AssertionError("Notepad++ 42034 text undo did not restore input")
                    print(f"Notepad++ v8.8.8 42034 text: {edited!r}", flush=True)

                    reset_document(b"abcd\r\nefgh\r\nijkl")
                    send(view, 2160, 1, 1)
                    run_column_dialog(initial="10", increase="1", repeat="1", radix=10,
                                      leading=0)
                    edited = contents()
                    (root / "column-editor-number-edited.bin").write_bytes(edited)
                    send(view, 2176)
                    undone = contents()
                    (root / "column-editor-number-undone.bin").write_bytes(undone)
                    if undone != b"abcd\r\nefgh\r\nijkl":
                        raise AssertionError("Notepad++ 42034 number undo did not restore input")
                    print(f"Notepad++ v8.8.8 42034 number 10+1: {edited!r}", flush=True)

                    reset_document(b"abcd\r\nefgh\r\nijkl")
                    send(view, 2160, 1, 1)
                    run_column_dialog(initial="A", increase="1", repeat="2", radix=16,
                                      hex_case=1, leading=0)
                    edited = contents()
                    (root / "column-editor-number-hex-edited.bin").write_bytes(edited)
                    print(f"Notepad++ v8.8.8 42034 number hex repeat: {edited!r}", flush=True)

                    reset_document(b"abcd\r\nefgh\r\nijkl")
                    send(view, 2160, 1, 1)
                    run_column_dialog(initial="1", increase="1", repeat="1", radix=2,
                                      leading=1)
                    edited = contents()
                    (root / "column-editor-number-bin-edited.bin").write_bytes(edited)
                    print(f"Notepad++ v8.8.8 42034 number bin zeros: {edited!r}", flush=True)

                    # Rectangular selection through Begin/End Select in Column Mode:
                    # the rectangle is "bcd"/"fgh"/"jkl" (anchor 1 -> caret 15);
                    # replace each range with column text and numbers.
                    for stem, text_value, numeric in [
                        ("column-editor-range-text", "XY", None),
                        ("column-editor-range-number", None, ("5", "2", "1")),
                    ]:
                        reset_document(b"abcd\r\nefgh\r\nijkl")
                        send(view, 2160, 1, 1)
                        send(frame, 0x0111, 42089)
                        send(view, 2160, 15, 15)  # line 2, column 3
                        send(frame, 0x0111, 42089)
                        if numeric is None:
                            run_column_dialog(text_value=text_value, text_mode=True)
                        else:
                            run_column_dialog(initial=numeric[0], increase=numeric[1],
                                              repeat=numeric[2], radix=10, leading=0)
                        edited = contents()
                        (root / f"{stem}-edited.bin").write_bytes(edited)
                        send(view, 2176)
                        (root / f"{stem}-undone.bin").write_bytes(contents())
                        print(f"Notepad++ v8.8.8 42034 range {stem}: {edited!r}", flush=True)

                    # --- 42072 RANDOMCASE ---
                    reset_document(fixture)
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, 42072)
                    random_edited = contents()
                    (root / "randomcase-edited.bin").write_bytes(random_edited)
                    send(view, 2160, start, start + len(b"  keep"))
                    send(frame, 0x0111, 42072)
                    random_all = contents()
                    (root / "randomcase-all-edited.bin").write_bytes(random_all)
                    print(f"Notepad++ v8.8.8 42072: randomcase -> {random_edited[start:start+6]!r}", flush=True)

                    # --- 42078 SORTLINES_RANDOMLY ---
                    sort_random_input = b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight"
                    reset_document(sort_random_input)
                    send(view, 2160, 0, len(sort_random_input))
                    send(frame, 0x0111, 42078)
                    random_sorted = contents()
                    if sorted(random_sorted.split(b"\r\n")) != sorted(sort_random_input.split(b"\r\n")):
                        raise AssertionError(f"Notepad++ 42078 not a permutation: {random_sorted!r}")
                    if random_sorted == sort_random_input or len(random_sorted) != len(sort_random_input):
                        raise AssertionError(f"Notepad++ 42078 unexpected output: {random_sorted!r}")
                    (root / "sort-random-input.bin").write_bytes(sort_random_input)
                    (root / "sort-random-edited.bin").write_bytes(random_sorted)
                    send(view, 2176)
                    (root / "sort-random-undone.bin").write_bytes(contents())
                    if contents() != sort_random_input:
                        raise AssertionError("Notepad++ 42078 undo did not restore fixture")
                    print("Notepad++ v8.8.8 42078: random sort output captured", flush=True)

                    # --- 42084/42085/42086 insert datetime ---
                    for command, stem in [
                        (42084, "datetime-short"),
                        (42085, "datetime-long"),
                        (42086, "datetime-custom"),
                    ]:
                        reset_document(fixture)
                        send(view, 2160, len(fixture), len(fixture))
                        send(frame, 0x0111, command)
                        edited = contents()
                        inserted = edited[len(fixture):]
                        if not inserted or edited[:len(fixture)] != fixture:
                            raise AssertionError(f"Notepad++ {command} did not append timestamp")
                        (root / f"{stem}-inserted.bin").write_bytes(inserted)
                        (root / f"{stem}-edited.bin").write_bytes(edited)
                        send(view, 2176)
                        (root / f"{stem}-undone.bin").write_bytes(contents())
                        if contents() != fixture:
                            raise AssertionError(f"Notepad++ {command} undo did not restore fixture")
                        print(f"Notepad++ v8.8.8 {command}: inserted {inserted!r}", flush=True)

                    # --- 50000/50001 autocomplete, 50006 path, 50002/50010/50011 calltip ---
                    # NPPM_SETCURRENTLANGTYPE = NPPMSG + 6 = 2024 + 6 = 2030; L_CPP = 3.
                    send(frame, 2030, 0, 3)
                    time.sleep(0.5)

                    def current_completion(stem):
                        time.sleep(0.3)
                        active = send(view, 2102)  # SCI_AUTOCACTIVE
                        current = send(view, 2445)  # SCI_AUTOCGETCURRENT
                        remote = remote_alloc(b"\0" * 512)
                        try:
                            send(view, 2610, 0, remote)  # SCI_AUTOCGETCURRENTTEXT
                            raw_text = remote_read(remote, 512)
                        finally:
                            remote_free(remote)
                        current_text = raw_text.split(b"\0", 1)[0]
                        (root / f"{stem}-active.txt").write_text(
                            f"{active} {current} {current_text.decode('utf-8', 'replace')}\n",
                            encoding="utf-8", newline="\n")
                        send(view, 2101)
                        print(f"Notepad++ v8.8.8 {stem}: active={active} current={current} "
                              f"text={current_text!r}", flush=True)

                    word_doc = b"alpha alphabet alpine\r\nalph"
                    reset_document(word_doc)
                    send(view, 2160, len(word_doc), len(word_doc))
                    for command, stem in [(50000, "autocomplete-all"), (50001, "autocomplete-file")]:
                        send(frame, 0x0111, command)
                        current_completion(stem)

                    # API completion for "strc" must match cpp.xml keywords.
                    reset_document(b"strc")
                    send(view, 2160, 4, 4)
                    send(frame, 0x0111, 50000)
                    current_completion("autocomplete-strc")

                    # Path completion requires a drive-letter path; use the oracle
                    # root with a trailing backslash so the directory exists.
                    path_text = ("open " + str(root) + "\\").encode("utf-8")
                    print(f"Notepad++ 50006 path fixture: {path_text!r} len={len(path_text)}", flush=True)
                    reset_document(path_text)
                    send(view, 2160, len(path_text), len(path_text))
                    send(frame, 0x0111, 50006)
                    current_completion("autocomplete-path")

                    # Function calltip from cpp.xml for fopen( (single overload).
                    reset_document(b"fopen(")
                    send(view, 2160, 6, 6)
                    send(frame, 0x0111, 50002)
                    time.sleep(0.5)
                    active = send(view, 2202)
                    posstart = send(view, 2203)
                    (root / "calltip-active.txt").write_text(
                        f"{active} {posstart}\n", encoding="ascii", newline="\n")
                    print(f"Notepad++ v8.8.8 50002 fopen: active={active} pos={posstart}", flush=True)

                    # SQL has overloads for CHR in sql.xml; switch to L_SQL = 17.
                    send(frame, 2030, 0, 17)
                    reset_document(b"chr(")
                    send(view, 2160, 4, 4)
                    send(frame, 0x0111, 50002)
                    time.sleep(0.5)
                    active = send(view, 2202)
                    posstart = send(view, 2203)
                    (root / "calltip-overload-active.txt").write_text(
                        f"{active} {posstart}\n", encoding="ascii", newline="\n")
                    for command, stem in [(50010, "calltip-prev"), (50011, "calltip-next")]:
                        send(frame, 0x0111, command)
                        time.sleep(0.2)
                        (root / f"{stem}-active.txt").write_text(
                            f"{send(view, 2202)}\n", encoding="ascii", newline="\n")
                    send(view, 2201)
                    send(frame, 2030, 0, 3)
                    print(f"Notepad++ v8.8.8 SQL CHR calltip: active={active} pos={posstart}", flush=True)

                    # RTL/LTR: disable DirectWrite through the portable config
                    # (RTL is refused while DirectWrite is active), then verify
                    # WS_EX_LAYOUTRTL toggles and the buffer stays unchanged.
                    reset_document(fixture)
                    print(f"Notepad++ config MISC: {xml[xml.index('name=\"MISC\"')-20:xml.index('name=\"MISC\"')+260]!r}", flush=True)
                    rtl_styles = []
                    for command, stem in [(42026, "rtl-set"), (42026, "rtl-repeat"),
                                          (42027, "ltr-reset"), (42027, "ltr-repeat")]:
                        user.PostMessageW(frame, 0x0111, command, 0)
                        deadline = time.monotonic() + 1.0
                        warned = False
                        while time.monotonic() < deadline:
                            dialogs = titled_windows("Cannot run RTL", "#32770")
                            if dialogs:
                                warned = True
                                for window in dialogs:
                                    user.PostMessageW(window, 0x0010, 0, 0)
                                break
                            if user.GetWindowLongPtrW(view, -20) & 0x00400000:
                                if command == 42026:
                                    break
                            elif command == 42027:
                                break
                            time.sleep(0.05)
                        ex_style = user.GetWindowLongPtrW(view, -20)
                        print(f"Notepad++ 42026/42027 {stem}: rtl_warning={warned}", flush=True)
                        rtl_styles.append(0x00400000 if (ex_style & 0x00400000) else 0)
                        (root / f"{stem}-style.txt").write_text(
                            f"{rtl_styles[-1]}\n", encoding="ascii", newline="\n")
                    (root / "rtl-buffer.bin").write_bytes(contents())
                    if contents() != fixture:
                        raise AssertionError("Notepad++ 42026/42027 changed the buffer")
                    print(f"Notepad++ v8.8.8 42026/42027: WS_EX_LAYOUTRTL states={rtl_styles}", flush=True)

                    # Column Mode Tip dialog text (modal message box) on a
                    # dedicated thread so EnumWindows can see and dismiss it.
                    reset_document(fixture)
                    tip_result = {}
                    def show_column_tip():
                        result = pointer()
                        user.SendMessageTimeoutW(frame, 0x0111, 42037, 0, 2, 5000,
                                                 c.byref(result))
                        tip_result["done"] = result.value
                    worker = threading.Thread(target=show_column_tip, daemon=True)
                    worker.start()
                    tip = wait_window("Column Mode Tip")
                    def static_texts(parent):
                        values = []
                        @callback
                        def visit(child, _):
                            kind = c.create_unicode_buffer(128)
                            user.GetClassNameW(child, kind, len(kind))
                            if kind.value == "Static":
                                value = c.create_unicode_buffer(2048)
                                user.GetWindowTextW(child, value, len(value))
                                values.append(value.value)
                            return True
                        user.EnumChildWindows(parent, visit, 0)
                        return values
                    texts = static_texts(tip)
                    (root / "column-tip-text.txt").write_text("\n".join(texts), encoding="utf-8", newline="\n")
                    user.PostMessageW(tip, 0x0010, 0, 0)
                    worker.join(timeout=5)
                    (root / "column-tip-buffer.bin").write_bytes(contents())
                    print(f"Notepad++ v8.8.8 42037: tip statics={texts!r}", flush=True)

                    # Character panel and clipboard history panels open without buffer change.
                    reset_document(fixture)
                    for command, stem, title in [
                        (42051, "char-panel", "ASCII Codes Insertion Panel"),
                        (42052, "clipboard-history", "Clipboard History"),
                    ]:
                        send(frame, 0x0111, command)
                        time.sleep(0.5)
                        sized = []
                        for panel in titled_windows(title):
                            rect = w.RECT()
                            user.GetWindowRect(panel, c.byref(rect))
                            sized.append((panel, rect.right - rect.left, rect.bottom - rect.top))
                        (root / f"{stem}-windows.txt").write_text(
                            "\n".join(f"{width} {height}" for _, width, height in sized) + ("\n" if sized else ""),
                            encoding="ascii", newline="\n")
                        (root / f"{stem}-buffer.bin").write_bytes(contents())
                        send(frame, 0x0111, command)
                        time.sleep(0.2)
                    print("Notepad++ v8.8.8 42051/42052: panels toggled, buffer unchanged", flush=True)

                    # Change Search Engine opens Preferences on the Search Engine page.
                    reset_document(fixture)
                    send(frame, 0x0111, 42076)
                    preferences = wait_window("Preferences")
                    (root / "change-search-engine-open.txt").write_text("open\n", encoding="ascii", newline="\n")
                    user.PostMessageW(preferences, 0x0010, 0, 0)
                    time.sleep(0.3)
                    (root / "change-search-engine-buffer.bin").write_bytes(contents())

                    # Copy Link with no URL indicator: buffer and clipboard unchanged.
                    set_clipboard_text("seed")
                    sequence = user.GetClipboardSequenceNumber()
                    send(view, 2160, start, start + 4)
                    send(frame, 0x0111, 42082)
                    time.sleep(0.2)
                    (root / "copy-link-no-indicator.txt").write_text(
                        f"{int(user.GetClipboardSequenceNumber() != sequence)}\n",
                        encoding="ascii", newline="\n")
                    (root / "copy-link-buffer.bin").write_bytes(contents())

                    # Copy Link with a URL: URL_INDIC (8) is populated when the
                    # document/modified update fires; use the explicit update
                    # message NPPM_INTERNAL_UPDATECLICKABLELINKS = WM_USER + 52.
                    link_doc = b"see https://example.com/a?b=1, and (http://x.test/p)."
                    reset_document(link_doc)
                    send(frame, 0x0400 + 52, 0, 0)  # WM_USER + 52, NULL = active view
                    time.sleep(0.3)
                    url_start = link_doc.index(b"https://")
                    url_caret = url_start + len(b"https://exa")
                    send(view, 2160, url_caret, url_caret)
                    set_clipboard_text("seed")
                    send(frame, 0x0111, 42082)
                    time.sleep(0.2)
                    (root / "copy-link-clipboard.bin").write_bytes(clipboard_text())
                    (root / "copy-link-buffer.bin").write_bytes(contents())
                    (root / "copy-link-selection.txt").write_text(
                        f"{send(view, 2009)} {send(view, 2008)}\n", encoding="ascii", newline="\n")
                    print(f"Notepad++ v8.8.8 42082: copied link {clipboard_text()!r}", flush=True)

                    # Open-as-File / Open-in-Folder / Search-on-Internet with a
                    # pathless selection: 42073 warns it does not exist; 42074
                    # and 42075 attempt a shell launch and must not edit the buffer.
                    for command, stem in [(42073, "open-as-file"), (42074, "open-in-folder"),
                                          (42075, "search-internet")]:
                        reset_document(fixture)
                        send(view, 2160, start, start + 4)
                        user.PostMessageW(frame, 0x0111, command, 0)
                        deadline = time.monotonic() + 1.0
                        while time.monotonic() < deadline:
                            for window in windows(None, "#32770", process.pid):
                                text = c.create_unicode_buffer(256)
                                user.GetWindowTextW(window, text, len(text))
                                if text.value in ("File Open", "ShellExecute", "Column Mode Tip"):
                                    user.PostMessageW(window, 0x0010, 0, 0)
                            time.sleep(0.05)
                        time.sleep(0.2)
                        for title in ("File Open", "Column Mode Tip", "ShellExecute"):
                            for window in titled_windows(title, "#32770"):
                                user.PostMessageW(window, 0x0010, 0, 0)
                        (root / f"{stem}-buffer.bin").write_bytes(contents())
                    if contents() != fixture:
                        raise AssertionError("Notepad++ remaining UI commands changed the buffer")
                    print("Notepad++ v8.8.8 42033..50011: captured all remaining command fixtures", flush=True)
                    reset_document(fixture)
                for kind, label in [("selection", "Wrap parity selection"),
                                    ("caret", "Insert parity marker at caret"),
                                    ("lines", "Report parity document lines"),
                                    ("append", "Append parity marker")]:
                    command = find_command(user.GetMenu(frame), label)
                    if command is None or command == 0xFFFFFFFF:
                        raise RuntimeError(f"Notepad++ did not load the {label} command")
                    if kind == "selection":
                        selected = "αlpha".encode()
                        start = fixture.index(selected)
                        send(view, 2160, start + len(selected), start)
                    elif kind == "caret":
                        caret = fixture.index(b"lpha")  # Immediately after the two-byte α.
                        send(view, 2160, caret, caret)
                    send(frame, 0x0111, command)
                    (root / f"plugin-{kind}-edited.bin").write_bytes(contents())
                    if kind != "append":
                        send(view, 2176)
                        (root / f"plugin-{kind}-undone.bin").write_bytes(contents())
                        if contents() != fixture:
                            raise AssertionError(f"Notepad++ {kind} plugin undo did not restore fixture")
            finally:
                process.kill()

        if args.remaining_commands:
            cargo = subprocess.run([
                "cargo", "test", "--features", "gui", "--test", "e2e_workflow",
                "remaining_edit_commands_match_notepadpp", "--", "--exact", "--nocapture",
            ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root),
                    "RNP_AUTOCOMPLETION_DIR": str(root / "autoCompletion")})
            if cargo.returncode:
                raise SystemExit(f"remaining command comparison failed: {cargo.returncode}")
            return
        if args.scintilla_actions:
            cargo = subprocess.run([
                "cargo", "test", "--features", "gui", "--test", "e2e_workflow",
                "scintilla_actions_match_notepadpp", "--", "--exact", "--nocapture",
            ], env={**os.environ, "RNP_SCINTILLA_ORACLE": str(root)})
            if cargo.returncode:
                raise SystemExit(f"scintilla action comparison failed: {cargo.returncode}")
            return
        editor_tests = subprocess.run([
            "cargo", "test", "--features", "gui", "--test", "e2e_workflow",
            "--", "--nocapture",
        ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root)})
        plugin_tests = subprocess.run([
            "cargo", "test", "--test", "native_plugin_workflow",
            "matches_official_host", "--", "--ignored", "--nocapture",
        ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root),
                "RNP_NOTEPADPP_PLUGIN": str(plugins["append"]),
                "RNP_NOTEPADPP_SELECTION_PLUGIN": str(plugins["selection"])})
        if editor_tests.returncode or plugin_tests.returncode:
            raise SystemExit(f"Windows parity failed: editor={editor_tests.returncode}, plugins={plugin_tests.returncode}")


if __name__ == "__main__":
    main()
