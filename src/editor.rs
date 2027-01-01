use crate::auto_completion::{AutocompleteConfig, CallTip, CompletionList, FunctionCallContext};
use crate::language::Language;
use encoding_rs::WINDOWS_1252;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn strip_line_ending(line: &str) -> &str {
    line.strip_suffix("\r\n")
        .or_else(|| line.strip_suffix(['\r', '\n']))
        .unwrap_or(line)
}

fn single_char_case(ch: char, uppercase: bool) -> char {
    fn single(mut mapped: impl Iterator<Item = char>, original: char) -> char {
        let first = mapped.next().unwrap_or(original);
        if mapped.next().is_none() {
            first
        } else {
            original
        }
    }
    if uppercase {
        single(ch.to_uppercase(), ch)
    } else {
        single(ch.to_lowercase(), ch)
    }
}

#[derive(Clone, Copy)]
enum TabConversion {
    Expand,
    CompressAll,
    CompressLeading,
}

#[derive(Clone, Copy)]
enum LineCommentEdit {
    Toggle,
    Add,
    Remove,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub title: String,
    pub path: Option<PathBuf>,
    pub text: String,
    pub dirty: bool,
    pub read_only: bool,
    pub system_read_only: bool,
    pub rtl: bool,
    pub encoding: String,
    pub newline: String,
    /// Explicit language override (NPPM_SETCURRENTLANGTYPE); `None` derives
    /// the language from the file extension.
    pub language: Option<Language>,
    /// Zero-based bookmark lines (Notepad++ MARK_BOOKMARK).
    pub bookmarks: Vec<usize>,
    /// Zero-based header lines of collapsed code folds.
    pub folded_headers: HashSet<usize>,
}
impl Document {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            path: None,
            text: String::new(),
            dirty: false,
            read_only: false,
            system_read_only: false,
            rtl: false,
            encoding: "UTF-8".into(),
            newline: "LF".into(),
            language: None,
            bookmarks: Vec::new(),
            folded_headers: HashSet::new(),
        }
    }

    /// True when edits must be blocked: either the user toggled read-only or
    /// the underlying file carries the read-only attribute.
    pub fn is_read_only(&self) -> bool {
        self.read_only || self.system_read_only
    }

    /// Return the saved basename without its directory; untitled documents have none.
    pub fn file_name_for_clipboard(&self) -> Option<String> {
        self.path
            .as_deref()?
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
    }

    /// Return an absolute path without resolving symlinks or requiring the file to exist.
    pub fn full_path_for_clipboard(&self) -> Option<String> {
        std::path::absolute(self.path.as_deref()?)
            .ok()
            .map(|path| path.to_string_lossy().into_owned())
    }

    /// Return the absolute directory containing the document.
    pub fn directory_for_clipboard(&self) -> Option<String> {
        let path = std::path::absolute(self.path.as_deref()?).ok()?;
        Some(path.parent()?.to_string_lossy().into_owned())
    }

    /// Returns a self-contained HTML print/export document.
    pub fn print_html(&self) -> String {
        let escaped = self
            .text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            "<!doctype html><meta charset=\"utf-8\"><title>{}</title><pre>{}</pre>",
            self.title, escaped
        )
    }
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let bytes = fs::read(&path)?;
        let (text, encoding) = decode_document_bytes(&bytes);
        let title = path
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("untitled")
            .to_string();
        let system_read_only = fs::metadata(&path)
            .map(|metadata| metadata.permissions().readonly())
            .unwrap_or(false);
        Ok(Self {
            title,
            path: Some(path),
            newline: detect_newline(&text).into(),
            text,
            dirty: false,
            read_only: false,
            system_read_only,
            rtl: false,
            encoding: encoding.into(),
            language: None,
            bookmarks: Vec::new(),
            folded_headers: HashSet::new(),
        })
    }
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?;
        let output = if self.newline == "CRLF" {
            normalize_newlines(&self.text, "\r\n")
        } else if self.newline == "CR" {
            normalize_newlines(&self.text, "\r")
        } else {
            normalize_newlines(&self.text, "\n")
        };
        let bytes = encode_document_text(&output, &self.encoding)?;
        fs::write(path, bytes)?;
        self.dirty = false;
        Ok(())
    }
    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        self.path = Some(path.as_ref().to_path_buf());
        self.title = path
            .as_ref()
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("untitled")
            .to_string();
        self.save()
    }
}

/// Detect the document EOL the way Notepad++ v8.8.8 does: inspect the first
/// line ending only (CRLF -> CRLF, lone CR -> CR, lone LF -> LF; default LF).
fn detect_newline(text: &str) -> &'static str {
    let bytes = text.as_bytes();
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\r' {
            return if bytes.get(index + 1) == Some(&b'\n') {
                "CRLF"
            } else {
                "CR"
            };
        }
        if byte == b'\n' {
            return "LF";
        }
    }
    "LF"
}

fn normalize_newlines(text: &str, newline: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            output.push_str(newline);
        } else if ch == '\n' {
            output.push_str(newline);
        } else {
            output.push(ch);
        }
    }
    output
}

/// Decode a file the way Notepad++ v8.8.8 determines buffer encoding: UTF-16
/// BOMs first, then UTF-8 BOM, then valid UTF-8, otherwise Windows-1252.
fn decode_document_bytes(bytes: &[u8]) -> (String, &'static str) {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return (decode_utf16(rest, true), "UTF-16LE");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return (decode_utf16(rest, false), "UTF-16BE");
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return match String::from_utf8(rest.to_vec()) {
            Ok(text) => (text, "UTF-8-BOM"),
            Err(error) => (
                WINDOWS_1252
                    .decode_without_bom_handling(error.as_bytes())
                    .0
                    .into_owned(),
                "Windows-1252",
            ),
        };
    }
    // Notepad++ v8.8.8 detects UTF-16LE without BOM through IsTextUnicode;
    // UTF-16BE without BOM detection is intentionally disabled upstream.
    if bytes.len() > 3
        && bytes.len() % 2 == 0
        && bytes[0] != 0
        && bytes[1] == 0
        && bytes.iter().skip(1).step_by(2).filter(|&&b| b == 0).count()
            * 10
            >= bytes.len() / 2 * 6
    {
        return (decode_utf16(bytes, true), "UTF-16LE-NoBOM");
    }
    match String::from_utf8(bytes.to_vec()) {
        Ok(text) => (text, "UTF-8"),
        Err(error) => (
            WINDOWS_1252
                .decode_without_bom_handling(error.as_bytes())
                .0
                .into_owned(),
            "Windows-1252",
        ),
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        units.push(if little_endian {
            u16::from_le_bytes([pair[0], pair[1]])
        } else {
            u16::from_be_bytes([pair[0], pair[1]])
        });
    }
    String::from_utf16_lossy(&units)
}

/// Encode buffer text for saving, including the BOM implied by the buffer's
/// Notepad++ Unicode mode.
/// Decode raw document bytes with the Notepad++ v8.8.8 detection order:
/// UTF-16BE/LE BOM, UTF-8 BOM, UTF-16LE without BOM, valid UTF-8, then
/// Windows-1252. Exposed for parity probes and long-running consistency checks.
pub fn decode_document(bytes: &[u8]) -> (String, String) {
    let (text, encoding) = decode_document_bytes(bytes);
    (text, encoding.to_string())
}

/// Encode document text for the requested Notepad++ encoding name.
pub fn encode_document(output: &str, encoding: &str) -> io::Result<Vec<u8>> {
    encode_document_text(output, encoding)
}

fn encode_document_text(output: &str, encoding: &str) -> io::Result<Vec<u8>> {
    match encoding {
        "UTF-8-BOM" => {
            let mut bytes = vec![0xEF, 0xBB, 0xBF];
            bytes.extend_from_slice(output.as_bytes());
            Ok(bytes)
        }
        "UTF-16LE" => {
            let mut bytes = vec![0xFF, 0xFE];
            for unit in output.encode_utf16() {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            Ok(bytes)
        }
        "UTF-16BE" => {
            let mut bytes = vec![0xFE, 0xFF];
            for unit in output.encode_utf16() {
                bytes.extend_from_slice(&unit.to_be_bytes());
            }
            Ok(bytes)
        }
        "UTF-16LE-NoBOM" => {
            let mut bytes = Vec::new();
            for unit in output.encode_utf16() {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            Ok(bytes)
        }
        "Windows-1252" => {
            let (bytes, _, had_errors) = WINDOWS_1252.encode(output);
            if had_errors {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "document contains characters not representable in Windows-1252",
                ));
            }
            Ok(bytes.into_owned())
        }
        _ => Ok(output.as_bytes().to_vec()),
    }
}

/// Compare two lines using Notepad++ SortLocale-like collation: ASCII letters
/// fold case and digit runs compare numerically; all other characters compare
/// by their Unicode scalar value.
/// Base letter plus diacritic rank for the Windows locale collation used by
/// Notepad++ `IDM_EDIT_SORTLINES_LOCALE` (`LINGUISTIC_IGNORECASE`,
/// `SORT_DIGITSASNUMBERS`): unaccented sorts before accented letters.
fn locale_letter(ch: char) -> (char, u8) {
    let lower = ch.to_lowercase().next().unwrap_or(ch);
    let (base, rank) = match lower {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => ('a', 1),
        'ç' => ('c', 1),
        'è' | 'é' | 'ê' | 'ë' => ('e', 1),
        'ì' | 'í' | 'î' | 'ï' => ('i', 1),
        'ñ' => ('n', 1),
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => ('o', 1),
        'ù' | 'ú' | 'û' | 'ü' => ('u', 1),
        'ý' | 'ÿ' => ('y', 1),
        other => (other, 0),
    };
    (base, rank)
}

/// Primary collation class: punctuation/symbols sort before digits, digits
/// before letters (Windows word-sort order).
fn locale_class(ch: char) -> u8 {
    if ch.is_ascii_digit() {
        1
    } else if ch.is_alphanumeric() {
        2
    } else {
        0
    }
}

fn locale_compare(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut left = a.chars().peekable();
    let mut right = b.chars().peekable();
    loop {
        match (left.peek().copied(), right.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let mut left_digits = 0usize;
                let mut ln = 0u128;
                while let Some(&ch) = left.peek() {
                    if !ch.is_ascii_digit() {
                        break;
                    }
                    ln = ln * 10 + u128::from(ch as u8 - b'0');
                    left_digits += 1;
                    left.next();
                }
                let mut right_digits = 0usize;
                let mut rn = 0u128;
                while let Some(&ch) = right.peek() {
                    if !ch.is_ascii_digit() {
                        break;
                    }
                    rn = rn * 10 + u128::from(ch as u8 - b'0');
                    right_digits += 1;
                    right.next();
                }
                match ln.cmp(&rn) {
                    // Leading zeros tie-break: "09" sorts before "9"
                    // ascending in the Windows locale sort key.
                    Ordering::Equal => match left_digits.cmp(&right_digits) {
                        Ordering::Equal => continue,
                        other => return other.reverse(),
                    },
                    other => return other,
                }
            }
            (Some(x), Some(y)) => {
                let class = locale_class(x).cmp(&locale_class(y));
                if class != Ordering::Equal {
                    return class;
                }
                let (xb, xr) = locale_letter(x);
                let (yb, yr) = locale_letter(y);
                let base = xb.cmp(&yb);
                if base != Ordering::Equal {
                    return base;
                }
                let accent = xr.cmp(&yr);
                if accent != Ordering::Equal {
                    return accent;
                }
                left.next();
                right.next();
            }
        }
    }
}

/// Return per-line byte ranges for a rectangular selection between two
/// arbitrary positions, clamped to each line's content end.
fn column_selection_ranges(text: &str, anchor: usize, caret: usize) -> Vec<(usize, usize)> {
    let (start, end) = (anchor.min(caret), anchor.max(caret));
    let line_of = |position: usize| text[..position.min(text.len())].matches('\n').count();
    let column_of = |position: usize| {
        let position = position.min(text.len());
        position - text[..position].rfind('\n').map_or(0, |i| i + 1)
    };
    let (start_line, end_line) = (line_of(start), line_of(end));
    let (low_col, high_col) = {
        let (a, b) = (column_of(start), column_of(end));
        (a.min(b), a.max(b))
    };
    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(index, _)| index + 1))
        .collect();
    let mut ranges = Vec::new();
    for line in start_line..=end_line {
        let line_start = line_starts.get(line).copied().unwrap_or(text.len());
        let mut line_end = line_starts
            .get(line + 1)
            .copied()
            .unwrap_or(text.len());
        if line_end > line_start && text.as_bytes().get(line_end - 1) == Some(&b'\n') {
            line_end -= 1;
        }
        if line_end > line_start && text.as_bytes().get(line_end - 1) == Some(&b'\r') {
            line_end -= 1;
        }
        let line_end = line_end.min(text.len());
        if line_start > text.len() {
            break;
        }
        let from = (line_start + low_col).min(line_end);
        let to = (line_start + high_col).min(line_end);
        ranges.push((from, to));
    }
    ranges
}

fn encode_query_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char)
            }
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}

/// Local wall-clock fields used by the date/time insertion commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateTimeParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// 0 = Sunday through 6 = Saturday.
    pub weekday: u32,
}

impl DateTimeParts {
    pub fn from_unix_seconds(seconds: i64) -> Self {
        let days = seconds.div_euclid(86_400);
        let time = seconds.rem_euclid(86_400);
        let hour = (time / 3_600) as u32;
        let minute = ((time % 3_600) / 60) as u32;
        let second = (time % 60) as u32;
        // Howard Hinnant's civil-from-days algorithm (proleptic Gregorian).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let year = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = if month <= 2 { year + 1 } else { year } as i32;
        let weekday = (days + 4).rem_euclid(7) as u32;
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            weekday,
        }
    }

    pub fn now_local() -> Self {
        #[cfg(unix)]
        {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as libc::time_t)
                .unwrap_or(0);
            let mut tm: libc::tm = unsafe { std::mem::zeroed() };
            let result = unsafe { libc::localtime_r(&now, &mut tm) };
            if !result.is_null() {
                return Self {
                    year: tm.tm_year + 1900,
                    month: (tm.tm_mon + 1) as u32,
                    day: tm.tm_mday as u32,
                    hour: tm.tm_hour as u32,
                    minute: tm.tm_min as u32,
                    second: tm.tm_sec as u32,
                    weekday: tm.tm_wday.clamp(0, 6) as u32,
                };
            }
        }
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Self::from_unix_seconds(seconds)
    }
}

/// Format a timestamp using the Windows date/time picture tokens Notepad++
/// exposes in its custom format preference (default `yyyy-MM-dd HH:mm:ss`).
pub fn format_datetime(format: &str, parts: DateTimeParts) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let mut output = String::new();
    let chars: Vec<char> = format.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        let mut run = 1;
        while index + run < chars.len() && chars[index + run] == ch {
            run += 1;
        }
        match ch {
            'y' => {
                if run >= 4 {
                    output.push_str(&format!("{:04}", parts.year));
                } else if run == 2 {
                    output.push_str(&format!("{:02}", parts.year.rem_euclid(100)));
                } else {
                    output.push_str(&parts.year.to_string());
                }
            }
            'M' => match run {
                1 => output.push_str(&parts.month.to_string()),
                2 => output.push_str(&format!("{:02}", parts.month)),
                3 => output.push_str(&MONTHS[(parts.month.max(1) - 1).min(11) as usize][..3]),
                _ => output.push_str(MONTHS[(parts.month.max(1) - 1).min(11) as usize]),
            },
            'd' => match run {
                1 => output.push_str(&parts.day.to_string()),
                2 => output.push_str(&format!("{:02}", parts.day)),
                3 => output.push_str(&WEEKDAYS[parts.weekday.min(6) as usize][..3]),
                _ => output.push_str(WEEKDAYS[parts.weekday.min(6) as usize]),
            },
            'H' => {
                if run >= 2 {
                    output.push_str(&format!("{:02}", parts.hour));
                } else {
                    output.push_str(&parts.hour.to_string());
                }
            }
            'h' => {
                let hour = match parts.hour % 12 {
                    0 => 12,
                    value => value,
                };
                if run >= 2 {
                    output.push_str(&format!("{hour:02}"));
                } else {
                    output.push_str(&hour.to_string());
                }
            }
            'm' => {
                if run >= 2 {
                    output.push_str(&format!("{:02}", parts.minute));
                } else {
                    output.push_str(&parts.minute.to_string());
                }
            }
            's' => {
                if run >= 2 {
                    output.push_str(&format!("{:02}", parts.second));
                } else {
                    output.push_str(&parts.second.to_string());
                }
            }
            't' => {
                let marker = if parts.hour < 12 { "AM" } else { "PM" };
                output.push_str(if run >= 2 { marker } else { &marker[..1] });
            }
            other => {
                for _ in 0..run {
                    output.push(other);
                }
            }
        }
        index += run;
    }
    output
}

/// Format the `IDM_EDIT_INSERT_DATETIME_SHORT` / `_LONG` timestamp the way
/// Notepad++ calls `GetDateFormatEx` + `GetTimeFormatEx` with
/// `TIME_NOSECONDS` (default order time + space + date).
pub fn format_locale_datetime(parts: DateTimeParts, long: bool) -> String {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDateFormatEx(
                locale: *const u16,
                flags: u32,
                date: *const SystemTime,
                format: *const u16,
                output: *mut u16,
                cch: i32,
                calendar: *const u16,
            ) -> i32;
            fn GetTimeFormatEx(
                locale: *const u16,
                flags: u32,
                time: *const SystemTime,
                format: *const u16,
                output: *mut u16,
                cch: i32,
            ) -> i32;
        }
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        let system = SystemTime {
            year: parts.year as u16,
            month: parts.month as u16,
            day_of_week: (parts.weekday + 1) as u16,
            day: parts.day as u16,
            hour: parts.hour as u16,
            minute: parts.minute as u16,
            second: parts.second as u16,
            milliseconds: 0,
        };
        // DATE_SHORTDATE = 1, DATE_LONGDATE = 2.
        let date_flag = if long { 2 } else { 1 };
        let result = unsafe {
            let mut date = [0u16; 128];
            let mut time = [0u16; 128];
            let date_ok = GetDateFormatEx(
                std::ptr::null(),
                date_flag,
                &system,
                std::ptr::null(),
                date.as_mut_ptr(),
                date.len() as i32,
                std::ptr::null(),
            );
            let time_ok = GetTimeFormatEx(
                std::ptr::null(),
                2, // TIME_NOSECONDS
                &system,
                std::ptr::null(),
                time.as_mut_ptr(),
                time.len() as i32,
            );
            if date_ok > 0 && time_ok > 0 {
                let text = |buf: &[u16]| {
                    let len = buf.iter().position(|&unit| unit == 0).unwrap_or(0);
                    String::from_utf16_lossy(&buf[..len])
                };
                let date = text(&date);
                let time = text(&time);
                Some(format!("{time} {date}"))
            } else {
                None
            }
        };
        if let Some(value) = result {
            return value;
        }
        let _ = long;
    }
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let hour12 = match parts.hour % 12 {
        0 => 12,
        value => value,
    };
    let time = format!(
        "{hour12}:{:02} {}",
        parts.minute,
        if parts.hour < 12 { "AM" } else { "PM" }
    );
    let date = if long {
        format!(
            "{}, {} {}, {}",
            WEEKDAYS[parts.weekday.min(6) as usize],
            MONTHS[(parts.month.max(1) - 1).min(11) as usize],
            parts.day,
            parts.year
        )
    } else {
        format!("{}/{}/{}", parts.month, parts.day, parts.year)
    };
    format!("{time} {date}")
}

/// Default customizable format from Notepad++ `Parameters.h`.
pub const DEFAULT_CUSTOM_DATETIME_FORMAT: &str = "yyyy-MM-dd HH:mm:ss";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorSet {
    pub positions: Vec<(usize, usize)>,
}
impl CursorSet {
    pub fn primary(position: usize) -> Self {
        Self {
            positions: vec![(position, position)],
        }
    }
    pub fn add_cursor(&mut self, position: usize) {
        self.positions.push((position, position));
        self.positions.sort_unstable();
        self.positions.dedup();
    }
    pub fn add_selection(&mut self, start: usize, end: usize) {
        self.positions.push((start.min(end), start.max(end)));
        self.positions.sort_unstable();
        self.positions.dedup();
    }
    pub fn ranges(&self) -> &[(usize, usize)] {
        &self.positions
    }
    /// Remove the last additional selection without discarding the primary one.
    pub fn undo_additional_selection(&mut self) -> bool {
        if self.positions.len() <= 1 {
            return false;
        }
        self.positions.pop();
        true
    }

    pub fn skip_additional_selection(&mut self) -> bool {
        self.undo_additional_selection()
    }
    pub fn select_all(&mut self, text: &str) {
        self.positions.clear();
        self.positions.push((0, text.len()));
    }
    pub fn move_line_boundary(&mut self, text: &str, end: bool, extend: bool) {
        for (anchor, position) in &mut self.positions {
            let pos = (*position).min(text.len());
            let start = text[..pos].rfind('\n').map_or(0, |i| i + 1);
            let target = if end {
                text[pos..].find('\n').map_or(text.len(), |i| pos + i)
            } else {
                start
            };
            if extend {
                *position = target;
            } else {
                *anchor = target;
                *position = target;
            }
        }
    }

    pub fn select_lines(&mut self, text: &str) {
        for (anchor, position) in &mut self.positions {
            let pos = (*position).min(text.len());
            let start = text[..pos].rfind('\n').map_or(0, |i| i + 1);
            let end = text[pos..]
                .find('\n')
                .map_or(text.len(), |i| pos + i + 1)
                .min(text.len());
            *anchor = start;
            *position = end;
        }
    }

    pub fn move_vertical(&mut self, text: &str, delta: isize, extend: bool) {
        for (anchor, position) in &mut self.positions {
            let before = &text[..(*position).min(text.len())];
            let line = before.matches('\n').count() as isize;
            let column = before.rsplit('\n').next().unwrap_or("").len();
            let lines: Vec<&str> = text.split('\n').collect();
            let target = (line + delta).clamp(0, lines.len().saturating_sub(1) as isize) as usize;
            let offset = lines
                .iter()
                .take(target)
                .map(|l| l.len() + 1)
                .sum::<usize>()
                + column.min(lines[target].len());
            if extend {
                *position = offset;
            } else {
                *anchor = offset;
                *position = offset;
            }
        }
    }

    pub fn move_horizontal(&mut self, delta: isize, text_len: usize, extend: bool) {
        for (anchor, position) in &mut self.positions {
            let next = (*position as isize + delta).clamp(0, text_len as isize) as usize;
            if extend {
                *position = next;
            } else {
                *anchor = next;
                *position = next;
            }
        }
    }

    pub fn move_word(&mut self, text: &str, forward: bool, extend: bool) {
        for (anchor, position) in &mut self.positions {
            let pos = (*position).min(text.len());
            let target = if forward {
                let rest = &text[pos..];
                let skip = rest
                    .char_indices()
                    .find(|(_, ch)| !ch.is_alphanumeric() && *ch != '_')
                    .map_or(rest.len(), |(i, _)| i);
                pos + rest[skip..]
                    .char_indices()
                    .find(|(_, ch)| ch.is_alphanumeric() || *ch == '_')
                    .map_or(rest[skip..].len(), |(i, _)| i)
            } else {
                let mut target = pos;
                while target > 0 {
                    let (index, ch) = text[..target].char_indices().next_back().unwrap();
                    if ch.is_alphanumeric() || ch == '_' {
                        break;
                    }
                    target = index;
                }
                while target > 0 {
                    let (index, ch) = text[..target].char_indices().next_back().unwrap();
                    if !ch.is_alphanumeric() && ch != '_' {
                        break;
                    }
                    target = index;
                }
                target
            };
            if extend {
                *position = target;
            } else {
                *anchor = target;
                *position = target;
            }
        }
    }

    pub fn select_words(&mut self, text: &str) {
        for (anchor, position) in &mut self.positions {
            let pos = (*position).min(text.len());
            let mut start = pos;
            while start > 0 {
                let (index, ch) = text[..start].char_indices().next_back().unwrap();
                if ch.is_alphanumeric() || ch == '_' {
                    start = index;
                } else {
                    break;
                }
            }
            let mut end = pos;
            while end < text.len() {
                let ch = text[end..].chars().next().unwrap();
                if ch.is_alphanumeric() || ch == '_' {
                    end += ch.len_utf8();
                } else {
                    break;
                }
            }
            *anchor = start;
            *position = end;
        }
    }

    pub fn select_all_occurrences(&mut self, text: &str) -> usize {
        let Some((start, end)) = self.ranges().first().copied() else {
            return 0;
        };
        let (start, end) = (start.min(end), start.max(end));
        if start == end || end > text.len() {
            return 0;
        }
        let query = &text[start..end];
        let mut matches = Vec::new();
        let mut offset = 0;
        while let Some(relative) = text[offset..].find(query) {
            let found = offset + relative;
            matches.push((found, found + query.len()));
            offset = found + query.len();
        }
        self.positions = matches;
        self.positions.len()
    }

