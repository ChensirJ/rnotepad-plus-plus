use rnotepad_plus_plus::{
    editor::{decode_document, encode_document, CursorSet, EditorState},
    plugin::{Plugin, PluginRegistry},
    r#macro::EditorMacro,
    LargeFile,
};
use serde_json::Value as JsonValue;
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

struct SoakPlugin;

impl Plugin for SoakPlugin {
    fn name(&self) -> &str {
        "soak"
    }
    fn tools(&self) -> Vec<String> {
        vec!["echo".into()]
    }
    fn call(&self, tool: &str, args: &JsonValue) -> Result<JsonValue, String> {
        if tool != "echo" {
            return Err(format!("unknown tool: {tool}"));
        }
        Ok(serde_json::json!({"echo": args}))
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
    let mut macro_replay = Latency::new();
    let mut bookmark_step = Latency::new();
    let mut fold_toggle = Latency::new();
    let mut encoding_decode = Latency::new();
    let mut encoding_encode = Latency::new();
    let mut plugin_call = Latency::new();
    let mut find_cycle = Latency::new();
    let mut tab_cycle = Latency::new();
    let mut macro_editor = EditorState::new();
    macro_editor.active_document_mut().text = "seed".into();
    let mut macro_cursors = CursorSet::primary(4);
    let mut recorder = EditorMacro::default();
    recorder.record_insert("!");
    recorder.record_delete_backward();
    recorder.record_insert("ok");
    let mut fold_editor = EditorState::new();
    fold_editor.active_document_mut().text = "header\r\n{\r\n  body\r\n}\r\ntail\r\n".into();
    let mut plugins = PluginRegistry::new();
    plugins.register(Box::new(SoakPlugin));
    let mut search_editor = EditorState::new();
    search_editor.active_document_mut().text =
        "int main() {\n  if (x) {\n    y();\n  }\n  z();\n}\n".into();
    let mut tab_editor = EditorState::new();
    tab_editor.documents = vec![
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("peer_a.txt");
            d.text = "peer A\n".into();
            d
        },
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("effects.cpp");
            d.text = search_editor.active_document().text.clone();
            d
        },
        {
            let mut d = rnotepad_plus_plus::editor::Document::new("peer_b.txt");
            d.text = "peer B longer\n".into();
            d
        },
    ];
    tab_editor.active = 1;
    let utf16le_nobom: Vec<u8> = "café\r\nsecond\n"
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let expected_encoding_text = "café\r\nsecond\n";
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
        // Accelerator-surface workflow: bookmarks, code folding and macro replay.
        let tick = Instant::now();
        let (line, added) = editor.toggle_bookmark_at(0);
        assert_eq!((line, added), (0, true), "bookmark add cycle {cycles}");
        assert_eq!(
            editor.bookmark_step(0, true),
            Some(editor.line_start_offset(0)),
            "bookmark wrap cycle {cycles}"
        );
        let (_, removed) = editor.toggle_bookmark_at(0);
        assert!(!removed, "bookmark remove cycle {cycles}");
        bookmark_step.record(tick.elapsed());

        let tick = Instant::now();
        assert_eq!(fold_editor.fold_all(), 1, "fold cycle {cycles}");
        assert_eq!(fold_editor.active_document().folded_headers.len(), 1);
        assert_eq!(fold_editor.unfold_all(), 1, "unfold cycle {cycles}");
        assert!(fold_editor.active_document().folded_headers.is_empty());
        fold_toggle.record(tick.elapsed());

        let tick = Instant::now();
        // Macro replay records undo snapshots; rebuild the scratch editor each
        // cycle so the soak measures long-running memory without accumulating
        // test-only undo history across cycles.
        macro_editor = EditorState::new();
        macro_editor.active_document_mut().text = "seed".into();
        macro_cursors = CursorSet::primary(4);
        recorder.replay(&mut macro_editor, &mut macro_cursors);
        assert_eq!(
            macro_editor.active_document().text,
            "seedok",
            "macro cycle {cycles}"
        );
        macro_replay.record(tick.elapsed());

        // Encoding boundary workflow: UTF-16LE no BOM decode and UTF-16BE BOM encode.
        let tick = Instant::now();
        let (decoded, detected) = decode_document(&utf16le_nobom);
        encoding_decode.record(tick.elapsed());
        assert_eq!(detected, "UTF-16LE-NoBOM", "encoding decode cycle {cycles}");
        assert_eq!(
            decoded, expected_encoding_text,
            "encoding text cycle {cycles}"
        );

        let tick = Instant::now();
        let encoded = encode_document(expected_encoding_text, "UTF-16BE")?;
        encoding_encode.record(tick.elapsed());
        assert!(
            encoded.starts_with(&[0xFE, 0xFF]),
            "encoding BOM cycle {cycles}"
        );
        let (round_trip, round_trip_encoding) = decode_document(&encoded);
        assert_eq!(
            round_trip_encoding, "UTF-16BE",
            "encoding round trip cycle {cycles}"
        );
        assert_eq!(
            round_trip, expected_encoding_text,
            "encoding round trip cycle {cycles}"
        );

        // Plugin registry call path.
        let tick = Instant::now();
        let reply = plugins.call("soak", "echo", &serde_json::json!({"cycle": cycles}))?;
        plugin_call.record(tick.elapsed());
        assert_eq!(reply["echo"]["cycle"], cycles, "plugin call cycle {cycles}");

        // Accelerator-search workflow: Ctrl+F3 selection-seeded find next,
        // Ctrl+Shift+F3 find previous and Ctrl+Alt+F3 volatile find next.
        let tick = Instant::now();
        assert_eq!(
            search_editor.find_span("()", 10, true, false, false),
            Some((29, 31)),
            "set-and-find-next cycle {cycles}"
        );
        assert_eq!(
            search_editor.find_span("()", 29, false, false, false),
            Some((8, 10)),
            "set-and-find-prev cycle {cycles}"
        );
        assert_eq!(
            search_editor.find_span("()", 10, true, false, false),
            Some((29, 31)),
            "volatile-find cycle {cycles}"
        );
        find_cycle.record(tick.elapsed());

        // Accelerator-tab workflow: Ctrl+Next/Prior wrap, Ctrl+Shift+Next/Prior
        // move the active tab and Ctrl+Numpad1 selects the first tab.
        let tick = Instant::now();
        tab_editor.active = 1;
        assert!(tab_editor.step_document(true), "tab next cycle {cycles}");
        assert_eq!(tab_editor.active, 2);
        assert!(tab_editor.step_document(false), "tab prev cycle {cycles}");
        assert_eq!(tab_editor.active, 1);
        assert!(tab_editor.move_active_tab(true), "tab move forward cycle {cycles}");
        assert_eq!(tab_editor.active, 2);
        assert!(tab_editor.move_active_tab(false), "tab move backward cycle {cycles}");
        assert_eq!(tab_editor.active, 1);
        assert!(tab_editor.select_document(0), "tab select cycle {cycles}");
        assert_eq!(tab_editor.active, 0);
        tab_cycle.record(tick.elapsed());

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
            "checks_per_cycle": 12, "consistency_checks": cycles * 12,
            "index_open_ns": index_open_ns,
            "latency": {"index_read": read.report(), "replace_all": replace.report(),
                        "undo": undo.report(), "redo": redo.report(),
                        "macro_replay": macro_replay.report(),
                        "bookmark_step": bookmark_step.report(),
                        "fold_toggle": fold_toggle.report(),
                        "encoding_decode": encoding_decode.report(),
                        "encoding_encode": encoding_encode.report(),
                        "plugin_call": plugin_call.report(),
                        "find_cycle": find_cycle.report(),
                        "tab_cycle": tab_cycle.report()}
        })
    );
    Ok(())
}
