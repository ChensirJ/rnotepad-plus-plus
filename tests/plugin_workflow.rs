use rnotepad_plus_plus::plugin::PluginRegistry;
use std::fs;

#[test]
fn manifest_reload_is_portable() {
    let directory = std::env::temp_dir().join(format!("rnp-plugin-e2e-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    fs::write(
        directory.join("demo.json"),
        r#"{"name":"demo","version":"1.0","tools":["format"],"description":"test","command_args":["--stdio"]}"#,
    )
    .unwrap();
    let mut registry = PluginRegistry::new();
    assert_eq!(registry.load_manifests(&directory).unwrap(), 1);
    assert_eq!(registry.reload_manifests(&directory).unwrap(), 1);
    assert_eq!(registry.tool_names(), vec!["format"]);
    fs::remove_dir_all(directory).unwrap();
}