    pub fn collapse_to(&mut self, index: usize, position: usize) {
        if let Some(cursor) = self.positions.get_mut(index) {
            *cursor = (position, position);
        }
    }
    pub fn extend_to(&mut self, index: usize, position: usize) {
        if let Some((anchor, _)) = self.positions.get(index).copied() {
            self.positions[index] = (anchor, position);
        }
    }
}

/// Clipboard-history payload tracked by Notepad++ command 42052.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardHistoryEntry {
    Text(String),
    Binary(Vec<u8>),
}

impl ClipboardHistoryEntry {
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Text(text) => text.is_empty(),
            Self::Binary(bytes) => bytes.is_empty(),
        }
    }

    pub fn display(&self) -> String {
        match self {
            Self::Text(text) => text.chars().take(64).collect(),
            Self::Binary(bytes) => {
                let text = String::from_utf8_lossy(bytes);
                let mut output: String = text.chars().take(64).collect();
                if bytes.len() > 64 {
                    let chars: Vec<char> = output.chars().collect();
                    let mut truncated = String::new();
                    for (index, ch) in chars.iter().enumerate() {
                        if chars.len() >= 64 && index >= chars.len().saturating_sub(3) {
                            truncated.push_str("...");
                            break;
                        }
                        truncated.push(*ch);
                    }
                    output = truncated;
                }
                output
            }
        }
    }
}

#[derive(Default)]
pub struct EditorState {
    pub documents: Vec<Document>,
    pub active: usize,
    undo: Vec<Vec<String>>,
    redo: Vec<Vec<String>>,
    selection_mark: Option<(usize, usize)>,
    column_mark: Option<(usize, usize)>,
    call_tips: Vec<String>,
    call_tip_index: usize,
    call_tip_context: Option<FunctionCallContext>,
    pub search_engine: String,
    pub search_engine_custom: String,
    /// Recently closed documents for Ctrl+Shift+T (`IDM_FILE_RESTORELASTCLOSEDFILE`).
    recent_closed: Vec<Document>,
}
impl EditorState {
    pub fn new() -> Self {
        Self {
            documents: vec![Document::new("Untitled")],
            search_engine: "google".into(),
            recent_closed: Vec::new(),
            ..Default::default()
        }
    }
    pub fn active_document(&self) -> &Document {
        &self.documents[self.active]
    }
    pub fn active_document_mut(&mut self) -> &mut Document {
        &mut self.documents[self.active]
    }
    /// Document language, honoring an explicit NPPM_SETCURRENTLANGTYPE value.
    pub fn active_language(&self) -> Language {
        let doc = self.active_document();
        doc.language
            .unwrap_or_else(|| Language::from_path(doc.path.as_deref()))
    }
    pub fn set_language(&mut self, language: Language) {
        self.active_document_mut().language = Some(language);
    }
    pub fn autocomplete_config(&self) -> Option<AutocompleteConfig> {
        AutocompleteConfig::load(self.active_language())
    }
    /// Format visible document names in tab order for the Unicode clipboard.
    pub fn all_file_names_for_clipboard(&self) -> String {
        self.document_paths_for_clipboard(false)
    }

    /// Format saved absolute paths, using the displayed name for untitled tabs.
    pub fn all_file_paths_for_clipboard(&self) -> String {
        self.document_paths_for_clipboard(true)
    }

    fn document_paths_for_clipboard(&self, full_path: bool) -> String {
        let mut names = String::new();
        for document in &self.documents {
            let path = full_path
                .then(|| document.full_path_for_clipboard())
                .flatten();
            names.push_str(path.as_deref().unwrap_or(&document.title));
            names.push_str("\r\n");
        }
        names
    }
    pub fn new_document(&mut self) {
        self.save_undo();
        self.documents.push(Document::new(format!(
            "Untitled {}",
            self.documents.len() + 1
        )));
        self.active = self.documents.len() - 1;
    }
    pub fn close_document(&mut self, index: usize) {
        if self.documents.len() > 1 && index < self.documents.len() {
            self.selection_mark = None;
            let closed = self.documents.remove(index);
            self.recent_closed.push(closed);
            self.active = self.active.min(self.documents.len() - 1);
        }
    }

    /// Restore the most recently closed document tab (Ctrl+Shift+T).
    pub fn restore_last_closed(&mut self) -> bool {
        let Some(document) = self.recent_closed.pop() else {
            return false;
        };
        self.documents.push(document);
        self.active = self.documents.len() - 1;
        true
    }
    pub fn open_document(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        self.documents.push(Document::open(path)?);
        self.active = self.documents.len() - 1;
        Ok(())
    }
    /// Toggle the user read-only state of the active document (Notepad++ 42028).
    pub fn toggle_user_read_only(&mut self) -> bool {
        let doc = self.active_document_mut();
        doc.read_only = !doc.read_only;
        doc.read_only
    }

    /// Set or clear the user read-only state on every open document (42102/42103).
    pub fn set_all_user_read_only(&mut self, value: bool) -> usize {
        for doc in &mut self.documents {
            doc.read_only = value;
        }
        self.documents.len()
    }

    /// Toggle the file-system read-only attribute of the active document (42033).
    ///
    /// Mirrors Notepad++'s `TOGGLESYSTEMREADONLY`, which flips the file
    /// attribute and updates `Buffer::setFileReadOnly`. Untitled documents
    /// have no attribute to change, so this returns `Ok(None)`.
    pub fn toggle_system_read_only(&mut self) -> io::Result<Option<bool>> {
        let path = match self.active_document().path.clone() {
            Some(path) => path,
            None => return Ok(None),
        };
        let mut permissions = fs::metadata(&path)?.permissions();
        let toggled = !permissions.readonly();
        permissions.set_readonly(toggled);
        fs::set_permissions(&path, permissions)?;
        let doc = self.active_document_mut();
        doc.system_read_only = toggled;
        Ok(Some(toggled))
    }

