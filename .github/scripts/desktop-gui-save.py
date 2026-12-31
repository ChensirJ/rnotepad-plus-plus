import argparse
import ctypes
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time


HISTORY_ORIGINAL = "Before α\r\nKeep café\r\n".encode()
HISTORY_PASTE = "After β".encode()


def wait_for_gui_log(process, log, pattern, description, *, offset=0):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Editor exited before {description}: {process.returncode}")
        with log.open("rb") as output:
            output.seek(offset)
            matches = list(re.finditer(pattern, output.read(), re.M))
        if matches:
            return matches[-1]
        time.sleep(0.1)
    raise RuntimeError(f"GUI did not report {description}")


def control_coordinates(process, log):
    locator = wait_for_gui_log(process, log, rb"^RNP_GUI_LOCATORS ((?:\d+ ){7}\d+)\r?$",
                               "Find, Replace, Replace all and Save coordinates")
    return list(map(int, locator[1].split()))


def expect_action(process, log, marker, description, *, offset=0):
    wait_for_gui_log(process, log, rb"^" + re.escape(marker) + rb"\r?$", description, offset=offset)
    print(f"{sys.platform} GUI: observed {description}")


def verify_print_pdf(path):
    from pypdf import PdfReader
    from pypdf.errors import PdfReadError

    deadline = time.monotonic() + 45
    last_error = "PDF not yet written"
    while time.monotonic() < deadline:
        if path.is_file() and path.stat().st_size > 0:
            try:
                reader = PdfReader(path)
                pages = list(reader.pages)
                text = " ".join(page.extract_text() or "" for page in pages)
                break
            except (OSError, ValueError, RuntimeError, EOFError, PdfReadError) as error:
                last_error = str(error)
        time.sleep(0.2)
    else:
        size = path.stat().st_size if path.is_file() else None
        raise AssertionError(f"Could not read system print PDF: {last_error} (size={size})")
    expected = "RNP native print first line RNP native print second line"
    if len(pages) != 1 or " ".join(text.split()) != expected:
        raise AssertionError(f"Expected 1 page with {expected!r}, got {len(pages)} page(s): {text!r}")
    print(f"{sys.platform} GUI (print-pdf): 1 PDF page; extracted text matches", flush=True)


def set_windows_clipboard(text):
    from ctypes import wintypes

    user = ctypes.WinDLL("user32", use_last_error=True)
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    user.CreateWindowExW.argtypes = [wintypes.DWORD, wintypes.LPCWSTR, wintypes.LPCWSTR,
                                     wintypes.DWORD, *([ctypes.c_int] * 4),
                                     wintypes.HWND, wintypes.HMENU, wintypes.HINSTANCE, ctypes.c_void_p]
    user.CreateWindowExW.restype = wintypes.HWND
    user.DestroyWindow.argtypes = [wintypes.HWND]
    user.OpenClipboard.argtypes = [wintypes.HWND]
    user.SetClipboardData.argtypes = [wintypes.UINT, wintypes.HANDLE]
    user.SetClipboardData.restype = wintypes.HANDLE
    kernel.GlobalAlloc.argtypes = [wintypes.UINT, ctypes.c_size_t]
    kernel.GlobalAlloc.restype = wintypes.HGLOBAL
    kernel.GlobalLock.argtypes = [wintypes.HGLOBAL]
    kernel.GlobalLock.restype = ctypes.c_void_p
    kernel.GlobalUnlock.argtypes = [wintypes.HGLOBAL]
    kernel.GlobalFree.argtypes = [wintypes.HGLOBAL]
    kernel.GlobalFree.restype = wintypes.HGLOBAL

    # Use a hidden window owned by this process; clipboard writes must not activate another process.
    owner = user.CreateWindowExW(0, "STATIC", None, 0, 0, 0, 0, 0, None, None, None, None)
    if not owner:
        raise ctypes.WinError(ctypes.get_last_error())
    memory = None
    try:
        for _ in range(30):
            if user.OpenClipboard(owner):
                break
            time.sleep(0.05)
        else:
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            data = text.encode("utf-16-le") + b"\0\0"
            memory = kernel.GlobalAlloc(0x0002, len(data))  # GMEM_MOVEABLE
            if not memory or not (address := kernel.GlobalLock(memory)):
                raise ctypes.WinError(ctypes.get_last_error())
            try:
                ctypes.memmove(address, data, len(data))
            finally:
                kernel.GlobalUnlock(memory)
            if not user.EmptyClipboard() or not user.SetClipboardData(13, memory):  # CF_UNICODETEXT
                raise ctypes.WinError(ctypes.get_last_error())
            memory = None  # Ownership transferred to the system.
        finally:
            user.CloseClipboard()
    finally:
        if memory:
            kernel.GlobalFree(memory)
        user.DestroyWindow(owner)


