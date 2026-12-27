use std::io;
use std::path::Path;
use std::process::Command;

/// Send an exported document to the platform's default printer.
pub fn print_file(path: impl AsRef<Path>) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    return print_file_with(path, "powershell");
    #[cfg(not(target_os = "windows"))]
    return print_file_with(path, "lp");
}

fn print_file_with(path: impl AsRef<Path>, program: impl AsRef<std::ffi::OsStr>) -> io::Result<()> {
    let path = path.as_ref();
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
    let status = command.status()?;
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
        std::fs::create_dir_all(&root).unwrap();
        let script = root.join("printer.sh");
        std::fs::write(
            &script,
            "#!/bin/sh\ntest \"$1\" = \"/tmp/rnp-print-target.html\"\n",
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).unwrap();
        std::fs::write("/tmp/rnp-print-target.html", "ok").unwrap();
        assert!(print_file_with("/tmp/rnp-print-target.html", &script).is_ok());
        let _ = std::fs::remove_file("/tmp/rnp-print-target.html");
        let _ = std::fs::remove_dir_all(root);
    }
}