    /// Insert timestamp text at the current caret, replacing any selection in
    /// one undo step (commands 42084/42085/42086). Returns the collapsed caret.
    pub fn insert_datetime_at(
        &mut self,
        anchor: usize,
        caret: usize,
        parts: DateTimeParts,
        format: &str,
    ) -> usize {
        let text = format_datetime(format, parts);
        let start = anchor.min(caret).min(self.active_document().text.len());
        let end = anchor.max(caret).min(self.active_document().text.len());
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &text);
        doc.dirty = true;
        start + text.len()
    }

    /// Insert the short/long ISO-locale date/time (42084/42085) or the
    /// customized format (42086) at the selection in one undo step. Short and
    /// long use `format_locale_datetime` (GetDateFormatEx/GetTimeFormatEx
    /// with TIME_NOSECONDS and default time + date order).
    pub fn insert_datetime_now(
        &mut self,
        anchor: usize,
        caret: usize,
        long: Option<bool>,
        custom_format: Option<&str>,
        parts: DateTimeParts,
    ) -> usize {
        let text = match (long, custom_format) {
            (Some(long), _) => format_locale_datetime(parts, long),
            (None, Some(format)) => format_datetime(format, parts),
            (None, None) => format_datetime(DEFAULT_CUSTOM_DATETIME_FORMAT, parts),
        };
        let start = anchor.min(caret).min(self.active_document().text.len());
        let end = anchor.max(caret).min(self.active_document().text.len());
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &text);
        doc.dirty = true;
        start + text.len()
    }

    /// Toggle right-to-left text direction on the active document (42026) or
    /// set left-to-right explicitly (42027). Returns whether RTL is active.
    pub fn set_rtl(&mut self, rtl: bool) -> bool {
        let doc = self.active_document_mut();
        doc.rtl = rtl;
        doc.rtl
    }

    /// Column Editor numeric mode (42034): insert numbers starting at
    /// `initial`, stepping by `increase`, repeated `repeat` times per line,
    /// from the caret line through the last line (`endLine`, including the
    /// empty trailing line after a final newline). `radix` is 2, 8, 10, or 16;
    /// `uppercase` applies only to hexadecimal digits; `leading` is 0 None,
    /// 1 zeros, or 2 spaces.
    #[allow(clippy::too_many_arguments)]
    pub fn insert_column_numbers(
        &mut self,
        caret: usize,
        initial: i64,
        increase: i64,
        repeat: usize,
        radix: u32,
        uppercase: bool,
        leading: u8,
    ) -> usize {
        if !matches!(radix, 2 | 8 | 10 | 16) {
            return 0;
        }
        let repeat = repeat.max(1);
        let snapshot = self.active_document().text.clone();
        let caret = caret.min(snapshot.len());
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(snapshot.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        let caret_line = snapshot[..caret].matches('\n').count();
        let line_start = line_starts.get(caret_line).copied().unwrap_or(snapshot.len());
        let column = caret.saturating_sub(line_start);
        let last_line = line_starts.len() - 1;
        if caret_line > last_line {
            return 0;
        }
        let count = last_line - caret_line + 1;
        let mut numbers = Vec::with_capacity(count);
        let mut current = initial as i128;
        let step = increase as i128;
        while numbers.len() < count {
            for _ in 0..repeat {
                numbers.push(current);
                if numbers.len() >= count {
                    break;
                }
            }
            current = current.wrapping_add(step);
        }
        let format_number = |value: i128| -> String {
            let digits = match radix {
                16 if uppercase => format!("{:X}", value.unsigned_abs()),
                16 => format!("{:x}", value.unsigned_abs()),
                8 => format!("{:o}", value.unsigned_abs()),
                2 => format!("{:b}", value.unsigned_abs()),
                _ => format!("{}", value.unsigned_abs()),
            };
            if value < 0 {
                format!("-{digits}")
            } else {
                digits
            }
        };
        let min_width = numbers
            .iter()
            .map(|value| format_number(*value).len())
            .max()
            .unwrap_or(1);
        let mut replacements = Vec::with_capacity(count);
        for (offset, value) in numbers.iter().enumerate() {
            let line = caret_line + offset;
            let line_begin = line_starts[line];
            let line_end = if line == last_line {
                snapshot.len()
            } else {
                line_starts[line + 1]
            };
            let mut body_end = line_end;
            while body_end > line_begin
                && matches!(snapshot.as_bytes()[body_end - 1], b'\n' | b'\r')
            {
                body_end -= 1;
            }
            let body = &snapshot[line_begin..body_end];
            let text = format_number(*value);
            // Upstream variedFormatNumber2String right-pads "none" leading
            // entries with spaces to the widest number width.
            let padded = match leading {
                1 => format!(
                    "{}{}",
                    "0".repeat(min_width.saturating_sub(text.len())),
                    text
                ),
                2 => format!(
                    "{}{}",
                    " ".repeat(min_width.saturating_sub(text.len())),
                    text
                ),
                _ => text,
            };
            let mut updated = body.to_owned();
            let width = body.chars().count();
            if width < column {
                updated.push_str(&" ".repeat(column - width));
                updated.push_str(&padded);
            } else {
                let byte = updated
                    .char_indices()
                    .nth(column)
                    .map_or(updated.len(), |(offset, _)| offset);
                updated.insert_str(byte, &padded);
            }
            replacements.push((line_begin, body_end, updated));
        }
        if replacements.is_empty() {
            return 0;
        }
        let mut new_text = snapshot.clone();
        for (begin, end, value) in replacements.iter().rev() {
            new_text.replace_range(*begin..*end, value);
        }
        if new_text == snapshot {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text = new_text;
        doc.dirty = true;
        count
    }

    /// Column Editor text mode (42034): insert `text` at the caret column on
    /// every line from the caret line through the last line (`endLine` includes
    /// the empty trailing line after a final newline). Lines shorter than the
    /// column are padded with spaces first, matching Notepad++'s
    /// `ColumnEditorDlg` text-mode branch.
    pub fn insert_column_text(&mut self, caret: usize, text: &str) -> usize {
        let snapshot = self.active_document().text.clone();
        let caret = caret.min(snapshot.len());
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(snapshot.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        let caret_line = snapshot[..caret].matches('\n').count();
        let line_start = line_starts.get(caret_line).copied().unwrap_or(snapshot.len());
        let column = caret.saturating_sub(line_start);
        let last_line = line_starts.len() - 1;
        let mut replacements: Vec<(usize, usize, String)> = Vec::new();
        for line in caret_line..=last_line {
            let line_begin = line_starts[line];
            if line_begin > snapshot.len() {
                break;
            }
            let mut line_end = if line == last_line {
                snapshot.len()
            } else {
                line_starts[line + 1]
            };
            while line_end > line_begin
                && matches!(snapshot.as_bytes()[line_end - 1], b'\n' | b'\r')
            {
                line_end -= 1;
            }
            let body = &snapshot[line_begin..line_end];
            let width = body.chars().count();
            let mut updated = body.to_owned();
            if width < column {
                updated.push_str(&" ".repeat(column - width));
                updated.push_str(text);
            } else {
                let byte = updated
                    .char_indices()
                    .nth(column)
                    .map_or(updated.len(), |(offset, _)| offset);
                updated.insert_str(byte, text);
            }
            replacements.push((line_begin, line_end, updated));
        }
        if replacements.is_empty() {
            return 0;
        }
        let mut new_text = snapshot.clone();
        for (begin, end, value) in replacements.iter().rev() {
            new_text.replace_range(*begin..*end, value);
        }
        if new_text == snapshot {
            return 0;
        }
        let inserted = replacements.len();
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text = new_text;
        doc.dirty = true;
        inserted
    }

    /// Column Editor for a rectangular/multiple selection (42034): replace
    /// each selected range in ascending position order with `text`.
    /// Returns the number of replaced ranges and their updated spans.
    pub fn replace_column_ranges_text(
        &mut self,
        ranges: &[(usize, usize)],
        text: &str,
    ) -> (usize, Vec<(usize, usize)>) {
        let mut ordered = ranges.to_vec();
        ordered.sort_unstable_by_key(|(start, _)| *start);
        ordered.retain(|(start, end)| start <= end && *end <= self.active_document().text.len());
        if ordered.is_empty() {
            return (0, Vec::new());
        }
        self.save_undo();
        let mut shift: isize = 0;
        let mut updated = Vec::with_capacity(ordered.len());
        let doc = self.active_document_mut();
        for (start, end) in ordered {
            let a = (start as isize + shift).max(0) as usize;
            let b = (end as isize + shift).max(a as isize) as usize;
            doc.text.replace_range(a..b, text);
            shift += text.len() as isize - (b - a) as isize;
            updated.push((a, a + text.len()));
        }
        doc.dirty = true;
        (updated.len(), updated)
    }

    /// Column Editor numeric mode for a rectangular/multiple selection:
    /// replace each selected range with its generated, padded number.
    #[allow(clippy::too_many_arguments)]
    pub fn replace_column_ranges_numbers(
        &mut self,
        ranges: &[(usize, usize)],
        initial: i64,
        increase: i64,
        repeat: usize,
        radix: u32,
        uppercase: bool,
        leading: u8,
    ) -> (usize, Vec<(usize, usize)>) {
        if !matches!(radix, 2 | 8 | 10 | 16) {
            return (0, Vec::new());
        }
        let repeat = repeat.max(1);
        let mut ordered = ranges.to_vec();
        ordered.sort_unstable_by_key(|(start, _)| *start);
        ordered.retain(|(start, end)| start <= end && *end <= self.active_document().text.len());
        if ordered.is_empty() {
            return (0, Vec::new());
        }
        let count = ordered.len();
        let mut numbers = Vec::with_capacity(count);
        let mut current = initial as i128;
        while numbers.len() < count {
            for _ in 0..repeat {
                numbers.push(current);
                if numbers.len() >= count {
                    break;
                }
            }
            current = current.wrapping_add(increase as i128);
        }
        let format_number = |value: i128| -> String {
            let digits = match radix {
                16 if uppercase => format!("{:X}", value.unsigned_abs()),
                16 => format!("{:x}", value.unsigned_abs()),
                8 => format!("{:o}", value.unsigned_abs()),
                2 => format!("{:b}", value.unsigned_abs()),
                _ => format!("{}", value.unsigned_abs()),
            };
            if value < 0 {
                format!("-{digits}")
            } else {
                digits
            }
        };
        let min_width = numbers
            .iter()
            .map(|value| format_number(*value).len())
            .max()
            .unwrap_or(1);
        self.save_undo();
        let mut shift: isize = 0;
        let mut updated = Vec::with_capacity(count);
        let doc = self.active_document_mut();
        for ((start, end), value) in ordered.into_iter().zip(numbers) {
            let a = (start as isize + shift).max(0) as usize;
            let b = (end as isize + shift).max(a as isize) as usize;
            let text = format_number(value);
            // Upstream variedFormatNumber2String right-pads "none" leading
            // entries with spaces to the widest number width.
            let padded = match leading {
                1 => format!(
                    "{}{}",
                    "0".repeat(min_width.saturating_sub(text.len())),
                    text
                ),
                2 => format!(
                    "{}{}",
                    " ".repeat(min_width.saturating_sub(text.len())),
                    text
                ),
                _ => text,
            };
            doc.text.replace_range(a..b, &padded);
            shift += padded.len() as isize - (b - a) as isize;
            updated.push((a, a + padded.len()));
        }
        doc.dirty = true;
        (count, updated)
    }

    pub fn save_undo(&mut self) {
        self.selection_mark = None;
        self.undo
            .push(self.documents.iter().map(|d| d.text.clone()).collect());
        self.redo.clear();
    }
    pub fn undo(&mut self) {
        if let Some(snapshot) = self.undo.pop() {
            self.selection_mark = None;
            self.redo
                .push(self.documents.iter().map(|d| d.text.clone()).collect());
            for (d, text) in self.documents.iter_mut().zip(snapshot) {
                d.text = text;
                d.dirty = true;
            }
        }
    }
    pub fn redo(&mut self) {
        if let Some(snapshot) = self.redo.pop() {
            self.selection_mark = None;
            self.undo
                .push(self.documents.iter().map(|d| d.text.clone()).collect());
            for (d, text) in self.documents.iter_mut().zip(snapshot) {
                d.text = text;
                d.dirty = true;
            }
        }
    }
    pub fn replace_all(&mut self, query: &str, replacement: &str) -> usize {
        if query.is_empty() {
            return 0;
        }
        let count = self.active_document().text.matches(query).count();
        if count > 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = doc.text.replace(query, replacement);
            doc.dirty = true;
        }
        count
    }

    pub fn replace_all_insensitive(&mut self, query: &str, replacement: &str) -> usize {
        if query.is_empty() {
            return 0;
        }
        let needle = query.to_lowercase();
        let text = self.active_document().text.clone();
        let boundaries: Vec<usize> = text
            .char_indices()
            .map(|(index, _)| index)
            .chain(std::iter::once(text.len()))
            .collect();
        let query_chars = query.chars().count();
        let matches: Vec<(usize, usize)> = boundaries
            .windows(query_chars.saturating_add(1))
            .filter_map(|window| {
                let start = window[0];
                let end = *window.last().unwrap();
                (text[start..end].to_lowercase() == needle).then_some((start, end))
            })
            .collect();
        let count = matches.len();
        if count > 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            let mut out = String::with_capacity(doc.text.len());
            let mut cursor = 0;
            for (start, end) in matches {
                if start < cursor {
                    continue;
                }
                out.push_str(&doc.text[cursor..start]);
                out.push_str(replacement);
                cursor = end;
            }
            out.push_str(&doc.text[cursor..]);
            doc.text = out;
            doc.dirty = true;
        }
        count
    }

    pub fn replace_all_matching(
        &mut self,
        query: &str,
        replacement: &str,
        case_sensitive: bool,
        whole_word: bool,
    ) -> usize {
        let positions = self.find_all(query, case_sensitive, whole_word);
        if positions.is_empty() {
            return 0;
        }
        let query_chars = query.chars().count();
        let text = self.active_document().text.clone();
        let mut ranges = Vec::with_capacity(positions.len());
        for start in positions {
            let end = text[start..]
                .char_indices()
                .nth(query_chars)
                .map_or(text.len(), |(offset, _)| start + offset);
            ranges.push((start, end));
        }
        let count = ranges.len();
        self.save_undo();
        let mut output =
            String::with_capacity(text.len().saturating_add(
                count.saturating_mul(replacement.len().saturating_sub(query.len())),
            ));
        let mut cursor = 0;
        for (start, end) in ranges {
            output.push_str(&text[cursor..start]);
            output.push_str(replacement);
            cursor = end;
        }
        output.push_str(&text[cursor..]);
        let doc = self.active_document_mut();
        doc.text = output;
        doc.dirty = true;
        count
    }

    pub fn line_count(&self) -> usize {
        self.active_document().text.lines().count().max(1)
    }
    pub fn set_encoding(&mut self, encoding: &str) {
        self.active_document_mut().encoding = encoding.to_string();
    }
    pub fn line_range_offsets(&self, start_line: usize, end_line: usize) -> (usize, usize) {
        let text = &self.active_document().text;
        let start = text
            .lines()
            .take(start_line.saturating_sub(1))
            .map(|line| line.len() + 1)
            .sum();
        let end = text
            .lines()
            .take(end_line)
            .map(|line| line.len() + 1)
            .sum::<usize>()
            .min(text.len());
        (start, end)
    }

    pub fn foldable_line_ranges(&self) -> Vec<(usize, usize)> {
        let lines: Vec<&str> = self.active_document().text.lines().collect();
        let mut stack = Vec::new();
        let mut ranges = Vec::new();
        for (line, content) in lines.iter().enumerate() {
            if content.contains('{') {
                stack.push(line);
            }
            if content.contains('}') {
                if let Some(start) = stack.pop() {
                    if line > start {
                        ranges.push((start, line));
                    }
                }
            }
        }
        ranges
    }

    /// Fold headers with their last child line, matching Notepad++'s
    /// `SCI_GETFOLDLEVEL` header/child relationship for the brace fixture.
    pub fn fold_headers(&self) -> Vec<(usize, usize, usize)> {
        let ranges = self.foldable_line_ranges();
        ranges
            .iter()
            .map(|&(start, end)| {
                let depth = ranges
                    .iter()
                    .filter(|&&(other_start, other_end)| {
                        other_start < start && start <= other_end
                    })
                    .count()
                    + 1;
                (start, end, depth)
            })
            .collect()
    }

    pub fn line_index_at(&self, caret: usize) -> usize {
        let text = &self.active_document().text;
        text[..caret.min(text.len())]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
    }

    pub fn line_start_offset(&self, line: usize) -> usize {
        let text = &self.active_document().text;
        text.split_inclusive('\n')
            .take(line)
            .map(str::len)
            .sum::<usize>()
            .min(text.len())
    }

    pub fn toggle_bookmark_at(&mut self, caret: usize) -> (usize, bool) {
        let line = self.line_index_at(caret);
        let doc = self.active_document_mut();
        if let Some(index) = doc.bookmarks.iter().position(|bookmark| *bookmark == line) {
            doc.bookmarks.remove(index);
            (line, false)
        } else {
            doc.bookmarks.push(line);
            doc.bookmarks.sort_unstable();
            (line, true)
        }
    }

    /// Move to the next/previous bookmark with Notepad++ wrap-around
    /// (`bookmarkNext` scanning from line+1 / line-1 and retrying from the
    /// document edge).
    pub fn bookmark_step(&self, caret: usize, forward: bool) -> Option<usize> {
        let doc = self.active_document();
        if doc.bookmarks.is_empty() {
            return None;
        }
        let line = self.line_index_at(caret);
        let target = if forward {
            doc.bookmarks
                .iter()
                .copied()
                .find(|bookmark| *bookmark > line)
                .or_else(|| doc.bookmarks.first().copied())
        } else {
            doc.bookmarks
                .iter()
                .copied()
                .filter(|bookmark| *bookmark < line)
                .next_back()
                .or_else(|| doc.bookmarks.last().copied())
        }?;
        Some(self.line_start_offset(target))
    }

    /// Scintilla `SCI_BRACEMATCH`: the character before the caret has
    /// priority; otherwise the character at the caret is used. Only matching
    /// pairs `()`, `[]`, `{}`, `<>` are counted, ignoring nesting of other
    /// pair types, matching `Document::BraceMatch`.
    pub fn matching_brace_byte(&self, caret: usize) -> Option<(usize, usize)> {
        let bytes = self.active_document().text.as_bytes();
        let caret = caret.min(bytes.len());
        let pair = |ch: u8| match ch {
            b'(' => Some((b'(', b')', 1isize)),
            b')' => Some((b')', b'(', -1)),
            b'[' => Some((b'[', b']', 1)),
            b']' => Some((b']', b'[', -1)),
            b'{' => Some((b'{', b'}', 1)),
            b'}' => Some((b'}', b'{', -1)),
            b'<' => Some((b'<', b'>', 1)),
            b'>' => Some((b'>', b'<', -1)),
            _ => None,
        };
        let position = if caret > 0 && pair(bytes[caret - 1]).is_some() {
            caret - 1
        } else if caret < bytes.len() && pair(bytes[caret]).is_some() {
            caret
        } else {
            return None;
        };
        let (open, close, direction) = pair(bytes[position])?;
        let mut depth = 1isize;
        let mut index = position as isize + direction;
        while index >= 0 && (index as usize) < bytes.len() {
            let ch = bytes[index as usize];
            if ch == open || ch == close {
                depth += if ch == open { 1 } else { -1 };
                if depth == 0 {
                    return Some((position, index as usize));
                }
            }
            index += direction;
        }
        None
    }

    /// Ctrl+B: move the caret to the matching brace.
    pub fn goto_matching_brace(&self, caret: usize) -> Option<usize> {
        self.matching_brace_byte(caret).map(|(_, opposite)| opposite)
    }

    /// Ctrl+Alt+B: select both braces inclusively.
    pub fn select_matching_braces(&self, caret: usize) -> Option<(usize, usize)> {
        self.matching_brace_byte(caret).map(|(at, opposite)| {
            let start = at.min(opposite);
            let end = at.max(opposite) + 1;
            (start, end)
        })
    }

    pub fn fold_all(&mut self) -> usize {
        let headers: Vec<usize> = self.fold_headers().into_iter().map(|(start, _, _)| start).collect();
        let doc = self.active_document_mut();
        doc.folded_headers = headers.iter().copied().collect();
        headers.len()
    }

    pub fn unfold_all(&mut self) -> usize {
        let count = self.active_document().folded_headers.len();
        self.active_document_mut().folded_headers.clear();
        count
    }

    pub fn header_containing(&self, line: usize) -> Option<usize> {
        let headers = self.fold_headers();
        headers
            .iter()
            .filter(|&&(start, end, _)| start <= line && line <= end)
            .max_by_key(|&&(start, _, _)| start)
            .map(|&(start, _, _)| start)
    }

    /// Ctrl+Alt+F: collapse the fold header for the caret line (or its
    /// enclosing header).
    pub fn fold_at(&mut self, caret: usize) -> Option<usize> {
        let line = self.line_index_at(caret);
        let header = self.header_containing(line)?;
        self.active_document_mut().folded_headers.insert(header);
        Some(header)
    }

    /// Ctrl+Alt+Shift+F: expand the fold header for the caret line.
    pub fn unfold_at(&mut self, caret: usize) -> Option<usize> {
        let line = self.line_index_at(caret);
        let header = self.header_containing(line)?;
        self.active_document_mut().folded_headers.remove(&header);
        Some(header)
    }

    /// Fold/unfold all headers at a one-based nesting depth.
    pub fn fold_level(&mut self, level: usize, collapse: bool) -> usize {
        let headers: Vec<(usize, usize)> = self
            .fold_headers()
            .into_iter()
            .filter(|&(_, _, depth)| depth == level)
            .map(|(start, end, _)| (start, end))
            .collect();
        let mut count = 0usize;
        for (start, _) in headers {
            if collapse {
                self.active_document_mut().folded_headers.insert(start);
                count += 1;
            } else {
                self.active_document_mut().folded_headers.remove(&start);
                count += 1;
            }
        }
        count
    }

    pub fn line_is_hidden(&self, line: usize, folded: &HashSet<usize>) -> bool {
        self.fold_headers().iter().any(|&(start, end, _)| {
            folded.contains(&start) && line > start && line <= end
        })
    }

    pub fn select_document(&mut self, index: usize) -> bool {
        if index < self.documents.len() {
            self.active = index;
            true
        } else if self.documents.len() > 1 {
            self.active = self.documents.len() - 1;
            true
        } else {
            false
        }
    }

    pub fn step_document(&mut self, forward: bool) -> bool {
        if self.documents.len() <= 1 {
            return false;
        }
        self.active = if forward {
            (self.active + 1) % self.documents.len()
        } else {
            (self.active + self.documents.len() - 1) % self.documents.len()
        };
        true
    }

    /// Ctrl+Shift+Next / Ctrl+Shift+Prior: swap the active tab with its
    /// neighbor and keep it active, as `IDM_VIEW_TAB_MOVEFORWARD/BACKWARD`.
    pub fn move_active_tab(&mut self, forward: bool) -> bool {
        let current = self.active;
        let target = if forward {
            if current + 1 >= self.documents.len() {
                return false;
            }
            current + 1
        } else {
            if current == 0 {
                return false;
            }
            current - 1
        };
        self.documents.swap(current, target);
        self.active = target;
        true
    }

    /// Close every document and leave one empty untitled tab
    /// (`IDM_FILE_CLOSEALL`).
    pub fn close_all_documents(&mut self) {
        self.selection_mark = None;
        self.column_mark = None;
        self.undo.clear();
        self.redo.clear();
        self.documents.clear();
        self.documents.push(Document::new("Untitled"));
        self.active = 0;
    }

    /// Reload the active document from its file, preserving the caret when
    /// still valid (`IDM_FILE_RELOAD`).
    pub fn reload_active_document(&mut self, caret: usize) -> io::Result<bool> {
        let Some(path) = self.active_document().path.clone() else {
            return Ok(false);
        };
        let mut fresh = Document::open(path)?;
        fresh.language = self.active_document().language;
        self.save_undo();
        let doc = self.active_document_mut();
        *doc = fresh;
        doc.dirty = false;
        let caret = caret.min(doc.text.len());
        self.selection_mark = Some((caret, caret));
        Ok(true)
    }

    pub fn copy_selection(&self, anchor: usize, caret: usize) -> Option<&str> {
        if anchor == caret {
            return None;
        }
        self.active_document()
            .text
            .get(anchor.min(caret)..anchor.max(caret))
    }

    pub fn cut_selection(&mut self, anchor: usize, caret: usize) -> Option<String> {
        let clipboard = self.copy_selection(anchor, caret)?.to_owned();
        let range = anchor.min(caret)..anchor.max(caret);
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(range, "");
        doc.dirty = true;
        Some(clipboard)
    }

    pub fn paste_selection(
        &mut self,
        anchor: usize,
        caret: usize,
        clipboard: &str,
    ) -> Option<usize> {
        let start = anchor.min(caret);
        let end = anchor.max(caret);
        if clipboard.is_empty() || self.active_document().text.get(start..end).is_none() {
            return None;
        }
        self.replace_selections(&mut [(start, end)], clipboard);
        Some(start + clipboard.len())
    }

    /// Current word under or immediately before `caret` (used by commands
    /// 42073 `OPENASFILE`, 42074 `OPENINFOLDER`, 42075 and 42082).
    pub fn word_at(&self, caret: usize) -> Option<(String, (usize, usize))> {
        let text = &self.active_document().text;
        let mut caret = caret.min(text.len());
        while caret > 0 && !text.is_char_boundary(caret) {
            caret -= 1;
        }
        let is_word = |ch: char| {
            ch.is_alphanumeric()
                || ch == '_'
                || ch == '-'
                || ch == '.'
                || ch == '/'
                || ch == '\\'
                || ch == ':'
        };
        let mut start = caret;
        while start > 0 {
            let Some((index, ch)) = text[..start].char_indices().next_back() else {
                break;
            };
            if is_word(ch) {
                start = index;
            } else {
                break;
            }
        }
        let mut end = caret;
        while end < text.len() {
            let ch = text[end..].chars().next()?;
            if is_word(ch) {
                end += ch.len_utf8();
            } else {
                break;
            }
        }
        if start == end {
            return None;
        }
        Some((text[start..end].to_owned(), (start, end)))
    }

    /// Resolve a possibly relative path found under the caret against the
    /// active document's directory (commands 42073/42074).
    pub fn resolve_word_path(&self, caret: usize) -> Option<PathBuf> {
        let (word, _) = self.word_at(caret)?;
        let candidate = PathBuf::from(&word);
        if candidate.is_absolute() {
            return Some(candidate);
        }
        let base = match self
            .active_document()
            .path
            .as_deref()
            .and_then(Path::parent)
        {
            Some(parent) => parent.to_path_buf(),
            None => std::env::current_dir().ok()?,
        };
        Some(base.join(candidate))
    }

    /// True when the path under the caret exists and can be opened as a file
    /// (42073 checks file existence before launching the associated app).
    pub fn open_as_file_target(&self, caret: usize) -> Option<PathBuf> {
        let path = self.resolve_word_path(caret)?;
        path.is_file().then_some(path)
    }

    /// Path under the caret for opening its containing folder (42074); even a
    /// non-existent final component is allowed, matching Notepad++.
    pub fn open_in_folder_target(&self, caret: usize) -> Option<PathBuf> {
        self.resolve_word_path(caret)
    }

    /// Tip text displayed by command 42037 `COLUMNMODETIP`.
    pub fn column_mode_tip() -> &'static str {
        "There are 3 ways to switch to column-select mode:\r\n\r\n1. (Keyboard and Mouse)  Hold Alt while left-click dragging\r\n\r\n2. (Keyboard only)  Hold Alt+Shift while using arrow keys\r\n\r\n3. (Keyboard or Mouse)\r\n      Put caret at desired start of column block position, then\r\n       execute \"Begin/End Select in Column Mode\" command;\r\n      Move caret to desired end of column block position, then\r\n       execute \"Begin/End Select in Column Mode\" command again\r\n"
    }

    /// Cycle the configured search engine (42076 `CHANGESEARCHENGINE`).
    pub fn cycle_search_engine(&mut self) -> &str {
        const ENGINES: [&str; 6] = [
            "google",
            "duckduckgo",
            "stackoverflow",
            "yahoo",
            "bing",
            "custom",
        ];
        let current = self.search_engine.to_ascii_lowercase();
        let next = ENGINES
            .iter()
            .position(|engine| *engine == current)
            .map_or(0, |index| (index + 1) % ENGINES.len());
        self.search_engine = ENGINES[next].to_string();
        &self.search_engine
    }

    /// Return the 256 character-panel entries (values 0..255 of the active
    /// codepage) used by command 42051 `CHAR_PANEL`. Notepad++ builds a
    /// 256-row list for the document codepage, not the full Unicode BMP; the
    /// default Windows-1252 table is used here.
    pub fn char_panel_entries() -> Vec<char> {
        (0u16..=255)
            .map(|value| {
                let byte = [value as u8];
                WINDOWS_1252
                    .decode_without_bom_handling(&byte)
                    .0
                    .chars()
                    .next()
                    .unwrap_or(char::REPLACEMENT_CHARACTER)
            })
            .collect()
    }

    /// Insert a character-panel entry (42051 double-click/Enter) replacing
    /// the selection in one undo step.
    pub fn insert_char_panel_entry(
        &mut self,
        anchor: usize,
        caret: usize,
        value: char,
    ) -> Option<usize> {
        self.replace_selections(&mut [(anchor, caret)], &value.to_string());
        Some(anchor.min(caret) + value.len_utf8())
    }

    /// Apply a clipboard-history entry (42052 double-click) as one undo step.
    /// Binary entries use their recorded byte length; text entries insert the
    /// UTF-8 text.
    pub fn paste_clipboard_history_entry(
        &mut self,
        anchor: usize,
        caret: usize,
        entry: &ClipboardHistoryEntry,
    ) -> Option<usize> {
        match entry {
            ClipboardHistoryEntry::Text(text) => {
                if text.is_empty() {
                    return None;
                }
                self.paste_selection(anchor, caret, text)
            }
            ClipboardHistoryEntry::Binary(bytes) => {
                self.paste_selection_binary(anchor, caret, bytes, Some(bytes.len()))
            }
        }
    }

    /// Record Notepad++ clipboard-history data: `CF_UNICODETEXT` text or the
    /// internal binary format (`CF_TEXT` + `CF_NPPTEXTLEN`). Newest-first,
    /// unique by exact data; existing entries move to the front.
    pub fn record_clipboard_history(history: &mut Vec<ClipboardHistoryEntry>, entry: ClipboardHistoryEntry) {
        if entry.is_empty() {
            return;
        }
        if let Some(position) = history.iter().position(|existing| existing == &entry) {
            if position == 0 {
                return;
            }
            history.remove(position);
        }
        history.insert(0, entry);
    }

    /// Record a clipboard entry into the in-memory clipboard history (command
    /// 42052 `CLIPBOARDHISTORY_PANEL`). History keeps the most recent unique
    /// entries, newest first, bounded by `limit`.
    pub fn push_clipboard_history(history: &mut Vec<String>, text: &str, limit: usize) {
        if text.is_empty() || limit == 0 {
            return;
        }
        history.retain(|entry| entry != text);
        history.insert(0, text.to_owned());
        history.truncate(limit);
    }

    /// Return the identifier prefix immediately before `caret` and its byte
    /// start, used by autocomplete commands 50000/50001/50006.
    pub fn word_prefix_at(&self, caret: usize) -> (usize, &str) {
        let text = &self.active_document().text;
        let mut caret = caret.min(text.len());
        while caret > 0 && !text.is_char_boundary(caret) {
            caret -= 1;
        }
        let mut start = caret;
        while start > 0 {
            let Some((index, ch)) = text[..start].char_indices().next_back() else {
                break;
            };
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                start = index;
            } else {
                break;
            }
        }
        (start, &text[start..caret])
    }

    /// Completion candidates for the word prefix at `caret` (commands 50000
    /// word list / 50001 current-file words). Candidates are unique, sorted,
    /// and exclude the exact full word; at least one character is required
    /// like Notepad++'s `AutoCompletion` behavior. The full-word exclusion
    /// compares case-insensitively for non-Plain documents.
    pub fn autocomplete_candidates(&self, caret: usize, current_file_only: bool) -> Vec<String> {
        let text = &self.active_document().text;
        let caret = caret.min(text.len());
        let (start, prefix) = self.word_prefix_at(caret);
        if prefix.is_empty() {
            return Vec::new();
        }
        let plain = self.active_language() == Language::Plain;
        if prefix.chars().all(|ch| ch.is_ascii_digit()) {
            return Vec::new();
        }
        let end = {
            let mut end = caret;
            while end < text.len() {
                let Some(ch) = text[end..].chars().next() else {
                    break;
                };
                if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                    end += ch.len_utf8();
                } else {
                    break;
                }
            }
            end
        };
        let full_word = &text[start..end];
        let mut words = std::collections::BTreeSet::new();
        for word in text.split(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '-')) {
            if word.is_empty() || word == full_word {
                continue;
            }
            let matched = if plain {
                word.starts_with(prefix)
            } else {
                word.to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
            };
            if matched {
                words.insert(word.to_string());
            }
        }
        if !current_file_only {
            if let Some(config) = self.autocomplete_config() {
                for item in config.sorted_keywords() {
                    if item.name != full_word && config.match_prefix(&item.name, prefix) {
                        words.insert(item.name);
                    }
                }
            }
        }
        words.into_iter().collect()
    }

    /// Path completion candidates at the caret (command 50006). `directory`
    /// supplies the base directory; results are basenames matching the partial
    /// path text after the last separator.
    pub fn path_completion_candidates(&self, caret: usize, directory: &Path) -> Vec<String> {
        let text = &self.active_document().text;
        let caret = caret.min(text.len());
        let start = text[..caret]
            .rfind(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | '('))
            .map_or(0, |index| index + 1);
        let fragment = &text[start..caret];
        let (base, prefix) = match fragment.rfind(['/', '\\']) {
            Some(index) => {
                let dir_part = &fragment[..index];
                (directory.join(dir_part), &fragment[index + 1..])
            }
            None => (directory.to_path_buf(), fragment),
        };
        let Ok(entries) = std::fs::read_dir(base) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.starts_with(prefix))
            .collect();
        names.sort();
        names
    }

    /// Build the Notepad++ `IDM_EDIT_AUTOCOMPLETE` (`autocFunc`) list from the
    /// active language's `autoCompletion/<lang>.xml`. The list is unfiltered
    /// and sorted per the XML `ignoreCase` setting, like `_keyWords`.
    pub fn api_completion_list(&self, caret: usize) -> Option<CompletionList> {
        let config = self.autocomplete_config()?;
        let text = &self.active_document().text;
        let caret = caret.min(text.len());
        let prefix = self.word_prefix_at(caret).1;
        if prefix.is_empty() {
            return None;
        }
        let max_len = config.max_keyword_len();
        let prefix_len = prefix.chars().count();
        if prefix_len >= max_len {
            return None;
        }
        let (list_text, items) = config.api_completion_list();
        let names: Vec<String> = items.into_iter().map(|item| item.name).collect();
        let mut completion = CompletionList::from_items(
            names,
            prefix,
            caret,
            prefix_len,
            ' ',
            config.ignore_case,
        );
        if completion.selected_index.is_none() {
            return None;
        }
        completion.list_text = list_text;
        completion.type_separator = '\u{1e}';
        Some(completion)
    }

    /// Build the `IDM_EDIT_AUTOCOMPLETE_CURRENTFILE` (`autocWord`) list from
    /// the active document. Matching is case-insensitive unless the document
    /// is Plain Text, the current full word is excluded and all-digit prefixes
    /// are skipped when `ignoreNumbers` is set.
    pub fn current_file_completion_list(&self, caret: usize) -> Option<CompletionList> {
        let text = &self.active_document().text;
        let caret = caret.min(text.len());
        let (start, prefix) = self.word_prefix_at(caret);
        if prefix.is_empty() {
            return None;
        }
        let plain = self.active_language() == Language::Plain;
        let ignore_case = self
            .autocomplete_config()
            .map(|config| config.ignore_case)
            .unwrap_or(true);
        if prefix.chars().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        let end = {
            let mut end = caret;
            while end < text.len() {
                let ch = text[end..].chars().next()?;
                if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                    end += ch.len_utf8();
                } else {
                    break;
                }
            }
            end
        };
        let full_word = &text[start..end];
        let mut words: Vec<String> = Vec::new();
        let bytes = text.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let ch = text[index..].chars().next()?;
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                let word_start = index;
                index += ch.len_utf8();
                while index < bytes.len() {
                    let next = text[index..].chars().next()?;
                    if next.is_alphanumeric() || next == '_' || next == '-' {
                        index += next.len_utf8();
                    } else {
                        break;
                    }
                }
                let word = &text[word_start..index];
                let matched = if plain || !ignore_case {
                    word.starts_with(prefix)
                } else {
                    word.to_ascii_lowercase()
                        .starts_with(&prefix.to_ascii_lowercase())
                };
                if matched && word != full_word && !words.iter().any(|entry| entry == word) {
                    words.push(word.to_string());
                }
            } else {
                index += ch.len_utf8();
            }
        }
        if words.is_empty() {
            return None;
        }
        if ignore_case {
            words.sort_by_key(|word| word.to_ascii_uppercase());
        } else {
            words.sort();
        }
        let mut completion = CompletionList::from_items(
            words,
            prefix,
            caret,
            prefix.chars().count(),
            ' ',
            ignore_case,
        );
        if completion.selected_index.is_none() {
            return None;
        }
        completion.case_insensitive_behaviour = completion.ignore_case;
        Some(completion)
    }

    /// Build the `IDM_EDIT_AUTOCOMPLETE_PATH` list. Returns `None` when the
    /// path fragment is not a drive-letter path or the directory cannot be
    /// enumerated.
    pub fn path_completion_list(&self, caret: usize) -> Option<CompletionList> {
        let text = &self.active_document().text;
        let (raw_len, entries) = crate::auto_completion::path_completion(text, caret);
        if raw_len == 0 || entries.is_empty() {
            return None;
        }
        let mut list = CompletionList::from_items(entries, "", caret, raw_len, '\n', true);
        list.selected_index = Some(0);
        list.selected_text = list.items.first().cloned();
        Some(list)
    }

    /// Parse the caret line into an XML-function call context (50002).
    pub fn api_function_context(&self, caret: usize) -> Option<FunctionCallContext> {
        let config = self.autocomplete_config()?;
        let text = &self.active_document().text;
        let caret = caret.min(text.len());
        let line_start = text[..caret].rfind('\n').map_or(0, |index| index + 1);
        config.function_context_at(&text[line_start..caret], caret)
    }

    /// Replace the identifier prefix at `caret` with `candidate` in one undo
    /// step and return the new caret position.
    pub fn accept_completion(&mut self, caret: usize, candidate: &str) -> Option<usize> {
        let (start, prefix) = self.word_prefix_at(caret);
        if prefix.is_empty() || candidate.len() <= prefix.len() {
            return None;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text
            .replace_range(start..caret.min(doc.text.len()), candidate);
        doc.dirty = true;
        Some(start + candidate.len())
    }

    /// Build function call tips from declarations in the active document
    /// (`name(param, ...)` or `fn name(...)`), used by commands 50002/50010/50011.
    pub fn function_call_tips(&self, caret: usize) -> Vec<String> {
        let text = &self.active_document().text;
        let (_, prefix) = self.word_prefix_at(caret);
        let needle = if prefix.is_empty() {
            text[..caret.min(text.len())]
                .chars()
                .next_back()
                .filter(|ch| *ch == '(')
                .map(|_| "")
        } else {
            Some(prefix)
        };
        let Some(needle) = needle else {
            return Vec::new();
        };
        let mut tips = Vec::new();
        let mut offset = 0;
        while let Some(relative) = text[offset..].find('(') {
            let open = offset + relative;
            let before = text[..open].trim_end();
            let name_start = before
                .rfind(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
                .map_or(0, |index| index + 1);
            let name = &before[name_start..];
            if needle.is_empty() || name.ends_with(needle) {
                if let Some(close_relative) = text[open..].find(')') {
                    let signature = &text[name_start..open + close_relative + 1];
                    if !signature.contains('\n') && !tips.iter().any(|tip| tip == signature) {
                        tips.push(signature.to_string());
                    }
                }
            }
            offset = open + 1;
        }
        tips
    }

    /// Start or restart the function call tip selection at `caret` (50002).
    /// Prefers the active language's `autoCompletion/<lang>.xml` function
    /// overloads (as Notepad++ does); falls back to document declarations.
    pub fn start_call_tip(&mut self, caret: usize) -> Option<String> {
        if let Some(context) = self.api_function_context(caret) {
            let tip = context.call_tip();
            self.call_tip_context = Some(context);
            self.call_tips = vec![tip.text.clone()];
            self.call_tip_index = 0;
            return Some(tip.text);
        }
        self.call_tip_context = None;
        self.call_tips = self.function_call_tips(caret);
        self.call_tip_index = 0;
        self.call_tips.first().cloned()
    }

    /// Full active Scintilla calltip payload for the XML-based function tip.
    pub fn active_call_tip(&self) -> Option<CallTip> {
        self.call_tip_context.as_ref().map(|context| context.call_tip())
    }

    /// Adjust the active overload selection using `SCI_CALLTIPSETHLT`-style
    /// payloads from 50010/50011. Returns the new tip text.
    pub fn cycle_function_call_tip(&mut self, next: bool) -> Option<String> {
        let context = self.call_tip_context.as_mut()?;
        let tip = if next {
            context.next()
        } else {
            context.previous()
        };
        self.call_tips = vec![tip.text.clone()];
        Some(tip.text)
    }

    /// Move to the previous/next call tip (50010/50011), wrapping around.
    /// Uses the XML overload list when a function context is active.
    pub fn cycle_call_tip(&mut self, next: bool) -> Option<String> {
        if self.call_tip_context.is_some() {
            return self.cycle_function_call_tip(next);
        }
        if self.call_tips.is_empty() {
            return None;
        }
        let len = self.call_tips.len();
        self.call_tip_index = if next {
            (self.call_tip_index + 1) % len
        } else {
            (self.call_tip_index + len - 1) % len
        };
        self.call_tips.get(self.call_tip_index).cloned()
    }

    /// Return the byte range of the URL under or immediately before `caret`
    /// (command 42082 `COPY_LINK`). Ports Notepad++ `isUrl` / `scanToUrlStart`
    /// / `scanToUrlEnd` including the default custom URI schemes and trailing
    /// punctuation trimming for enclosed URLs.
    pub fn url_at(&self, caret: usize) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let mut caret = caret.min(text.len());
        while caret > 0 && !text.is_char_boundary(caret) {
            caret -= 1;
        }
        const DEFAULT_SCHEMES: &str = "svn:// cvs:// git:// imap:// irc:// irc6:// ircs:// ldap:// ldaps:// news: telnet:// gopher:// ssh:// sftp:// smb:// skype: snmp:// spotify: steam:// sms: slack:// chrome:// bitcoin:";
        let schemes = format!("ftp:// http:// https:// mailto: file:// {DEFAULT_SCHEMES} ");
        let scheme_list: Vec<&str> = schemes.split_whitespace().collect();
        let starts = |ch: char| ch.is_ascii_alphabetic();
        let delimiter = |ch: char| !(ch.is_ascii_digit() || ch.is_ascii_alphabetic() || ch == '_');
        let is_url_text = |ch: char| -> bool {
            if ch as u32 <= 0x20 {
                return false;
            }
            !matches!(ch, '"' | '#' | '<' | '>' | '{' | '}' | '?' | '\u{7f}')
        };
        let is_query_delimiter = |ch: char| matches!(ch, '&' | '+' | '=' | ';');
        let chars: Vec<char> = text.chars().collect();
        let mut index_of = vec![0usize; chars.len() + 1];
        let mut byte = 0;
        for (index, ch) in chars.iter().enumerate() {
            index_of[index] = byte;
            byte += ch.len_utf8();
        }
        index_of[chars.len()] = text.len();
        let caret_char = text[..caret].chars().count();
        let len = chars.len();

        let candidate_at = |start: usize| -> Option<(usize, usize)> {
            let mut p = start;
            let mut p0 = start;
            let mut in_scheme = false;
            let mut found: Option<(usize, usize)> = None;
            while p < len {
                if !in_scheme {
                    if starts(chars[p]) && (p == 0 || delimiter(chars[p - 1])) {
                        p0 = p;
                        in_scheme = true;
                    }
                } else if chars[p] == ':' {
                    let remaining = len - p0;
                    let candidate: String = chars[p0..len].iter().collect();
                    let matched = scheme_list.iter().any(|scheme| {
                        scheme.len() <= remaining
                            && candidate
                                .get(..scheme.len())
                                .map(|prefix| prefix.eq_ignore_ascii_case(scheme))
                                .unwrap_or(false)
                    });
                    if matched {
                        found = Some((p - p0 + 1, p0));
                        break;
                    }
                    if !starts(chars[p]) {
                        in_scheme = false;
                    }
                } else if !starts(chars[p]) {
                    in_scheme = false;
                }
                p += 1;
            }
            let (scheme_len, scheme_start) = found?;
            if scheme_start != start {
                return None;
            }
            let mut p = start + scheme_len;
            let mut quote = '\0';
            let mut state = 0u8;
            let mut url_end = len;
            while p < len {
                let ch = chars[p];
                match state {
                    0 => {
                        if ch == '?' {
                            state = 1;
                        } else if ch == '#' {
                            state = 5;
                        } else if !is_url_text(ch) {
                            url_end = p;
                            break;
                        }
                    }
                    1 => {
                        if ch == '#' {
                            state = 5;
                        } else if is_query_delimiter(ch) {
                            state = 2;
                        } else if !is_url_text(ch) {
                            url_end = p;
                            break;
                        }
                    }
                    2 => {
                        if matches!(ch, '\'' | '"' | '`') {
                            quote = ch;
                            state = 3;
                        } else if ch == '(' {
                            quote = ')';
                            state = 3;
                        } else if ch == '[' {
                            quote = ']';
                            state = 3;
                        } else if ch == '{' {
                            quote = '}';
                            state = 3;
                        } else if is_url_text(ch) {
                            state = 1;
                        } else {
                            url_end = p;
                            break;
                        }
                    }
                    3 => {
                        if ch < ' ' {
                            url_end = p;
                            break;
                        }
                        if ch == quote {
                            state = 4;
                        }
                    }
                    4 => {
                        if is_query_delimiter(ch) {
                            state = 2;
                        } else {
                            url_end = p;
                            break;
                        }
                    }
                    _ => {
                        if ch != '?' && !is_url_text(ch) {
                            url_end = p;
                            break;
                        }
                    }
                }
                p += 1;
            }
            if url_end <= start + scheme_len {
                return None;
            }
            if caret_char < start || caret_char > url_end {
                return None;
            }
            let mut end_char = url_end;
            let enclosed =
                (start > 0 && chars[start - 1] == '\'' && chars[end_char - 1] == '\'')
                    || (start > 0 && chars[start - 1] == '`' && chars[end_char - 1] == '`');
            if enclosed {
                end_char -= 1;
            }
            loop {
                if end_char <= 1 {
                    break;
                }
                let last = chars[end_char - 1];
                if ".,:;?!#".contains(last) {
                    end_char -= 1;
                    continue;
                }
                let pair = match last {
                    ')' => Some('('),
                    ']' => Some('['),
                    _ => None,
                };
                if let Some(opening) = pair {
                    let mut count = 0i32;
                    let mut balanced = true;
                    for j in (start..end_char - 1).rev() {
                        if chars[j] == last {
                            count += 1;
                        }
                        if chars[j] == opening {
                            if count > 0 {
                                count -= 1;
                            } else {
                                balanced = false;
                                break;
                            }
                        }
                    }
                    if count == 0 && balanced {
                        end_char -= 1;
                        continue;
                    }
                }
                break;
            }
            let candidate: String = chars[start..end_char].iter().collect();
            if candidate.len() <= scheme_len {
                return None;
            }
            let host_part = &candidate[scheme_len..];
            if host_part.is_empty() || host_part.chars().all(|ch| ch == '/') {
                return None;
            }
            Some((index_of[start], index_of[end_char]))
        };

        let mut start = 0usize;
        while start <= caret_char && start < len {
            if let Some((start_byte, end_byte)) = candidate_at(start) {
                return Some((start_byte, end_byte));
            }
            start += 1;
        }
        None
    }

    /// Copy the URL at the caret (42082). Returns the copied URL and its byte
    /// range; the buffer and caret are left unchanged, matching Notepad++.
    pub fn copy_link(&self, caret: usize) -> Option<(String, (usize, usize))> {
        let (start, end) = self.url_at(caret)?;
        let url = self.active_document().text[start..end].to_owned();
        Some((url, (start, end)))
    }

    /// Build the search-engine URL used by `SEARCHONINTERNET` (42075) from a
    /// target word. Supports the same engines as Notepad++ preferences.
    pub fn search_url(engine: &str, custom: Option<&str>, word: &str) -> String {
        let choice = engine.to_ascii_lowercase();
        let mut template = match choice.as_str() {
            "duckduckgo" | "bing" => "https://duckduckgo.com/?q=$(CURRENT_WORD)".to_string(),
            "yahoo" => "https://search.yahoo.com/search?q=$(CURRENT_WORD)".to_string(),
            "stackoverflow" => "https://stackoverflow.com/search?q=$(CURRENT_WORD)".to_string(),
            "custom" => custom
                .unwrap_or("")
                .chars()
                .filter(|ch| !ch.is_whitespace())
                .collect::<String>(),
            _ => "https://www.google.com/search?q=$(CURRENT_WORD)".to_string(),
        };
        if template.is_empty()
            || !(template.starts_with("http://") || template.starts_with("https://"))
        {
            template = "https://www.google.com/search?q=$(CURRENT_WORD)".to_string();
        }
        template.replace("$(CURRENT_WORD)", &encode_query_component(word))
    }

    /// Paste clipboard HTML or RTF text over the selection (42038/42039).
    /// Notepad++ reads the registered CF_HTML / CF_RTF payload and inserts it
    /// verbatim; callers supply that payload here.
    pub fn paste_formatted(
        &mut self,
        anchor: usize,
        caret: usize,
        format: &str,
        payload: &str,
    ) -> Option<usize> {
        if !matches!(format, "html" | "rtf") {
            return None;
        }
        self.paste_selection(anchor, caret, payload)
    }

    /// Binary copy (command 42002-adjacent 42048): return selected bytes as a
    /// NUL-terminated multibyte payload, matching Notepad++ `CF_TEXT` plus the
    /// trailing zero terminator. Untitled/selection-less documents yield `None`.
    pub fn copy_selection_binary(&self, anchor: usize, caret: usize) -> Option<Vec<u8>> {
        let selected = self.copy_selection(anchor, caret)?;
        let mut payload = selected.as_bytes().to_vec();
        payload.push(0);
        Some(payload)
    }

    /// Binary cut (42049): copy the NUL-terminated selection payload and erase
    /// the selection in one undo step.
    pub fn cut_selection_binary(&mut self, anchor: usize, caret: usize) -> Option<Vec<u8>> {
        let payload = self.copy_selection_binary(anchor, caret)?;
        self.cut_selection(anchor, caret)?;
        Some(payload)
    }

    /// Binary paste (42050): insert raw clipboard bytes up to the recorded
    /// length (or the first NUL when no length is given), allowing embedded
    /// NUL characters that ordinary UNICODE paste would truncate.
    pub fn paste_selection_binary(
        &mut self,
        anchor: usize,
        caret: usize,
        payload: &[u8],
        recorded_length: Option<usize>,
    ) -> Option<usize> {
        let length = match recorded_length {
            Some(length) => length.min(payload.len()),
            None => payload
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(payload.len()),
        };
        let start = anchor.min(caret);
        let end = anchor.max(caret);
        let text = &self.active_document().text;
        text.get(start..end)?;
        let inserted = String::from_utf8_lossy(&payload[..length]).into_owned();
        self.replace_selections(&mut [(start, end)], &inserted);
        Some(start + inserted.len())
    }

    pub fn delete_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut ranges: Vec<(usize, usize)> = cursors
            .positions
            .iter()
            .map(|(a, b)| {
                if a != b {
                    ((*a).min(*b), (*a).max(*b))
                } else {
                    let end = (*a).min(text.len());
                    let width = text[end..].chars().next().map_or(0, char::len_utf8);
                    (end, (end + width).min(text.len()))
                }
            })
            .collect();
        let count = ranges.iter().filter(|(a, b)| b > a).count();
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges.into_iter().map(|(a, _)| (a, a)).collect();
        count
    }

    pub fn backspace_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut ranges = Vec::new();
        for (anchor, position) in &cursors.positions {
            if anchor != position {
                ranges.push(((*anchor).min(*position), (*anchor).max(*position)));
            } else {
                let end = (*position).min(text.len());
                let start = text[..end]
                    .char_indices()
                    .next_back()
                    .map_or(end, |(i, _)| i);
                ranges.push((start, end));
            }
        }
        let count = ranges.iter().filter(|(a, b)| b > a).count();
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges.into_iter().map(|(a, _)| (a, a)).collect();
        count
    }

    pub fn delete_word_backward(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut ranges = Vec::new();
        for (anchor, position) in &cursors.positions {
            if anchor != position {
                ranges.push(((*anchor).min(*position), (*anchor).max(*position)));
                continue;
            }
            let end = (*position).min(text.len());
            let mut start = end;
            while start > 0 {
                let (index, ch) = text[..start].char_indices().next_back().unwrap();
                if ch.is_alphanumeric() || ch == '_' {
                    start = index;
                } else {
                    break;
                }
            }
            while start > 0 {
                let (index, ch) = text[..start].char_indices().next_back().unwrap();
                if ch.is_whitespace() {
                    start = index;
                } else {
                    break;
                }
            }
            ranges.push((start, end));
        }
        let count = ranges.iter().filter(|(start, end)| end > start).count();
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges
            .into_iter()
            .map(|(start, _)| (start, start))
            .collect();
        count
    }

    pub fn delete_word_forward(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut ranges = Vec::new();
        for (anchor, position) in &cursors.positions {
            if anchor != position {
                ranges.push(((*anchor).min(*position), (*anchor).max(*position)));
                continue;
            }
            let start = (*position).min(text.len());
            let mut end = start;
            while end < text.len() {
                let (index, ch) = text[end..].char_indices().next().unwrap();
                if ch.is_alphanumeric() || ch == '_' {
                    end += index + ch.len_utf8();
                } else {
                    break;
                }
            }
            while end < text.len() {
                let (index, ch) = text[end..].char_indices().next().unwrap();
                if ch.is_whitespace() {
                    end += index + ch.len_utf8();
                } else {
                    break;
                }
            }
            ranges.push((start, end));
        }
        let count = ranges.iter().filter(|(start, end)| end > start).count();
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges
            .into_iter()
            .map(|(start, _)| (start, start))
            .collect();
        count
    }

    pub fn duplicate_lines_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let document = self.active_document();
        let text = &document.text;
        let newline = match document.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        let mut lines = Vec::new();
        for (_, position) in &cursors.positions {
            let mut position = (*position).min(text.len());
            if position > 0 && text.as_bytes().get(position - 1..=position) == Some(b"\r\n") {
                position -= 1;
            }
            let is_eol = |byte: &u8| matches!(byte, b'\r' | b'\n');
            let bytes = text.as_bytes();
            let start = bytes[..position]
                .iter()
                .rposition(is_eol)
                .map_or(0, |index| index + 1);
            let end = bytes[position..]
                .iter()
                .position(is_eol)
                .map_or(text.len(), |index| position + index);
            if !lines.contains(&(start, end)) {
                lines.push((start, end));
            }
        }
        if lines.is_empty() {
            return 0;
        }
        let count = lines.len();
        self.save_undo();
        lines.sort_unstable_by_key(|(_, end)| *end);
        let additions: Vec<(usize, usize)> = lines
            .iter()
            .map(|(start, end)| (*end, end - start + newline.len()))
            .collect();
        let doc = self.active_document_mut();
        for (start, end) in lines.into_iter().rev() {
            let value = format!("{newline}{}", &doc.text[start..end]);
            doc.text.insert_str(end, &value);
        }
        doc.dirty = true;
        for (anchor, position) in &mut cursors.positions {
            let old_anchor = *anchor;
            let old_position = *position;
            let shift: usize = additions
                .iter()
                .filter(|(end, _)| old_position >= *end)
                .map(|(_, length)| *length)
                .sum();
            let anchor_shift: usize = additions
                .iter()
                .filter(|(end, _)| old_anchor >= *end)
                .map(|(_, length)| *length)
                .sum();
            *position = old_position + shift;
            *anchor = old_anchor + anchor_shift;
        }
        count
    }

    pub fn delete_to_line_end(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let ranges: Vec<(usize, usize)> = cursors
            .positions
            .iter()
            .map(|(_, position)| {
                let start = (*position).min(text.len());
                let end = text[start..]
                    .find('\n')
                    .map_or(text.len(), |offset| start + offset);
                (start, end)
            })
            .collect();
        let count = ranges.iter().filter(|(start, end)| end > start).count();
        let mut ranges = ranges;
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges
            .into_iter()
            .map(|(start, _)| (start, start))
            .collect();
        count
    }

    pub fn delete_lines_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut ranges = Vec::new();
        for (_, position) in &cursors.positions {
            let position = (*position).min(text.len());
            let start = text[..position].rfind('\n').map_or(0, |index| index + 1);
            let end = text[position..]
                .find('\n')
                .map_or(text.len(), |index| position + index + 1);
            if !ranges.contains(&(start, end)) {
                ranges.push((start, end));
            }
        }
        let count = ranges.len();
        self.replace_selections(&mut ranges, "");
        cursors.positions = ranges
            .into_iter()
            .map(|(start, _)| (start, start))
            .collect();
        count
    }

    /// The first invocation remembers the caret; the second selects from it to the current caret.
    pub fn begin_or_end_select(&mut self, caret: usize) -> Option<(usize, usize)> {
        let text = &self.documents.get(self.active)?.text;
        if !text.is_char_boundary(caret) {
            return None;
        }
        if let Some((document, anchor)) = self.selection_mark.take() {
            if document == self.active && text.is_char_boundary(anchor) {
                return Some((anchor, caret));
            }
        }
        self.selection_mark = Some((self.active, caret));
        None
    }

    /// Notepad++ `IDM_EDIT_BEGINENDSELECT_COLUMNMODE` (42089).
    ///
    /// The first call remembers the caret; the second call returns per-line
    /// byte ranges forming a rectangular selection between the remembered
    /// position and the current caret (Scintilla `SC_SEL_RECTANGLE`).
    pub fn begin_or_end_select_column(&mut self, caret: usize) -> Option<Vec<(usize, usize)>> {
        if !self.active_document().text.is_char_boundary(caret) {
            return None;
        }
        if let Some((document, anchor)) = self.column_mark.take() {
            if document == self.active && self.active_document().text.is_char_boundary(anchor) {
                let text = &self.active_document().text;
                return Some(column_selection_ranges(text, anchor, caret));
            }
        }
        self.column_mark = Some((self.active, caret));
        None
    }

    pub fn toggle_line_comments(&mut self, cursors: &mut CursorSet) -> usize {
        self.toggle_line_comments_with_marker(cursors, "// ")
    }

    pub fn toggle_line_comments_with_marker(
        &mut self,
        cursors: &mut CursorSet,
        marker: &str,
    ) -> usize {
        let text = &self.active_document().text;
        let mut lines = Vec::new();
        for (anchor, position) in &cursors.positions {
            let first = (*anchor).min(*position).min(text.len());
            let last = (*anchor).max(*position).min(text.len());
            let mut point = text[..first].rfind('\n').map_or(0, |index| index + 1);
            loop {
                if !lines.contains(&point) {
                    lines.push(point);
                }
                if point >= last {
                    break;
                }
                let Some(offset) = text[point..].find('\n') else {
                    break;
                };
                let next = point + offset + 1;
                if next > last {
                    break;
                }
                point = next;
            }
        }
        if lines.is_empty() {
            return 0;
        }
        let mut ranges = Vec::new();
        for start in lines {
            let end = text[start..]
                .find('\n')
                .map_or(text.len(), |index| start + index);
            ranges.push((start, end));
        }
        let uncomment = ranges
            .iter()
            .all(|(start, end)| text[*start..*end].trim_start().starts_with(marker));
        self.save_undo();
        let count = ranges.len();
        let doc = self.active_document_mut();
        for (start, end) in ranges.into_iter().rev() {
            let line = &doc.text[start..end];
            let indent = line.len() - line.trim_start().len();
            let offset = start + indent;
            if uncomment {
                if doc.text[offset..end].starts_with(marker) {
                    doc.text.replace_range(offset..offset + marker.len(), "");
                }
            } else {
                doc.text.insert_str(offset, marker);
            }
        }
        doc.dirty = true;
        count
    }

    pub fn insert_c_stream_comment(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (mut start, mut end) = (anchor.min(caret), anchor.max(caret));
        text.get(start..end)?;
        if start == end {
            start = text[..caret]
                .rfind(['\r', '\n'])
                .map_or(0, |offset| offset + 1);
            end = text[caret..]
                .find(['\r', '\n'])
                .map_or(text.len(), |offset| caret + offset);
            let line = &text[start..end];
            start += line.len() - line.trim_start_matches([' ', '\t']).len();
        }
        let replacement = format!("/* {} */", &text[start..end]);
        self.replace_selections(&mut [(start, end)], &replacement);
        let (start, end) = (start + 3, end + 3);
        Some(if anchor > caret {
            (end, start)
        } else {
            (start, end)
        })
    }

    pub fn remove_c_stream_comment(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (lower, upper) = (anchor.min(caret), anchor.max(caret));
        text.get(lower..upper)?;
        let mut ranges = Vec::new();
        let mut search = 0;
        while let Some(open) = text[search..].find("/*") {
            let open = search + open;
            let body_start = open + 2;
            let Some(close) = text[body_start..].find("*/") else {
                break;
            };
            let close = body_start + close;
            search = close + 2;
            if open >= upper && lower != upper {
                break;
            }
            if lower >= search || upper < open {
                continue;
            }
            let trim_start = body_start + usize::from(text[body_start..close].starts_with(' '));
            let trim_end = close - usize::from(text[trim_start..close].ends_with(' '));
            ranges.extend([(open, trim_start), (trim_end, search)]);
        }
        if ranges.is_empty() {
            return None;
        }
        let adjust = |position: usize| {
            position
                - ranges
                    .iter()
                    .map(|&(start, end)| position.min(end).saturating_sub(start))
                    .sum::<usize>()
        };
        let result = (adjust(anchor), adjust(caret));
        self.replace_selections(&mut ranges, "");
        Some(result)
    }

    /// Toggle each nonblank line in one C-style stream selection.
    pub fn toggle_c_line_comments(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Option<(usize, usize)> {
        self.edit_c_line_comments(anchor, caret, LineCommentEdit::Toggle)
    }

    pub fn add_c_line_comments(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        self.edit_c_line_comments(anchor, caret, LineCommentEdit::Add)
    }

    pub fn remove_c_line_comments(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Option<(usize, usize)> {
        self.edit_c_line_comments(anchor, caret, LineCommentEdit::Remove)
    }

    fn edit_c_line_comments(
        &mut self,
        anchor: usize,
        caret: usize,
        mode: LineCommentEdit,
    ) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (lower, upper) = (anchor.min(caret), anchor.max(caret));
        text.get(lower..upper)?;
        let start = text[..lower]
            .rfind(['\r', '\n'])
            .map_or(0, |offset| offset + 1);
        let mut cursor = start;
        let mut output = String::with_capacity(text.len());
        output.push_str(&text[..start]);
        let mut changes = Vec::new();
        for line in text[start..].split_inclusive(['\r', '\n']) {
            if cursor > upper || (cursor == upper && lower != upper) {
                break;
            }
            let body = line.trim_end_matches(['\r', '\n']);
            let content = body.trim_start_matches([' ', '\t']);
            if content.is_empty() {
                output.push_str(line);
            } else {
                let indent = body.len() - content.len();
                output.push_str(&body[..indent]);
                if let Some(rest) = content
                    .strip_prefix("//")
                    .filter(|_| !matches!(mode, LineCommentEdit::Add))
                {
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    changes.push((cursor + indent, content.len() - rest.len(), 0));
                    output.push_str(rest);
                } else if !matches!(mode, LineCommentEdit::Remove) {
                    changes.push((cursor + indent, 0, 3));
                    output.push_str("// ");
                    output.push_str(content);
                } else {
                    output.push_str(content);
                }
                output.push_str(&line[body.len()..]);
            }
            cursor += line.len();
        }
        if changes.is_empty() {
            return Some((anchor, caret));
        }
        output.push_str(&text[cursor..]);
        let adjust = |position: usize| {
            let mut mapped = position;
            for &(offset, removed, inserted) in &changes {
                if position >= offset {
                    mapped = mapped + inserted - (position - offset).min(removed);
                }
            }
            mapped
        };
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text = output;
        doc.dirty = true;
        Some((adjust(anchor), adjust(caret)))
    }

    pub fn replace_selections(&mut self, selections: &mut [(usize, usize)], value: &str) {
        if selections.is_empty() {
            return;
        }
        self.save_undo();
        let mut ranges = selections.to_vec();
        ranges.sort_unstable_by_key(|r| r.0);
        ranges.dedup_by(|a, b| a.0 >= b.0 && a.1 <= b.1);
        let doc = self.active_document_mut();
        let mut shift: isize = 0;
        for (start, end) in ranges.iter_mut() {
            let a = (*start as isize + shift).max(0) as usize;
            let b = (*end as isize + shift).max(a as isize) as usize;
            if b <= doc.text.len() {
                doc.text.replace_range(a..b, value);
                shift += value.len() as isize - (b - a) as isize;
                *start = a + value.len();
                *end = *start;
            }
        }
        doc.dirty = true;
    }

    pub fn proper_case_force(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        self.proper_case(anchor, caret, true)
    }

    pub fn proper_case_blend(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        self.proper_case(anchor, caret, false)
    }

    fn proper_case(&mut self, anchor: usize, caret: usize, force: bool) -> Option<(usize, usize)> {
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        let selection = self.active_document().text.get(start..end)?;
        let mut output = String::with_capacity(selection.len());
        let (mut previous, mut before_previous) = ('\0', '\0');
        for ch in selection.chars() {
            let after_apostrophe =
                matches!(previous, '\'' | '’') && before_previous.is_alphanumeric();
            let inside_word = previous.is_alphanumeric() || after_apostrophe;
            let converted = if !ch.is_alphabetic() || (inside_word && !force) {
                ch
            } else {
                single_char_case(ch, !inside_word)
            };
            output.push(converted);
            before_previous = previous;
            previous = converted;
        }
        if output != selection {
            self.replace_selections(&mut [(start, end)], &output);
        }
        Some((start, start + output.len()))
    }

    pub fn sentence_case_force(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        self.sentence_case(anchor, caret, true)
    }

    pub fn sentence_case_blend(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        self.sentence_case(anchor, caret, false)
    }

    fn sentence_case(
        &mut self,
        anchor: usize,
        caret: usize,
        force: bool,
    ) -> Option<(usize, usize)> {
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        let selection = self.active_document().text.get(start..end)?;
        let mut output = String::with_capacity(selection.len());
        let mut chars = selection.chars().peekable();
        let mut new_sentence = true;
        let (mut saw_cr, mut saw_lf) = (false, false);
        let mut previous = '\0';
        while let Some(ch) = chars.next() {
            let next = chars.peek().copied();
            let converted = if ch.is_alphabetic() {
                let mut mapped = if new_sentence || force {
                    single_char_case(ch, new_sentence)
                } else {
                    ch
                };
                if mapped == 'i'
                    && (previous.is_whitespace() || matches!(previous, '(' | '"'))
                    && next.is_some_and(|next| next.is_whitespace() || next == '\'')
                {
                    mapped = 'I';
                }
                new_sentence = false;
                (saw_cr, saw_lf) = (false, false);
                mapped
            } else {
                match ch {
                    '.' | '!' | '?' => {
                        new_sentence = next.is_some_and(|next| !next.is_alphanumeric())
                    }
                    '\r' => {
                        new_sentence |= saw_cr;
                        saw_cr = true;
                    }
                    '\n' => {
                        new_sentence |= saw_lf;
                        saw_lf = true;
                    }
                    _ => {}
                }
                ch
            };
            output.push(converted);
            previous = converted;
        }
        if output != selection {
            self.replace_selections(&mut [(start, end)], &output);
        }
        Some((start, start + output.len()))
    }

    pub fn uppercase_selections(&mut self, cursors: &mut CursorSet) -> usize {
        let mut ranges: Vec<(usize, usize)> = cursors
            .positions
            .iter()
            .filter_map(|(start, end)| {
                (*start != *end).then_some(((*start).min(*end), (*start).max(*end)))
            })
            .collect();
        ranges.sort_unstable();
        ranges.dedup();
        if ranges.is_empty() {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        for (start, end) in ranges.iter().rev() {
            let replacement = doc.text[*start..*end].to_uppercase();
            doc.text.replace_range(*start..*end, &replacement);
        }
        doc.dirty = true;
        ranges.len()
    }

    pub fn lowercase_selections(&mut self, cursors: &mut CursorSet) -> usize {
        let mut ranges: Vec<(usize, usize)> = cursors
            .positions
            .iter()
            .filter_map(|(start, end)| {
                (*start != *end).then_some(((*start).min(*end), (*start).max(*end)))
            })
            .collect();
        ranges.sort_unstable();
        ranges.dedup();
        if ranges.is_empty() {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        for (start, end) in ranges.iter().rev() {
            let replacement = doc.text[*start..*end].to_lowercase();
            doc.text.replace_range(*start..*end, &replacement);
        }
        doc.dirty = true;
        ranges.len()
    }

    pub fn toggle_case_selections(&mut self, cursors: &mut CursorSet) -> usize {
        let mut ranges: Vec<(usize, usize)> = cursors
            .positions
            .iter()
            .filter_map(|(start, end)| {
                (*start != *end).then_some(((*start).min(*end), (*start).max(*end)))
            })
            .collect();
        ranges.sort_unstable();
        ranges.dedup();
        if ranges.is_empty() {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        for (start, end) in ranges.iter().rev() {
            let replacement: String = doc.text[*start..*end]
                .chars()
                .flat_map(|character| {
                    if character.is_uppercase() {
                        character.to_lowercase().collect::<Vec<_>>()
                    } else {
                        character.to_uppercase().collect::<Vec<_>>()
                    }
                })
                .collect();
            doc.text.replace_range(*start..*end, &replacement);
        }
        doc.dirty = true;
        ranges.len()
    }

    /// Swap the current and previous line bodies, leaving each EOL in place.
    pub fn transpose_line(&mut self, caret: usize) -> bool {
        let text = &self.active_document().text;
        let bytes = text.as_bytes();
        let mut caret = caret.min(bytes.len());
        if caret > 0 && bytes.get(caret - 1..=caret) == Some(b"\r\n") {
            caret -= 1;
        }
        let is_eol = |byte: &u8| matches!(byte, b'\r' | b'\n');
        let Some(separator_end) = bytes[..caret].iter().rposition(is_eol).map(|i| i + 1) else {
            return false;
        };
        let separator_start = separator_end
            - if bytes[..separator_end].ends_with(b"\r\n") {
                2
            } else {
                1
            };
        let previous_start = bytes[..separator_start]
            .iter()
            .rposition(is_eol)
            .map_or(0, |i| i + 1);
        let current_end = bytes[caret..]
            .iter()
            .position(is_eol)
            .map_or(bytes.len(), |i| caret + i);
        let replacement = format!(
            "{}{}{}",
            &text[separator_end..current_end],
            &text[separator_start..separator_end],
            &text[previous_start..separator_start]
        );
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text
            .replace_range(previous_start..current_end, &replacement);
        doc.dirty = true;
        true
    }

    pub fn transpose_chars(&mut self, cursors: &mut CursorSet) -> usize {
        let mut positions: Vec<usize> = cursors.positions.iter().map(|(_, p)| *p).collect();
        let mut changed = 0;
        self.save_undo();
        let doc = self.active_document_mut();
        for position in &mut positions {
            let end = (*position).min(doc.text.len());
            let Some((right_start, right)) = doc.text[end..].char_indices().next() else {
                continue;
            };
            let right_start = end + right_start;
            let Some((left_start, left)) = doc.text[..right_start].char_indices().next_back()
            else {
                continue;
            };
            let right_end = right_start + right.len_utf8();
            let replacement = format!("{right}{left}");
            doc.text.replace_range(left_start..right_end, &replacement);
            *position = left_start + replacement.len();
            changed += 1;
        }
        if changed > 0 {
            doc.dirty = true;
        }
        cursors.positions = positions.into_iter().map(|p| (p, p)).collect();
        changed
    }

    pub fn indent_lines_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut starts = Vec::new();
        for (anchor, position) in &cursors.positions {
            for point in [*anchor, *position] {
                let point = point.min(text.len());
                let start = text[..point].rfind('\n').map_or(0, |index| index + 1);
                if !starts.contains(&start) {
                    starts.push(start);
                }
            }
        }
        if starts.is_empty() {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        for start in starts.iter().rev() {
            doc.text.insert(*start, '\t');
        }
        doc.dirty = true;
        starts.len()
    }

    pub fn unindent_lines_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut starts = Vec::new();
        for (anchor, position) in &cursors.positions {
            for point in [*anchor, *position] {
                let point = point.min(text.len());
                let start = text[..point].rfind('\n').map_or(0, |index| index + 1);
                if !starts.contains(&start) {
                    starts.push(start);
                }
            }
        }
        let mut changed = 0;
        self.save_undo();
        let doc = self.active_document_mut();
        for start in starts.iter().rev() {
            if doc.text[*start..].starts_with('\t') {
                doc.text.replace_range(*start..*start + 1, "");
                changed += 1;
            } else if doc.text[*start..].starts_with("    ") {
                doc.text.replace_range(*start..*start + 4, "");
                changed += 1;
            }
        }
        if changed > 0 {
            doc.dirty = true;
        }
        changed
    }

    /// Insert hard breaks in the logical lines touched by a byte range.
    pub fn split_lines_at_column(&mut self, anchor: usize, caret: usize, columns: usize) -> usize {
        if columns == 0 {
            return 0;
        }
        let doc = self.active_document();
        let text = &doc.text;
        let first = anchor.min(caret).min(text.len());
        let last = anchor.max(caret).min(text.len());
        let newline = match doc.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        let mut breaks = Vec::new();
        let mut line_start = 0;
        let mut endings = text.match_indices(['\r', '\n']).peekable();
        while line_start <= last {
            let (end, ending) = endings.next().unwrap_or((text.len(), ""));
            if end >= first {
                let mut start = line_start;
                while let Some((width_limit, _)) = text[start..end].char_indices().nth(columns) {
                    let prefix_end = start + width_limit;
                    let mut split = prefix_end;
                    let mut next_is_space = matches!(text.as_bytes()[prefix_end], b' ' | b'\t');
                    for (offset, ch) in text[start..prefix_end].char_indices().rev() {
                        let is_space = matches!(ch, ' ' | '\t');
                        if is_space && !next_is_space {
                            split = start + offset + ch.len_utf8();
                            break;
                        }
                        next_is_space = is_space;
                    }
                    breaks.push(split);
                    start = split;
                }
            }
            if ending.is_empty() {
                break;
            }
            line_start = end + 1;
            if ending == "\r" && endings.peek() == Some(&(line_start, "\n")) {
                endings.next();
                line_start += 1;
            }
        }
        if !breaks.is_empty() {
            self.save_undo();
            let doc = self.active_document_mut();
            for &offset in breaks.iter().rev() {
                doc.text.insert_str(offset, newline);
            }
            doc.dirty = true;
        }
        breaks.len()
    }

    /// Expand tabs at fixed tab stops in complete selected lines.
    pub fn tabs_to_spaces(
        &mut self,
        anchor: usize,
        caret: usize,
        width: usize,
    ) -> Option<(usize, usize)> {
        self.convert_tab_stops(anchor, caret, width, TabConversion::Expand)
    }

    /// Compress spaces at fixed tab stops, including runs after non-whitespace.
    pub fn spaces_to_tabs(
        &mut self,
        anchor: usize,
        caret: usize,
        width: usize,
    ) -> Option<(usize, usize)> {
        self.convert_tab_stops(anchor, caret, width, TabConversion::CompressAll)
    }

    pub fn leading_spaces_to_tabs(
        &mut self,
        anchor: usize,
        caret: usize,
        width: usize,
    ) -> Option<(usize, usize)> {
        self.convert_tab_stops(anchor, caret, width, TabConversion::CompressLeading)
    }

    fn convert_tab_stops(
        &mut self,
        anchor: usize,
        caret: usize,
        width: usize,
        conversion: TabConversion,
    ) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (lower, upper) = (anchor.min(caret), anchor.max(caret));
        text.get(lower..upper)?;
        if width == 0 {
            return None;
        }
        let line_start = |offset| text[..offset].rfind(['\r', '\n']).map_or(0, |pos| pos + 1);
        let entire_document = anchor == caret;
        let (start, end) = if entire_document {
            (0, text.len())
        } else {
            let end = if line_start(upper) == upper {
                upper
            } else {
                text[upper..]
                    .find(['\r', '\n'])
                    .map_or(text.len(), |pos| upper + pos)
            };
            (line_start(lower), end)
        };
        let selected = &text[start..end];
        let mut converted = String::with_capacity(selected.len());
        let mut column = 0;
        let mut leading = true;
        let compress = !matches!(conversion, TabConversion::Expand);
        let mut new_caret = 0;
        let mut chars = selected.char_indices().peekable();
        while let Some((offset, ch)) = chars.next() {
            if offset + start <= caret {
                new_caret = converted.len();
            }
            match ch {
                ' ' if compress
                    && (leading || matches!(conversion, TabConversion::CompressAll)) =>
                {
                    let to_stop = width - column % width;
                    let mut spaces = 1;
                    while spaces < to_stop && chars.next_if(|&(_, ch)| ch == ' ').is_some() {
                        spaces += 1;
                    }
                    let reaches_stop = spaces == to_stop;
                    let next_is_space_or_tab = matches!(chars.peek(), Some((_, ' ' | '\t')));
                    let absorbs_tab =
                        !reaches_stop && chars.next_if(|&(_, ch)| ch == '\t').is_some();
                    if absorbs_tab || (reaches_stop && (spaces > 1 || next_is_space_or_tab)) {
                        converted.push('\t');
                        column += to_stop;
                    } else {
                        converted.extend(std::iter::repeat_n(' ', spaces));
                        column += spaces;
                    }
                }
                '\t' => {
                    let spaces = width - column % width;
                    if compress {
                        converted.push('\t');
                    } else {
                        converted.extend(std::iter::repeat_n(' ', spaces));
                    }
                    column += spaces;
                }
                '\r' | '\n' => {
                    converted.push(ch);
                    column = 0;
                    leading = true;
                }
                _ => {
                    converted.push(ch);
                    column += 1;
                    leading = false;
                }
            }
        }
        if converted == selected {
            return Some((anchor, caret));
        }
        if entire_document && caret == end {
            new_caret = converted.len();
        }
        let selection = if entire_document {
            (new_caret, new_caret)
        } else {
            (start, start + converted.len())
        };
        self.replace_selections(&mut [(start, end)], &converted);
        Some(selection)
    }

    /// Replace line endings in a stream selection, or in the entire document if empty.
    pub fn replace_eol_with_spaces(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        text.get(start..end)?;
        let (start, end) = if anchor == caret {
            (0, text.len())
        } else {
            (start, end)
        };
        let mut selection = [anchor, caret];
        self.join_line_endings(start, end, &mut selection);
        Some((selection[0], selection[1]))
    }

    /// Join the lines spanned by a byte selection in one undo step.
    pub fn join_selected_lines(&mut self, anchor: usize, caret: usize) -> usize {
        let len = self.active_document().text.len();
        self.join_line_endings(
            anchor.min(caret).min(len),
            anchor.max(caret).min(len),
            &mut [],
        )
    }

    fn join_line_endings(&mut self, start: usize, end: usize, positions: &mut [usize]) -> usize {
        let text = &self.active_document().text;
        let (output, joined) = Self::joined_line_endings(text, start, end, positions);
        if joined != 0 {
            self.save_undo();
            let document = self.active_document_mut();
            document.text = output;
            document.dirty = true;
        }
        joined
    }

    fn joined_line_endings(
        text: &str,
        start: usize,
        end: usize,
        positions: &mut [usize],
    ) -> (String, usize) {
        let mut output = String::with_capacity(text.len());
        let mut copied = 0;
        let mut joined = 0;
        let mut breaks = text.match_indices(['\r', '\n']).peekable();
        while let Some((offset, ending)) = breaks.next() {
            let mut next_line = offset + 1;
            if ending == "\r" && breaks.peek() == Some(&(next_line, "\n")) {
                breaks.next();
                next_line += 1;
            }
            if next_line > end {
                break;
            }
            if next_line <= start {
                continue;
            }
            output.push_str(&text[copied..offset]);
            let replacement_start = output.len();
            if !output.ends_with(' ') {
                output.push(' ');
            }
            let deleted = next_line - offset;
            let inserted = output.len() - replacement_start;
            for position in positions.iter_mut() {
                if *position >= replacement_start + deleted {
                    *position = *position - deleted + inserted;
                } else if *position > replacement_start {
                    *position = replacement_start;
                }
            }
            copied = next_line;
            joined += 1;
        }
        output.push_str(&text[copied..]);
        (output, joined)
    }

    /// Trim spaces and tabs at line edges, then join the selected lines in one undo step.
    pub fn trim_all(&mut self, anchor: usize, caret: usize) -> Option<(usize, usize)> {
        let text = &self.active_document().text;
        let (lower, upper) = (anchor.min(caret), anchor.max(caret));
        text.get(lower..upper)?;
        let whole = lower == upper;
        let (start, end) = if whole {
            (0, text.len())
        } else {
            let line_start = |pos| {
                text[..pos]
                    .rfind(['\r', '\n'])
                    .map_or(0, |offset| offset + 1)
            };
            let end = if line_start(upper) == upper {
                upper
            } else {
                text[upper..]
                    .find(['\r', '\n'])
                    .map_or(text.len(), |offset| upper + offset)
            };
            (line_start(lower), end)
        };
        let mut trimmed = String::with_capacity(text.len());
        trimmed.push_str(&text[..start]);
        let mut input_offset = start;
        let mut mapped_caret = caret;
        for line in text[start..end].split_inclusive(['\r', '\n']) {
            let body = line.trim_end_matches(['\r', '\n']);
            let leading = body.trim_start_matches([' ', '\t']);
            let center = leading.trim_end_matches([' ', '\t']);
            if whole && (input_offset..input_offset + line.len()).contains(&caret) {
                let offset = caret - input_offset;
                mapped_caret = trimmed.len()
                    + if offset < body.len() {
                        offset
                            .saturating_sub(body.len() - leading.len())
                            .min(center.len())
                    } else {
                        center.len() + offset - body.len()
                    };
            }
            trimmed.push_str(center);
            trimmed.push_str(&line[body.len()..]);
            input_offset += line.len();
        }
        let trimmed_end = trimmed.len();
        if whole && caret == end {
            mapped_caret = trimmed_end;
        }
        trimmed.push_str(&text[end..]);
        let (join_start, join_end, mut selection) = if whole {
            (0, trimmed.len(), [mapped_caret, mapped_caret])
        } else if trimmed.len() == text.len() {
            (lower, upper, [anchor, caret])
        } else {
            (start, trimmed_end, [start, trimmed_end])
        };
        let (output, _) = Self::joined_line_endings(&trimmed, join_start, join_end, &mut selection);
        if output != *text {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = output;
            doc.dirty = true;
        }
        Some((selection[0], selection[1]))
    }

    pub fn join_lines_at_cursors(&mut self, cursors: &mut CursorSet) -> usize {
        let text = &self.active_document().text;
        let mut offsets = Vec::new();
        for (_, position) in &cursors.positions {
            let position = (*position).min(text.len());
            if let Some(offset) = text[position..].find('\n') {
                let newline = position + offset;
                if !offsets.contains(&newline) {
                    offsets.push(newline);
                }
            }
        }
        if offsets.is_empty() {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        for newline in offsets.iter().rev() {
            doc.text.replace_range(*newline..*newline + 1, " ");
        }
        doc.dirty = true;
        offsets.len()
    }

    pub fn move_lines(&mut self, cursors: &mut CursorSet, direction: isize) -> usize {
        if direction == 0 || cursors.positions.is_empty() {
            return 0;
        }
        let (anchor, caret) = cursors.positions[0];
        let doc = self.active_document();
        let text = &doc.text;
        let bytes = text.as_bytes();
        let starts: Vec<_> = std::iter::once(0)
            .chain(bytes.iter().enumerate().filter_map(|(i, &byte)| {
                (byte == b'\n' || (byte == b'\r' && bytes.get(i + 1) != Some(&b'\n')))
                    .then_some(i + 1)
            }))
            .collect();
        let first = starts.partition_point(|&i| i <= anchor.min(caret)) - 1;
        let selection_end = anchor.max(caret).min(text.len());
        let start = starts[first];
        let after = if selection_end == start {
            first + 1
        } else {
            starts.partition_point(|&i| i < selection_end)
        };
        let end = starts.get(after).copied().unwrap_or(text.len());
        let moved = &text[start..end];
        let newline = match doc.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        let (range, replacement, new_start, new_end) = if direction < 0 {
            let Some(previous) = first.checked_sub(1).map(|i| starts[i]) else {
                return 0;
            };
            let preceding = &text[previous..start];
            let (separator, preceding) = if after >= starts.len() {
                (newline, strip_line_ending(preceding))
            } else {
                ("", preceding)
            };
            (
                previous..end,
                format!("{moved}{separator}{preceding}"),
                previous,
                previous + moved.len() + separator.len(),
            )
        } else {
            if after >= starts.len() {
                return 0;
            }
            let next_end = starts.get(after + 1).copied().unwrap_or(text.len());
            let following = &text[end..next_end];
            let (separator, moved) = if after + 1 == starts.len() {
                (newline, strip_line_ending(moved))
            } else {
                ("", moved)
            };
            let new_start = start + following.len() + separator.len();
            (
                start..next_end,
                format!("{following}{separator}{moved}"),
                new_start,
                new_start + moved.len(),
            )
        };
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(range, &replacement);
        doc.dirty = true;
        cursors.positions[0] = (new_end, new_start);
        1
    }

    pub fn reverse_line_order(&mut self, anchor: usize, caret: usize) -> usize {
        let doc = self.active_document();
        let text = &doc.text;
        let bytes = text.as_bytes();
        let lower = anchor.min(caret).min(bytes.len());
        let upper = anchor.max(caret).min(bytes.len());
        let starts: Vec<_> = std::iter::once(0)
            .chain(bytes.iter().enumerate().filter_map(|(i, &byte)| {
                (byte == b'\n' || (byte == b'\r' && bytes.get(i + 1) != Some(&b'\n')))
                    .then_some(i + 1)
            }))
            .collect();
        let (start, end) = if lower == upper {
            (0, bytes.len())
        } else {
            let first = starts.partition_point(|&offset| offset <= lower) - 1;
            let after = starts.partition_point(|&offset| offset < upper);
            if after <= first + 1 {
                return 0;
            }
            (
                starts[first],
                starts.get(after).copied().unwrap_or(bytes.len()),
            )
        };
        let newline = match doc.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        let selected = &text[start..end];
        let body = if end < text.len() {
            selected.strip_suffix(newline).unwrap_or(selected)
        } else {
            selected
        };
        let parts: Vec<_> = body.rsplit(newline).collect();
        let replacement = parts.join(newline) + &selected[body.len()..];
        if replacement == selected {
            return 0;
        }
        let count = parts.len();
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &replacement);
        doc.dirty = true;
        count
    }

    /// Sort complete signed-integer lines in a stream selection.
    pub fn insert_blank_line_above(&mut self, caret: usize) -> Option<usize> {
        self.insert_blank_line(caret, false)
    }

    pub fn insert_blank_line_below(&mut self, caret: usize) -> Option<usize> {
        self.insert_blank_line(caret, true)
    }

    fn insert_blank_line(&mut self, caret: usize, below: bool) -> Option<usize> {
        let doc = self.active_document();
        let before = doc.text.get(..caret)?;
        let newline = match doc.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        if below {
            let (insert_at, new_caret) = match doc.text[caret..].find(['\r', '\n']) {
                Some(offset) => {
                    let eol = &doc.text[caret + offset..];
                    let next_line = caret + offset + if eol.starts_with("\r\n") { 2 } else { 1 };
                    (next_line, next_line)
                }
                None => (doc.text.len(), doc.text.len() + newline.len()),
            };
            self.replace_selections(&mut [(insert_at, insert_at)], newline);
            return Some(new_caret);
        }
        let line_start = before.rfind(['\r', '\n']).map_or(0, |offset| offset + 1);
        let previous_eol = &doc.text[..line_start];
        let insert_at = if previous_eol.ends_with("\r\n") {
            line_start - 2
        } else {
            line_start.saturating_sub(1)
        };
        self.replace_selections(&mut [(insert_at, insert_at)], newline);
        Some(if line_start == 0 {
            0
        } else {
            insert_at + newline.len()
        })
    }

    pub fn sort_integer_lines_ascending(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Result<usize, &'static str> {
        self.sort_integer_lines(anchor, caret, false)
    }

    pub fn sort_integer_lines(
        &mut self,
        anchor: usize,
        caret: usize,
        descending: bool,
    ) -> Result<usize, &'static str> {
        self.sort_numeric_lines(anchor, caret, descending, |key| {
            key.parse::<i64>()
                .map_err(|_| "Select lines containing signed 64-bit integers")
        })
        .map(|(count, _)| count)
    }

    pub fn sort_decimal_dot_lines_ascending(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Result<usize, &'static str> {
        self.sort_decimal_dot_lines(anchor, caret, false)
    }

    pub fn sort_decimal_dot_lines(
        &mut self,
        anchor: usize,
        caret: usize,
        descending: bool,
    ) -> Result<usize, &'static str> {
        self.sort_numeric_lines(anchor, caret, descending, |key| {
            key.parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .ok_or("Select lines containing finite numbers with a decimal point")
        })
        .map(|(count, _)| count)
    }

    pub fn sort_decimal_comma_lines_ascending(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> Result<(usize, (usize, usize)), &'static str> {
        self.sort_decimal_comma_lines(anchor, caret, false)
    }

    pub fn sort_decimal_comma_lines(
        &mut self,
        anchor: usize,
        caret: usize,
        descending: bool,
    ) -> Result<(usize, (usize, usize)), &'static str> {
        self.sort_numeric_lines(anchor, caret, descending, |key| {
            if !key.contains('.') {
                if let Ok(value) = key.replace(',', ".").parse::<f64>() {
                    if value.is_finite() {
                        return Ok(value);
                    }
                }
            }
            Err("Select lines containing finite numbers with a decimal comma")
        })
    }

    fn sort_numeric_lines<T: PartialOrd>(
        &mut self,
        anchor: usize,
        caret: usize,
        descending: bool,
        parse: impl Fn(&str) -> Result<T, &'static str>,
    ) -> Result<(usize, (usize, usize)), &'static str> {
        let doc = self.active_document();
        let text = &doc.text;
        let newline = match doc.newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        };
        let (lower, upper) = (anchor.min(caret), anchor.max(caret));
        if text.get(lower..upper).is_none() {
            return Err("Invalid selection");
        }
        let (start, end) = if lower == upper {
            (0, text.len())
        } else {
            let start = text[..lower]
                .rfind(newline)
                .map_or(0, |offset| offset + newline.len());
            let end = if text[..upper].ends_with(newline) {
                upper
            } else {
                text[upper..]
                    .find(newline)
                    .map_or(text.len(), |offset| upper + offset + newline.len())
            };
            (start, end)
        };
        let selected = &text[start..end];
        let body = selected.strip_suffix(newline).unwrap_or(selected);
        let selection = if anchor == caret {
            (anchor, caret)
        } else {
            (start, start + body.len())
        };
        let mut lines = Vec::new();
        for line in body.split(newline) {
            let key = line.trim();
            let number = if key.is_empty() {
                None
            } else {
                Some(parse(key)?)
            };
            lines.push((number, line));
        }
        lines.sort_by(|(a, _), (b, _)| {
            let order = a
                .partial_cmp(b)
                .expect("numeric sort keys must be comparable");
            if descending {
                order.reverse()
            } else {
                order
            }
        });
        let replacement = lines
            .iter()
            .map(|(_, line)| *line)
            .collect::<Vec<_>>()
            .join(newline)
            + &selected[body.len()..];
        if replacement == selected {
            return Ok((0, selection));
        }
        let count = lines.len();
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &replacement);
        doc.dirty = true;
        Ok((count, selection))
    }

    pub fn sort_lines_at_cursors(&mut self, cursors: &CursorSet) -> usize {
        self.sort_lines_at_cursors_with_order(cursors, false)
    }

    pub fn sort_lines_at_cursors_with_order(
        &mut self,
        cursors: &CursorSet,
        descending: bool,
    ) -> usize {
        self.sort_selected_lines(cursors, descending, false)
    }

    pub fn sort_lines_ignoring_case(&mut self, cursors: &CursorSet, descending: bool) -> usize {
        self.sort_selected_lines(cursors, descending, true)
    }

    /// Sort selected lines using locale collation (commands 42100/42101).
    ///
    /// Matches Notepad++ 8.8.8 `SortLocale` (single stream selection or caret
    /// only, stable sort, digits as numbers, case-insensitive, symbols kept).
    /// Selection shapes follow upstream: caret-only sorts the whole document
    /// except a trailing empty line; a selection ending at a line start stops
    /// before that line; a final unterminated line gets the document EOL
    /// appended while sorting, then the trailing EOL is removed.
    /// Apply Notepad++ RANDOMCASE (42072) to the selection: alphabetic
    /// characters are randomly upper- or lower-cased while other characters
    /// stay unchanged. A seed keeps the result reproducible for tests.
    pub fn random_case_selection(&mut self, anchor: usize, caret: usize, seed: u64) -> bool {
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        let Some(selection) = self.active_document().text.get(start..end) else {
            return false;
        };
        let mut state = seed ^ 0xa076_1d64_78bd_642f;
        let mut next = || {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545_f491_4f6c_dd1d)
        };
        let converted: String = selection
            .chars()
            .map(|character| {
                if character.is_alphabetic() {
                    if next() & 1 == 0 {
                        character.to_uppercase().collect::<String>()
                    } else {
                        character.to_lowercase().collect::<String>()
                    }
                } else {
                    character.to_string()
                }
            })
            .collect();
        if converted == selection {
            return false;
        }
        self.save_undo();
        self.active_document_mut()
            .text
            .replace_range(start..end, &converted);
        self.active_document_mut().dirty = true;
        true
    }

    /// Shuffle selected lines deterministically from a caller-provided seed
    /// (command 42078 `SORTLINES_RANDOMLY`). Like Notepad++ this sorts complete
    /// lines covered by a stream selection, or the whole document when the
    /// caret has no selection; a single selected line is left untouched.
    pub fn sort_lines_randomly(
        &mut self,
        cursors: &CursorSet,
        seed: u64,
        descending_order: bool,
    ) -> usize {
        let snapshot = self.active_document().text.clone();
        let text = &snapshot;
        let Some((first, last)) = cursors
            .positions
            .iter()
            .map(|(a, p)| ((*a).min(*p), (*a).max(*p)))
            .fold(None::<(usize, usize)>, |range, (start, end)| {
                Some(match range {
                    Some((first, last)) => (first.min(start), last.max(end)),
                    None => (start, end),
                })
            })
        else {
            return 0;
        };
        let has_selection = first != last;
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        let line_of = |position: usize| text[..position.min(text.len())].matches('\n').count();
        let (top_line, bottom_line, start, end) = if has_selection {
            let start_line = line_of(first.min(text.len()));
            let start = line_starts[start_line];
            let mut last_line = line_of(last.min(text.len()));
            if line_starts[last_line] == last.min(text.len()) && last_line > start_line {
                last_line -= 1;
            }
            if last_line == start_line {
                return 0;
            }
            let end = line_starts
                .get(last_line + 1)
                .copied()
                .unwrap_or(text.len())
                .min(text.len());
            (start_line, last_line, start, end)
        } else {
            let mut bottom = line_starts.len() - 1;
            if line_starts[bottom] == text.len() && bottom > 0 {
                bottom -= 1;
            }
            let _ = descending_order;
            (0, bottom, 0, text.len())
        };
        if bottom_line <= top_line {
            return 0;
        }
        // Split with the document EOL string (Notepad++ `sortLines`) so a
        // line lacking a trailing EOL does not merge with the next line when
        // shuffled out of the last position. The final line keeps its missing
        // EOL in the replacement range.
        let doc_eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = text[start..end].split(doc_eol).map(str::to_owned).collect();
        let trailing_eol = lines.last().map_or(false, |line| line.is_empty());
        if trailing_eol {
            lines.pop();
        }
        if lines.len() < 2 {
            return 0;
        }
        let count = lines.len();
        // xorshift64* Fisher-Yates gives a reproducible permutation for a seed.
        let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
        let mut next = || {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545_f491_4f6c_dd1d)
        };
        for index in (1..count).rev() {
            let swap = (next() as usize) % (index + 1);
            lines.swap(index, swap);
        }
        let mut sorted = lines.join(doc_eol);
        if trailing_eol {
            sorted.push_str(doc_eol);
        }
        if sorted == text[start..end] {
            return count;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &sorted);
        doc.dirty = true;
        count
    }

    pub fn sort_lines_locale(&mut self, cursors: &CursorSet, descending: bool) -> usize {
        let snapshot = self.active_document().text.clone();
        let text = &snapshot;
        let Some((first, last)) = cursors
            .positions
            .iter()
            .map(|(a, p)| ((*a).min(*p), (*a).max(*p)))
            .fold(None::<(usize, usize)>, |range, (start, end)| {
                Some(match range {
                    Some((first, last)) => (first.min(start), last.max(end)),
                    None => (start, end),
                })
            })
        else {
            return 0;
        };
        let line_starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        let line_of = |position: usize| text[..position.min(text.len())].matches('\n').count();
        let last_line_index = line_starts.len() - 1;
        let mut noselection = false;
        let (top_line, bottom_line, start, end, missing_eol) = if first == last {
            noselection = true;
            let mut bottom = last_line_index;
            if line_starts[bottom] == text.len() && bottom > 0 {
                bottom -= 1;
            }
            (
                0,
                bottom,
                0,
                text.len(),
                line_starts[last_line_index] != text.len(),
            )
        } else {
            let forward = first < last;
            let top_line = line_of(if forward { first } else { last });
            let start = line_starts[top_line];
            let end_position = if forward { last } else { first }.min(text.len());
            let mut bottom_line = line_of(end_position);
            let missing;
            let end;
            if line_starts[bottom_line] == end_position {
                bottom_line = bottom_line.saturating_sub(1);
                end = line_starts[bottom_line + 1];
                missing = false;
            } else if bottom_line == last_line_index {
                missing = true;
                end = text.len();
            } else {
                missing = false;
                end = line_starts[bottom_line + 1];
            }
            (top_line, bottom_line, start, end, missing)
        };
        if bottom_line < top_line {
            return 0;
        }
        let line_count = bottom_line - top_line + 1;
        if line_count < 2 {
            return line_count;
        }
        let doc_eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = Vec::with_capacity(line_count);
        for line in top_line..=bottom_line {
            let line_start = line_starts[line];
            let next_start = line_starts
                .get(line + 1)
                .copied()
                .unwrap_or(text.len())
                .min(end);
            let content = &text[line_start.min(end)..next_start];
            lines.push(content.to_owned());
        }
        if missing_eol {
            if let Some(last) = lines.last_mut() {
                last.push_str(doc_eol);
            }
        }
        let key = |line: &str| line.trim_end_matches(['\r', '\n']).to_owned();
        if descending {
            lines.sort_by(|a, b| locale_compare(&key(b), &key(a)));
        } else {
            lines.sort_by(|a, b| locale_compare(&key(a), &key(b)));
        }
        let mut sorted = lines.concat();
        if missing_eol {
            if sorted.ends_with("\r\n") {
                sorted.truncate(sorted.len() - 2);
            } else if sorted.ends_with('\n') || sorted.ends_with('\r') {
                sorted.truncate(sorted.len() - 1);
            }
        }
        let replacement = &text[start..end];
        if sorted == replacement {
            return line_count;
        }
        let _ = noselection;
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &sorted);
        doc.dirty = true;
        line_count
    }

    fn sort_selected_lines(
        &mut self,
        cursors: &CursorSet,
        descending: bool,
        ignore_case: bool,
    ) -> usize {
        let text = &self.active_document().text;
        let Some((first, last)) = cursors
            .positions
            .iter()
            .map(|(a, p)| ((*a).min(*p), (*a).max(*p)))
            .fold(None::<(usize, usize)>, |range, (start, end)| {
                Some(match range {
                    Some((first, last)) => (first.min(start), last.max(end)),
                    None => (start, end),
                })
            })
        else {
            return 0;
        };
        let start = text[..first.min(text.len())]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let last_line_start = text[..last.min(text.len())]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let end = text[last_line_start..]
            .find('\n')
            .map_or(text.len(), |i| last_line_start + i + 1);
        let mut lines: Vec<&str> = text[start..end].split_inclusive('\n').collect();
        if lines.len() < 2 {
            return lines.len();
        }
        if ignore_case {
            lines.sort_by_cached_key(|line| line.trim_end_matches(['\r', '\n']).to_uppercase());
        } else {
            lines.sort_unstable_by_key(|line| line.trim_end_matches(['\r', '\n']));
        }
        if descending {
            lines.reverse();
        }
        let replacement = lines.concat();
        let count = lines.len();
        drop(lines);
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text.replace_range(start..end, &replacement);
        doc.dirty = true;
        count
    }

    pub fn trim_leading_whitespace(&mut self) -> usize {
        self.trim_leading_whitespace_in_selection(0, 0)
    }

    /// Trim the lines touched by a byte selection, or the whole document for a caret.
    pub fn trim_leading_whitespace_in_selection(&mut self, anchor: usize, caret: usize) -> usize {
        self.trim_line_edges(anchor, caret, true, false)
    }

    pub fn trim_both_whitespace_in_selection(&mut self, anchor: usize, caret: usize) -> usize {
        self.trim_line_edges(anchor, caret, true, true)
    }

    pub fn trim_trailing_whitespace_in_selection(&mut self, anchor: usize, caret: usize) -> usize {
        self.trim_line_edges(anchor, caret, false, true)
    }

    fn trim_line_edges(
        &mut self,
        anchor: usize,
        caret: usize,
        leading: bool,
        trailing: bool,
    ) -> usize {
        let text = &self.active_document().text;
        let mut start = anchor.min(caret).min(text.len());
        let end = anchor.max(caret).min(text.len());
        let whole_document = start == end;
        if start > 0 && text.as_bytes().get(start - 1..=start) == Some(b"\r\n") {
            start -= 1;
        }
        let mut output = String::with_capacity(text.len());
        let mut changed = 0;
        let mut offset = 0;
        for line in text.split_inclusive(['\r', '\n']) {
            let line_end = offset + line.len();
            if whole_document || (offset < end && start < line_end) {
                let body = line.trim_end_matches(['\r', '\n']);
                let trimmed = if leading {
                    body.trim_start_matches([' ', '\t'])
                } else {
                    body
                };
                let trimmed = if trailing {
                    trimmed.trim_end_matches([' ', '\t'])
                } else {
                    trimmed
                };
                changed += usize::from(trimmed.len() != body.len());
                output.push_str(trimmed);
                output.push_str(&line[body.len()..]);
            } else {
                output.push_str(line);
            }
            offset = line_end;
        }
        if changed != 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = output;
            doc.dirty = true;
        }
        changed
    }

    pub fn trim_trailing_whitespace(&mut self) -> usize {
        self.trim_trailing_whitespace_in_selection(0, 0)
    }

    /// Remove zero-length lines throughout the document, preserving whitespace-only lines.
    pub fn remove_empty_lines(&mut self) -> usize {
        self.remove_empty_lines_in_selection(0, 0)
    }

    pub fn remove_empty_lines_in_selection(&mut self, anchor: usize, caret: usize) -> usize {
        self.remove_blank_lines(anchor, caret, false)
    }

    pub fn remove_whitespace_only_lines_in_selection(
        &mut self,
        anchor: usize,
        caret: usize,
    ) -> usize {
        self.remove_blank_lines(anchor, caret, true)
    }

    fn remove_blank_lines(&mut self, anchor: usize, caret: usize, include_spaces: bool) -> usize {
        let text = &self.active_document().text;
        let start = anchor.min(caret).min(text.len());
        let end = anchor.max(caret).min(text.len());
        let whole_document = start == end;
        let mut output = String::with_capacity(text.len());
        let mut lines = text.split_inclusive(['\r', '\n']).peekable();
        let mut removed = 0;
        let mut offset = 0;
        let mut last_kept_end = 0;
        while let Some(line) = lines.next() {
            let crlf = line.ends_with('\r') && lines.peek() == Some(&"\n");
            let line_end = offset + line.len() + usize::from(crlf);
            let body = line.trim_end_matches(['\r', '\n']);
            let blank =
                body.is_empty() || (include_spaces && body.trim_matches([' ', '\t']).is_empty());
            if blank && (whole_document || (start <= offset && line_end <= end)) {
                removed += 1;
            } else {
                output.push_str(line);
                if crlf {
                    output.push('\n');
                }
                last_kept_end = line_end;
            }
            if crlf {
                lines.next();
            }
            offset = line_end;
        }
        // A final line ending creates an empty last line, even after removing
        // all physical empty lines above.
        let trimmed_end = output.trim_end_matches(['\r', '\n']).len();
        let trailing_bytes = output.len() - trimmed_end;
        if trailing_bytes != 0
            && (whole_document || (end == text.len() && start <= last_kept_end - trailing_bytes))
        {
            output.truncate(trimmed_end);
            removed += 1;
        }
        if removed != 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = output;
            doc.dirty = true;
        }
        removed
    }

    pub fn remove_consecutive_duplicate_lines(&mut self, anchor: usize, caret: usize) -> usize {
        let text = &self.active_document().text;
        let start = anchor.min(caret).min(text.len());
        let end = anchor.max(caret).min(text.len());
        let mut endings = text.match_indices(['\r', '\n']).peekable();
        let mut previous = None;
        let mut output = String::with_capacity(text.len());
        let mut removed = 0;
        let mut offset = 0;
        while offset < text.len() {
            let (line_end, ending) = endings.next().unwrap_or((text.len(), ""));
            let mut next = line_end + ending.len();
            if ending == "\r" && endings.peek() == Some(&(next, "\n")) {
                endings.next();
                next += 1;
            }
            let line = &text[offset..next];
            let selected = start == end || (offset < end && start < next);
            if selected && previous == Some(line) {
                removed += 1;
            } else {
                output.push_str(line);
            }
            previous = selected.then_some(line);
            offset = next;
        }
        if removed != 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = output;
            doc.dirty = true;
        }
        removed
    }

    pub fn remove_duplicate_lines(&mut self) -> usize {
        let text = &self.active_document().text;
        let mut seen = std::collections::HashSet::new();
        let mut result = String::with_capacity(text.len());
        let mut removed = 0;
        for line in text.split_inclusive('\n') {
            let key = line.trim_end_matches(['\r', '\n']);
            if seen.insert(key) {
                result.push_str(line);
            } else {
                removed += 1;
            }
        }
        if removed == 0 {
            return 0;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        doc.text = result;
        doc.dirty = true;
        removed
    }

    pub fn insert_at_cursors(&mut self, cursors: &mut [usize], value: &str) {
        if cursors.is_empty() {
            return;
        }
        self.save_undo();
        let doc = self.active_document_mut();
        cursors.sort_unstable();
        for (offset, cursor) in cursors.iter_mut().enumerate() {
            let at = (*cursor + offset * value.len()).min(doc.text.len());
            doc.text.insert_str(at, value);
            *cursor = at + value.len();
        }
        doc.dirty = true;
    }

    pub fn select_all_matching_occurrences(
        &self,
        cursors: &mut CursorSet,
        case_sensitive: bool,
        whole_word: bool,
    ) -> usize {
        let text = &self.active_document().text;
        if cursors
            .positions
            .first()
            .is_some_and(|(anchor, caret)| anchor == caret)
        {
            cursors.select_words(text);
        }
        let Some(query) = cursors
            .positions
            .first()
            .and_then(|&(anchor, caret)| text.get(anchor.min(caret)..anchor.max(caret)))
            .filter(|query| !query.is_empty())
        else {
            return 0;
        };
        let char_count = query.chars().count();
        cursors.positions = self
            .find_all(query, case_sensitive, whole_word)
            .into_iter()
            .map(|start| {
                let end = text[start..]
                    .char_indices()
                    .nth(char_count)
                    .map_or(text.len(), |(offset, _)| start + offset);
                (start, end)
            })
            .collect();
        cursors.positions.len()
    }

    pub fn select_next_matching_occurrence(
        &self,
        cursors: &mut CursorSet,
        case_sensitive: bool,
        whole_word: bool,
    ) -> bool {
        let text = &self.active_document().text;
        let Some(&(anchor, caret)) = cursors.positions.first() else {
            return false;
        };
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        let Some(query) = text.get(start..end).filter(|query| !query.is_empty()) else {
            return false;
        };
        let char_count = query.chars().count();
        let matches = self.find_all(query, case_sensitive, whole_word);
        let ranges = |start: usize| {
            let end = text[start..]
                .char_indices()
                .nth(char_count)
                .map_or(text.len(), |(offset, _)| start + offset);
            (start, end)
        };
        let next = matches
            .iter()
            .copied()
            .filter(|&candidate| candidate >= end)
            .chain(
                matches
                    .iter()
                    .copied()
                    .filter(|&candidate| candidate < start),
            )
            .map(ranges)
            .next();
        let Some(range) = next else {
            return false;
        };
        cursors.add_selection(range.0, range.1);
        true
    }

    pub fn find_all(&self, query: &str, case_sensitive: bool, whole_word: bool) -> Vec<usize> {
        if query.is_empty() {
            return Vec::new();
        }
        let source = &self.active_document().text;
        if case_sensitive {
            return source
                .match_indices(query)
                .filter_map(|(index, _)| {
                    if whole_word {
                        let before = source[..index].chars().next_back();
                        let after = source[index + query.len()..].chars().next();
                        if before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                            || after.is_some_and(|c| c.is_alphanumeric() || c == '_')
                        {
                            return None;
                        }
                    }
                    Some(index)
                })
                .collect();
        }
        let needle = query.to_lowercase();
        let boundaries: Vec<usize> = source
            .char_indices()
            .map(|(index, _)| index)
            .chain(std::iter::once(source.len()))
            .collect();
        let query_chars = query.chars().count();
        boundaries
            .windows(query_chars + 1)
            .filter_map(|window| {
                let start = window[0];
                let end = *window.last().unwrap();
                if source[start..end].to_lowercase() != needle {
                    return None;
                }
                if whole_word {
                    let before = source[..start].chars().next_back();
                    let after = source[end..].chars().next();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                        || after.is_some_and(|c| c.is_alphanumeric() || c == '_')
                    {
                        return None;
                    }
                }
                Some(start)
            })
            .collect()
    }

    /// Next/previous match relative to `from` with wrap-around, returning the
    /// selection span Notepad++ selects (`processFindNext`).
    pub fn find_span(
        &self,
        query: &str,
        from: usize,
        forward: bool,
        case_sensitive: bool,
        whole_word: bool,
    ) -> Option<(usize, usize)> {
        if query.is_empty() {
            return None;
        }
        let matches = self.find_all(query, case_sensitive, whole_word);
        let start = if forward {
            matches
                .iter()
                .copied()
                .find(|position| *position >= from)
                .or_else(|| matches.first().copied())?
        } else {
            matches
                .iter()
                .copied()
                .rev()
                .find(|position| *position < from)
                .or_else(|| matches.last().copied())?
        };
        Some((start, (start + query.len()).min(self.active_document().text.len())))
    }

    pub fn find_next(&self, query: &str, from: usize) -> Option<usize> {
        if query.is_empty() {
            None
        } else {
            self.active_document().text[from..]
                .find(query)
                .map(|i| from + i)
        }
    }

    pub fn replace_next(
        &mut self,
        cursors: &mut CursorSet,
        query: &str,
        replacement: &str,
        case_sensitive: bool,
        whole_word: bool,
    ) -> bool {
        let (anchor, caret) = cursors.positions.first().copied().unwrap_or((0, 0));
        let matches = self.find_all(query, case_sensitive, whole_word);
        let selection_start = anchor.min(caret);
        let selection_end = anchor.max(caret);
        let selected_match_end = self.active_document().text[selection_start..]
            .char_indices()
            .nth(query.chars().count())
            .map_or(self.active_document().text.len(), |(offset, _)| {
                selection_start + offset
            });
        let (start, end) = if selection_start < selection_end
            && selection_end == selected_match_end
            && matches.contains(&selection_start)
        {
            (selection_start, selection_end)
        } else {
            let from = anchor.max(caret);
            let Some(start) = matches
                .iter()
                .copied()
                .find(|position| *position >= from)
                .or_else(|| matches.first().copied())
            else {
                return false;
            };
            let end = self.active_document().text[start..]
                .char_indices()
                .nth(query.chars().count())
                .map_or(self.active_document().text.len(), |(offset, _)| {
                    start + offset
                });
            (start, end)
        };
        let mut range = [(start, end)];
        self.replace_selections(&mut range, replacement);
        cursors.positions = vec![(start + replacement.len(), start + replacement.len())];
        true
    }
}

