#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    Plain,
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Cpp,
    Java,
    Json,
    Markdown,
    Shell,
    Sql,
    Html,
    Css,
    Yaml,
    Go,
    CSharp,
    Ruby,
    Php,
    Kotlin,
    Swift,
    Lua,
    Toml,
    Ini,
    R,
    Scala,
    Dart,
    Elixir,
    Haskell,
    Clojure,
}
impl Language {
    pub fn from_path(path: Option<&std::path::Path>) -> Self {
        if let Some(name) = path.and_then(|p| p.file_name()).and_then(|x| x.to_str()) {
            if matches!(name, "Dockerfile" | "Makefile" | "makefile" | ".env") {
                return Self::Shell;
            }
        }
        match path
            .and_then(|p| p.extension())
            .and_then(|x| x.to_str())
            .unwrap_or("")
        {
            "rs" => Self::Rust,
            "py" => Self::Python,
            "js" => Self::JavaScript,
            "ts" => Self::TypeScript,
            "cpp" | "cc" | "h" | "hpp" => Self::Cpp,
            "java" => Self::Java,
            "json" | "jsonc" | "json5" => Self::Json,
            "md" => Self::Markdown,
            "sh" | "bash" => Self::Shell,
            "sql" => Self::Sql,
            "html" | "htm" | "xml" => Self::Html,
            "css" => Self::Css,
            "yaml" | "yml" => Self::Yaml,
            "go" => Self::Go,
            "cs" => Self::CSharp,
            "rb" => Self::Ruby,
            "php" => Self::Php,
            "kt" | "kts" => Self::Kotlin,
            "swift" => Self::Swift,
            "lua" => Self::Lua,
            "toml" => Self::Toml,
            "ini" | "cfg" | "properties" => Self::Ini,
            "r" => Self::R,
            "scala" => Self::Scala,
            "dart" => Self::Dart,
            "ex" | "exs" => Self::Elixir,
            "hs" | "lhs" => Self::Haskell,
            "clj" | "cljs" | "cljc" => Self::Clojure,
            _ => Self::Plain,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "Plain text",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Cpp => "C/C++",
            Self::Java => "Java",
            Self::Json => "JSON",
            Self::Markdown => "Markdown",
            Self::Shell => "Shell",
            Self::Sql => "SQL",
            Self::Html => "HTML/XML",
            Self::Css => "CSS",
            Self::Yaml => "YAML",
            Self::Go => "Go",
            Self::CSharp => "C#",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
            Self::Kotlin => "Kotlin",
            Self::Swift => "Swift",
            Self::Lua => "Lua",
            Self::Toml => "TOML",
            Self::Ini => "INI",
            Self::R => "R",
            Self::Scala => "Scala",
            Self::Dart => "Dart",
            Self::Elixir => "Elixir",
            Self::Haskell => "Haskell",
            Self::Clojure => "Clojure",
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_languages() {
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("main.rs"))),
            Language::Rust
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("data.json"))),
            Language::Json
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("settings.jsonc"))),
            Language::Json
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("config.json5"))),
            Language::Json
        );
        assert_eq!(Language::from_path(None), Language::Plain);
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("Dockerfile"))),
            Language::Shell
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new(".env"))),
            Language::Shell
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("main.kt"))),
            Language::Kotlin
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("main.swift"))),
            Language::Swift
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("main.go"))),
            Language::Go
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("app.cs"))),
            Language::CSharp
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("query.sql"))),
            Language::Sql
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("Cargo.toml"))),
            Language::Toml
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("settings.ini"))),
            Language::Ini
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("messages.properties"))),
            Language::Ini
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("analysis.r"))),
            Language::R
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("Main.scala"))),
            Language::Scala
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("main.dart"))),
            Language::Dart
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("app.ex"))),
            Language::Elixir
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("Main.hs"))),
            Language::Haskell
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("core.clj"))),
            Language::Clojure
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("index.html"))),
            Language::Html
        );
    }
}
