import argparse
import ctypes
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time


def control_coordinates(process, log):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Editor exited before reporting controls: {process.returncode}")
        locators = re.findall(rb"^RNP_GUI_LOCATORS ((?:\d+ ){7}\d+)\r?$", log.read_bytes(), re.M)
        if locators:
            return list(map(int, locators[-1].split()))
        time.sleep(0.1)
    raise RuntimeError("Editor did not report Find, Replace, Replace all and Save coordinates")


def windows_input(process, log, mode):
    from ctypes import wintypes

    user = ctypes.WinDLL("user32", use_last_error=True)
    user.GetForegroundWindow.restype = wintypes.HWND
    user.GetWindowDpiAwarenessContext.argtypes = [wintypes.HWND]
    user.GetWindowDpiAwarenessContext.restype = wintypes.HANDLE
    user.SetThreadDpiAwarenessContext.argtypes = [wintypes.HANDLE]
    user.SetThreadDpiAwarenessContext.restype = wintypes.HANDLE
    user.GetDpiForWindow.argtypes = [wintypes.HWND]
    user.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]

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
    if not user.SetThreadDpiAwarenessContext(user.GetWindowDpiAwarenessContext(window)):
        raise ctypes.WinError(ctypes.get_last_error())
    scale = user.GetDpiForWindow(window) / 96

    def click(x, y, *, pixels=False):
        if user.GetForegroundWindow() != window:
            raise RuntimeError("Editor lost foreground focus")
        point = wintypes.POINT(x, y) if pixels else wintypes.POINT(round(x * scale), round(y * scale))
        if not user.ClientToScreen(window, ctypes.byref(point)) or not user.SetCursorPos(point.x, point.y):
            raise ctypes.WinError(ctypes.get_last_error())
        user.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.05)
        user.mouse_event(4, 0, 0, 0, 0)
        time.sleep(0.2)

    def type_letters(keys):
        for key in keys.upper():
            user.keybd_event(ord(key), 0, 0, 0)
            user.keybd_event(ord(key), 0, 2, 0)
        time.sleep(0.2)

    if mode != "save":
        coordinates = control_coordinates(process, log)
        find, replace, replace_all, save = (coordinates[i:i + 2] for i in range(0, 8, 2))
        click(*find, pixels=True)
        type_letters("needle")
        click(*replace, pixels=True)
        type_letters("patch")
        click(*(replace if mode == "miss-replace" else replace_all), pixels=True)
        click(*(find if mode == "miss-save" else save), pixels=True)
        return

    click(180, 140)
    user.keybd_event(0x11, 0, 0, 0)  # Ctrl down
    user.keybd_event(0x41, 0, 0, 0)
    user.keybd_event(0x41, 0, 2, 0)
    user.keybd_event(0x11, 0, 2, 0)
    type_letters("abc")
    click(99, 12)  # Save in the top panel


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("mode", nargs="?", default="save",
                        choices=("save", "replace-save", "miss-replace", "miss-save"))
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    mode = args.mode
    original, expected = b"Original text\n", b"abc"
    if mode != "save":
        original = "alpha needle\r\nneedle beta needle\r\nkeep café\r\n".encode()
        expected = "alpha patch\r\npatch beta patch\r\nkeep café\r\n".encode()
    with tempfile.TemporaryDirectory(prefix="rnp-gui-") as directory:
        root = Path(directory)
        document = root / "document.txt"
        document.write_bytes(original)
        log = root / "gui.log"
        env = {**os.environ, "HOME": directory, "USERPROFILE": directory}
        if mode != "save":
            env["RNP_GUI_TEST_LOCATORS"] = "1"
        with log.open("wb") as output, subprocess.Popen(
            [str(binary), "--gui", str(document)], stdout=output, stderr=output,
            env=env,
        ) as process:
            try:
                if sys.platform == "win32":
                    windows_input(process, log, mode)
                elif sys.platform == "darwin":
                    coordinates = control_coordinates(process, log) if mode != "save" else []
                    subprocess.run(["swift", str(Path(__file__).with_name("macos-gui-save.swift")),
                                    str(process.pid), mode, *map(str, coordinates)], check=True, timeout=90)
                else:
                    raise RuntimeError(f"Unsupported desktop: {sys.platform}")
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
                    print(f"{sys.platform} GUI ({mode}): byte assertion failed; original bytes unchanged")
                    return 42
                raise AssertionError(f"Expected {expected!r} on disk in {mode}; got {actual!r}")
            except Exception:
                print(log.read_text(errors="replace"), file=sys.stderr)
                raise
            finally:
                if process.poll() is None:
                    process.kill()


if __name__ == "__main__":
    sys.exit(main())
