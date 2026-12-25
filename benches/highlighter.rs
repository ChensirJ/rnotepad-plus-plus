#[cfg(feature = "gui")]
fn main() {
    let text = "fn main() { let value = 42; // benchmark\n}\n".repeat(20_000);
    let start = std::time::Instant::now();
    let job = rnotepad_plus_plus::highlighter::layout_for(
        &text,
        14.0,
        true,
        rnotepad_plus_plus::language::Language::Rust,
    );
    println!(
        "highlighted {} bytes into {} characters in {:?}",
        text.len(),
        job.text.len(),
        start.elapsed()
    );
}
#[cfg(not(feature = "gui"))]
fn main() {
    eprintln!("run with --features gui");
}
