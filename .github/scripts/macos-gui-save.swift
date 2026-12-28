import AppKit
import ApplicationServices

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

guard CommandLine.arguments.count >= 4, let pid = pid_t(CommandLine.arguments[1]) else {
    fail("Expected editor PID, test mode and log path")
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
    guard bounds.contains(point) else {
        fail("Click \(point) falls outside the editor window \(bounds)")
    }
    for type in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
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
let log = URL(fileURLWithPath: CommandLine.arguments[3])
let points = CommandLine.arguments.dropFirst(4).compactMap(Int.init)
func clickControl(_ index: Int) {
    click(CGFloat(points[index]), CGFloat(points[index + 1]))
}

if mode == "save" {
    guard points.count == 4 else {
        fail("Expected window-relative editor and Save coordinates")
    }
    clickControl(0)
    key(0, flags: .maskCommand)  // Cmd+A
    key(0)  // a
    key(11) // b
    key(8)  // c
    var observedInput = false
    for _ in 0..<50 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_EDITED_BYTES 3") {
            observedInput = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard observedInput else { fail("Editor did not report three-byte input before Save") }
    print("darwin GUI: observed three-byte editor input before Save")
    clickControl(2)
} else {
    guard points.count == 8, ["replace-save", "miss-replace", "miss-save"].contains(mode) else {
        fail("Expected a replace mode and four window-relative control coordinates")
    }
    clickControl(0) // Find
    for code: CGKeyCode in [45, 14, 14, 2, 37, 14] { key(code) } // needle
    clickControl(2) // Replace
    for code: CGKeyCode in [35, 0, 17, 8, 4] { key(code) } // patch
    clickControl(mode == "miss-replace" ? 2 : 4)
    clickControl(mode == "miss-save" ? 0 : 6)
}
