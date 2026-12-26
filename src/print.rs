use std::io;
use std::path::Path;
use std::process::Command;

/// Send an exported document to the platform's default printer.
pub fn print_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("powershell");
        command.args(["-NoProfile", "-Command", "Start-Process", "-FilePath"]);
        command.arg(path);
        command.arg("-Verb");
        command.arg("Print");
        command
    };
    #[cfg(not(target_os = "windows"))]
    let mut command = {
        let mut command = Command::new("lp");
        command.arg(path);
        command
    };
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("printer command exited with {status}")))
    }
}

#[cfg(test)]
mod tests {
    use super::print_file;

    #[test]
    fn missing_print_target_returns_error() {
        assert!(print_file("/path/that/does/not/exist/rnotepad.html").is_err());
    }
}