/// Direct Scintilla cursor/edit operations used by the shortcut and
/// Scintilla-action parity fixtures. These mirror the upstream
/// `Editor::KeyCommand`, `Editor::HorizontalMove`, `Editor::DelWordOrLine`,
/// `Editor::Indent`, and `Editor::Duplicate` dispatch paths without going
/// through Notepad++ menu IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScintillaAction {
    SelectAll,
    Clear,
    ClearAll,
    Undo,
    Redo,
    NewLine,
    Tab,
    BackTab,
    FormFeed,
    SelectionDuplicate,
    LineCut,
    LineCopy,
    LineDelete,
    LineDuplicate,
    LineTranspose,
    Cancel,
    ScrollCaret,
    MoveCaretInsideView,
    ZoomIn,
    ZoomOut,
    SetZoom,
    EditToggleOvertype,
    LineScrollDown,
    LineScrollUp,
    WordPartLeft,
    WordPartLeftExtend,
    WordPartRight,
    WordPartRightExtend,
    HomeDisplay,
    HomeDisplayExtend,
    HomeWrap,
    HomeWrapExtend,
    VCHomeDisplay,
    VCHomeDisplayExtend,
    VCHomeWrap,
    VCHomeWrapExtend,
    LineEndDisplay,
    LineEndDisplayExtend,
    LineEndWrap,
    LineEndWrapExtend,
    LineDown,
    LineDownExtend,
    LineUp,
    LineUpExtend,
    CharLeft,
    CharLeftExtend,
    CharRight,
    CharRightExtend,
    WordLeft,
    WordLeftExtend,
    WordRight,
    WordRightExtend,
    WordLeftEnd,
    WordLeftEndExtend,
    WordRightEnd,
    WordRightEndExtend,
    Home,
    HomeExtend,
    LineEnd,
    LineEndExtend,
    VCHome,
    VCHomeExtend,
    DocumentStart,
    DocumentStartExtend,
    DocumentEnd,
    DocumentEndExtend,
    ParaDown,
    ParaDownExtend,
    ParaUp,
    ParaUpExtend,
    DeleteBack,
    DeleteBackNotLine,
    DelWordLeft,
    DelWordRight,
    DelWordRightEnd,
    DelLineLeft,
    DelLineRight,
    LinesJoin,
    PageUp,
    PageUpExtend,
    PageDown,
    PageDownExtend,
    StutteredPageUp,
    StutteredPageUpExtend,
    StutteredPageDown,
    StutteredPageDownExtend,
    LineDownRectExtend,
    LineUpRectExtend,
    CharLeftRectExtend,
    CharRightRectExtend,
    HomeRectExtend,
    VCHomeRectExtend,
    LineEndRectExtend,
    PageUpRectExtend,
    PageDownRectExtend,
    RotateSelection,
    SwapMainAnchorCaret,
}

