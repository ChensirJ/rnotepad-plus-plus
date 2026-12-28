use rnotepad_plus_plus::{editor::EditorState, LargeFile};
use serde_json::{json, Value};
use std::{
    env, fs,
    time::{Duration, Instant},
};

const LINES: u64 = 250_000;
const EDIT_LINES: usize = 50_000;

#[cfg(windows)]
fn peak_working_set_bytes() -> std::io::Result<usize> {
    use std::{ffi::c_void, mem::size_of};

    // PROCESS_MEMORY_COUNTERS from psapi.h: DWORD fields followed by SIZE_T fields.
    #[derive(Default)]
    #[repr(C)]
    struct ProcessMemoryCounters {
        size: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut ProcessMemoryCounters,
            size: u32,
        ) -> i32;
    }

    let size = size_of::<ProcessMemoryCounters>() as u32;
    let mut counters = ProcessMemoryCounters {
        size,
        ..Default::default()
    };
    // The pseudo-handle refers to this process and needs no cleanup.
    if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(counters.peak_working_set_size)
}

struct Latency {
    // Each bucket represents an inclusive power-of-two upper bound in ns.
    buckets: [u64; 64],
    count: u64,
    max_ns: u64,
}

impl Latency {
    fn new() -> Self {
        Self {
            buckets: [0; 64],
            count: 0,
            max_ns: 0,
        }
    }

    fn record(&mut self, elapsed: Duration) {
        let ns = elapsed.as_nanos().clamp(1, 1u128 << 63) as u64;
        let bucket = ns.next_power_of_two().trailing_zeros() as usize;
        self.buckets[bucket] += 1;
        self.count += 1;
        self.max_ns = self.max_ns.max(ns);
    }

    fn percentile(&self, percent: u64) -> u64 {
        let rank = (self.count * percent).div_ceil(100);
        let mut seen = 0;
        for (bucket, count) in self.buckets.iter().enumerate() {
            seen += count;
            if seen >= rank {
                return (1u64 << bucket).min(self.max_ns);
            }
        }
        unreachable!("all latency samples must be in the histogram")
    }

    fn report(&self) -> Value {
        json!({"samples": self.count, "p50_upper_ns": self.percentile(50),
               "p95_upper_ns": self.percentile(95), "p99_upper_ns": self.percentile(99),
               "max_ns": self.max_ns})
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let seconds: u64 = args
        .next()
        .ok_or("usage: stability_soak SECONDS FIXTURE_PATH")?
        .to_string_lossy()
        .parse()?;
    let fixture = args.next().ok_or("missing fixture path")?;
    assert!(seconds > 0, "duration must be positive");
    let fixture_text: String = (0..LINES)
        .map(|line| format!("indexed line {line}\r\n"))
        .collect();
    fs::write(&fixture, fixture_text)?;
    let started = Instant::now();
    let index = LargeFile::open(&fixture, 2048, 64 * 1024)?;
    let index_open_ns = started.elapsed().as_nanos();
    assert_eq!(index.line_count(), LINES);

    let original = "needle café\n".repeat(EDIT_LINES);
    let expected = "replacement café\n".repeat(EDIT_LINES);
    let mut editor = EditorState::new();
    editor.active_document_mut().text.clone_from(&original);
    let (mut read, mut replace, mut undo, mut redo) = (
        Latency::new(),
        Latency::new(),
        Latency::new(),
        Latency::new(),
    );
    let mut cycles = 0u64;
    let started = Instant::now();
    loop {
        let line = (cycles * 17_371) % LINES;
        let tick = Instant::now();
        let actual = index.read_line(line)?;
        read.record(tick.elapsed());
        assert_eq!(
            actual,
            Some(format!("indexed line {line}")),
            "cycle {cycles}"
        );

        let tick = Instant::now();
        let count = editor.replace_all("needle", "replacement");
        replace.record(tick.elapsed());
        assert_eq!(count, EDIT_LINES, "cycle {cycles}");
        assert_eq!(
            editor.active_document().text,
            expected,
            "replace cycle {cycles}"
        );

        let tick = Instant::now();
        editor.undo();
        undo.record(tick.elapsed());
        assert_eq!(
            editor.active_document().text,
            original,
            "undo cycle {cycles}"
        );

        let tick = Instant::now();
        editor.redo();
        redo.record(tick.elapsed());
        assert_eq!(
            editor.active_document().text,
            expected,
            "redo cycle {cycles}"
        );

        let tick = Instant::now();
        editor.undo();
        undo.record(tick.elapsed());
        assert_eq!(
            editor.active_document().text,
            original,
            "reset cycle {cycles}"
        );
        cycles += 1;
        if started.elapsed() >= Duration::from_secs(seconds) {
            break;
        }
    }
    #[cfg(windows)]
    eprintln!("peak_working_set_bytes={}", peak_working_set_bytes()?);

    println!(
        "{}",
        json!({
            "schema": 1, "requested_seconds": seconds, "elapsed_seconds": started.elapsed().as_secs_f64(),
            "indexed_lines": LINES, "edited_lines": EDIT_LINES, "cycles": cycles,
            "consistency_checks": cycles * 6, "index_open_ns": index_open_ns,
            "latency": {"index_read": read.report(), "replace_all": replace.report(),
                        "undo": undo.report(), "redo": redo.report()}
        })
    );
    Ok(())
}
