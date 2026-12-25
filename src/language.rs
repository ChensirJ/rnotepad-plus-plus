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
}
impl Language {
    pub fn from_path(path: Option<&std::path::Path>) -> Self {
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
            "json" => Self::Json,
            "md" => Self::Markdown,
            "sh" | "bash" => Self::Shell,
            "sql" => Self::Sql,
            "html" | "htm" | "xml" => Self::Html,
            "css" => Self::Css,
            "yaml" | "yml" => Self::Yaml,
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
        assert_eq!(Language::from_path(None), Language::Plain);
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("query.sql"))),
            Language::Sql
        );
        assert_eq!(
            Language::from_path(Some(std::path::Path::new("index.html"))),
            Language::Html
        );
    }
}