impl ScintillaAction {
    /// Message ID from upstream `Scintilla.h`.
    pub fn message(self) -> u32 {
        match self {
            Self::SelectAll => 2013,
            Self::Clear => 2180,
            Self::ClearAll => 2004,
            Self::Undo => 2176,
            Self::Redo => 2011,
            Self::NewLine => 2329,
            Self::Tab => 2327,
            Self::BackTab => 2328,
            Self::FormFeed => 2330,
            Self::SelectionDuplicate => 2469,
            Self::LineCut => 2337,
            Self::LineCopy => 2455,
            Self::LineDelete => 2338,
            Self::LineDuplicate => 2404,
            Self::LineTranspose => 2339,
            Self::Cancel => 2325,
            Self::ScrollCaret => 2169,
            Self::MoveCaretInsideView => 2401,
            Self::ZoomIn => 2333,
            Self::ZoomOut => 2334,
            Self::SetZoom => 2373,
            Self::EditToggleOvertype => 2324,
            Self::LineScrollDown => 2342,
            Self::LineScrollUp => 2343,
            Self::WordPartLeft => 2390,
            Self::WordPartLeftExtend => 2391,
            Self::WordPartRight => 2392,
            Self::WordPartRightExtend => 2393,
            Self::HomeDisplay => 2345,
            Self::HomeDisplayExtend => 2346,
            Self::HomeWrap => 2349,
            Self::HomeWrapExtend => 2450,
            Self::VCHomeDisplay => 2652,
            Self::VCHomeDisplayExtend => 2653,
            Self::VCHomeWrap => 2453,
            Self::VCHomeWrapExtend => 2454,
            Self::LineEndDisplay => 2347,
            Self::LineEndDisplayExtend => 2348,
            Self::LineEndWrap => 2451,
            Self::LineEndWrapExtend => 2452,
            Self::LineDown => 2300,
            Self::LineDownExtend => 2301,
            Self::LineUp => 2302,
            Self::LineUpExtend => 2303,
            Self::CharLeft => 2304,
            Self::CharLeftExtend => 2305,
            Self::CharRight => 2306,
            Self::CharRightExtend => 2307,
            Self::WordLeft => 2308,
            Self::WordLeftExtend => 2309,
            Self::WordRight => 2310,
            Self::WordRightExtend => 2311,
            Self::Home => 2312,
            Self::HomeExtend => 2313,
            Self::LineEnd => 2314,
            Self::LineEndExtend => 2315,
            Self::DocumentStart => 2316,
            Self::DocumentStartExtend => 2317,
            Self::DocumentEnd => 2318,
            Self::DocumentEndExtend => 2319,
            Self::DeleteBack => 2326,
            Self::VCHome => 2331,
            Self::VCHomeExtend => 2332,
            Self::DelWordLeft => 2335,
            Self::DelWordRight => 2336,
            Self::DeleteBackNotLine => 2344,
            Self::DelLineLeft => 2395,
            Self::DelLineRight => 2396,
            Self::LinesJoin => 2288,
            Self::PageUp => 2320,
            Self::PageUpExtend => 2321,
            Self::PageDown => 2322,
            Self::PageDownExtend => 2323,
            Self::StutteredPageUp => 2435,
            Self::StutteredPageUpExtend => 2436,
            Self::StutteredPageDown => 2437,
            Self::StutteredPageDownExtend => 2438,
            Self::LineDownRectExtend => 2426,
            Self::LineUpRectExtend => 2427,
            Self::CharLeftRectExtend => 2428,
            Self::CharRightRectExtend => 2429,
            Self::HomeRectExtend => 2430,
            Self::VCHomeRectExtend => 2431,
            Self::LineEndRectExtend => 2432,
            Self::PageUpRectExtend => 2433,
            Self::PageDownRectExtend => 2434,
            Self::DelWordRightEnd => 2518,
            Self::ParaDown => 2413,
            Self::ParaDownExtend => 2414,
            Self::ParaUp => 2415,
            Self::ParaUpExtend => 2416,
            Self::WordLeftEnd => 2439,
            Self::WordLeftEndExtend => 2440,
            Self::WordRightEnd => 2441,
            Self::WordRightEndExtend => 2442,
            Self::RotateSelection => 2606,
            Self::SwapMainAnchorCaret => 2607,
        }
    }
}

