"""Capture Notepad++ editor bytes without saving (which could normalize EOLs)."""
import ctypes as c
from ctypes import wintypes as w
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import time
import zipfile


def main():
    user = c.WinDLL("user32", use_last_error=True)
    pointer = c.c_size_t
    callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    user.EnumWindows.argtypes = [callback, w.LPARAM]
    user.EnumChildWindows.argtypes = [w.HWND, callback, w.LPARAM]
    user.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
    user.GetClassNameW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
    user.SendMessageTimeoutW.argtypes = [w.HWND, w.UINT, pointer, w.LPARAM,
                                         w.UINT, w.UINT, c.POINTER(pointer)]
    user.SendMessageTimeoutW.restype = w.LPARAM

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

    with tempfile.TemporaryDirectory(prefix="rnp-npp-8.8.8-") as directory:
        root = Path(directory)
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
        document = root / "mixed-eol.txt"
        document.write_bytes(fixture)
        executable = next(root.rglob("notepad++.exe"))
        with subprocess.Popen([str(executable), "-multiInst", "-nosession", "-noPlugin",
                               str(document)]) as process:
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
                trim_selection = (fixture.index(b"eta"), fixture.index(b"lpha"))
                empty_selection = (fixture.index(b"\tlast"), fixture.index(b"eta"))
                for command, name, (anchor, caret) in [
                    (42042, "leading", trim_selection),
                    (42043, "both", trim_selection),
                    (42055, "empty", (0, 0)),
                    (42055, "empty-selection", empty_selection),
                    (42056, "blank", (0, 0)),
                ]:
                    send(view, 2160, anchor, caret)  # SCI_SETSEL
                    send(frame, 0x0111, command)  # WM_COMMAND
                    (root / f"{name}-edited.bin").write_bytes(contents())
                    send(view, 2176)  # SCI_UNDO, exactly once
                    undone = contents()
                    (root / f"{name}-undone.bin").write_bytes(undone)
                    if undone != fixture:
                        raise AssertionError(f"Notepad++ {name} single undo did not restore the fixture")
            finally:
                process.kill()

        subprocess.run([
            "cargo", "test", "--features", "gui", "--test", "e2e_workflow",
            "trim_leading_space_expands_cross_line_selection_and_undoes_in_one_step",
            "--", "--exact", "--nocapture",
        ], env={**os.environ, "RNP_NOTEPADPP_ORACLE": str(root)}, check=True)


if __name__ == "__main__":
    main()
