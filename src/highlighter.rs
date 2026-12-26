use crate::language::Language;
use eframe::egui::{
    text::{LayoutJob, TextFormat},
    Color32, FontId,
};
const KEYWORDS: &[&str] = &[
    "fn",
    "let",
    "mut",
    "pub",
    "struct",
    "impl",
    "use",
    "mod",
    "if",
    "else",
    "for",
    "while",
    "return",
    "class",
    "function",
    "const",
    "import",
    "from",
    "def",
    "async",
    "await",
    "match",
    "enum",
    "trait",
    "pub",
    "package",
    "interface",
    "extends",
];
pub fn layout(text: &str, font_size: f32, dark: bool) -> LayoutJob {
    layout_for(text, font_size, dark, Language::Plain)
}
pub fn layout_for(text: &str, font_size: f32, dark: bool, language: Language) -> LayoutJob {
    let mut job = LayoutJob::default();
    let normal = if dark {
        Color32::LIGHT_GRAY
    } else {
        Color32::DARK_GRAY
    };
    let font = FontId::monospace(font_size);
    for (line_no, line) in text.split_inclusive('\n').enumerate() {
        if line_no > 0 {
            job.append(
                "\n",
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: normal,
                    ..Default::default()
                },
            );
        }
        let keywords = match language {
            Language::Python => &["def", "class", "import", "from", "None", "True", "False"][..],
            Language::JavaScript | Language::TypeScript => &[
                "function", "const", "let", "var", "class", "import", "export", "async", "await",
            ][..],
            Language::Json => &["true", "false", "null"][..],
            Language::Cpp => &[
                "auto",
                "namespace",
                "template",
                "typename",
                "public",
                "private",
                "virtual",
                "nullptr",
            ][..],
            Language::Java => &[
                "public",
                "private",
                "protected",
                "static",
                "void",
                "new",
                "extends",
                "implements",
            ][..],
            Language::Shell => &[
                "if", "then", "fi", "for", "in", "do", "done", "echo", "export",
            ][..],
            Language::Sql => &[
                "SELECT", "FROM", "WHERE", "INSERT", "INTO", "UPDATE", "DELETE", "CREATE", "TABLE",
                "JOIN", "GROUP", "ORDER", "BY", "AS", "AND", "OR", "NULL",
            ][..],
            Language::Html => &[
                "html", "head", "body", "div", "span", "script", "style", "class", "id",
            ][..],
            Language::Css => &[
                "display",
                "position",
                "color",
                "background",
                "margin",
                "padding",
                "font-size",
            ][..],
            Language::Yaml => &["true", "false", "null", "yes", "no"][..],
            Language::Toml => &["true", "false", "string", "integer", "float", "bool"][..],
            Language::Ini => &["true", "false", "yes", "no", "on", "off"][..],
            Language::R => &[
                "function", "if", "else", "for", "while", "library", "TRUE", "FALSE", "NULL",
            ][..],
            Language::Scala => &[
                "class", "object", "trait", "def", "val", "var", "match", "case", "extends",
                "import",
            ][..],
            Language::Dart => &[
                "class", "void", "final", "const", "var", "import", "return", "async", "await",
                "extends",
            ][..],
            Language::Elixir => &[
                "def",
                "defmodule",
                "do",
                "end",
                "case",
                "cond",
                "fn",
                "in",
                "use",
                "alias",
                "import",
            ][..],
            Language::Haskell => &[
                "module", "where", "import", "data", "type", "class", "instance", "let", "in",
                "case", "of", "do",
            ][..],
            Language::Clojure => &[
                "def", "defn", "fn", "let", "if", "do", "loop", "recur", "ns", "require",
                "defmacro",
            ][..],
            Language::Go => &[
                "package",
                "import",
                "func",
                "type",
                "struct",
                "interface",
                "go",
                "defer",
                "chan",
                "range",
                "map",
                "nil",
                "true",
                "false",
            ][..],
            Language::CSharp => &[
                "namespace",
                "using",
                "class",
                "interface",
                "public",
                "private",
                "protected",
                "static",
                "void",
                "string",
                "int",
                "async",
                "await",
                "new",
                "null",
            ][..],
            Language::Ruby => &[
                "def",
                "class",
                "module",
                "require",
                "attr_reader",
                "attr_accessor",
                "do",
                "end",
                "if",
                "unless",
                "nil",
                "true",
                "false",
            ][..],
            Language::Php => &[
                "function",
                "class",
                "namespace",
                "use",
                "public",
                "private",
                "protected",
                "echo",
                "return",
                "new",
                "null",
                "true",
                "false",
            ][..],
            Language::Kotlin => &[
                "package",
                "import",
                "class",
                "object",
                "fun",
                "val",
                "var",
                "interface",
                "private",
                "public",
                "override",
                "when",
                "is",
                "null",
                "true",
                "false",
            ][..],
            Language::Swift => &[
                "import", "class", "struct", "enum", "protocol", "func", "let", "var", "guard",
                "if", "else", "switch", "case", "nil", "true", "false",
            ][..],
            Language::Lua => &[
                "local", "function", "end", "if", "then", "else", "elseif", "for", "in", "while",
                "do", "repeat", "until", "return", "nil", "true", "false",
            ][..],
            _ => KEYWORDS,
        };
        if language == Language::Markdown && line.trim_start().starts_with('#') {
            job.append(
                line,
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: Color32::from_rgb(120, 190, 255),
                    ..Default::default()
                },
            );
            continue;
        }
        let mut i = 0;
        while i < line.len() {
            let rest = &line[i..];
            if rest.starts_with("/*") {
                let end = rest.find("*/").map(|n| i + n + 2).unwrap_or(line.len());
                job.append(
                    &line[i..end],
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: Color32::from_rgb(120, 170, 120),
                        ..Default::default()
                    },
                );
                i = end;
                continue;
            }
            if rest.starts_with("//")
                || rest.starts_with('#')
                || rest.starts_with("--")
                || rest.starts_with("<!--")
            {
                job.append(
                    rest,
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: Color32::from_rgb(120, 170, 120),
                        ..Default::default()
                    },
                );
                break;
            }
            let ch = rest.chars().next().unwrap();
            if ch == '"' || ch == '\'' {
                let quote = ch;
                let end = rest[1..]
                    .find(quote)
                    .map(|n| i + n + 2)
                    .unwrap_or(line.len());
                job.append(
                    &line[i..end],
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: Color32::from_rgb(220, 170, 120),
                        ..Default::default()
                    },
                );
                i = end;
                continue;
            }
            if ch.is_ascii_alphanumeric() || ch == '_' {
                let end = i + rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                let word = &line[i..end];
                let color = if keywords.contains(&word) {
                    Color32::from_rgb(130, 180, 255)
                } else if word.chars().all(|c| c.is_ascii_digit()) {
                    Color32::from_rgb(220, 180, 120)
                } else {
                    normal
                };
                job.append(
                    word,
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color,
                        ..Default::default()
                    },
                );
                i = end;
            } else {
                let end = i + ch.len_utf8();
                let color = if "{}[]():;,=+-*/<>!&|".contains(ch) {
                    Color32::from_rgb(190, 150, 220)
                } else {
                    normal
                };
                job.append(
                    &line[i..end],
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color,
                        ..Default::default()
                    },
                );
                i = end;
            }
        }
    }
    job
}