/// Status observed after a direct Scintilla action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScintillaOutcome {
    pub text: String,
    pub selection: (usize, usize),
    pub clipboard: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WordClass {
    Space,
    NewLine,
    Word,
    Punctuation,
}

fn word_class(ch: char) -> WordClass {
    match ch {
        '\r' | '\n' => WordClass::NewLine,
        ' ' | '\t'..='\u{0d}' | '\u{7f}' => WordClass::Space,
        '_' => WordClass::Word,
        ch if ch.is_ascii_alphanumeric() || (!ch.is_ascii() && ch.is_alphanumeric()) => {
            WordClass::Word
        }
        _ => WordClass::Punctuation,
    }
}

fn next_char(text: &str, pos: usize) -> Option<(usize, char)> {
    if pos >= text.len() {
        None
    } else {
        text[pos..].char_indices().next().map(|(offset, ch)| (pos + offset, ch))
    }
}

fn prev_char(text: &str, pos: usize) -> Option<(usize, char)> {
    if pos == 0 {
        None
    } else {
        text[..pos.min(text.len())].char_indices().next_back()
    }
}

fn char_end(text: &str, pos: usize) -> usize {
    if text.as_bytes().get(pos..pos + 2) == Some(b"\r\n") {
        pos + 2
    } else {
        next_char(text, pos).map_or(pos, |(offset, ch)| offset + ch.len_utf8())
    }
}

