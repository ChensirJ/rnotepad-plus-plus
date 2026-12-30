//! Read-only, sparse-indexed access to very large text files.
//!
//! This module deliberately has no dependencies outside the Rust standard
//! library.  It never maps or loads the complete file: the index stores one
//! byte offset every `stride` lines and line reads use a bounded scratch
//! buffer.  A returned line is, of course, allocated to the size of that
//! line.  `\n` is the record separator; a preceding `\r` is removed from the
//! returned content so both LF and CRLF files have the same view.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Checkpoint {
    line: u64,
    byte_offset: u64,
}

/// A read-only view over a file with a sparse line index.
///
/// The index construction is one sequential pass over the file and uses
/// `O(number_of_lines / stride)` memory.  `read_line_bytes` seeks to the
/// closest checkpoint and scans forward, so it does not require an in-memory
/// copy of the file.  Access is synchronized to make concurrent reads safe
/// even on platforms where duplicated file descriptors share their cursor.
pub struct LargeFile {
    file: Mutex<File>,
    byte_len: u64,
    line_count: u64,
    chunk_size: usize,
    stride: u64,
    checkpoints: Vec<Checkpoint>,
}

impl LargeFile {
    /// Open `path` and build a sparse index. `stride` and `chunk_size` are
    /// clamped to one when zero is supplied.
    pub fn open<P: AsRef<Path>>(path: P, stride: u64, chunk_size: usize) -> io::Result<Self> {
        let file = File::open(path)?;
        let byte_len = file.metadata()?.len();
        let stride = stride.max(1);
        let chunk_size = chunk_size.max(1);
        let mut this = Self {
            file: Mutex::new(file),
            byte_len,
            line_count: 0,
            chunk_size,
            stride,
            checkpoints: Vec::new(),
        };
        this.build_index()?;
        Ok(this)
    }

    /// Number of bytes in the underlying file.
    #[inline]
    pub fn byte_len(&self) -> u64 {
        self.byte_len
    }

    /// Number of logical lines. An empty file has zero lines; a final `\n`
    /// terminates the preceding line and does not create an extra empty line.
    #[inline]
    pub fn line_count(&self) -> u64 {
        self.line_count
    }

    /// Number of sparse index entries retained in memory.
    #[inline]
    pub fn checkpoint_count(&self) -> usize {
        self.checkpoints.len()
    }

