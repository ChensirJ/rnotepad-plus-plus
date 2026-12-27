use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn tools(&self) -> Vec<String>;
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String>;
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub command_args: Vec<String>,
}
pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn Plugin>>,
    manifests: Vec<PluginManifest>,
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            manifests: Vec::new(),
        }
    }
    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.insert(plugin.name().to_string(), plugin);
    }
    pub fn load_manifests(&mut self, directory: impl AsRef<Path>) -> io::Result<usize> {
        let mut loaded = 0;
        for entry in fs::read_dir(directory)? {
            let path = entry?.path();
            if path.extension().and_then(|x| x.to_str()) == Some("json") {
                if let Ok(data) = fs::read_to_string(path) {
                    if let Ok(manifest) = serde_json::from_str::<PluginManifest>(&data) {
                        if manifest.name.trim().is_empty()
                            || manifest.version.trim().is_empty()
                            || manifest.tools.is_empty()
                            || manifest
                                .command
                                .as_deref()
                                .is_some_and(|command| command.trim().is_empty())
                            || manifest.tools.iter().any(|tool| tool.trim().is_empty())
                            || manifest.tools.iter().enumerate().any(|(index, tool)| {
                                manifest.tools[..index]
                                    .iter()
                                    .any(|previous| previous == tool)
                            })
                        {
                            continue;
                        }
                        if let Some(existing) =
                            self.manifests.iter_mut().find(|m| m.name == manifest.name)
                        {
                            *existing = manifest;
                        } else {
                            self.manifests.push(manifest);
                            loaded += 1;
                        }
                    }
                }
            }
        }
        Ok(loaded)
    }
    pub fn reload_manifests(&mut self, directory: impl AsRef<Path>) -> io::Result<usize> {
        self.manifests.clear();
        self.load_manifests(directory)
    }
    pub fn execute_manifest(&self, name: &str, tool: &str, args: &Value) -> Result<Value, String> {
        let manifest = self
            .manifests
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("plugin not found: {name}"))?;
        if !manifest.tools.iter().any(|candidate| candidate == tool) {
            return Err(format!("tool not found in plugin {name}: {tool}"));
        }
        let command = manifest
            .command
            .as_ref()
            .ok_or_else(|| "manifest has no executable command".to_string())?;
        let input = serde_json::json!({"tool": tool, "arguments": args}).to_string();
        let output = Command::new(command)
            .args(&manifest.command_args)
            .arg(name)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                use std::io::Write;
                if let Some(stdin) = child.stdin.as_mut() {
                    stdin.write_all(input.as_bytes())?;
                }
                child.wait_with_output()
            })
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())
    }

    pub fn manifests(&self) -> &[PluginManifest] {
        &self.manifests
    }
    pub fn tool_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .plugins
            .values()
            .flat_map(|p| p.tools())
            .chain(self.manifests.iter().flat_map(|m| m.tools.clone()))
            .collect();
        names.sort();
        names.dedup();
        names
    }
    pub fn call(&self, plugin: &str, tool: &str, args: &Value) -> Result<Value, String> {
        let implementation = self
            .plugins
            .get(plugin)
            .ok_or_else(|| format!("plugin not found: {plugin}"))?;
        if !implementation
            .tools()
            .iter()
            .any(|candidate| candidate == tool)
        {
            return Err(format!("tool not found in plugin {plugin}: {tool}"));
        }
        implementation.call(tool, args)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct P;
    impl Plugin for P {
        fn name(&self) -> &str {
            "test"
        }
        fn tools(&self) -> Vec<String> {
            vec!["echo".into()]
        }
        fn call(&self, _: &str, a: &Value) -> Result<Value, String> {
            Ok(a.clone())
        }
    }
    #[test]
    fn registry_dispatches() {
        let mut r = PluginRegistry::new();
        r.register(Box::new(P));
        assert_eq!(r.tool_names(), vec!["echo"]);
        r.manifests.push(PluginManifest {
            name: "demo".into(),
            version: "1".into(),
            description: String::new(),
            tools: vec!["echo".into(), "format".into()],
            command: None,
            command_args: Vec::new(),
        });
        assert_eq!(r.tool_names(), vec!["echo", "format"]);
        assert_eq!(
            r.call("test", "echo", &serde_json::json!(1)).unwrap(),
            serde_json::json!(1)
        );
        assert!(r.call("test", "missing", &serde_json::json!(1)).is_err());
    }

    #[test]
    fn rejects_invalid_manifest_tools() {
        let directory = std::env::temp_dir().join(format!("rnp_manifest_{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("invalid.json"),
            r#"{"name":"bad","version":"1","tools":["echo","echo"]}"#,
        )
        .unwrap();
        let mut registry = PluginRegistry::new();
        assert_eq!(registry.load_manifests(&directory).unwrap(), 0);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn rejects_manifest_without_version() {
        let directory = std::env::temp_dir().join(format!("rnp_version_{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("invalid.json"),
            r#"{"name":"bad","version":"","tools":["echo"]}"#,
        )
        .unwrap();
        let mut registry = PluginRegistry::new();
        assert_eq!(registry.load_manifests(&directory).unwrap(), 0);
        let _ = fs::remove_dir_all(directory);
    }
    #[cfg(unix)]
    #[test]
    fn executes_manifest_command() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("rnp_exec_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let script = d.join("plugin.sh");
        fs::write(
            &script,
            "#!/bin/sh
input=$(cat)
case \"$input\" in
  *'\"value\":42'*) printf '{\"ok\":true}' ;;
  *) printf '{\"ok\":false}' ;;
esac
",
        )
        .unwrap();
        let mut perm = fs::metadata(&script).unwrap().permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&script, perm).unwrap();
        let mut r = PluginRegistry::new();
        let manifest = PluginManifest {
            name: "demo".into(),
            version: "1".into(),
            description: String::new(),
            tools: vec!["run".into()],
            command: Some(script.to_string_lossy().into()),
            command_args: Vec::new(),
        };
        r.manifests.push(manifest);
        assert_eq!(
            r.execute_manifest("demo", "run", &serde_json::json!({"value": 42}))
                .unwrap()["ok"],
            true
        );
        assert!(r
            .execute_manifest("demo", "missing", &serde_json::json!({}))
            .is_err());
        fs::write(&script, "#!/bin/sh\nprintf 'not-json'\n").unwrap();
        assert!(r
            .execute_manifest("demo", "run", &serde_json::json!({"value": 42}))
            .is_err());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn loads_manifest() {
        let d = std::env::temp_dir().join(format!("rnp_plugins_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("demo.json"),
            r#"{"name":"demo","version":"1","tools":["format"],"command":"demo-plugin"}"#,
        )
        .unwrap();
        let mut r = PluginRegistry::new();
        assert_eq!(r.load_manifests(&d).unwrap(), 1);
        assert_eq!(r.manifests()[0].name, "demo");
        fs::write(d.join("broken.json"), "not json").unwrap();
        assert_eq!(r.load_manifests(&d).unwrap(), 0);
        fs::write(d.join("invalid.json"), r#"{"name":"","tools":[]}"#).unwrap();
        assert_eq!(r.load_manifests(&d).unwrap(), 0);
        assert_eq!(r.load_manifests(&d).unwrap(), 0);
        fs::write(
            d.join("demo.json"),
            r#"{"name":"demo","version":"2","tools":["format"]}"#,
        )
        .unwrap();
        assert_eq!(r.load_manifests(&d).unwrap(), 0);
        assert_eq!(r.manifests()[0].version, "2");
        assert_eq!(r.manifests().len(), 1);
        fs::remove_file(d.join("demo.json")).unwrap();
        assert_eq!(r.reload_manifests(&d).unwrap(), 0);
        assert!(r.manifests().is_empty());
        let _ = fs::remove_dir_all(d);
    }
}