fn char_start(text: &str, pos: usize) -> usize {
    if pos >= 2 && text.as_bytes().get(pos - 2..pos) == Some(b"\r\n") {
        pos - 2
    } else {
        prev_char(text, pos).map_or(pos, |(offset, _)| offset)
    }
}

fn line_start(text: &str, pos: usize) -> usize {
    text[..pos.min(text.len())]
        .rfind('\n')
        .map_or(0, |index| index + 1)
}

fn line_end(text: &str, pos: usize) -> usize {
    let pos = pos.min(text.len());
    text[pos..]
        .find(['\r', '\n'])
        .map_or(text.len(), |offset| pos + offset)
}

fn next_line_start(text: &str, line_start_pos: usize) -> usize {
    let bytes = text.as_bytes();
    let mut pos = line_start_pos.min(bytes.len());
    while pos < bytes.len() && bytes[pos] != b'\n' {
        pos += 1;
    }
    (pos + usize::from(pos < bytes.len())).min(bytes.len())
}

fn line_at(text: &str, pos: usize) -> usize {
    text[..pos.min(text.len())].matches('\n').count()
}

fn line_start_by_index(text: &str, target: usize) -> usize {
    if target == 0 {
        return 0;
    }
    let mut line = 0;
    for (index, ch) in text.char_indices() {
        if ch == '\n' {
            line += 1;
            if line == target {
                return index + 1;
            }
        }
    }
    text.len()
}

fn line_count(text: &str) -> usize {
    text.matches('\n').count() + 1
}

fn line_is_white(text: &str, line: usize) -> bool {
    let start = line_start_by_index(text, line);
    let end = line_end(text, start);
    text[start..end].chars().all(|ch| ch == ' ' || ch == '\t')
}

fn next_word_start(text: &str, pos: usize, forward: bool) -> usize {
    let pos = pos.min(text.len());
    if forward {
        let mut cursor = pos;
        let Some((_, first)) = next_char(text, cursor) else {
            return cursor;
        };
        let class = word_class(first);
        while let Some((offset, ch)) = next_char(text, cursor) {
            if word_class(ch) != class {
                break;
            }
            cursor = offset + ch.len_utf8();
        }
        while let Some((_, ch)) = next_char(text, cursor) {
            if word_class(ch) != WordClass::Space {
                break;
            }
            cursor += ch.len_utf8();
        }
        cursor
    } else {
        let mut cursor = pos;
        while let Some((offset, ch)) = prev_char(text, cursor) {
            if word_class(ch) != WordClass::Space {
                break;
            }
            cursor = offset;
        }
        if let Some((_, ch)) = prev_char(text, cursor) {
            let class = word_class(ch);
            while let Some((offset, ch)) = prev_char(text, cursor) {
                if word_class(ch) != class {
                    break;
                }
                cursor = offset;
            }
        }
        cursor
    }
}

fn next_word_end(text: &str, pos: usize, forward: bool) -> usize {
    let pos = pos.min(text.len());
    if forward {
        let mut cursor = pos;
        while let Some((_, ch)) = next_char(text, cursor) {
            if word_class(ch) != WordClass::Space {
                break;
            }
            cursor += ch.len_utf8();
        }
        if let Some((_, ch)) = next_char(text, cursor) {
            let class = word_class(ch);
            while let Some((offset, ch)) = next_char(text, cursor) {
                if word_class(ch) != class {
                    break;
                }
                cursor = offset + ch.len_utf8();
            }
        }
        cursor
    } else {
        let mut cursor = pos;
        if let Some((_, ch)) = prev_char(text, cursor) {
            if word_class(ch) != WordClass::Space {
                let class = word_class(ch);
                loop {
                    let Some((offset, ch)) = prev_char(text, cursor) else {
                        break;
                    };
                    if word_class(ch) != class {
                        break;
                    }
                    cursor = offset;
                }
            }
        }
        while let Some((offset, ch)) = prev_char(text, cursor) {
            if word_class(ch) != WordClass::Space {
                break;
            }
            cursor = offset;
        }
        cursor
    }
}

fn vc_home(text: &str, pos: usize) -> usize {
    let start = line_start(text, pos);
    let end = line_end(text, start);
    let mut text_start = start;
    while text_start < end {
        let ch = text[text_start..].chars().next().unwrap();
        if ch != ' ' && ch != '\t' {
            break;
        }
        text_start += ch.len_utf8();
    }
    if pos == text_start { start } else { text_start }
}

fn para_up(text: &str, pos: usize) -> usize {
    let mut line = line_at(text, pos) as isize;
    let start = line_start_by_index(text, line as usize);
    if pos == start {
        line -= 1;
    }
    while line >= 0 && line_is_white(text, line as usize) {
        line -= 1;
    }
    while line >= 0 && !line_is_white(text, line as usize) {
        line -= 1;
    }
    line += 1;
    line_start_by_index(text, line.max(0) as usize)
}

fn para_down(text: &str, pos: usize) -> usize {
    let total = line_count(text);
    let mut line = line_at(text, pos);
    while line < total && !line_is_white(text, line) {
        line += 1;
    }
    while line < total && line_is_white(text, line) {
        line += 1;
    }
    if line < total {
        line_start_by_index(text, line)
    } else {
        line_end(text, line_start_by_index(text, total.saturating_sub(1)))
    }
}

fn column_at(text: &str, pos: usize, tab: usize) -> usize {
    let start = line_start(text, pos);
    let mut column = 0;
    let mut index = start;
    while index < pos.min(text.len()) {
        let ch = text[index..].chars().next().unwrap();
        if ch == '\t' {
            column = (column / tab + 1) * tab;
        } else {
            column += 1;
        }
        index += ch.len_utf8();
    }
    column
}

fn move_vertical_to(text: &str, pos: usize, delta: isize, tab: usize) -> usize {
    let lines: Vec<&str> = text.split('\n').collect();
    let line = line_at(text, pos) as isize;
    let column = column_at(text, pos, tab);
    let target = (line + delta).clamp(0, lines.len().saturating_sub(1) as isize) as usize;
    let target_line = lines[target].strip_suffix('\r').unwrap_or(lines[target]);
    let mut offset: usize = lines.iter().take(target).map(|line| line.len() + 1).sum();
    let mut current = 0;
    for ch in target_line.chars() {
        let next = if ch == '\t' {
            (current / tab + 1) * tab
        } else {
            current + 1
        };
        if next > column {
            break;
        }
        offset += ch.len_utf8();
        current = next;
        if current == column {
            break;
        }
    }
    offset
}

fn move_vertical_to_after_tab(text: &str, pos: usize, delta: isize, tab: usize) -> usize {
    let lines: Vec<&str> = text.split('\n').collect();
    let line = line_at(text, pos) as isize;
    let column = column_at(text, pos, tab);
    let target = (line + delta).clamp(0, lines.len().saturating_sub(1) as isize) as usize;
    let target_line = lines[target].strip_suffix('\r').unwrap_or(lines[target]);
    let mut offset: usize = lines.iter().take(target).map(|line| line.len() + 1).sum();
    let mut current = 0;
    for ch in target_line.chars() {
        let next = if ch == '\t' {
            (current / tab + 1) * tab
        } else {
            current + 1
        };
        offset += ch.len_utf8();
        if next >= column {
            break;
        }
        current = next;
    }
    offset
}

fn set_line_indentation(text: &mut String, line: usize, indent: usize, tab: usize, use_tabs: bool) -> usize {
    let start = line_start_by_index(text, line);
    let end_line = line_end(text, start);
    let mut indent_end = start;
    while indent_end < end_line {
        let ch = text[indent_end..].chars().next().unwrap();
        if ch != ' ' && ch != '\t' {
            break;
        }
        indent_end += ch.len_utf8();
    }
    let current = column_at(text, indent_end, tab);
    if current == indent {
        return indent_end;
    }
    let mut replacement = String::new();
    if use_tabs {
        let tabs = indent / tab;
        replacement.extend(std::iter::repeat('\t').take(tabs));
    }
    let spaces = if use_tabs {
        indent % tab
    } else {
        indent
    };
    replacement.extend(std::iter::repeat(' ').take(spaces));
    text.replace_range(start..indent_end, &replacement);
    start + replacement.len()
}

fn line_indentation(text: &str, line: usize, tab: usize) -> usize {
    let start = line_start_by_index(text, line);
    let end = line_end(text, start);
    let mut column = 0;
    let mut index = start;
    while index < end {
        let ch = text[index..].chars().next().unwrap();
        if ch == ' ' {
            column += 1;
        } else if ch == '\t' {
            column = (column / tab + 1) * tab;
        } else {
            break;
        }
        index += ch.len_utf8();
    }
    column
}


fn move_after_delete(anchor: usize, caret: usize, start: usize, len: usize) -> (usize, usize) {
    let end = start + len;
    let adjust = |p: usize| {
        if p < start {
            p
        } else if p <= end {
            start
        } else {
            p - len
        }
    };
    (adjust(anchor), adjust(caret))
}


fn is_ascii_punctuation_char(ch: char) -> bool {
    matches!(
        ch,
        '!' | '"' | '#' | '$' | '%' | '&' | '\'' | '(' | ')' | '*' | '+' | ',' | '-'
            | '.' | '/' | ':' | ';' | '<' | '=' | '>' | '?' | '@' | '[' | '\\' | ']'
            | '^' | '_' | '`' | '{' | '|' | '}' | '~'
    )
}

fn is_word_part_separator(ch: char) -> bool {
    // Upstream: (WordCharacterClass(ch) == word) && IsPunctuation(ch).
    // IsPunctuation is ASCII-only, so only ASCII word characters that are
    // punctuation ('_') qualify.
    ch.is_ascii() && (ch.is_ascii_alphanumeric() || ch == '_') && is_ascii_punctuation_char(ch)
}

fn is_scintilla_space_char(ch: Option<char>) -> bool {
    matches!(ch, Some(' ')) || ch.is_some_and(|c| ('\u{09}'..='\u{0d}').contains(&c))
}

fn char_after(text: &str, pos: usize) -> Option<char> {
    next_char(text, pos).map(|(_, ch)| ch)
}

fn char_before(text: &str, pos: usize) -> Option<(usize, char)> {
    prev_char(text, pos)
}

