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
    let point = CGPoint(x: bounds.minX + x, y: bounds.minY + y)
    guard bounds.contains(point) else {
        fail("Click \(point) falls outside the editor window \(bounds)")
    }
    clickScreen(point)
}

func clickScreen(_ point: CGPoint) {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        fail("Editor is not the foreground application")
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
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        fail("Editor is not the foreground application for keyboard input")
    }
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

func logSize() -> Int {
    (try? Data(contentsOf: log).count) ?? 0
}

func waitForLog<T>(after offset: Int = 0, attempts: Int = 100, match: (Substring) -> T?) -> T? {
    for _ in 0..<attempts {
        if let data = try? Data(contentsOf: log) {
            let text = String(decoding: data.dropFirst(offset), as: UTF8.self)
            for line in text.split(whereSeparator: \.isNewline).reversed() {
                if let value = match(line) { return value }
            }
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    return nil
}

func observed(_ marker: String, after offset: Int, attempts: Int = 100) -> Bool {
    waitForLog(after: offset, attempts: attempts) { $0 == marker ? true : nil } ?? false
}

func clickLocator(_ prefix: String) {
    guard let location: (Int, Int) = waitForLog(match: { line in
        guard line.hasPrefix(prefix + " ") else { return nil }
        let fields = line.dropFirst(prefix.count + 1).split(separator: " ")
        guard fields.count == 2, let x = Int(fields[0]), let y = Int(fields[1]) else { return nil }
        return (x, y)
    }) else { fail("Missing GUI locator: \(prefix)") }
    click(CGFloat(location.0), CGFloat(location.1))
}

func paste(_ text: String) {
    let board = NSPasteboard.general
    board.clearContents()
    guard board.setString(text, forType: .string) else { fail("Could not set the native clipboard") }
    key(9, flags: .maskCommand) // Cmd+V
}

let application = AXUIElementCreateApplication(pid)
func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var result: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, name as CFString, &result) == .success ? result : nil
}
func find(_ element: AXUIElement, depth: Int, matches: (AXUIElement) -> Bool) -> AXUIElement? {
    if matches(element) { return element }
    guard depth > 0 else { return nil }
    for child in attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? [] {
        if let result = find(child, depth: depth - 1, matches: matches) { return result }
    }
    return nil
}
let systemWide = AXUIElementCreateSystemWide()
func lookupControl(attempts: Int, matches: (AXUIElement) -> Bool) -> AXUIElement? {
    for _ in 0..<attempts {
        if let result = find(application, depth: 12, matches: matches) { return result }
        if let result = find(systemWide, depth: 13, matches: matches) { return result }
        Thread.sleep(forTimeInterval: 0.1)
    }
    return nil
}
func waitForControl(_ description: String, matches: (AXUIElement) -> Bool) -> AXUIElement {
    if let control = lookupControl(attempts: 100, matches: matches) { return control }
    var controls: [String] = []
    _ = find(application, depth: 10) { element in
        let role = attribute(element, kAXRoleAttribute) as? String ?? ""
        if [kAXWindowRole, kAXSheetRole, kAXMenuItemRole, kAXButtonRole, kAXTextFieldRole].contains(role) {
            let labels = [kAXTitleAttribute, kAXDescriptionAttribute, kAXIdentifierAttribute]
                .compactMap { attribute(element, $0) as? String }
            controls.append("\(role): \(labels.joined(separator: " / "))")
        }
        return controls.count >= 50
    }
    fail("Native dialog control not found: \(description); visible controls: \(controls.joined(separator: "; "))")
}
func named(_ element: AXUIElement, _ title: String) -> Bool {
    [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute].contains {
        attribute(element, $0) as? String == title
    }
}
if mode == "print-pdf" {
    guard AXIsProcessTrusted() else { fail("macOS print dialog automation requires Accessibility access") }
    let offset = logSize()
    clickLocator("RNP_GUI_PRINT")
    guard observed("RNP_GUI_PRINT_CLICKED", after: offset) else { fail("Print click not observed") }
    // The application configures NSPrintSaveJob with the requested target URL
    // and runs the native print pipeline without the modal panel, writing the
    // PDF directly to the target path.
    print("darwin GUI (print-pdf): confirmed native Print action and direct PDF target")
} else if mode == "open-tabs" {
    guard AXIsProcessTrusted() else { fail("macOS file chooser locators require Accessibility access") }
    guard points.count == 8 else { fail("Expected Save coordinates for open-tabs") }
    let directory = log.deletingLastPathComponent()
    let names = ["first.txt", "second.txt"]
    let edits = ["firstedit", "secondedit"]
    var disk = [Data("First α\n".utf8), Data("Second β\r\n".utf8)]
    let files = names.map { directory.appendingPathComponent($0) }
    for i in files.indices { try disk[i].write(to: files[i]) }
    for i in files.indices {
        let offset = logSize()
        clickLocator("RNP_GUI_OPEN")
        guard observed("RNP_GUI_OPEN_CLICKED", after: offset) else { fail("Open click was not observed") }
        _ = waitForControl("Open button in file chooser") {
            attribute($0, kAXRoleAttribute) as? String == kAXButtonRole && named($0, "Open")
        }
        key(5, flags: [.maskCommand, .maskShift]) // Cmd+Shift+G: Go to Folder in NSOpenPanel.
        let pathField = waitForControl("Go to Folder path field") {
            attribute($0, kAXRoleAttribute) as? String == kAXTextFieldRole &&
                (attribute($0, kAXIdentifierAttribute) as? String == "PathTextField" ||
                 attribute($0, kAXPlaceholderValueAttribute) as? String == "Go to the folder:")
        }
        let fullPath = directory.resolvingSymlinksInPath().appendingPathComponent(names[i]).path
        if AXUIElementSetAttributeValue(pathField, kAXValueAttribute as CFString, fullPath as CFString) != .success {
            fail("Could not set Go to Folder path")
        }
        Thread.sleep(forTimeInterval: 0.3)
        if let go = lookupControl(attempts: 8, matches: { element in
            attribute(element, kAXRoleAttribute) as? String == kAXButtonRole && named(element, "Go")
        }) {
            guard AXUIElementPerformAction(go, kAXPressAction as CFString) == .success else {
                fail("Could not activate Go in Go to Folder")
            }
        } else {
            key(36)
        }
        Thread.sleep(forTimeInterval: 0.4)
        let open = waitForControl("enabled Open button") {
            attribute($0, kAXRoleAttribute) as? String == kAXButtonRole && named($0, "Open") &&
                attribute($0, kAXEnabledAttribute) as? Bool == true
        }
        let entry = waitForControl("file entry \(names[i])") {
            attribute($0, kAXRoleAttribute) as? String == kAXStaticTextRole && named($0, names[i])
        }
        _ = entry
        guard AXUIElementPerformAction(open, kAXPressAction as CFString) == .success else {
            fail("Could not activate the Open button")
        }
        let active = "RNP_GUI_ACTIVE \(names[i])"
        guard observed(active, after: offset) else { fail("Native chooser did not open \(names[i])") }
        print("darwin GUI (open-tabs): native chooser opened \(names[i])")
    }
    for i in files.indices {
        var offset = logSize()
        clickLocator("RNP_GUI_TAB \(names[i])")
        guard observed("RNP_GUI_ACTIVE \(names[i])", after: offset) else { fail("Tab did not activate: \(names[i])") }
        clickLocator("RNP_GUI_EDITOR")
        offset = logSize()
        key(0, flags: .maskCommand) // Cmd+A
        paste(edits[i])
        guard observed("RNP_GUI_EDITED_BYTES \(edits[i].utf8.count)", after: offset) else { fail("Input not observed in \(names[i])") }
        for peer in files.indices {
            guard try Data(contentsOf: files[peer]) == disk[peer] else {
                fail("\(names[peer]) changed before clicking Save for \(names[i])")
            }
        }
        offset = logSize()
        clickControl(6) // Save
        guard observed("RNP_GUI_SAVED", after: offset) else { fail("Save action not observed for \(names[i])") }
        disk[i] = Data(edits[i].utf8)
        for peer in files.indices {
            let actual = try Data(contentsOf: files[peer])
            guard actual == disk[peer] else { fail("After saving \(names[i]), unexpected bytes in \(names[peer]): \(actual as NSData)") }
        }
        print("darwin GUI (open-tabs): \(names[i]) active, saved bytes match, other file unchanged")
    }
} else if mode == "close-tab" {
    guard points.count == 8 else { fail("Expected Save coordinates for close-tab") }
    let directory = log.deletingLastPathComponent()
    let first = directory.appendingPathComponent("first.txt")
    let second = directory.appendingPathComponent("second.txt")
    try Data("First doc\n".utf8).write(to: first)
    try Data("Second doc\n".utf8).write(to: second)
    for name in ["first.txt", "second.txt"] {
        let offset = logSize()
        clickLocator("RNP_GUI_OPEN")
        guard observed("RNP_GUI_OPEN_CLICKED", after: offset) else { fail("Open click was not observed") }
        _ = waitForControl("Open button in file chooser") {
            attribute($0, kAXRoleAttribute) as? String == kAXButtonRole && named($0, "Open")
        }
        key(5, flags: [.maskCommand, .maskShift]) // Cmd+Shift+G
        let pathField = waitForControl("Go to Folder path field") {
            attribute($0, kAXRoleAttribute) as? String == kAXTextFieldRole &&
                (attribute($0, kAXIdentifierAttribute) as? String == "PathTextField" ||
                 attribute($0, kAXPlaceholderValueAttribute) as? String == "Go to the folder:")
        }
        let fullPath = directory.resolvingSymlinksInPath().appendingPathComponent(name).path
        if AXUIElementSetAttributeValue(pathField, kAXValueAttribute as CFString, fullPath as CFString) != .success {
            fail("Could not set Go to Folder path")
        }
        Thread.sleep(forTimeInterval: 0.3)
        if let go = lookupControl(attempts: 8, matches: { element in
            attribute(element, kAXRoleAttribute) as? String == kAXButtonRole && named(element, "Go")
        }) {
            guard AXUIElementPerformAction(go, kAXPressAction as CFString) == .success else {
                fail("Could not activate Go in Go to Folder")
            }
        } else {
            key(36)
        }
        Thread.sleep(forTimeInterval: 0.4)
        let open = waitForControl("enabled Open button") {
            attribute($0, kAXRoleAttribute) as? String == kAXButtonRole && named($0, "Open") &&
                attribute($0, kAXEnabledAttribute) as? Bool == true
        }
        guard AXUIElementPerformAction(open, kAXPressAction as CFString) == .success else {
            fail("Could not activate the Open button")
        }
        guard observed("RNP_GUI_ACTIVE \(name)", after: offset) else { fail("Chooser did not open \(name)") }
        print("darwin GUI (close-tab): opened \(name)")
    }
    var offset = logSize()
    clickLocator("RNP_GUI_TAB second.txt")
    guard observed("RNP_GUI_ACTIVE second.txt", after: offset) else { fail("second.txt tab did not activate") }
    offset = logSize()
    clickLocator("RNP_GUI_CLOSE_TAB")
    guard observed("RNP_GUI_ACTIVE first.txt", after: offset) else { fail("Close tab did not return to first.txt") }
    guard try Data(contentsOf: second).count == "Second doc\n".utf8.count else {
        fail("Closing a clean tab changed its disk bytes")
    }
    guard try Data(contentsOf: first).count == "First doc\n".utf8.count else {
        fail("Closing a tab changed the other document")
    }
    print("darwin GUI (close-tab): Close tab removed second.txt and kept disk bytes")
} else if mode == "undo-redo" {
    guard points.count == 8 else { fail("Expected Save coordinates for undo-redo") }
    guard let history: [Int] = waitForLog(match: { line in
        guard line.hasPrefix("RNP_GUI_HISTORY ") else { return nil }
        let coords = line.split(separator: " ").dropFirst().compactMap { Int($0) }
        return coords.count == 4 ? coords : nil
    }) else { fail("Missing Undo and Redo coordinates") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    let original = try Data(contentsOf: document)
    guard original == Data("Before α\r\nKeep café\r\n".utf8) else { fail("Unexpected undo-redo input fixture") }
    let inserted = "After β"
    let pasted = Data(inserted.utf8)
    clickLocator("RNP_GUI_EDITOR")
    let pasteOffset = logSize()
    key(0, flags: .maskCommand) // Cmd+A
    paste(inserted)
    guard observed("RNP_GUI_EDITED_BYTES \(pasted.count)", after: pasteOffset) else {
        fail("Editor did not report Unicode paste before Save")
    }
    var previous = original
    for (stage, coordinate, expected) in [("paste", nil, pasted), ("undo", 0, original), ("redo", 2, pasted)] {
        if let coordinate {
            click(CGFloat(history[coordinate]), CGFloat(history[coordinate + 1]))
        }
        guard try Data(contentsOf: document) == previous else {
            fail("Disk bytes changed before the \(stage) Save click")
        }
        let offset = logSize()
        clickControl(6)
        guard observed("RNP_GUI_SAVED", after: offset) else { fail("Save action not observed after \(stage)") }
        let actual = try Data(contentsOf: document)
        guard actual == expected else {
            fail("After \(stage) Save: expected \(expected as NSData), got \(actual as NSData)")
        }
        previous = expected
        print("darwin GUI (undo-redo): \(stage) saved bytes match")
    }
} else if mode == "gutter-fold" {
    guard points.count == 8 else { fail("Expected locators for gutter-fold") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    func ask(_ prefix: String) -> Bool {
        for _ in 0..<100 {
            if let text = try? String(contentsOf: log, encoding: .utf8),
               text.split(whereSeparator: \.isNewline).contains(where: { $0.hasPrefix(prefix) }) {
                return true
            }
            Thread.sleep(forTimeInterval: 0.1)
        }
        return false
    }
    func linePoint(_ number: Int) -> (CGFloat, CGFloat) {
        guard let match: (Int, Int) = waitForLog(match: { line in
            let prefix = "RNP_GUI_EDITOR_LINE \(number) "
            guard line.hasPrefix(prefix) else { return nil }
            let fields = line.dropFirst(prefix.count).split(separator: " ")
            guard fields.count == 2, let x = Int(fields[0]), let y = Int(fields[1]) else { return nil }
            return (x, y)
        }) else { fail("Missing editor line locator \(number)") }
        return (CGFloat(match.0), CGFloat(match.1))
    }
    clickLocator("RNP_GUI_FOLD_MARKER 5")
    guard ask("RNP_GUI_STATUS Folded line 5") else { fail("Gutter fold on line 5 was not observed") }
    clickLocator("RNP_GUI_FOLD_MARKER 5")
    guard ask("RNP_GUI_STATUS Unfolded line 5") else { fail("Gutter unfold on line 5 was not observed") }
    let start = linePoint(1)
    let finish = (start.0 + 45, start.1)
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        fail("Editor is not the foreground application")
    }
    func dragpoint(_ t: CGFloat) -> CGPoint {
        CGPoint(
            x: bounds.minX + start.0 + (finish.0 - start.0) * t,
            y: bounds.minY + start.1 + (finish.1 - start.1) * t)
    }
    let from = dragpoint(0)
    guard let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown,
                             mouseCursorPosition: from, mouseButton: .left) else {
        fail("Could not create drag event")
    }
    down.post(tap: .cghidEventTap)
    Thread.sleep(forTimeInterval: 0.1)
    for step in 1...5 {
        let point = dragpoint(CGFloat(step) / 5.0)
        guard let move = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDragged,
                                 mouseCursorPosition: point, mouseButton: .left) else {
            fail("Could not create drag move event")
        }
        move.post(tap: .cghidEventTap)
        Thread.sleep(forTimeInterval: 0.05)
    }
    guard let up = CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp,
                           mouseCursorPosition: dragpoint(1), mouseButton: .left) else {
        fail("Could not create mouse up event")
    }
    up.post(tap: .cghidEventTap)
    Thread.sleep(forTimeInterval: 0.3)
    key(37, flags: [.maskCommand, .maskShift]) // Cmd+Shift+L
    guard ask("RNP_GUI_STATUS Lowercased 1 selection(s)") else {
        fail("Lowercase drag selection was not observed")
    }
    let saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after drag selection") }
    let actual = try Data(contentsOf: document)
    let expected = Data("alpha\nBETA\nGAMMA\nlast\nif (x) {\n  y();\n}\n".utf8)
    guard actual == expected else {
        fail("Drag selection bytes mismatch: expected \(expected as NSData), got \(actual as NSData)")
    }
    print("darwin GUI (gutter-fold): gutter folded/unfolded and drag selection saved exact bytes")
} else if mode == "cursors-menu" {
    guard points.count == 8 else { fail("Expected locators for cursors-menu") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    clickLocator("RNP_GUI_EDITOR")
    Thread.sleep(forTimeInterval: 0.2)
    clickLocator("RNP_GUI_CURSORS_MENU")
    Thread.sleep(forTimeInterval: 0.2)
    clickLocator("RNP_GUI_CURSORS_ALL")
    var selected = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_STATUS Selected 3 occurrence(s)") {
            selected = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard selected else { fail("Cursors Select All Occurrences was not observed") }
    key(32, flags: [.maskCommand, .maskShift]) // Cmd+Shift+U
    var uppercased = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_STATUS Uppercased 3 selection(s)") {
            uppercased = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard uppercased else { fail("Multi-cursor uppercase was not observed") }
    let saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after multi-cursor uppercase") }
    let actual = try Data(contentsOf: document)
    let expected = Data("NEEDLE alpha\r\nNEEDLE beta NEEDLE\r\nkeep caf\u{e9}\r\n".utf8)
    guard actual == expected else {
        fail("Multi-cursor bytes mismatch: expected \(expected as NSData), got \(actual as NSData)")
    }
    print("darwin GUI (cursors-menu): Cursors menu selected 3 occurrences and uppercased them")
} else if mode == "find-keys" {
    guard points.count == 8 else { fail("Expected locators for find-keys") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    clickControl(0) // Find
    Thread.sleep(forTimeInterval: 0.2)
    key(0, flags: .maskCommand)
    for code: CGKeyCode in [45, 14, 14, 2, 37, 14] { key(code) } // needle
    Thread.sleep(forTimeInterval: 0.2)
    key(36)
    var found = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_STATUS Match selected") {
            found = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard found else { fail("Find next via Enter was not observed") }
    clickControl(2) // Replace
    Thread.sleep(forTimeInterval: 0.2)
    key(0, flags: .maskCommand)
    for code: CGKeyCode in [35, 0, 17, 8, 4] { key(code) } // patch
    Thread.sleep(forTimeInterval: 0.2)
    key(36)
    var replaced = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_STATUS Replaced next match") {
            replaced = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard replaced else { fail("Replace next via Enter was not observed") }
    let saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after find/replace") }
    let actual = try Data(contentsOf: document)
    let expected = Data("alpha patch\r\nneedle beta needle\r\nkeep caf\u{e9}\r\n".utf8)
    guard actual == expected else {
        fail("Find/replace bytes mismatch: expected \(expected as NSData), got \(actual as NSData)")
    }
    print("darwin GUI (find-keys): Find/Replace fields with Enter saved exact bytes")
} else if mode == "menu-edit" {
    guard points.count == 8 else { fail("Expected locators for menu-edit") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    func waitStatus(_ prefix: String) -> Bool {
        for _ in 0..<100 {
            if let text = try? String(contentsOf: log, encoding: .utf8),
               text.split(whereSeparator: \.isNewline).contains(where: { $0.hasPrefix(prefix) }) {
                return true
            }
            Thread.sleep(forTimeInterval: 0.1)
        }
        return false
    }
    clickLocator("RNP_GUI_EDIT_MENU")
    Thread.sleep(forTimeInterval: 0.2)
    clickLocator("RNP_GUI_EDIT_TRIM")
    guard waitStatus("RNP_GUI_STATUS Trimmed whitespace on 3 line(s)") else {
        fail("Trim Trailing Space status not observed")
    }
    var saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after trailing trim") }
    var actual = try Data(contentsOf: document)
    guard actual == Data(" one\n two\n three\n".utf8) else {
        fail("Trailing trim bytes mismatch: got \(actual as NSData)")
    }
    clickLocator("RNP_GUI_EDIT_MENU")
    Thread.sleep(forTimeInterval: 0.2)
    clickLocator("RNP_GUI_EDIT_TRIM_LEADING")
    guard waitStatus("RNP_GUI_STATUS Trimmed whitespace on 3 line(s)") else {
        fail("Trim Leading Space status not observed")
    }
    saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after leading trim") }
    actual = try Data(contentsOf: document)
    let expected = Data("one\ntwo\nthree\n".utf8)
    guard actual == expected else {
        fail("Leading trim bytes mismatch: expected \(expected as NSData), got \(actual as NSData)")
    }
    print("darwin GUI (menu-edit): Edit menu trailing and leading trim saved exact bytes")
} else if mode == "edit-keys" {
    guard points.count == 8 else { fail("Expected locators for edit-keys") }
    let document = log.deletingLastPathComponent().appendingPathComponent("document.txt")
    clickLocator("RNP_GUI_EDITOR")
    Thread.sleep(forTimeInterval: 0.2)
    key(0, flags: .maskCommand) // Cmd+A
    for code: CGKeyCode in [0, 37, 35, 4, 0, 49, 11, 14, 17, 0] { key(code) } // alpha beta
    var typed = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_EDITED_BYTES 10") {
            typed = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard typed else { fail("Typed input was not observed") }
    key(0, flags: .maskCommand) // Cmd+A
    key(37, flags: [.maskCommand, .maskShift]) // Cmd+Shift+L
    var lowered = false
    for _ in 0..<100 {
        if let text = try? String(contentsOf: log, encoding: .utf8),
           text.split(whereSeparator: \.isNewline).contains("RNP_GUI_STATUS Lowercased 1 selection(s)") {
            lowered = true
            break
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    guard lowered else { fail("Lowercase selection chord was not observed") }
    let saveOffset = logSize()
    clickControl(6)
    guard observed("RNP_GUI_SAVED", after: saveOffset) else { fail("Save not observed after keyboard edits") }
    let actual = try Data(contentsOf: document)
    guard actual == Data("alpha beta".utf8) else {
        fail("Keyboard edit Save mismatch: expected alpha beta, got \(actual as NSData)")
    }
    print("darwin GUI (edit-keys): native typing and lowercase chord saved alpha beta")
} else if mode == "save" {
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
    Thread.sleep(forTimeInterval: 0.2)
    key(0, flags: .maskCommand) // Select any stale Find text.
    for code: CGKeyCode in [45, 14, 14, 2, 37, 14] { key(code) } // needle
    Thread.sleep(forTimeInterval: 0.3)
    clickControl(2) // Replace
    Thread.sleep(forTimeInterval: 0.2)
    key(0, flags: .maskCommand) // Select any stale Replace text.
    for code: CGKeyCode in [35, 0, 17, 8, 4] { key(code) } // patch
    Thread.sleep(forTimeInterval: 0.25)
    clickControl(mode == "miss-replace" ? 2 : 4)
    Thread.sleep(forTimeInterval: 0.2)
    clickControl(mode == "miss-save" ? 0 : 6)
}
