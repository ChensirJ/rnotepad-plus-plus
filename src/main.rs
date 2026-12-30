use rnotepad_plus_plus::LargeFile;

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn usage(program: &str) {
    eprintln!("Usage: {program} [--gui [file]]");
    eprintln!("Usage: {program} <file> [line-number] [--stride N] [--chunk-size N]");
    eprintln!("       {program} <file> --stats [--stride N] [--chunk-size N]");
    eprintln!("Line numbers are zero-based. Without a line number, lines are streamed to stdout.");
}

fn parse_u64(value: &str, name: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("invalid {name}: {value}"))
}

fn run() -> Result<(), String> {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "rnotepad++".into());
    let first = args.next();
    if first.is_none() {
        #[cfg(feature = "gui")]
        return rnotepad_plus_plus::gui::run(None).map_err(|e| e.to_string());
    }
    if first.as_deref() == Some("--gui") {
        #[cfg(feature = "gui")]
        return rnotepad_plus_plus::gui::run(args.next().map(std::path::PathBuf::from))
            .map_err(|e| e.to_string());
        #[cfg(not(feature = "gui"))]
        return Err("GUI support is disabled; rebuild with --features gui".into());
    }
    if first.as_deref() == Some("--list-non-edit-accelerators") {
        #[cfg(feature = "gui")]
        {
            for line in rnotepad_plus_plus::gui::accelerator_inventory_lines() {
                println!("{line}");
            }
            return Ok(());
        }
        #[cfg(not(feature = "gui"))]
        return Err("GUI support is disabled; rebuild with --features gui".into());
    }
    if first.as_deref() == Some("--version") || first.as_deref() == Some("-V") {
        println!("Rnotepad ++ {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if first.as_deref() == Some("--mcp") {
        return rnotepad_plus_plus::mcp::serve().map_err(|e| e.to_string());
    }
    let path = first.ok_or_else(|| {
        usage(&program);
        "missing file path".to_string()
    })?;
    let mut line = None;
    let mut stats = false;
    let mut stride = 1024;
    let mut chunk_size = 64 * 1024;
    let rest: Vec<String> = args.collect();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--stats" => stats = true,
            "--stride" | "--chunk-size" => {
                let option = &rest[i];
                i += 1;
                let value = rest
                    .get(i)
                    .ok_or_else(|| format!("missing value for {option}"))?;
                if option == "--stride" {
                    stride = parse_u64(value, "stride")?;
                } else {
                    chunk_size = parse_u64(value, "chunk size")? as usize;
                }
            }
            value if line.is_none() => line = Some(parse_u64(value, "line number")?),
            value => return Err(format!("unexpected argument: {value}")),
        }
        i += 1;
    }

    let file = LargeFile::open(&path, stride, chunk_size)
        .map_err(|error| format!("cannot open {path}: {error}"))?;
    if stats {
        println!(
            "bytes: {}\nlines: {}\ncheckpoints: {}",
            file.byte_len(),
            file.line_count(),
            file.checkpoint_count()
        );
        return Ok(());
    }
    let stdout = io::stdout();
    let mut output = stdout.lock();
    match line {
        Some(number) => match file.read_line_bytes(number).map_err(|e| e.to_string())? {
            Some(bytes) => {
                output.write_all(&bytes).map_err(|e| e.to_string())?;
                output.write_all(b"\n").map_err(|e| e.to_string())?;
            }
            None => {
                return Err(format!(
                    "line {number} is out of range ({} lines)",
                    file.line_count()
                ))
            }
        },
        None => {
            for number in 0..file.line_count() {
                let bytes = file
                    .read_line_bytes(number)
                    .map_err(|e| e.to_string())?
                    .unwrap();
                output.write_all(&bytes).map_err(|e| e.to_string())?;
                output.write_all(b"\n").map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
