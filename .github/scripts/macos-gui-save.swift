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
func lookupControl(attempts: Int, matches: (AXUIElement) -> Bool) -> AXUIElement? {
    for _ in 0..<attempts {
        if let result = find(application, depth: 12, matches: matches) { return result }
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
    func activate(_ element: AXUIElement, _ title: String) {
        guard AXUIElementPerformAction(element, kAXPressAction as CFString) == .success else {
            fail("Could not activate native control \(title)")
        }
    }
    func isFilename(_ element: AXUIElement) -> Bool {
        guard attribute(element, kAXRoleAttribute) as? String == kAXTextFieldRole else { return false }
        let identifier = attribute(element, kAXIdentifierAttribute) as? String ?? ""
        return named(element, "Save As:") || named(element, "Save As") || identifier == "saveNameField"
    }

    let offset = logSize()
    clickLocator("RNP_GUI_PRINT")
    guard observed("RNP_GUI_PRINT_CLICKED", after: offset) else { fail("Print click not observed") }
    let pdf = waitForControl("PDF") { named($0, "PDF") }
    print("darwin GUI (print-pdf): native print panel appeared")
    activate(pdf, "PDF")
    // The PDF control on current AppKit can run its default Save as PDF action
    // directly or expose that action as a menu item, depending on system version.
    if let next = lookupControl(attempts: 15, matches: { element in
        named(element, "Save as PDF") || isFilename(element)
    }) {
        if !isFilename(next) { activate(next, "Save as PDF") }
    } else {
        key(125) // Select the first PDF menu item, Save as PDF.
        key(36)
    }
    _ = waitForControl("Save As filename", matches: isFilename)
    key(5, flags: [.maskCommand, .maskShift])
    Thread.sleep(forTimeInterval: 0.3)
    paste(log.deletingLastPathComponent().path)
    key(36)
    Thread.sleep(forTimeInterval: 0.6)
    let filename = waitForControl("Save As filename", matches: isFilename)
    guard AXUIElementSetAttributeValue(filename, kAXValueAttribute as CFString, "printed.pdf" as CFString) == .success else {
        fail("Could not set the PDF filename")
    }
    let save = waitForControl("Save") { element in
        attribute(element, kAXRoleAttribute) as? String == kAXButtonRole && named(element, "Save")
    }
    activate(save, "Save")
    print("darwin GUI (print-pdf): confirmed native PDF output")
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
        _ = pathField
        Thread.sleep(forTimeInterval: 0.2)
        key(0, flags: .maskCommand) // Replace any previous Go to Folder path.
        paste(directory.resolvingSymlinksInPath().path)
        Thread.sleep(forTimeInterval: 0.5)
        key(36) // Navigate to the directory, then select the file explicitly.
        func entryForFile() -> AXUIElement? {
            lookupControl(attempts: 30) {
                attribute($0, kAXRoleAttribute) as? String == kAXStaticTextRole && named($0, names[i])
            }
        }
        var entry = entryForFile()
        if entry == nil {
            // The Go to Folder sheet can swallow the first Return; retry once.
            Thread.sleep(forTimeInterval: 0.5)
            key(36)
            entry = entryForFile()
        }
        guard let entry else {
            fail("file entry \(names[i]) did not appear after Go to Folder")
        }
        func geometry(_ element: AXUIElement, _ name: String, _ type: AXValueType, _ output: UnsafeMutableRawPointer) {
            guard let raw = attribute(element, name), CFGetTypeID(raw) == AXValueGetTypeID(),
                  AXValueGetValue(raw as! AXValue, type, output) else {
                fail("Missing \(name) for a native file chooser control")
            }
        }
        func clickNative(_ element: AXUIElement) {
            var origin = CGPoint.zero
            var size = CGSize.zero
            geometry(element, kAXPositionAttribute, .cgPoint, &origin)
            geometry(element, kAXSizeAttribute, .cgSize, &size)
            guard size.width > 0, size.height > 0 else { fail("Native file chooser control is not visible") }
            clickScreen(CGPoint(x: origin.x + size.width / 2, y: origin.y + size.height / 2))
        }
        clickNative(entry)
        let open = waitForControl("enabled Open button") {
            attribute($0, kAXRoleAttribute) as? String == kAXButtonRole && named($0, "Open") &&
                attribute($0, kAXEnabledAttribute) as? Bool == true
        }
        clickNative(open)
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
    for code: CGKeyCode in [45, 14, 14, 2, 37, 14] { key(code) } // needle
    clickControl(2) // Replace
    for code: CGKeyCode in [35, 0, 17, 8, 4] { key(code) } // patch
    clickControl(mode == "miss-replace" ? 2 : 4)
    clickControl(mode == "miss-save" ? 0 : 6)
}