fn word_part_left(text: &str, pos: usize) -> usize {
    if pos == 0 {
        return 0;
    }
    let mut pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
    let mut ce_start = char_after(text, pos).unwrap_or('\0');
    if is_word_part_separator(ce_start) {
        while pos > 0 && is_word_part_separator(char_after(text, pos).unwrap_or('\0')) {
            pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
        }
    }
    if pos > 0 {
        ce_start = char_after(text, pos).unwrap_or('\0');
        pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
        if ce_start.is_ascii_lowercase() {
            while pos > 0
                && char_after(text, pos).is_some_and(|ch| ch.is_ascii_lowercase())
            {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if !ch.is_ascii_uppercase() && !ch.is_ascii_lowercase() {
                pos += ch.len_utf8();
            }
        } else if ce_start.is_ascii_uppercase() {
            while pos > 0
                && char_after(text, pos).is_some_and(|ch| ch.is_ascii_uppercase())
            {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if !ch.is_ascii_uppercase() {
                pos += ch.len_utf8();
            }
        } else if ce_start.is_ascii_digit() {
            while pos > 0 && char_after(text, pos).is_some_and(|ch| ch.is_ascii_digit()) {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if !ch.is_ascii_digit() {
                pos += ch.len_utf8();
            }
        } else if is_ascii_punctuation_char(ce_start) {
            while pos > 0
                && char_after(text, pos).is_some_and(is_ascii_punctuation_char)
            {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if !is_ascii_punctuation_char(ch) {
                pos += ch.len_utf8();
            }
        } else if is_scintilla_space_char(Some(ce_start)) {
            while pos > 0
                && is_scintilla_space_char(char_after(text, pos))
            {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if !is_scintilla_space_char(Some(ch)) {
                pos += ch.len_utf8();
            }
        } else if !ce_start.is_ascii() {
            while pos > 0 && char_after(text, pos).is_some_and(|ch| !ch.is_ascii()) {
                pos = prev_char(text, pos).map_or(0, |(offset, _)| offset);
            }
            let ch = char_after(text, pos).unwrap_or('\0');
            if ch.is_ascii() {
                pos += ch.len_utf8();
            }
        } else {
            pos += char_after(text, pos).unwrap_or('\0').len_utf8();
        }
    }
    pos
}

fn word_part_right(text: &str, pos: usize) -> usize {
    let mut pos = pos.min(text.len());
    let mut ce_start = char_after(text, pos).unwrap_or('\0');
    if is_word_part_separator(ce_start) {
        while pos < text.len()
            && is_word_part_separator(char_after(text, pos).unwrap_or('\0'))
        {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
        ce_start = char_after(text, pos).unwrap_or('\0');
    }
    if !ce_start.is_ascii() {
        while pos < text.len() && char_after(text, pos).is_some_and(|ch| !ch.is_ascii()) {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
    } else if ce_start.is_ascii_lowercase() {
        while pos < text.len()
            && char_after(text, pos).is_some_and(|ch| ch.is_ascii_lowercase())
        {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
    } else if ce_start.is_ascii_uppercase() {
        let next_pos = next_char(text, pos).map_or(pos, |(o, c)| o + c.len_utf8());
        if char_after(text, next_pos).is_some_and(|ch| ch.is_ascii_lowercase()) {
            pos += ce_start.len_utf8();
            while pos < text.len()
                && char_after(text, pos).is_some_and(|ch| ch.is_ascii_lowercase())
            {
                if let Some((offset, ch)) = next_char(text, pos) {
                    pos = offset + ch.len_utf8();
                }
            }
        } else {
            while pos < text.len()
                && char_after(text, pos).is_some_and(|ch| ch.is_ascii_uppercase())
            {
                if let Some((offset, ch)) = next_char(text, pos) {
                    pos = offset + ch.len_utf8();
                }
            }
        }
        if char_after(text, pos).is_some_and(|ch| ch.is_ascii_lowercase())
            && char_before(text, pos).is_some_and(|(_, ch)| ch.is_ascii_uppercase())
        {
            if let Some((offset, _)) = char_before(text, pos) {
                pos = offset;
            }
        }
    } else if ce_start.is_ascii_digit() {
        while pos < text.len() && char_after(text, pos).is_some_and(|ch| ch.is_ascii_digit()) {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
    } else if is_ascii_punctuation_char(ce_start) {
        while pos < text.len()
            && char_after(text, pos).is_some_and(is_ascii_punctuation_char)
        {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
    } else if is_scintilla_space_char(Some(ce_start)) {
        while pos < text.len() && is_scintilla_space_char(char_after(text, pos)) {
            if let Some((offset, ch)) = next_char(text, pos) {
                pos = offset + ch.len_utf8();
            }
        }
    } else {
        if let Some((offset, ch)) = next_char(text, pos) {
            pos = offset + ch.len_utf8();
        }
    }
    pos
}

fn word_part_position(text: &str, pos: usize, forwards: bool) -> usize {
    if forwards {
        word_part_right(text, pos)
    } else {
        word_part_left(text, pos)
    }
}

fn selection_range(selection: (usize, usize)) -> (usize, usize) {
    (selection.0.min(selection.1), selection.0.max(selection.1))
}

impl EditorState {
    /// Apply a direct Scintilla action to the active document and selection.
    /// Return the resulting text, selection and clipboard text when the action
    /// writes to the clipboard.
    pub fn apply_scintilla_action(
        &mut self,
        selection: &mut (usize, usize),
        action: ScintillaAction,
    ) -> ScintillaOutcome {
        let mut clipboard = None;
        let text = self.active_document().text.clone();
        let (anchor, caret) = *selection;
        let tab = 4usize;
        let eol = match self.active_document().newline.as_str() {
            "CRLF" => "\r\n",
            "CR" => "\r",
            _ => "\n",
        }
        .to_string();
        let collapse = |selection: &mut (usize, usize), position: usize| {
            *selection = (position, position);
        };
        match action {
            ScintillaAction::SelectAll => {
                *selection = (text.len(), 0); // SCI_SETSEL(0, len) -> anchor=0, caret=len? fixed below
                *selection = (0, text.len());
            }
            ScintillaAction::Clear => {
                if anchor != caret {
                    let (start, end) = selection_range((anchor, caret));
                    let mut ranges = [(start, end)];
                    self.replace_selections(&mut ranges, "");
                    let len = end - start;
                    *selection = move_after_delete(anchor, caret, start, len);
                } else {
                    let start = caret.min(text.len());
                    let end = char_end(&text, start);
                    if end > start {
                        let mut ranges = [(start, end)];
                        self.replace_selections(&mut ranges, "");
                        *selection = move_after_delete(anchor, caret, start, end - start);
                    }
                }
            }
            ScintillaAction::ClearAll => {
                if !text.is_empty() {
                    let mut ranges = [(0, text.len())];
                    self.replace_selections(&mut ranges, "");
                }
                collapse(selection, 0);
            }
            ScintillaAction::Undo => {
                self.undo();
                let len = self.active_document().text.len();
                *selection = (anchor.min(len), caret.min(len));
            }
            ScintillaAction::Redo => {
                self.redo();
                let len = self.active_document().text.len();
                *selection = (anchor.min(len), caret.min(len));
            }
            ScintillaAction::NewLine => {
                let (start, end) = selection_range((anchor, caret));
                let mut ranges = [(start, end)];
                self.replace_selections(&mut ranges, &eol);
                let caret_pos = start + eol.len();
                let working = self.active_document().text.clone();
                let current_line = line_at(&working, caret_pos);
                let mut previous_line = current_line as isize - 1;
                while previous_line >= 0 {
                    let ls = line_start_by_index(&working, previous_line as usize);
                    if line_end(&working, ls) > ls {
                        break;
                    }
                    previous_line -= 1;
                }
                if previous_line >= 0 {
                    let indent = line_indentation(&working, previous_line as usize, tab);
                    let mut updated = working.clone();
                    let pos = set_line_indentation(&mut updated, current_line, indent, tab, true);
                    if updated != working {
                        let mut ranges = [(0, working.len())];
                        self.replace_selections(&mut ranges, &updated);
                    }
                    let target = if updated != working {
                        line_start_by_index(&updated, current_line)
                            + line_indentation(&updated, current_line, tab)
                    } else {
                        caret_pos
                    };
                    let _ = pos;
                    collapse(selection, target);
                } else {
                    collapse(selection, caret_pos);
                }
            }
            ScintillaAction::Tab | ScintillaAction::BackTab => {
                let forwards = action == ScintillaAction::Tab;
                let mut working = text.clone();
                let line = line_at(&working, caret);
                if anchor == caret || line_at(&working, anchor) == line {
                    // Clear any same-line selection before indentation logic.
                    let mut selection_text = working.clone();
                    let removed = if anchor != caret {
                        let (start, end) = selection_range((anchor, caret));
                        selection_text.replace_range(start..end, "");
                        let _ = &mut selection_text;
                        let removed = end - start;
                        let adjusted = move_after_delete(anchor, caret, start, removed);
                        working = selection_text;
                        Some((adjusted.0, adjusted.1, removed))
                    } else {
                        None
                    };
                    let _ = removed;
                    let (new_anchor, mut new_caret) = if anchor != caret {
                        let (start, end) = selection_range((anchor, caret));
                        let adjusted = move_after_delete(anchor, caret, start, end - start);
                        adjusted
                    } else {
                        (anchor, caret)
                    };
                    let line = line_at(&working, new_caret);
                    let column = column_at(&working, new_caret, tab);
                    let indent_start = line_start_by_index(&working, line);
                    let indent_end = {
                        let end_line = line_end(&working, indent_start);
                        let mut index = indent_start;
                        while index < end_line {
                            let ch = working[index..].chars().next().unwrap();
                            if ch != ' ' && ch != '\t' {
                                break;
                            }
                            index += ch.len_utf8();
                        }
                        index
                    };
                    let indent_column = column_at(&working, indent_end, tab);
                    if column <= indent_column {
                        let indentation = line_indentation(&working, line, tab);
                        let new_indent = if forwards {
                            indentation + tab - indentation % tab
                        } else {
                            indentation.saturating_sub(tab)
                        };
                        let pos = set_line_indentation(&mut working, line, new_indent, tab, true);
                        let mut ranges = [(0, text.len())];
                        self.replace_selections(&mut ranges, &working);
                        collapse(selection, pos);
                    } else if forwards {
                        let mut ranges = [(new_caret, new_caret)];
                        self.replace_selections(&mut ranges, "\t");
                        new_caret += 1;
                        let _ = new_anchor;
                        collapse(selection, new_caret);
                    } else {
                        let new_column = ((column.saturating_sub(1)) / tab) * tab;
                        let mut target = new_caret;
                        while column_at(&working, target, tab) > new_column && target > 0 {
                            target = char_start(&working, target);
                        }
                        collapse(selection, target);
                    }
                } else {
                    // Multi-line selection: indent/dedent complete lines.
                    let (first, last) = selection_range((anchor, caret));
                    let mut first_line = line_at(&working, first);
                    let mut last_line = line_at(&working, last);
                    if last_line > first_line
                        && line_start_by_index(&working, last_line) == last
                    {
                        last_line -= 1;
                    }
                    for line_index in (first_line..=last_line).rev() {
                        if forwards {
                            let indentation = line_indentation(&working, line_index, tab);
                            set_line_indentation(
                                &mut working,
                                line_index,
                                indentation + tab - indentation % tab,
                                tab,
                                true,
                            );
                        } else {
                            let indentation = line_indentation(&working, line_index, tab);
                            set_line_indentation(
                                &mut working,
                                line_index,
                                indentation.saturating_sub(tab),
                                tab,
                                true,
                            );
                        }
                    }
                    let _ = (&mut first_line, &mut last_line);
                    let mut ranges = [(0, text.len())];
                    self.replace_selections(&mut ranges, &working);
                    // Selection updated as upstream: recalc anchor/caret endpoints.
                    let new_first = line_start_by_index(&working, first_line);
                    let new_anchor = if anchor < caret {
                        new_first
                    } else {
                        let line = line_at(&working, anchor.min(working.len()));
                        line_start_by_index(&working, line)
                    };
                    let new_caret = if anchor < caret {
                        let line = line_at(&working, caret.min(working.len()));
                        line_start_by_index(&working, line)
                    } else {
                        new_first
                    };
                    *selection = (new_anchor, new_caret);
                }
            }
            ScintillaAction::FormFeed => {
                let (start, end) = selection_range((anchor, caret));
                let mut ranges = [(start, end)];
                self.replace_selections(&mut ranges, "\u{0c}");
                collapse(selection, start + 1);
            }
            ScintillaAction::SelectionDuplicate | ScintillaAction::LineDuplicate => {
                let line_mode = matches!(action, ScintillaAction::LineDuplicate) || anchor == caret;
                let (start, end) = if line_mode {
                    let line = line_at(&text, caret);
                    let ls = line_start_by_index(&text, line);
                    (ls, line_end(&text, ls))
                } else {
                    selection_range((anchor, caret))
                };
                let value = if line_mode {
                    format!("{eol}{}", &text[start..end])
                } else {
                    text[start..end].to_string()
                };
                let insert_at = end;
                let len = value.len();
                self.save_undo();
                let doc = self.active_document_mut();
                doc.text.insert_str(insert_at, &value);
                doc.dirty = true;
                let shift = |p: usize| if p > insert_at { p + len } else { p };
                *selection = (shift(anchor), shift(caret));
            }
            ScintillaAction::LineCopy | ScintillaAction::LineCut => {
                let (start, end) = selection_range((anchor, caret));
                let first_line = line_at(&text, start);
                let last_line = line_at(&text, end);
                let region_start = line_start_by_index(&text, first_line);
                let region_end = next_line_start(&text, line_start_by_index(&text, last_line));
                clipboard = Some(text[region_start..region_end].to_string());
                if action == ScintillaAction::LineCut {
                    let mut ranges = [(region_start, region_end)];
                    self.replace_selections(&mut ranges, "");
                    *selection = move_after_delete(
                        anchor,
                        caret,
                        region_start,
                        region_end - region_start,
                    );
                }
            }
            ScintillaAction::LineDelete => {
                let line = line_at(&text, caret);
                let start = line_start_by_index(&text, line);
                let end = next_line_start(&text, start);
                if end > start {
                    let mut ranges = [(start, end)];
                    self.replace_selections(&mut ranges, "");
                    *selection = move_after_delete(anchor, caret, start, end - start);
                }
            }
            ScintillaAction::LineTranspose => {
                let line = line_at(&text, caret);
                if line > 0 {
                    let start_prev = line_start_by_index(&text, line - 1);
                    let end_prev = line_end(&text, start_prev);
                    let start_current = line_start_by_index(&text, line);
                    let end_current = line_end(&text, start_current);
                    let previous = text[start_prev..end_prev].to_string();
                    let current = text[start_current..end_current].to_string();
                    let mut working = text.clone();
                    working.replace_range(start_current..end_current, "");
                    working.replace_range(start_prev..end_prev, "");
                    let separator = &text[end_prev..start_current];
                    let caret_pos = start_prev + current.len() + separator.len();
                    working.insert_str(start_prev, &current);
                    working.insert_str(caret_pos, &previous);
                    let mut ranges = [(0, text.len())];
                    self.replace_selections(&mut ranges, &working);
                    collapse(selection, caret_pos);
                }
            }
            ScintillaAction::LineDown | ScintillaAction::LineDownExtend => {
                let extend = matches!(action, ScintillaAction::LineDownExtend);
                let target = move_vertical_to(&text, caret, 1, tab);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::LineUp | ScintillaAction::LineUpExtend => {
                let extend = matches!(action, ScintillaAction::LineUpExtend);
                let target = move_vertical_to(&text, caret, -1, tab);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::CharLeft | ScintillaAction::CharLeftExtend => {
                if matches!(action, ScintillaAction::CharLeft) && anchor != caret {
                    let (start, _) = selection_range((anchor, caret));
                    collapse(selection, start);
                } else {
                    let target = char_start(&text, caret);
                    if matches!(action, ScintillaAction::CharLeftExtend) {
                        *selection = (anchor, target);
                    } else {
                        collapse(selection, target);
                    }
                }
            }
            ScintillaAction::CharRight | ScintillaAction::CharRightExtend => {
                if matches!(action, ScintillaAction::CharRight) && anchor != caret {
                    let (_, end) = selection_range((anchor, caret));
                    collapse(selection, end);
                } else {
                    let target = char_end(&text, caret);
                    if matches!(action, ScintillaAction::CharRightExtend) {
                        *selection = (anchor, target);
                    } else {
                        collapse(selection, target);
                    }
                }
            }
            ScintillaAction::WordLeft
            | ScintillaAction::WordLeftExtend
            | ScintillaAction::WordRight
            | ScintillaAction::WordRightExtend
            | ScintillaAction::WordLeftEnd
            | ScintillaAction::WordLeftEndExtend
            | ScintillaAction::WordRightEnd
            | ScintillaAction::WordRightEndExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::WordLeftExtend
                        | ScintillaAction::WordRightExtend
                        | ScintillaAction::WordLeftEndExtend
                        | ScintillaAction::WordRightEndExtend
                );
                let target = match action {
                    ScintillaAction::WordLeft | ScintillaAction::WordLeftExtend => {
                        next_word_start(&text, caret, false)
                    }
                    ScintillaAction::WordRight | ScintillaAction::WordRightExtend => {
                        next_word_start(&text, caret, true)
                    }
                    ScintillaAction::WordLeftEnd | ScintillaAction::WordLeftEndExtend => {
                        next_word_end(&text, caret, false)
                    }
                    _ => next_word_end(&text, caret, true),
                };
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::Home | ScintillaAction::HomeExtend => {
                let target = line_start(&text, caret);
                if matches!(action, ScintillaAction::HomeExtend) {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::LineEnd | ScintillaAction::LineEndExtend => {
                let target = line_end(&text, caret);
                if matches!(action, ScintillaAction::LineEndExtend) {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::VCHome | ScintillaAction::VCHomeExtend => {
                let target = vc_home(&text, caret);
                if matches!(action, ScintillaAction::VCHomeExtend) {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::DocumentStart | ScintillaAction::DocumentStartExtend => {
                if matches!(action, ScintillaAction::DocumentStartExtend) {
                    *selection = (anchor, 0);
                } else {
                    collapse(selection, 0);
                }
            }
            ScintillaAction::DocumentEnd | ScintillaAction::DocumentEndExtend => {
                if matches!(action, ScintillaAction::DocumentEndExtend) {
                    *selection = (anchor, text.len());
                } else {
                    collapse(selection, text.len());
                }
            }
            ScintillaAction::ParaDown | ScintillaAction::ParaDownExtend => {
                let target = para_down(&text, caret);
                if matches!(action, ScintillaAction::ParaDownExtend) {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::ParaUp | ScintillaAction::ParaUpExtend => {
                let target = para_up(&text, caret);
                if matches!(action, ScintillaAction::ParaUpExtend) {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::DeleteBack | ScintillaAction::DeleteBackNotLine => {
                let allow_line_start = matches!(action, ScintillaAction::DeleteBack);
                if anchor != caret {
                    let (start, end) = selection_range((anchor, caret));
                    let mut ranges = [(start, end)];
                    self.replace_selections(&mut ranges, "");
                    collapse(selection, start);
                } else {
                    let pos = caret.min(text.len());
                    if allow_line_start || pos != line_start(&text, pos) {
                        let start = char_start(&text, pos);
                        if start < pos {
                            let mut ranges = [(start, pos)];
                            self.replace_selections(&mut ranges, "");
                            *selection = move_after_delete(anchor, caret, start, pos - start);
                        }
                    }
                }
            }
            ScintillaAction::DelWordLeft
            | ScintillaAction::DelWordRight
            | ScintillaAction::DelWordRightEnd
            | ScintillaAction::DelLineLeft
            | ScintillaAction::DelLineRight => {
                let pos = caret.min(text.len());
                let (start, end) = match action {
                    ScintillaAction::DelWordLeft => (next_word_start(&text, pos, false), pos),
                    ScintillaAction::DelWordRight => (pos, next_word_start(&text, pos, true)),
                    ScintillaAction::DelWordRightEnd => (pos, next_word_end(&text, pos, true)),
                    ScintillaAction::DelLineLeft => (line_start(&text, pos), pos),
                    _ => (pos, line_end(&text, pos)),
                };
                if end > start {
                    let mut ranges = [(start, end)];
                    self.replace_selections(&mut ranges, "");
                    *selection = move_after_delete(anchor, caret, start, end - start);
                }
            }
            ScintillaAction::Cancel
            | ScintillaAction::ScrollCaret
            | ScintillaAction::MoveCaretInsideView
            | ScintillaAction::ZoomIn
            | ScintillaAction::ZoomOut
            | ScintillaAction::SetZoom
            | ScintillaAction::EditToggleOvertype
            | ScintillaAction::LineScrollDown
            | ScintillaAction::LineScrollUp => {
                // Single-selection buffer/selection state is unchanged.
            }
            ScintillaAction::WordPartLeft
            | ScintillaAction::WordPartLeftExtend
            | ScintillaAction::WordPartRight
            | ScintillaAction::WordPartRightExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::WordPartLeftExtend | ScintillaAction::WordPartRightExtend
                );
                let forwards = matches!(
                    action,
                    ScintillaAction::WordPartRight | ScintillaAction::WordPartRightExtend
                );
                let target = word_part_position(&text, caret, forwards);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::HomeDisplay
            | ScintillaAction::HomeDisplayExtend
            | ScintillaAction::HomeWrap
            | ScintillaAction::HomeWrapExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::HomeDisplayExtend | ScintillaAction::HomeWrapExtend
                );
                let target = line_start(&text, caret);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::VCHomeDisplay
            | ScintillaAction::VCHomeDisplayExtend
            | ScintillaAction::VCHomeWrap
            | ScintillaAction::VCHomeWrapExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::VCHomeDisplayExtend | ScintillaAction::VCHomeWrapExtend
                );
                let target = vc_home(&text, caret);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::LineEndDisplay
            | ScintillaAction::LineEndDisplayExtend
            | ScintillaAction::LineEndWrap
            | ScintillaAction::LineEndWrapExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::LineEndDisplayExtend | ScintillaAction::LineEndWrapExtend
                );
                let target = line_end(&text, caret);
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::LinesJoin => {
                // Upstream Editor::LinesJoin acts on the Scintilla target
                // range (the whole document for direct SCI_LINESJOIN): delete
                // each line EOL and insert a separating space when the
                // preceding character is not already a space.
                let mut joined = text.clone();
                let mut anchor = anchor.min(joined.len());
                let mut caret_pos = caret.min(joined.len());
                let mut changed = false;
                loop {
                    let Some(pos) = joined.find(['\r', '\n']) else {
                        break;
                    };
                    let width = if joined.as_bytes().get(pos..pos + 2) == Some(b"\r\n") {
                        2
                    } else {
                        1
                    };
                    let previous = joined[..pos].chars().next_back();
                    let insert = if previous == Some(' ') { 0 } else { 1 };
                    joined.replace_range(pos..pos + width, if insert == 1 { " " } else { "" });
                    let delta = insert as isize - width as isize;
                    if anchor > pos {
                        anchor = (anchor as isize + delta).max(pos as isize) as usize;
                    }
                    if caret_pos > pos {
                        caret_pos = (caret_pos as isize + delta).max(pos as isize) as usize;
                    }
                    changed = true;
                }
                // Scintilla's final LineEnd iteration for an unterminated last
                // line inserts one separating space at the document end.
                if changed && !text.is_empty() && !text.ends_with(['\r', '\n']) {
                    let extra = if joined.ends_with(' ') { 0 } else { 1 };
                    if extra == 1 {
                        joined.push(' ');
                        if anchor >= text.len() {
                            anchor = joined.len();
                        }
                        if caret_pos >= text.len() {
                            caret_pos = joined.len();
                        }
                    }
                }
                if changed {
                    self.save_undo();
                    let doc = self.active_document_mut();
                    doc.text = joined;
                    doc.dirty = true;
                    *selection = (anchor, caret_pos);
                }
            }
            ScintillaAction::PageUp
            | ScintillaAction::PageUpExtend
            | ScintillaAction::PageDown
            | ScintillaAction::PageDownExtend
            | ScintillaAction::StutteredPageUp
            | ScintillaAction::StutteredPageUpExtend
            | ScintillaAction::StutteredPageDown
            | ScintillaAction::StutteredPageDownExtend => {
                let extend = matches!(
                    action,
                    ScintillaAction::PageUpExtend
                        | ScintillaAction::PageDownExtend
                        | ScintillaAction::StutteredPageUpExtend
                        | ScintillaAction::StutteredPageDownExtend
                );
                let down = matches!(
                    action,
                    ScintillaAction::PageDown
                        | ScintillaAction::PageDownExtend
                        | ScintillaAction::StutteredPageDown
                        | ScintillaAction::StutteredPageDownExtend
                );
                // Scintilla page height depends on the visible viewport.
                // Use the fixture viewport's line height and page line count:
                // Notepad++ default 600px viewport / ~16px line height -> 37
                // lines; scrolled by one page in that direction. For headless
                // document fixtures only endpoints clamp to document bounds.
                let page_lines = 37isize;
                let delta = if down { page_lines } else { -page_lines };
                let current_line = line_at(&text, caret) as isize;
                let target_line = current_line + delta;
                let total_lines = line_count(&text) as isize;
                let target = if target_line >= total_lines {
                    text.len()
                } else if target_line < 0 {
                    0
                } else {
                    move_vertical_to(&text, caret, delta, tab)
                };
                if extend {
                    *selection = (anchor, target);
                } else {
                    collapse(selection, target);
                }
            }
            ScintillaAction::LineDownRectExtend | ScintillaAction::LineUpRectExtend => {
                // Rectangular vertical movement lands after a tab that crosses
                // the target column rather than before it.
                let delta = if action == ScintillaAction::LineDownRectExtend { 1 } else { -1 };
                let target = move_vertical_to_after_tab(&text, caret, delta, tab);
                *selection = (anchor, target);
            }
            ScintillaAction::CharLeftRectExtend
            | ScintillaAction::CharRightRectExtend
            | ScintillaAction::HomeRectExtend
            | ScintillaAction::VCHomeRectExtend
            | ScintillaAction::LineEndRectExtend
            | ScintillaAction::PageUpRectExtend
            | ScintillaAction::PageDownRectExtend => {
                let stream = match action {
                    ScintillaAction::CharLeftRectExtend => ScintillaAction::CharLeftExtend,
                    ScintillaAction::CharRightRectExtend => ScintillaAction::CharRightExtend,
                    ScintillaAction::HomeRectExtend => ScintillaAction::HomeExtend,
                    ScintillaAction::VCHomeRectExtend => ScintillaAction::VCHomeExtend,
                    ScintillaAction::LineEndRectExtend => ScintillaAction::LineEndExtend,
                    ScintillaAction::PageUpRectExtend => ScintillaAction::PageUpExtend,
                    ScintillaAction::PageDownRectExtend => ScintillaAction::PageDownExtend,
                    _ => unreachable!(),
                };
                return self.apply_scintilla_action(selection, stream);
            }
            ScintillaAction::RotateSelection => {
                // Single selection is unchanged by rotate.
            }
            ScintillaAction::SwapMainAnchorCaret => {
                *selection = (caret, anchor);
            }
        }
        let text = self.active_document().text.clone();
        ScintillaOutcome {
            text,
            selection: *selection,
            clipboard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs_and_undo() {
        let mut e = EditorState::new();
        e.active_document_mut().text = "abc".into();
        e.save_undo();
        e.active_document_mut().text = "abcd".into();
        e.undo();
        assert_eq!(e.active_document().text, "abc");
        e.redo();
        assert_eq!(e.active_document().text, "abcd");
        e.new_document();
        assert_eq!(e.documents.len(), 2);
        e.active_document_mut().text = "fn main() {\n  if ready {\n  }\n}\n".into();
        assert_eq!(e.foldable_line_ranges(), vec![(1, 2), (0, 3)]);
        e.active_document_mut().text = "Rust rust RUST".into();
        assert_eq!(e.replace_all_insensitive("rust", "go"), 3);
        assert_eq!(e.active_document().text, "go go go");
        e.active_document_mut().text = "Grüße GRÜßE".into();
        assert_eq!(e.replace_all_insensitive("grüße", "hi"), 2);
        assert_eq!(e.active_document().text, "hi hi");
        e.active_document_mut().text = "go go go".into();
        let mut cursors = vec![0, 3];
        e.insert_at_cursors(&mut cursors, "!");
        assert_eq!(e.active_document().text, "!go !go go");
        assert_eq!(e.find_all("go", true, true), vec![1, 5, 8]);
        let mut selections = vec![(0, 3), (4, 7)];
        assert_eq!(e.line_range_offsets(1, 1), (0, 10));
        let mut cursors = CursorSet::primary(2);
        cursors.add_cursor(5);
        cursors.add_selection(8, 6);
        assert_eq!(cursors.ranges(), &[(2, 2), (5, 5), (6, 8)]);
        let mut vertical = CursorSet::primary(2);
        vertical.move_vertical("abc\ndef\nghi", 1, false);
        assert_eq!(vertical.ranges()[0], (6, 6));
        let mut boundary = CursorSet::primary(5);
        boundary.move_line_boundary("abc\ndef\nghi", false, false);
        assert_eq!(boundary.ranges()[0], (4, 4));
        boundary.move_line_boundary("abc\ndef\nghi", true, false);
        assert_eq!(boundary.ranges()[0], (7, 7));
        let mut line_selection = CursorSet::primary(5);
        line_selection.select_lines("abc\ndef\nghi");
        assert_eq!(line_selection.ranges()[0], (4, 8));
        cursors.move_horizontal(2, 12, false);
        assert_eq!(cursors.ranges()[0], (4, 4));
        cursors.collapse_to(0, 4);
        cursors.extend_to(1, 9);
        assert_eq!(cursors.ranges(), &[(4, 4), (7, 9), (10, 10)]);
        e.replace_selections(&mut selections, "X");
        let mut delete = CursorSet::primary(0);
        assert_eq!(e.delete_at_cursors(&mut delete), 1);
        assert_eq!(e.active_document().text, " X go");
        let mut overlapping = vec![(0, 2), (1, 3)];
        e.replace_selections(&mut overlapping, "Y");
        assert_eq!(e.active_document().text, "Ygo");
        let mut backspace = CursorSet::primary(1);
        assert_eq!(e.backspace_at_cursors(&mut backspace), 1);
        assert_eq!(e.active_document().text, "go");
        e.active_document_mut().text = "hello world".into();
        let mut word_backspace = CursorSet::primary(11);
        assert_eq!(e.delete_word_backward(&mut word_backspace), 1);
        assert_eq!(e.active_document().text, "hello");
        e.active_document_mut().text = "hello world  next".into();
        let mut word_delete = CursorSet::primary(6);
        assert_eq!(e.delete_word_forward(&mut word_delete), 1);
        assert_eq!(e.active_document().text, "hello next");
        e.active_document_mut().text = "你好 world".into();
        let mut unicode_word_delete = CursorSet::primary(0);
        assert_eq!(e.delete_word_forward(&mut unicode_word_delete), 1);
        assert_eq!(e.active_document().text, "world");
        e.active_document_mut().text = "go".into();
        let mut duplicate = CursorSet::primary(1);
        assert_eq!(e.duplicate_lines_at_cursors(&mut duplicate), 1);
        assert_eq!(e.active_document().text, "go\ngo");
        let mut kill = CursorSet::primary(1);
        assert_eq!(e.delete_to_line_end(&mut kill), 1);
        assert_eq!(e.active_document().text, "g\ngo");
        e.active_document_mut().text = "one\ntwo\nthree\n".into();
        let mut line_delete = CursorSet::primary(5);
        assert_eq!(e.delete_lines_at_cursors(&mut line_delete), 1);
        assert_eq!(e.active_document().text, "one\nthree\n");
        e.active_document_mut().text = "one\ntwo\n".into();
        let mut shell_comment = CursorSet::primary(1);
        assert_eq!(
            e.toggle_line_comments_with_marker(&mut shell_comment, "# "),
            1
        );
        assert_eq!(e.active_document().text, "# one\ntwo\n");
        e.active_document_mut().text = "one\nthree\n".into();
        let mut comment = CursorSet::primary(2);
        assert_eq!(e.toggle_line_comments(&mut comment), 1);
        assert_eq!(e.active_document().text, "// one\nthree\n");
        assert_eq!(e.toggle_line_comments(&mut comment), 1);
        assert_eq!(e.active_document().text, "one\nthree\n");
        e.active_document_mut().text = "one\ntwo\nthree\n".into();
        let mut comment_selection = CursorSet::primary(0);
        comment_selection.add_selection(0, 7);
        assert_eq!(e.toggle_line_comments(&mut comment_selection), 2);
        assert_eq!(e.active_document().text, "// one\n// two\nthree\n");
        e.active_document_mut().text = "one\nthree\n".into();
        let mut uppercase = CursorSet::primary(0);
        uppercase.add_selection(0, 3);
        assert_eq!(e.uppercase_selections(&mut uppercase), 1);
        assert_eq!(e.active_document().text, "ONE\nthree\n");
        assert_eq!(e.lowercase_selections(&mut uppercase), 1);
        assert_eq!(e.active_document().text, "one\nthree\n");
        e.active_document_mut().text = "AbC\n".into();
        let mut toggle_case = CursorSet::primary(3);
        toggle_case.add_selection(0, 3);
        assert_eq!(e.toggle_case_selections(&mut toggle_case), 1);
        assert_eq!(e.active_document().text, "aBc\n");
        e.active_document_mut().text = "ab".into();
        let mut transpose = CursorSet::primary(1);
        assert_eq!(e.transpose_chars(&mut transpose), 1);
        assert_eq!(e.active_document().text, "ba");
        e.active_document_mut().text = "one\ntwo\n".into();
        let mut indent = CursorSet::primary(5);
        indent.add_selection(0, 3);
        assert_eq!(e.indent_lines_at_cursors(&mut indent), 2);
        assert_eq!(e.active_document().text, "\tone\n\ttwo\n");
        assert_eq!(e.unindent_lines_at_cursors(&mut indent), 2);
        assert_eq!(e.active_document().text, "one\ntwo\n");
        let mut join = CursorSet::primary(1);
        assert_eq!(e.join_lines_at_cursors(&mut join), 1);
        assert_eq!(e.active_document().text, "one two\n");
        e.active_document_mut().text = "one\ntwo\nthree\n".into();
        let mut move_line = CursorSet::primary(5);
        assert_eq!(e.move_lines(&mut move_line, 1), 1);
        assert_eq!(e.active_document().text, "one\nthree\ntwo\n");
        e.active_document_mut().text = "z\na\nm\n".into();
        let mut sort_lines = CursorSet::primary(0);
        sort_lines.add_selection(0, 6);
        assert_eq!(e.sort_lines_at_cursors(&sort_lines), 3);
        assert_eq!(e.active_document().text, "a\nm\nz\n");
        e.active_document_mut().text = "a\nz\nm\n".into();
        assert_eq!(e.sort_lines_at_cursors_with_order(&sort_lines, true), 3);
        assert_eq!(e.active_document().text, "z\nm\na\n");
        e.active_document_mut().text = "one  \n two\t\nclean\n".into();
        assert_eq!(e.trim_trailing_whitespace(), 2);
        assert_eq!(e.active_document().text, "one\n two\nclean\n");
        e.active_document_mut().text = "a\nb\na\n".into();
        assert_eq!(e.remove_duplicate_lines(), 1);
        assert_eq!(e.active_document().text, "a\nb\n");
        e.active_document_mut().text = "one two one".into();
        let mut replace_next = CursorSet::primary(0);
        assert!(e.replace_next(&mut replace_next, "one", "1", true, true));
        assert_eq!(e.active_document().text, "1 two one");
        replace_next.positions[0].1 = e.active_document().text.len();
        assert!(e.replace_next(&mut replace_next, "one", "2", true, true));
        assert_eq!(e.active_document().text, "1 two 2");
        e.active_document_mut().text = "Grüße GRÜßE".into();
        let mut unicode_next = CursorSet::primary(0);
        assert!(e.replace_next(&mut unicode_next, "grüße", "ok", false, true));
        assert_eq!(e.active_document().text, "ok GRÜßE");
        e.active_document_mut().text = "one stone ONE".into();
        assert_eq!(e.replace_all_matching("one", "X", false, true), 2);
        assert_eq!(e.active_document().text, "X stone X");
        e.active_document_mut().text = "Grüße GRÜßE".into();
        assert_eq!(e.replace_all_matching("grüße", "ok", false, true), 2);
        assert_eq!(e.active_document().text, "ok ok");
        let mut word = CursorSet::primary(1);
        word.select_words("hello world");
        assert_eq!(word.ranges()[0], (0, 5));
        assert_eq!(word.select_all_occurrences("hello world hello"), 2);
        assert_eq!(word.ranges(), &[(0, 5), (12, 17)]);
    }

    #[test]
    fn print_html_escapes_document_text() {
        let mut document = Document::new("print");
        document.text = "<tag>&".into();
        assert!(document.print_html().contains("&lt;tag&gt;&amp;"));
    }

    #[test]
    fn preserves_crlf_on_save() {
        let path = std::env::temp_dir().join(format!("rnotepad_test_{}", std::process::id()));
        std::fs::write(&path, b"a\r\nb\r\n").unwrap();
        let mut doc = Document::open(&path).unwrap();
        doc.text = "x\ny".into();
        doc.save().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"x\r\ny");
        let _ = std::fs::remove_file(path);
    }
}
