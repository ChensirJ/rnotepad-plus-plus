use rnotepad_plus_plus::LargeFile;
use std::env;
use std::time::Instant;
fn main() -> std::io::Result<()> {
    let path = env::args().nth(1).expect("usage: large_file <path>");
    let start = Instant::now();
    let file = LargeFile::open(path, 1024, 64 * 1024)?;
    println!(
        "indexed {} bytes / {} lines in {:?} ({} checkpoints)",
        file.byte_len(),
        file.line_count(),
        start.elapsed(),
        file.checkpoint_count()
    );
    Ok(())
}
