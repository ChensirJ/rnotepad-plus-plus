import AppKit
import ApplicationServices

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

guard CommandLine.arguments.count >= 3, let pid = pid_t(CommandLine.arguments[1]) else {
    fail("Expected editor PID and test mode")
}
guard CGPreflightPostEventAccess() else {
    fail("macOS GUI input requires permission to post Quartz events")
}

var bounds: CGRect?
for _ in 0..<50 {
    let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]]
    if let window = windows?.first(where: {
        $0[kCGWindowOwnerPID as String] as? Int == Int(pid)
            && $0[kCGWindowLayer as String] as? Int == 0
    }), let rectangle = window[kCGWindowBounds as String] as? NSDictionary {
        bounds = CGRect(dictionaryRepresentation: rectangle as CFDictionary)
        break
    }
    Thread.sleep(forTimeInterval: 0.2)
}
guard let bounds, let app = NSRunningApplication(processIdentifier: pid) else {
    fail("Editor window did not appear")
}
app.activate(options: [])
for _ in 0..<20 {
    if NSWorkspace.shared.frontmostApplication?.processIdentifier == pid { break }
    Thread.sleep(forTimeInterval: 0.1)
}

func click(_ x: CGFloat, _ y: CGFloat) {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        fail("Editor is not the foreground application")
    }
    let point = CGPoint(x: bounds.minX + x, y: bounds.minY + y)
    for type in [CGEventType.leftMouseDown, .leftMouseUp] {
        guard let event = CGEvent(mouseEventSource: nil, mouseType: type,
                                  mouseCursorPosition: point, mouseButton: .left) else {
            fail("Could not create mouse event")
        }
        event.post(tap: .cghidEventTap)
        Thread.sleep(forTimeInterval: 0.05)
    }
    Thread.sleep(forTimeInterval: 0.15)
}

func key(_ code: CGKeyCode, flags: CGEventFlags = []) {
    for down in [true, false] {
        guard let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down) else {
            fail("Could not create keyboard event")
        }
        event.flags = flags
        event.post(tap: .cghidEventTap)
        Thread.sleep(forTimeInterval: 0.03)
    }
}

let mode = CommandLine.arguments[2]
if mode == "save" {
    click(180, 160)
    key(0, flags: .maskCommand)  // Cmd+A
    key(0)  // a
    key(11) // b
    key(8)  // c
    click(99, 40) // Save, below the native title bar
} else {
    let points = CommandLine.arguments.dropFirst(3).compactMap(Int.init)
    guard points.count == 8, ["replace-save", "miss-replace", "miss-save"].contains(mode) else {
        fail("Expected a replace mode and four window-relative control coordinates")
    }
    func clickControl(_ index: Int) {
        click(CGFloat(points[index]), CGFloat(points[index + 1]))
    }
    clickControl(0) // Find
    for code: CGKeyCode in [45, 14, 14, 2, 37, 14] { key(code) } // needle
    clickControl(2) // Replace
    for code: CGKeyCode in [35, 0, 17, 8, 4] { key(code) } // patch
    clickControl(mode == "miss-replace" ? 2 : 4)
    clickControl(mode == "miss-save" ? 0 : 6)
}
