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
    args = parser.parse_args()
    copy_tabs = args.copy_all_names or args.copy_all_paths
    args.notifications = args.notifications or args.gui_notifications is not None
    user = c.WinDLL("user32", use_last_error=True)
    kernel = c.WinDLL("kernel32", use_last_error=True)
    user.OpenClipboard.argtypes = [w.HWND]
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

    def send(window, message, wp=0, lp=0):
        result = pointer()
        if not user.SendMessageTimeoutW(window, message, wp, lp, 2, 3000, c.byref(result)):
            raise OSError(f"Message {message} failed: Windows error {c.get_last_error()}")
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
        root = Path(resources.enter_context(tempfile.TemporaryDirectory(prefix="rnp-npp-8.8.8-")))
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
        document.write_bytes(fixture)
        executable = next(root.rglob("notepad++.exe"))
        upstream = "https://raw.githubusercontent.com/notepad-plus-plus/notepad-plus-plus/v8.8.8/"
        headers = {} if args.third_party or args.converter_plugin or args.mime_plugin or copy_tabs or args.whole_word_multiselect else {
            "PluginInterface.h": "PowerEditor/src/MISC/PluginsManager/",
            "Notepad_plus_msgs.h": "PowerEditor/src/MISC/PluginsManager/",
            "Scintilla.h": "scintilla/include/",
            "Sci_Position.h": "scintilla/include/",
        }
        for name, source in headers.items():
            subprocess.run(["curl.exe", "-fsSL", "--retry", "5", "--retry-all-errors",
                            "--retry-delay", "2", "--max-time", "60", "-o", str(root / name),
                            upstream + source + name], check=True)
        fixtures = Path(__file__).resolve().parents[2] / "fixtures"
        plugins = {}
        plugin_fixtures = [("append", "ParityAppend"), ("selection", "ParitySelection")]
        if args.notifications:
            plugin_fixtures = [("notifications", "ParityNotifications")]
        elif args.dual_view:
            plugin_fixtures = [("views", "ParityViews")]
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
        trace = root / "notifications.txt"
        env = {**os.environ, "RNP_NOTIFICATION_TRACE": str(trace)} if args.notifications else None
        startup_files = [str(document)]
        if copy_tabs:
            peer = document_dir / "前 α.txt"
            peer.write_bytes(b"peer\n")
            startup_files.insert(0, str(peer))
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
                            if send(candidate, 2006) == len(fixture):  # SCI_GETLENGTH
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

                if contents() != fixture:
                    raise AssertionError("Notepad++ did not load the original bytes verbatim")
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
