use serde_json::Value;
use std::collections::HashMap;

pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn tools(&self) -> Vec<String>;
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String>;
}
pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn Plugin>>,
}
impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
        }
    }
    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.insert(plugin.name().to_string(), plugin);
    }
    pub fn tool_names(&self) -> Vec<String> {
        self.plugins.values().flat_map(|p| p.tools()).collect()
    }
    pub fn call(&self, plugin: &str, tool: &str, args: &Value) -> Result<Value, String> {
        self.plugins
            .get(plugin)
            .ok_or_else(|| format!("plugin not found: {plugin}"))?
            .call(tool, args)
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
        assert_eq!(
            r.call("test", "echo", &serde_json::json!(1)).unwrap(),
            serde_json::json!(1)
        );
    }
}