#[cfg(test)]
mod tests {
    use super::layout;
    #[test]
    fn lays_out_keywords_strings_and_comments() {
        let job = layout("fn main() { // comment\n let x = \"ok\"; }", 14.0, true);
        assert!(job.text.contains("fn main"));
        assert!(job.text.contains("comment"));
        assert!(job.text.contains("ok"));
        let json = layout("{\"enabled\": true, \"count\": 42}", 14.0, true);
        assert!(json.text.contains("enabled"));
        let operators = layout("fn main() { let x = 1; }", 14.0, true);
        assert!(operators.text.contains("="));
        let sql = layout("SELECT * FROM users -- comment", 14.0, true);
        assert!(sql.text.contains("comment"));
        let block = layout("/* block comment */", 14.0, true);
        assert!(block.text.contains("block comment"));
        assert!(
            super::layout_for("func main() {}", 14.0, true, crate::language::Language::Go)
                .text
                .contains("func")
        );
        assert!(super::layout_for(
            "SELECT id FROM users",
            14.0,
            true,
            crate::language::Language::Sql
        )
        .text
        .contains("SELECT"));
        assert!(
            super::layout_for("# Heading", 14.0, true, crate::language::Language::Markdown)
                .text
                .contains("Heading")
        );
        assert!(super::layout_for(
            "enabled = true",
            14.0,
            true,
            crate::language::Language::Toml
        )
        .text
        .contains("true"));
        assert!(
            super::layout_for("enabled = yes", 14.0, true, crate::language::Language::Ini)
                .text
                .contains("yes")
        );
        assert!(
            super::layout_for("x <- TRUE", 14.0, true, crate::language::Language::R)
                .text
                .contains("TRUE")
        );
        assert!(
            super::layout_for("object Main", 14.0, true, crate::language::Language::Scala)
                .text
                .contains("object")
        );
        assert!(super::layout_for(
            "final value = 1",
            14.0,
            true,
            crate::language::Language::Dart
        )
        .text
        .contains("final"));
        assert!(super::layout_for(
            "defmodule Demo do",
            14.0,
            true,
            crate::language::Language::Elixir
        )
        .text
        .contains("defmodule"));
        assert!(super::layout_for(
            "module Main where",
            14.0,
            true,
            crate::language::Language::Haskell
        )
        .text
        .contains("module"));
        assert!(super::layout_for(
            "(defn hello [])",
            14.0,
            true,
            crate::language::Language::Clojure
        )
        .text
        .contains("defn"));
    }
}