def windows_input(process, log, mode):
    from ctypes import wintypes

    user = ctypes.WinDLL("user32", use_last_error=True)
    user.GetForegroundWindow.restype = wintypes.HWND
    user.GetWindowDpiAwarenessContext.argtypes = [wintypes.HWND]
    user.GetWindowDpiAwarenessContext.restype = wintypes.HANDLE
    user.SetThreadDpiAwarenessContext.argtypes = [wintypes.HANDLE]
    user.SetThreadDpiAwarenessContext.restype = wintypes.HANDLE
    user.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user.WindowFromPoint.argtypes = [wintypes.POINT]
    user.WindowFromPoint.restype = wintypes.HWND
    user.SendMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user.EnumWindows.argtypes = [ctypes.c_void_p, wintypes.LPARAM]
    user.IsWindowVisible.argtypes = [wintypes.HWND]

    # AppActivate retries until the window exists; verify who owns foreground focus.
    with subprocess.Popen([
        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
        "$ws = New-Object -ComObject WScript.Shell; "
        f"for ($i=0; $i -lt 50; $i++) {{ if ($ws.AppActivate({process.pid})) "
        "{ exit 0 }; Start-Sleep -Milliseconds 200 }; exit 1",
    ]) as activator:
        try:
            deadline = time.monotonic() + 20
            while activator.poll() is None and time.monotonic() < deadline:
                if process.poll() is not None:
                    raise RuntimeError(f"Editor exited before window activation: {process.returncode}")
                time.sleep(0.1)
            if activator.returncode != 0:
                raise RuntimeError("Could not activate the Windows editor window")
        finally:
            if activator.poll() is None:
                activator.kill()
    window = user.GetForegroundWindow()
    owner = wintypes.DWORD()
    user.GetWindowThreadProcessId(window, ctypes.byref(owner))
    if owner.value != process.pid:
        raise RuntimeError("Editor is not the foreground window")
    # AppActivate can return an owned helper window; pick the process's
    # largest visible top-level window (the actual editor frame).
    candidates = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def collect(hwnd, _):
        hwnd_owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(hwnd_owner))
        if hwnd_owner.value == process.pid and user.IsWindowVisible(hwnd):
            rect = wintypes.RECT()
            if user.GetClientRect(hwnd, ctypes.byref(rect)):
                area = max(rect.right - rect.left, 0) * max(rect.bottom - rect.top, 0)
                if area > 0:
                    candidates.append((area, hwnd))
        return True

    user.EnumWindows(ctypes.cast(collect, ctypes.c_void_p), 0)
    if candidates:
        window = max(candidates)[1]
    if not user.SetThreadDpiAwarenessContext(user.GetWindowDpiAwarenessContext(window)):
        raise ctypes.WinError(ctypes.get_last_error())
    # The GUI can be activated before the first layout pass gives the window a
    # non-zero client area; wait for rendered locator coordinates to settle.
    settle_deadline = time.monotonic() + 10
    while time.monotonic() < settle_deadline:
        client = wintypes.RECT()
        if user.GetClientRect(window, ctypes.byref(client)) and client.right > 0 and client.bottom > 0:
            break
        time.sleep(0.1)
    def ensure_foreground():
        def foreground_matches():
            current = user.GetForegroundWindow()
            if current == window:
                return True
            owner_process = wintypes.DWORD()
            user.GetWindowThreadProcessId(current, ctypes.byref(owner_process))
            return owner_process.value == process.pid
        deadline = time.monotonic() + 1
        while time.monotonic() < deadline:
            if foreground_matches():
                return
            time.sleep(0.1)
        for _ in range(2):
            subprocess.run([
                "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                "$ws = New-Object -ComObject WScript.Shell; "
                f"for ($i=0; $i -lt 20; $i++) {{ if ($ws.AppActivate({process.pid})) {{ exit 0 }}; Start-Sleep -Milliseconds 100 }}; exit 1",
            ], check=False, timeout=10)
            deadline = time.monotonic() + 2
            while time.monotonic() < deadline:
                if foreground_matches():
                    return
                time.sleep(0.1)
        raise RuntimeError("Editor lost foreground focus")

    def main_window():
        best = None
        found = []

        @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
        def visit(hwnd, _):
            hwnd_owner = wintypes.DWORD()
            user.GetWindowThreadProcessId(hwnd, ctypes.byref(hwnd_owner))
            if hwnd_owner.value == process.pid and user.IsWindowVisible(hwnd):
                rect = wintypes.RECT()
                if user.GetClientRect(hwnd, ctypes.byref(rect)):
                    area = max(rect.right - rect.left, 0) * max(rect.bottom - rect.top, 0)
                    if area > 0:
                        found.append((area, hwnd))
            return True

        user.EnumWindows(ctypes.cast(visit, ctypes.c_void_p), 0)
        if found:
            best = max(found)[1]
        return best

    def click(x, y, *, hover=None):
        nonlocal window
        ensure_foreground()
        client = wintypes.RECT()
        check_deadline = time.monotonic() + 5
        while True:
            resolved = main_window()
            if resolved is not None:
                window = resolved
            if not user.GetClientRect(window, ctypes.byref(client)):
                raise ctypes.WinError(ctypes.get_last_error())
            if 0 <= x < client.right and 0 <= y < client.bottom:
                break
            if time.monotonic() >= check_deadline:
                raise RuntimeError(f"Click {x},{y} is outside the {client.right}x{client.bottom} editor client area")
            time.sleep(0.1)
        point = wintypes.POINT(x, y)
        if not user.ClientToScreen(window, ctypes.byref(point)) or not user.SetCursorPos(point.x, point.y):
            raise ctypes.WinError(ctypes.get_last_error())
        if hover is not None:
            wait_for_gui_log(process, log, rb"^RNP_GUI_HOVER " + re.escape(hover.encode()) + rb"\r?$",
                             f"pointer over {hover}")
        else:
            time.sleep(0.1)
        ensure_foreground()
        user.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.05)
        user.mouse_event(4, 0, 0, 0, 0)
        time.sleep(0.2)

    def type_letters(keys):
        for key in keys.upper():
            user.keybd_event(ord(key), 0, 0, 0)
            time.sleep(0.02)
            user.keybd_event(ord(key), 0, 2, 0)
            time.sleep(0.02)
        time.sleep(0.2)

    def press(key, modifier=None, shift=False):
        if modifier is not None:
            user.keybd_event(modifier, 0, 0, 0)
        if shift:
            user.keybd_event(0x10, 0, 0, 0)
        user.keybd_event(key, 0, 0, 0)
        time.sleep(0.03)
        user.keybd_event(key, 0, 2, 0)
        if shift:
            user.keybd_event(0x10, 0, 2, 0)
        if modifier is not None:
            user.keybd_event(modifier, 0, 2, 0)
        time.sleep(0.15)

    def type_unicode(text):
        for character in text:
            codepoint = ord(character)
            user.keybd_event(0, codepoint, 0x0004, 0)
            user.keybd_event(0, codepoint, 0x0004 | 0x0002, 0)
            time.sleep(0.02)
        time.sleep(0.15)

    def locator(marker):
        match = wait_for_gui_log(process, log, rb"^" + re.escape(marker) + rb" (\d+) (\d+)\r?$", marker.decode())
        return int(match[1]), int(match[2])

    coordinates = control_coordinates(process, log)
    find, replace, replace_all, save = (coordinates[i:i + 2] for i in range(0, 8, 2))
    if mode == "print-pdf":
        def wait_dialog(title):
            deadline = time.monotonic() + 20
            last = ""
            while time.monotonic() < deadline and process.poll() is None:
                foreground = user.GetForegroundWindow()
                caption = ctypes.create_unicode_buffer(256)
                user.GetWindowTextW(foreground, caption, len(caption))
                last = caption.value
                if time.monotonic() % 1 < 0.1:
                    print(f"win32 GUI (print-pdf): foreground={last!r}", flush=True)
                    artifact_dir = os.environ.get("RNP_GUI_ARTIFACT_DIR")
                    if artifact_dir:
                        os.makedirs(artifact_dir, exist_ok=True)
                        with open(os.path.join(artifact_dir, "print-dialog.log"), "a", encoding="utf-8") as debug:
                            debug.write(f"{last!r}\n")
                save_dialog = title == "Save Print Output As" and "Save" in last and "Print" in last
                if foreground != window and (last == title or save_dialog):
                    print(f"win32 GUI (print-pdf): native dialog {title!r}", flush=True)
                    return foreground
                time.sleep(0.1)
            raise RuntimeError(f"Native dialog {title!r} did not appear; foreground title: {last!r}")

        set_windows_clipboard(str(log.parent / "printed.pdf"))
        offset = log.stat().st_size
        for _ in range(5):
            click(*locator(b"RNP_GUI_PRINT"))
            time.sleep(0.3)
            if b"RNP_GUI_PRINT_CLICKED" in log.read_bytes()[offset:]:
                break
        expect_action(process, log, b"RNP_GUI_PRINT_CLICKED", "Print click")
        dialog = wait_dialog("Print")
        controls = []
        callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
        user.EnumChildWindows.argtypes = [wintypes.HWND, callback_type, wintypes.LPARAM]
        user.IsWindowVisible.argtypes = [wintypes.HWND]
        user.IsWindowEnabled.argtypes = [wintypes.HWND]

        @callback_type
        def collect(child, _):
            if user.IsWindowVisible(child) and user.IsWindowEnabled(child):
                caption, kind = ctypes.create_unicode_buffer(256), ctypes.create_unicode_buffer(64)
                user.GetWindowTextW(child, caption, len(caption))
                user.GetClassNameW(child, kind, len(kind))
                if caption.value:
                    controls.append((child, kind.value, caption.value))
            return True

        user.EnumChildWindows(dialog, collect, 0)
        buttons = [child for child, kind, caption in controls
                   if kind == "Button" and caption.replace("&", "").strip() in ("Print", "OK")]
        if len(buttons) != 1:
            # Windows' modern print surface can expose no child controls through
            # EnumChildWindows; its focused default action is still Print.
            if not controls:
                press(0x0D)
                if os.environ.get("RNP_PRINT_TARGET_TEST_SKIP_SAVE"):
                    return
                wait_dialog("Save Print Output As")
                press(ord("N"), 0x12)
                press(ord("A"), 0x11)
                press(ord("V"), 0x11)
                press(0x0D)
                return
            raise RuntimeError(f"Expected one enabled Print button; visible controls: {controls!r}")
        bounds = wintypes.RECT()
        if not user.GetWindowRect(buttons[0], ctypes.byref(bounds)):
            raise ctypes.WinError(ctypes.get_last_error())
        if user.GetForegroundWindow() != dialog:
            raise RuntimeError("The Print dialog lost foreground focus")
        if not user.SetCursorPos((bounds.left + bounds.right) // 2, (bounds.top + bounds.bottom) // 2):
            raise ctypes.WinError(ctypes.get_last_error())
        user.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.05)
        user.mouse_event(4, 0, 0, 0, 0)
        time.sleep(0.2)
        user.SendMessageW(buttons[0], 0x00F5, 0, 0)  # BM_CLICK
        time.sleep(0.2)
        press(ord("P"), 0x12)
        press(0x0D)
        if os.environ.get("RNP_PRINT_TARGET_TEST_SKIP_SAVE"):
            return
        try:
            save_dialog = wait_dialog("Save Print Output As")
        except RuntimeError:
            press(ord("P"), 0x12)
            press(0x0D)
            save_dialog = wait_dialog("Save Print Output As")
        save_controls = []
        user.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
        user.SetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPCWSTR]

        @callback_type
        def collect_save(child, _):
            caption, kind = ctypes.create_unicode_buffer(512), ctypes.create_unicode_buffer(64)
            user.GetWindowTextW(child, caption, len(caption))
            user.GetClassNameW(child, kind, len(kind))
            save_controls.append((child, kind.value, caption.value))
            return True

        user.EnumChildWindows(save_dialog, collect_save, 0)
        edits = [child for child, kind, _ in save_controls if kind == "Edit"]
        save_buttons = [child for child, kind, caption in save_controls
                        if kind == "Button" and caption.replace("&", "").strip() in ("Save", "OK")]
        pdf_path = str(log.parent / "printed.pdf")
        press(ord("N"), 0x12)
        press(ord("A"), 0x11)
        press(ord("V"), 0x11)
        press(0x0D)
        return
    if mode == "undo-redo":
        history = wait_for_gui_log(process, log, rb"^RNP_GUI_HISTORY ((?:\d+ ){3}\d+)\r?$",
                                   "Undo and Redo coordinates")
        points = list(map(int, history[1].split()))
        document = log.parent / "document.txt"
        set_windows_clipboard(HISTORY_PASTE.decode())
        import base64

        encoded = base64.b64encode(HISTORY_PASTE).decode("ascii")
        subprocess.run(
            ["powershell", "-NoProfile", "-Command",
             "Set-Clipboard -Value ([Text.Encoding]::UTF8.GetString("
             f"[Convert]::FromBase64String('{encoded}')))"],
            check=True,
        )
        time.sleep(0.5)
        editor_point = locator(b"RNP_GUI_EDITOR")
        click(*editor_point)
        time.sleep(0.25)
        offset = log.stat().st_size
        # Software-rendered runners can deliver the click after the first
        # keyboard event; retry the complete focus/select/paste sequence.
        for _ in range(4):
            if log.stat().st_size != offset:
                break
            click(*locator(b"RNP_GUI_EDITOR"))
            time.sleep(0.4)
            press(ord("A"), 0x11)
            press(ord("V"), 0x11)
            if log.stat().st_size == offset:
                press(0x2D, 0x10)  # Shift+Insert is the Windows paste equivalent.
            if log.stat().st_size == offset:
                click(*editor_point)
                time.sleep(0.3)
                press(ord("A"), 0x11)
                type_unicode(HISTORY_PASTE.decode())
        if log.stat().st_size == offset:
            client_point = wintypes.POINT(*editor_point)
            user.ClientToScreen(window, ctypes.byref(client_point))
            editor_handle = user.WindowFromPoint(client_point)
            user.SendMessageW(editor_handle, 0x0302, 0, 0)  # WM_PASTE
            user.SendMessageW(window, 0x0302, 0, 0)  # Some egui backends expose only the top-level window.
        if log.stat().st_size == offset:
            subprocess.run([
                "powershell", "-NoProfile", "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^v')",
            ], check=True)
        expect_action(process, log, f"RNP_GUI_EDITED_BYTES {len(HISTORY_PASTE)}".encode(),
                      "editor input after native Unicode paste", offset=offset)
        previous = HISTORY_ORIGINAL
        for stage, target, expected in [("paste", None, HISTORY_PASTE),
                                        ("undo", points[:2], HISTORY_ORIGINAL),
                                        ("redo", points[2:], HISTORY_PASTE)]:
            if target is not None:
                click(*target)
            if document.read_bytes() != previous:
                raise AssertionError(f"Disk bytes changed before the {stage} Save click")
            offset = log.stat().st_size
            click(*save)
            expect_action(process, log, b"RNP_GUI_SAVED", f"successful Save after {stage}", offset=offset)
            actual = document.read_bytes()
            if actual != expected:
                raise AssertionError(f"After {stage} Save: expected {expected!r}, got {actual!r}")
            previous = expected
            print(f"win32 GUI (undo-redo): {stage} saved bytes match", flush=True)
        return

    if mode == "open-tabs":
        user.GetDlgItem.argtypes = [wintypes.HWND, ctypes.c_int]
        user.GetDlgItem.restype = wintypes.HWND
        user.IsWindowEnabled.argtypes = [wintypes.HWND]
        user.WindowFromPoint.argtypes = [wintypes.POINT]
        user.WindowFromPoint.restype = wintypes.HWND
        user.IsChild.argtypes = [wintypes.HWND, wintypes.HWND]
        user.GetParent.argtypes = [wintypes.HWND]
        user.GetParent.restype = wintypes.HWND
        user.GetDlgCtrlID.argtypes = [wintypes.HWND]
        user.IsWindowVisible.argtypes = [wintypes.HWND]
        callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
        user.EnumChildWindows.argtypes = [wintypes.HWND, callback_type, wintypes.LPARAM]
        user.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM,
                                            wintypes.LPARAM, wintypes.UINT, wintypes.UINT,
                                            ctypes.POINTER(wintypes.WPARAM)]
        user.SendMessageTimeoutW.restype = wintypes.LPARAM
        pointer_word = wintypes.WPARAM

        class KeyboardInput(ctypes.Structure):
            _fields_ = [("virtual_key", wintypes.WORD), ("scan", wintypes.WORD),
                        ("flags", wintypes.DWORD), ("time", wintypes.DWORD),
                        ("extra_info", pointer_word)]

        class MouseInput(ctypes.Structure):
            _fields_ = [("x", wintypes.LONG), ("y", wintypes.LONG),
                        ("data", wintypes.DWORD), ("flags", wintypes.DWORD),
                        ("time", wintypes.DWORD), ("extra_info", pointer_word)]

        class InputPayload(ctypes.Union):
            _fields_ = [("keyboard", KeyboardInput), ("mouse", MouseInput)]

        class Input(ctypes.Structure):
            _fields_ = [("kind", wintypes.DWORD), ("payload", InputPayload)]

        user.SendInput.argtypes = [wintypes.UINT, ctypes.POINTER(Input), ctypes.c_int]
        user.SendInput.restype = wintypes.UINT

        def type_path(path):
            encoded = str(path).encode("utf-16-le")
            events = (Input * len(encoded))()
            for i in range(0, len(encoded), 2):
                unit = int.from_bytes(encoded[i:i + 2], "little")
                events[i] = Input(1, InputPayload(keyboard=KeyboardInput(0, unit, 4, 0, 0)))
                events[i + 1] = Input(1, InputPayload(keyboard=KeyboardInput(0, unit, 6, 0, 0)))
            sent = user.SendInput(len(events), events, ctypes.sizeof(Input))
            if sent != len(events):
                raise RuntimeError(f"Injected {sent}/{len(events)} file path key events")

        def wait_foreground(predicate, description):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and process.poll() is None:
                foreground = user.GetForegroundWindow()
                if foreground and predicate(foreground):
                    return foreground
                time.sleep(0.1)
            raise RuntimeError(f"Did not observe foreground {description}; got {describe_foreground()}")

        def describe_foreground():
            foreground = user.GetForegroundWindow()
            caption = ctypes.create_unicode_buffer(256)
            user.GetWindowTextW(foreground, caption, len(caption))
            labels = []

            @callback_type
            def read_label(child, _):
                kind = ctypes.create_unicode_buffer(64)
                user.GetClassNameW(child, kind, len(kind))
                if kind.value == "Static" and user.IsWindowVisible(child):
                    text = ctypes.create_unicode_buffer(1024)
                    size = wintypes.WPARAM()
                    if user.SendMessageTimeoutW(child, 0x000D, len(text), ctypes.addressof(text),
                                                2, 200, ctypes.byref(size)) and text.value:  # WM_GETTEXT
                        labels.append(text.value)
                return len(labels) < 8

            if foreground:
                user.EnumChildWindows(foreground, read_label, 0)
            return f"{foreground}: {caption.value!r}; labels={labels!r}"

        def is_file_dialog(foreground):
            dialog_pid = wintypes.DWORD()
            user.GetWindowThreadProcessId(foreground, ctypes.byref(dialog_pid))
            name = ctypes.create_unicode_buffer(64)
            user.GetClassNameW(foreground, name, len(name))
            title = ctypes.create_unicode_buffer(128)
            user.GetWindowTextW(foreground, title, len(title))
            return (foreground != window and dialog_pid.value == process.pid
                    and name.value == "#32770" and title.value == "Open document")

        def click_chooser_control(control, description):
            bounds = wintypes.RECT()
            if not control or not user.IsWindowEnabled(control) or not user.GetWindowRect(control, ctypes.byref(bounds)):
                raise RuntimeError(f"Native chooser has no enabled {description}")
            point = wintypes.POINT((bounds.left + bounds.right) // 2, (bounds.top + bounds.bottom) // 2)
            # Shell autocomplete can own foreground focus after typing. The
            # actual screen hit still has to be the chooser's Open button.
            hit = user.WindowFromPoint(point)
            if hit != control and not user.IsChild(control, hit):
                raise RuntimeError(f"Native {description} failed hit testing at {point.x},{point.y}: "
                                   f"expected {control}, got {hit}; foreground={describe_foreground()}")
            if not user.SetCursorPos(point.x, point.y):
                raise ctypes.WinError(ctypes.get_last_error())
            user.mouse_event(2, 0, 0, 0, 0)
            time.sleep(0.05)
            user.mouse_event(4, 0, 0, 0, 0)

        def filename_field(dialog):
            candidates = []
            controls = []

            @callback_type
            def inspect(child, _):
                kind = ctypes.create_unicode_buffer(64)
                user.GetClassNameW(child, kind, len(kind))
                if kind.value == "Edit" and user.IsWindowVisible(child):
                    node = child
                    ids = []
                    while node and node != dialog:
                        ids.append(user.GetDlgCtrlID(node))
                        node = user.GetParent(node)
                    controls.append(ids)
                    if 1148 in ids or 1152 in ids:  # cmb13 and edt1 in dlgs.h.
                        candidates.append(child)
                return True

            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                if user.GetForegroundWindow() != dialog:
                    raise RuntimeError(f"Native chooser lost focus before File name was ready: {describe_foreground()}")
                candidates.clear()
                controls.clear()
                user.EnumChildWindows(dialog, inspect, 0)
                if len(candidates) == 1:
                    return candidates[0]
                time.sleep(0.1)
            raise RuntimeError(f"Expected one native File name edit; visible edit control IDs: {controls!r}")

        files = {"first.txt": "First α\n".encode(), "second.txt": "Second β\r\n".encode()}
        edited = {"first.txt": b"firstedit", "second.txt": b"secondedit"}
        for name, original in files.items():
            (log.parent / name).write_bytes(original)
        for name in files:
            wait_foreground(lambda foreground: foreground == window, f"editor before opening {name}")
            offset = log.stat().st_size
            click(*locator(b"RNP_GUI_OPEN"))
            dialog = wait_foreground(is_file_dialog, f"native file chooser for {name}")
            print(f"win32 GUI (open-tabs): native chooser {dialog} for {name}", flush=True)
            click_chooser_control(filename_field(dialog), f"File name field for {name}")
            press(ord("A"), 0x11)
            if user.GetForegroundWindow() != dialog:
                raise RuntimeError(f"Native file chooser lost focus before typing {name}")
            type_path(name)
            time.sleep(0.2)
            click_chooser_control(user.GetDlgItem(dialog, 1), f"Open button for {name}")
            wait_foreground(lambda foreground: foreground == window, f"editor after opening {name}")
            expect_action(process, log, f"RNP_GUI_ACTIVE {name}".encode(), f"opened {name}", offset=offset)
        if os.environ.get("RNP_NOTEPADPP_NOTIFY_DLL") and os.environ.get("RNP_NOTIFICATION_TRACE"):
            for name, next_name in [("first.txt", "second.txt"), ("second.txt", "Untitled")]:
                offset = log.stat().st_size
                click(*locator(f"RNP_GUI_TAB {name}".encode()))
                expect_action(process, log, f"RNP_GUI_ACTIVE {name}".encode(), f"activated {name}", offset=offset)
                offset = log.stat().st_size
                click(*locator(b"RNP_GUI_CLOSE_TAB"))
                expect_action(process, log, f"RNP_GUI_ACTIVE {next_name}".encode(), f"closed {name}", offset=offset)
            press(0x73, 0x12)  # Alt+F4: normal shutdown, not process termination.
            if process.wait(timeout=10) != 0:
                raise RuntimeError(f"GUI notification probe exited with {process.returncode}")
            return
        expected_disk = files.copy()
        for name, expected in edited.items():
            offset = log.stat().st_size
            click(*locator(f"RNP_GUI_TAB {name}".encode()))
            expect_action(process, log, f"RNP_GUI_ACTIVE {name}".encode(), f"activated {name}", offset=offset)
            click(*locator(b"RNP_GUI_EDITOR"))
            offset = log.stat().st_size
            press(ord("A"), 0x11)
            type_letters(expected.decode())
            expect_action(process, log, f"RNP_GUI_EDITED_BYTES {len(expected)}".encode(), f"input in {name}", offset=offset)
            for peer, content in expected_disk.items():
                if (log.parent / peer).read_bytes() != content:
                    raise AssertionError(f"{peer} changed before clicking Save for {name}")
            offset = log.stat().st_size
            click(*save)
            expect_action(process, log, b"RNP_GUI_SAVED", f"successful Save of {name}", offset=offset)
            expected_disk[name] = expected
            for peer, content in expected_disk.items():
                actual = (log.parent / peer).read_bytes()
                if actual != content:
                    raise AssertionError(f"After saving {name}: {peer} expected {content!r}, got {actual!r}")
                result = "target matches" if peer == name else "other file unchanged"
                print(f"win32 GUI (open-tabs): Save {name}: {peer} {result}; bytes={actual.hex()}", flush=True)
            print(f"win32 GUI (open-tabs): {name} active, saved bytes match, other file unchanged")
        return
    if mode == "split-view":
        click(*locator(b"RNP_GUI_SPLIT"))
        click(*locator(b"RNP_GUI_SPLIT_MOVE"))
        wait_for_gui_log(process, log, rb"^RNP_GUI_SECONDARY_TAB document\.txt \d+ \d+\r?$",
                         "document tab in secondary view")
        offset = log.stat().st_size
        click(*locator(b"RNP_GUI_SECONDARY_EDITOR"))
        press(ord("A"), 0x11)
        type_letters("editedview")
        wait_for_gui_log(process, log,
                         rb"^RNP_GUI_SECONDARY_VIEW 1 document\.txt 10\r?$",
                         "secondary view edit", offset=offset)
        offset = log.stat().st_size
        click(*locator(b"RNP_GUI_SECONDARY_SAVE"))
        expect_action(process, log, b"RNP_GUI_SECONDARY_SAVED",
                      "secondary view Save", offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        if actual != b"editedview":
            raise AssertionError(f"Split view Save mismatch: expected b'editedview', got {actual!r}")
        offset = log.stat().st_size
        click(*locator(b"RNP_GUI_SPLIT_MOVE"))
        wait_for_gui_log(process, log, rb"^RNP_GUI_STATUS Moved document to other view\r?$",
                         "document moved back to primary view", offset=offset)
        wait_for_gui_log(process, log, rb"^RNP_GUI_VIEW 1 document\.txt 10\r?$",
                         "document active in primary view", offset=offset)
        offset = log.stat().st_size
        click(*locator(b"RNP_GUI_EDITOR"))
        press(ord("A"), 0x11)
        type_letters("primaryedit")
        wait_for_gui_log(process, log, rb"^RNP_GUI_EDITED_BYTES 11\r?$",
                         "primary view edit after move", offset=offset)
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "primary view Save after move", offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        if actual != b"primaryedit":
            raise AssertionError(f"Primary Save mismatch: expected b'primaryedit', got {actual!r}")
        print("win32 GUI (split-view): secondary and primary views edited and saved independently", flush=True)
        return
    if mode == "native-plugin":
        # Install the CI-built fixture into the temporary HOME plugin directory.
        plugins_dir = log.parent / ".rnotepad-plus-plus" / "plugins"
        plugins_dir.mkdir(parents=True, exist_ok=True)
        dll = plugins_dir / "ParityAppend.dll"
        source = os.environ.get("RNP_NATIVE_PLUGIN_DLL")
        if not source or not Path(source).is_file():
            raise RuntimeError(f"Native plugin source DLL missing: {source}")
        shutil.copyfile(source, dll)
        click(*locator(b"RNP_GUI_PLUGINS"))
        click(*locator(b"RNP_GUI_SCAN_NATIVE"))
        expect_action(process, log, b"RNP_GUI_STATUS 1 native plugin(s), 1 command(s)", "native plugin scan")
        click(*locator(b"RNP_GUI_NATIVE_CMD 0"))
        expect_action(process, log, b"RNP_GUI_STATUS Ran native plugin command Append parity marker", "native plugin command run")
        wait_for_gui_log(process, log, rb"^RNP_GUI_VIEW \d+ document\.txt 30\r?$", "native plugin append length")
        print("win32 GUI: observed native plugin append length 30")
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "successful Save after native plugin append", offset=offset)
        expected = b"Original text\n [native plugin]"
        actual = (log.parent / "document.txt").read_bytes()
        if actual != expected:
            raise AssertionError(f"Native plugin Save mismatch: expected {expected!r}, got {actual!r}")
        print("win32 GUI (native-plugin): scanned DLL command and saved appended bytes", flush=True)
        return
    if mode == "edit-keys":
        editor = locator(b"RNP_GUI_EDITOR")
        click(*editor)
        time.sleep(0.3)
        offset = log.stat().st_size
        press(ord("A"), 0x11)
        for key in "alpha beta":
            vk = 0x20 if key == " " else ord(key.upper())
            user.keybd_event(vk, 0, 0, 0)
            time.sleep(0.02)
            user.keybd_event(vk, 0, 2, 0)
            time.sleep(0.02)
        time.sleep(0.2)
        expect_action(process, log, b"RNP_GUI_EDITED_BYTES 10",
                      "typed editor input", offset=offset)
        offset = log.stat().st_size
        press(ord("A"), 0x11)
        press(ord("L"), 0x11, shift=True)
        expect_action(process, log, b"RNP_GUI_STATUS Lowercased 1 selection(s)",
                      "lowercase selection chord", offset=offset)
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after keyboard edits",
                      offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        if actual != b"alpha beta":
            raise AssertionError(
                f"Keyboard edit Save mismatch: expected b'alpha beta', got {actual!r}")
        print("win32 GUI (edit-keys): native typing and lowercase chord saved alpha beta",
              flush=True)
        return
    if mode == "gutter-fold":
        # Gutter fold marker for line 5 (the brace block header), fold then unfold.
        click(*locator(b"RNP_GUI_FOLD_MARKER 5"))
        expect_action(process, log, b"RNP_GUI_STATUS Folded line 5",
                      "gutter fold on line 5")
        offset = log.stat().st_size
        click(*locator(b"RNP_GUI_FOLD_MARKER 5"))
        expect_action(process, log, b"RNP_GUI_STATUS Unfolded line 5",
                      "gutter unfold on line 5", offset=offset)
        # Drag selection from the start of line 1 to the start of line 4,
        # then uppercase the selection and save.
        x1, y1 = locator(b"RNP_GUI_EDITOR_LINE 1")
        x2, y2 = locator(b"RNP_GUI_EDITOR_LINE 4")
        screen1 = wintypes.POINT(x1, y1)
        screen2 = wintypes.POINT(x2, y2)
        user.ClientToScreen(window, ctypes.byref(screen1))
        user.ClientToScreen(window, ctypes.byref(screen2))
        ensure_foreground()
        user.SetCursorPos(screen1.x, screen1.y)
        time.sleep(0.1)
        user.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.1)
        for step in range(1, 6):
            user.SetCursorPos(
                screen1.x + (screen2.x - screen1.x) * step // 5,
                screen1.y + (screen2.y - screen1.y) * step // 5,
            )
            time.sleep(0.05)
        user.mouse_event(4, 0, 0, 0, 0)
        time.sleep(0.3)
        offset = log.stat().st_size
        press(ord("L"), 0x11, shift=True)
        expect_action(process, log, b"RNP_GUI_STATUS Lowercased 1 selection(s)",
                      "lowercase drag selection", offset=offset)
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after drag selection",
                      offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        expected = b"alpha\nbeta\ngamma\nlast\nif (x) {\n  y();\n}\n"
        if actual != expected:
            raise AssertionError(f"Drag selection bytes mismatch: expected {expected!r}, got {actual!r}")
        print("win32 GUI (gutter-fold): gutter folded/unfolded and drag selection saved exact bytes",
              flush=True)
        return
    if mode == "cursors-menu":
        # Cursors > Select All Occurrences via the rendered menu.
        click(*locator(b"RNP_GUI_EDITOR"))
        time.sleep(0.3)
        click(*locator(b"RNP_GUI_CURSORS_MENU"))
        time.sleep(0.2)
        click(*locator(b"RNP_GUI_CURSORS_ALL"))
        expect_action(process, log, b"RNP_GUI_STATUS Selected 3 occurrence(s)",
                      "Cursors Select All Occurrences")
        offset = log.stat().st_size
        press(ord("U"), 0x11, shift=True)
        expect_action(process, log, b"RNP_GUI_STATUS Uppercased 3 selection(s)",
                      "uppercase all three occurrences", offset=offset)
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after multi-cursor uppercase",
                      offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        expected = b"NEEDLE alpha\r\nNEEDLE beta NEEDLE\r\nkeep caf\xc3\xa9\r\n"
        if actual != expected:
            raise AssertionError(f"Multi-cursor bytes mismatch: expected {expected!r}, got {actual!r}")
        print("win32 GUI (cursors-menu): Cursors menu selected 3 occurrences and uppercased them",
              flush=True)
        return
    if mode == "find-keys":
        def click_editor():
            click(*locator(b"RNP_GUI_EDITOR"))
            time.sleep(0.3)
        # Find next through the Find field plus Enter.
        click(*find)
        press(ord("A"), 0x11)
        type_letters("needle")
        expect_action(process, log, b'RNP_GUI_FIND_INPUT "needle"', "Find input")
        offset = log.stat().st_size
        press(0x0D)
        expect_action(process, log, b"RNP_GUI_STATUS Match selected",
                      "Find next via Enter", offset=offset)
        # Replace next through the Replace field plus Enter.
        click(*replace)
        press(ord("A"), 0x11)
        type_letters("patch")
        expect_action(process, log, b'RNP_GUI_REPLACE_INPUT "patch"', "Replace input")
        offset = log.stat().st_size
        press(0x0D)
        expect_action(process, log, b"RNP_GUI_STATUS Replaced next match",
                      "Replace next via Enter", offset=offset)
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after keyboard find/replace",
                      offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        expected = b"alpha patch\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n"
        if actual != expected:
            raise AssertionError(f"Find/replace bytes mismatch: expected {expected!r}, got {actual!r}")
        print("win32 GUI (find-keys): Find/Replace fields with Enter saved exact bytes", flush=True)
        return
    if mode == "menu-edit":
        def open_edit_item(locator_name):
            click(*locator(b"RNP_GUI_EDIT_MENU"))
            time.sleep(0.2)
            click(*locator(locator_name))
        # Native Edit menu: Trim Trailing Space, save, then Trim Leading Space.
        open_edit_item(b"RNP_GUI_EDIT_TRIM")
        expect_action(process, log, b"RNP_GUI_STATUS Trimmed whitespace on 3 line(s)",
                      "Edit menu Trim Trailing Space")
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after trailing trim", offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        if actual != b" one\n two\n three\n":
            raise AssertionError(f"Trailing trim bytes mismatch: got {actual!r}")
        open_edit_item(b"RNP_GUI_EDIT_TRIM_LEADING")
        expect_action(process, log, b"RNP_GUI_STATUS Trimmed whitespace on 3 line(s)",
                      "Edit menu Trim Leading Space")
        offset = log.stat().st_size
        click(*save)
        expect_action(process, log, b"RNP_GUI_SAVED", "Save after leading trim", offset=offset)
        actual = (log.parent / "document.txt").read_bytes()
        expected = b"one\ntwo\nthree\n"
        if actual != expected:
            raise AssertionError(f"Leading trim bytes mismatch: expected {expected!r}, got {actual!r}")
        print("win32 GUI (menu-edit): Edit menu trailing and leading trim saved exact bytes",
              flush=True)
        return
    if mode != "save":
        click(*find, hover="find")
        type_letters("needle")
        expect_action(process, log, b'RNP_GUI_FIND_INPUT "needle"', "exact Find input")
        click(*replace, hover="replace")
        type_letters("patch")
        expect_action(process, log, b'RNP_GUI_REPLACE_INPUT "patch"', "exact Replace input")
        if mode == "miss-replace":
            click(*replace)
        else:
            click(*replace_all, hover="replace-all")
            expect_action(process, log, b"RNP_GUI_REPLACE_ALL_CLICKED", "Replace all click")
            expect_action(process, log, b"RNP_GUI_REPLACED 3", "three replacements before Save")
        click(*(find if mode == "miss-save" else save))
        if mode != "miss-save":
            expect_action(process, log, b"RNP_GUI_SAVED", "successful Save action")
        return

    editor = wait_for_gui_log(process, log, rb"^RNP_GUI_EDITOR (\d+) (\d+)\r?$", "editor coordinates")
    click(int(editor[1]), int(editor[2]))
    user.keybd_event(0x11, 0, 0, 0)  # Ctrl down
    user.keybd_event(0x41, 0, 0, 0)
    user.keybd_event(0x41, 0, 2, 0)
    user.keybd_event(0x11, 0, 2, 0)
    type_letters("abc")
    expect_action(process, log, b"RNP_GUI_EDITED_BYTES 3", "three-byte editor input before Save")
    click(*save)
    expect_action(process, log, b"RNP_GUI_SAVED", "successful Save action")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("mode", nargs="?", default="save",
                        choices=("save", "replace-save", "miss-replace", "miss-save", "open-tabs", "close-tab", "undo-redo", "print-pdf", "native-plugin", "split-view", "edit-keys", "menu-edit", "find-keys", "cursors-menu", "gutter-fold"))
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    mode = args.mode
    original, expected = b"Original text\n", b"abc"
    if mode == "undo-redo":
        original = HISTORY_ORIGINAL
    elif mode == "print-pdf":
        original = b"RNP native print first line\nRNP native print second line\n"
    elif mode in ("replace-save", "miss-replace", "miss-save"):
        original = "alpha needle\r\nneedle beta needle\r\nkeep café\r\n".encode()
        expected = "alpha patch\r\npatch beta patch\r\nkeep café\r\n".encode()
    if mode == "gutter-fold":
        original = b"ALPHA\nBETA\nGAMMA\nlast\nif (x) {\n  y();\n}\n"
        expected = b"alpha\nbeta\ngamma\nlast\nif (x) {\n  y();\n}\n"
    elif mode == "cursors-menu":
        original = b"needle alpha\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n"
        expected = b"NEEDLE alpha\r\nNEEDLE beta NEEDLE\r\nkeep caf\xc3\xa9\r\n"
    elif mode == "find-keys":
        original = b"alpha needle\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n"
        expected = b"alpha patch\r\nneedle beta needle\r\nkeep caf\xc3\xa9\r\n"
    elif mode == "edit-keys":
        original, expected = b"seed text\n", b"alpha beta"
    elif mode == "menu-edit":
        original = b" one \n two \n three \n"
        expected = b"one\ntwo\nthree\n"
    with tempfile.TemporaryDirectory(prefix="rnp-gui-", ignore_cleanup_errors=True) as directory:
        root = Path(directory).resolve(strict=True)
        document = root / "document.txt"
        document.write_bytes(original)
        log = root / "gui.log"
        # The application checks HOME first; leave USERPROFILE intact so the
        # Windows shell can resolve its real Desktop and other known folders.
        env = {**os.environ, "HOME": str(root),
               "RNP_GUI_TEST_LOCATORS": "1"}
        if mode == "print-pdf":
            env["RNP_PRINT_TARGET"] = str(root / "printed.pdf")
            env["RNP_PRINT_LOG"] = str(root / "print-script.log")
            os.environ["RNP_PRINT_TARGET_TEST_SKIP_SAVE"] = "1"
        launch = [str(binary), "--gui"]
        if mode not in ("open-tabs", "close-tab"):
            launch.append(str(document))
        with log.open("wb") as output, subprocess.Popen(
            launch, stdout=output, stderr=output,
            env=env, cwd=root if sys.platform == "win32" and mode == "open-tabs" else None,
        ) as process:
            try:
                if sys.platform == "win32":
                    windows_input(process, log, mode)
                    if mode in ("open-tabs", "undo-redo", "native-plugin", "split-view", "edit-keys", "menu-edit", "find-keys", "cursors-menu", "gutter-fold"):
                        return 0
                    if mode == "print-pdf" and os.environ.get("RNP_PRINT_TARGET_TEST_SKIP_SAVE"):
                        deadline = time.monotonic() + 10
                        while time.monotonic() < deadline:
                            if (root / "printed.pdf").is_file() and (root / "printed.pdf").stat().st_size > 0:
                                break
                            time.sleep(0.2)
                        verify_print_pdf(root / "printed.pdf")
                        return 0
                elif sys.platform == "darwin":
                    coordinates = control_coordinates(process, log)
                    if mode == "save":
                        editor = wait_for_gui_log(process, log, rb"^RNP_GUI_EDITOR (\d+) (\d+)\r?$", "editor coordinates")
                        coordinates = [int(editor[1]), int(editor[2]), *coordinates[-2:]]
                    elif mode == "edit-keys":
                        coordinates = [*coordinates[:6], *coordinates[-2:]]
                    elif mode == "menu-edit":
                        coordinates = [*coordinates[:6], *coordinates[-2:]]
                    elif mode == "find-keys":
                        coordinates = [*coordinates[:6], *coordinates[-2:]]
                    elif mode == "cursors-menu":
                        coordinates = [*coordinates[:6], *coordinates[-2:]]
                    elif mode == "gutter-fold":
                        coordinates = [*coordinates[:6], *coordinates[-2:]]
                    subprocess.run(["swift", str(Path(__file__).with_name("macos-gui-save.swift")),
                                    str(process.pid), mode, str(log), *map(str, coordinates)], check=True, timeout=150)
                    if mode in ("open-tabs", "undo-redo", "close-tab", "edit-keys", "menu-edit", "find-keys", "cursors-menu", "gutter-fold"):
                        return 0
                    if mode == "save":
                        expect_action(process, log, b"RNP_GUI_SAVED", "successful Save action")
                else:
                    raise RuntimeError(f"Unsupported desktop: {sys.platform}")
                if mode == "print-pdf":
                    if sys.platform == "win32":
                        verify_print_pdf(root / "printed.pdf")
                    else:
                        deadline = time.monotonic() + 20
                        while time.monotonic() < deadline:
                            if (root / "printed.pdf").is_file() and (root / "printed.pdf").stat().st_size > 0:
                                break
                            time.sleep(0.2)
                        verify_print_pdf(root / "printed.pdf")
                    return 0
                actual = document.read_bytes()
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline:
                    if process.poll() is not None:
                        raise RuntimeError(f"Editor exited with status {process.returncode}")
                    actual = document.read_bytes()
                    if actual == expected:
                        print(f"{sys.platform} GUI ({mode}): mouse-click Save produced the expected bytes")
                        return 0
                    time.sleep(0.1)
                if mode.startswith("miss-") and actual == original:
                    if sys.platform == "win32":
                        unexpected = b"RNP_GUI_REPLACE_ALL_CLICKED" if mode == "miss-replace" else b"RNP_GUI_SAVED"
                        if any(line.startswith(unexpected) for line in log.read_bytes().splitlines()):
                            raise AssertionError(f"Unexpected action logged in {mode}: {unexpected!r}")
                    print(f"{sys.platform} GUI ({mode}): byte assertion failed (exit 42); original bytes unchanged")
                    return 42
                raise AssertionError(f"Expected {expected!r} on disk in {mode}; got {actual!r}")
            except Exception:
                print(log.read_text(errors="replace"), file=sys.stderr)
                raise
            finally:
                if process.poll() is None and sys.platform == "win32":
                    subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                    # Give Windows time to close the child's inherited log handle before
                    # TemporaryDirectory cleanup removes gui.log.
                    try:
                        process.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        pass
                if process.poll() is None:
                    process.kill()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
                artifact_dir = os.environ.get("RNP_GUI_ARTIFACT_DIR")
                if artifact_dir:
                    os.makedirs(artifact_dir, exist_ok=True)
                    shutil.copy2(log, os.path.join(artifact_dir, "gui.log"))


if __name__ == "__main__":
    sys.exit(main())
