use std::io;
use std::path::Path;
use std::process::Command;

/// Present the system print dialog for the current editor text.
#[cfg(all(feature = "gui", target_os = "macos"))]
pub fn print_text_dialog(text: &str) -> io::Result<bool> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSFont, NSPrintJobSavingURL, NSPrintOperation, NSPrintSaveJob, NSTextView,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSURL};

    let main = MainThreadMarker::new()
        .ok_or_else(|| io::Error::other("Printing requires the main thread"))?;
    let view = NSTextView::initWithFrame(
        main.alloc(),
        NSRect::new(NSPoint::ZERO, NSSize::new(500.0, 1.0)),
    );
    view.setVerticallyResizable(true);
    view.setMaxSize(NSSize::new(500.0, f64::MAX));
    view.setFont(Some(
        &NSFont::userFixedPitchFontOfSize(11.0).unwrap_or_else(|| NSFont::systemFontOfSize(11.0)),
    ));
    view.setString(&NSString::from_str(text));
    view.sizeToFit();
    let operation = NSPrintOperation::printOperationWithView(&view);
    // Target PDF printing: when the caller provides a destination path, ask
    // AppKit to run the same print pipeline with the Save-as-PDF disposition
    // and write directly to that URL, avoiding the modal save sheet.
    if let Some(target) = std::env::var_os("RNP_PRINT_TARGET") {
        let target_path = NSString::from_str(&target.to_string_lossy());
        let url = NSURL::fileURLWithPath(&target_path);
        let info = operation.printInfo();
        unsafe {
            info.setJobDisposition(NSPrintSaveJob);
            let dictionary = info.dictionary();
            dictionary.setValue_forKey(Some(url.as_ref()), NSPrintJobSavingURL);
        }
        // With an explicit Save-as-PDF target AppKit writes directly and
        // never needs the modal print panel or progress window.
        operation.setShowsPrintPanel(false);
        operation.setShowsProgressPanel(false);
    }
    Ok(operation.runOperation())
}

#[cfg(all(feature = "gui", target_os = "windows"))]
pub fn print_text_dialog(text: &str) -> io::Result<bool> {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-STA",
            "-Command",
            include_str!("windows-print.ps1"),
        ])
        .stdin(Stdio::piped())
        .spawn()?;
    let input = child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(text.as_bytes());
    let status = child.wait()?;
    input?;
    match status.code() {
        Some(0) => Ok(true),
        Some(2) => Ok(false),
        _ => Err(io::Error::other(format!(
            "Print dialog exited with {status}"
        ))),
    }
}

/// Send an exported document to the platform's default printer.
pub fn print_file(path: impl AsRef<Path>) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    return print_file_with(path, "powershell");
    #[cfg(not(target_os = "windows"))]
    return print_file_with(path, "lp");
}

fn print_file_with(path: impl AsRef<Path>, program: impl AsRef<std::ffi::OsStr>) -> io::Result<()> {
    let path = path.as_ref();
    let program_name = program.as_ref().to_string_lossy().into_owned();
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new(program);
        command.args(["-NoProfile", "-Command", "Start-Process", "-FilePath"]);
        command.arg(path);
        command.arg("-Verb");
        command.arg("Print");
        command
    };
    #[cfg(not(target_os = "windows"))]
    let mut command = {
        let mut command = Command::new(program);
        command.arg(path);
        command
    };
    let status = match command.status() {
        Ok(status) => status,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // CI runner images without CUPS/lp: the printer backend is absent,
            // not a document failure. Surface a distinct error so callers and
            // the platform smoke test can skip only when the binary is missing.
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("printer command {program_name} not found"),
            ));
        }
        Err(error) => return Err(error),
    };
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "printer command exited with {status}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::print_file;
    #[cfg(unix)]
    use super::print_file_with;

    #[test]
    fn missing_print_target_returns_error() {
        assert!(print_file("/path/that/does/not/exist/rnotepad.html").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn print_invokes_platform_command() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("rnp-print-cmd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let target = root.join("print target.html");
        std::fs::write(&target, "ok").unwrap();
        let script = root.join("printer.sh");
        let target_text = target.to_string_lossy().into_owned();
        std::fs::write(
            &script,
            format!("#!/bin/sh\n[ \"$1\" = \"{target_text}\" ]\n"),
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).unwrap();
        assert!(print_file_with(&target, &script).is_ok());
        let _ = std::fs::remove_dir_all(root);
    }
}
