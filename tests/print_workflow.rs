use rnotepad_plus_plus::editor::Document;
use std::fs;

#[test]
fn print_export_creates_valid_self_contained_html() {
    let path = std::env::temp_dir().join(format!("rnp-print-{}.html", std::process::id()));
    let mut document = Document::new("print-test");
    document.text = "<hello> & goodbye".into();
    fs::write(&path, document.print_html()).unwrap();
    let html = fs::read_to_string(&path).unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("&lt;hello&gt; &amp; goodbye"));
    fs::remove_file(path).unwrap();
}
