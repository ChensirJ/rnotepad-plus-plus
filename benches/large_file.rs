use rnotepad_plus_plus::LargeFile;
use std::env;
use std::time::Instant;
fn main() -> std::io::Result<()> {
    let path = env::args().nth(1).expect("usage: large_file <path>");
    let start = Instant::now();
    let file = LargeFile::open(path, 1024, 64 * 1024)?;
    let index_time = start.elapsed();
    let read_start = Instant::now();
    let mut bytes = 0usize;
    for line in (0..file.line_count()).step_by(997) {
        bytes += file.read_line_bytes(line)?.map_or(0, |v| v.len());
    }
    println!(
        "indexed {} bytes / {} lines in {:?} ({} checkpoints); sampled {} bytes in {:?}",
        file.byte_len(),
        file.line_count(),
        index_time,
        file.checkpoint_count(),
        bytes,
        read_start.elapsed()
    );
    Ok(())
}