    /// Return a line without its `\n`/`\r\n` terminator. Bytes are returned
    /// unchanged, which also permits files that are not valid UTF-8.
    pub fn read_line_bytes(&self, line: u64) -> io::Result<Option<Vec<u8>>> {
        if line >= self.line_count {
            return Ok(None);
        }

        let cp = match self.checkpoints.binary_search_by_key(&line, |c| c.line) {
            Ok(i) => self.checkpoints[i],
            Err(0) => self.checkpoints[0],
            Err(i) => self.checkpoints[i - 1],
        };

        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("file lock poisoned"))?;
        file.seek(SeekFrom::Start(cp.byte_offset))?;
        let mut buf = vec![0u8; self.chunk_size];
        let mut current_line = cp.line;
        let mut result = Vec::new();

        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                // The requested line is known to exist, and can be an
                // unterminated final line.
                if current_line == line {
                    // A lone CR at EOF is content; only CR immediately
                    // before an observed LF is treated as a CRLF terminator.
                    return Ok(Some(result));
                }
                return Ok(None);
            }
            for &byte in &buf[..n] {
                if byte == b'\n' {
                    if current_line == line {
                        if result.last() == Some(&b'\r') {
                            result.pop();
                        }
                        return Ok(Some(result));
                    }
                    current_line += 1;
                } else if current_line == line {
                    result.push(byte);
                }
            }
        }
    }

    /// UTF-8 convenience wrapper. Invalid bytes are replaced with U+FFFD.
    pub fn read_line(&self, line: u64) -> io::Result<Option<String>> {
        self.read_line_bytes(line)
            .map(|line| line.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    fn build_index(&mut self) -> io::Result<()> {
        if self.byte_len == 0 {
            return Ok(());
        }
        self.checkpoints.push(Checkpoint {
            line: 0,
            byte_offset: 0,
        });

        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("file lock poisoned"))?;
        file.seek(SeekFrom::Start(0))?;
        let mut buf = vec![0u8; self.chunk_size];
        let mut offset = 0u64;
        let mut line = 0u64;
        let mut newlines = 0u64;
        let mut last_byte = 0u8;
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            for &byte in &buf[..n] {
                last_byte = byte;
                if byte == b'\n' {
                    newlines += 1;
                    line += 1;
                    let next_offset = offset + 1;
                    // A line beginning at EOF is not a logical line.  This
                    // check also handles files ending in multiple newlines.
                    if next_offset < self.byte_len && line.is_multiple_of(self.stride) {
                        self.checkpoints.push(Checkpoint {
                            line,
                            byte_offset: next_offset,
                        });
                    }
                }
                offset += 1;
            }
        }
        self.line_count = newlines + u64::from(last_byte != b'\n');
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::LargeFile;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(tag: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "rnotepad_large_file_{tag}_{}_{}",
            std::process::id(),
            nonce
        ))
    }

    #[test]
    fn handles_lf_crlf_and_unterminated_final_line() {
        let path = temp_path("eol");
        fs::write(&path, b"one\r\ntwo\nthree").unwrap();
        let file = LargeFile::open(&path, 1, 2).unwrap();
        assert_eq!(file.line_count(), 3);
        assert_eq!(file.read_line_bytes(0).unwrap().unwrap(), b"one");
        assert_eq!(file.read_line_bytes(1).unwrap().unwrap(), b"two");
        assert_eq!(file.read_line(2).unwrap().unwrap(), "three");
        assert!(file.read_line_bytes(3).unwrap().is_none());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn chunk_boundaries_and_sparse_checkpoints_are_correct() {
        let path = temp_path("chunks");
        let mut out = File::create(&path).unwrap();
        let expected: Vec<Vec<u8>> = (0..257)
            .map(|i| format!("line-{i:03}-{}", "x".repeat(i % 11)).into_bytes())
            .collect();
        for line in &expected {
            out.write_all(line).unwrap();
            out.write_all(b"\n").unwrap();
        }
        out.flush().unwrap();
        let file = LargeFile::open(&path, 17, 3).unwrap();
        assert_eq!(file.line_count(), expected.len() as u64);
        assert_eq!(file.checkpoint_count(), 1 + (expected.len() - 1) / 17);
        for (i, wanted) in expected.iter().enumerate() {
            assert_eq!(file.read_line_bytes(i as u64).unwrap().unwrap(), *wanted);
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn empty_and_binary_files() {
        let empty = temp_path("empty");
        fs::write(&empty, []).unwrap();
        let file = LargeFile::open(&empty, 8, 4).unwrap();
        assert_eq!(file.line_count(), 0);
        assert_eq!(file.read_line_bytes(0).unwrap(), None);
        fs::remove_file(empty).unwrap();

        let binary = temp_path("binary");
        fs::write(&binary, [0xff, 0x00, b'\n', 0x80]).unwrap();
        let file = LargeFile::open(&binary, 2, 1).unwrap();
        assert_eq!(file.line_count(), 2);
        assert_eq!(file.read_line_bytes(0).unwrap().unwrap(), vec![0xff, 0x00]);
        assert_eq!(file.read_line_bytes(1).unwrap().unwrap(), vec![0x80]);
        fs::remove_file(binary).unwrap();

        let lone_cr = temp_path("lone-cr");
        fs::write(&lone_cr, b"abc\r").unwrap();
        let file = LargeFile::open(&lone_cr, 1, 2).unwrap();
        assert_eq!(file.read_line_bytes(0).unwrap().unwrap(), b"abc\r");
        fs::remove_file(lone_cr).unwrap();
    }
}

pub mod mcp;

pub mod editor;

#[cfg(feature = "gui")]
pub mod gui;

#[cfg(all(feature = "gui", target_os = "macos"))]
mod gui_macos;

pub mod auto_completion;
pub mod config;
pub mod gui_automation;
#[cfg(feature = "gui")]
pub mod highlighter;
pub mod language;
pub mod r#macro;
pub mod native_plugin;
#[cfg(all(windows, target_pointer_width = "64"))]
pub mod notepadpp_plugin;
pub mod plugin;
pub mod print;
pub mod session;
