//! Notepad++ v8.8.8 `autoCompletion/<language>.xml` parsing and the
//! word/API completion and function-call-tip models used by the Edit menu.

use crate::language::Language;
use std::path::PathBuf;

/// One keyword/function entry from an `AutoComplete` XML file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionItem {
    pub name: String,
    pub function: bool,
    pub overloads: Vec<CallTipOverload>,
}

/// One `<Overload>` child of a function keyword.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallTipOverload {
    pub ret_val: String,
    pub description: String,
    pub params: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutocompleteConfig {
    pub ignore_case: bool,
    pub start_func: char,
    pub stop_func: char,
    pub param_separator: char,
    pub terminal: char,
    pub additional_word_char: String,
    pub keywords: Vec<CompletionItem>,
}

impl Default for AutocompleteConfig {
    fn default() -> Self {
        Self {
            ignore_case: true,
            start_func: '(',
            stop_func: ')',
            param_separator: ',',
            terminal: ';',
            additional_word_char: String::new(),
            keywords: Vec::new(),
        }
    }
}

fn xml_unescape(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_attributes(body: &str) -> Vec<(String, String)> {
    let mut attributes = Vec::new();
    let chars: Vec<char> = body.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        while index < chars.len() && chars[index].is_whitespace() {
            index += 1;
        }
        let start = index;
        while index < chars.len()
            && !chars[index].is_whitespace()
            && chars[index] != '='
            && chars[index] != '/'
            && chars[index] != '>'
        {
            index += 1;
        }
        if start == index {
            index += 1;
            continue;
        }
        let name: String = chars[start..index].iter().collect();
        while index < chars.len() && chars[index].is_whitespace() {
            index += 1;
        }
        if index >= chars.len() || chars[index] != '=' {
            attributes.push((name, String::new()));
            continue;
        }
        index += 1;
        while index < chars.len() && chars[index].is_whitespace() {
            index += 1;
        }
        if index >= chars.len() {
            break;
        }
        let quote = chars[index];
        if quote != '"' && quote != '\'' {
            continue;
        }
        index += 1;
        let value_start = index;
        while index < chars.len() && chars[index] != quote {
            index += 1;
        }
        let value: String = chars[value_start..index].iter().collect();
        attributes.push((name, xml_unescape(&value)));
        index += 1;
    }
    attributes
}

fn first_char(value: &str, fallback: char) -> char {
    value.chars().next().unwrap_or(fallback)
}

impl AutocompleteConfig {
    pub fn parse(xml: &str) -> Option<Self> {
        let mut config = Self::default();
        let mut current_keyword: Option<CompletionItem> = None;
        let mut current_overload: Option<CallTipOverload> = None;
        let mut index = 0;
        let bytes = xml.as_bytes();
        let mut saw_keyword_container = false;
        while index < xml.len() {
            let Some(relative) = xml[index..].find('<') else {
                break;
            };
            let tag_start = index + relative;
            if xml[tag_start..].starts_with("<!--") {
                if let Some(end) = xml[tag_start..].find("-->") {
                    index = tag_start + end + 3;
                } else {
                    break;
                }
                continue;
            }
            let Some(relative_end) = xml[tag_start..].find('>') else {
                break;
            };
            let tag_end = tag_start + relative_end;
            let raw = &xml[tag_start + 1..tag_end];
            index = tag_end + 1;
            if raw.starts_with('?') || raw.starts_with('!') {
                continue;
            }
            let closing = raw.starts_with('/');
            let self_closing = raw.trim_end().ends_with('/');
            let body = raw
                .trim_start_matches('/')
                .trim_end_matches('/')
                .trim();
            let name_end = body
                .find(|c: char| c.is_whitespace())
                .unwrap_or(body.len());
            let tag_name = &body[..name_end];
            let attributes = parse_attributes(&body[name_end..]);
            let attr = |key: &str| {
                attributes
                    .iter()
                    .find(|(name, _)| name == key)
                    .map(|(_, value)| value.as_str())
            };
            if closing {
                match tag_name {
                    "KeyWord" => {
                        if let Some(overload) = current_overload.take() {
                            if let Some(keyword) = current_keyword.as_mut() {
                                keyword.overloads.push(overload);
                            }
                        }
                        if let Some(keyword) = current_keyword.take() {
                            if !keyword.name.is_empty() {
                                config.keywords.push(keyword);
                            }
                        }
                    }
                    "Overload" => {
                        if let (Some(keyword), Some(overload)) =
                            (current_keyword.as_mut(), current_overload.take())
                        {
                            keyword.overloads.push(overload);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            match tag_name {
                "AutoComplete" => saw_keyword_container = true,
                "Environment" => {
                    if let Some(value) = attr("ignoreCase") {
                        config.ignore_case = value != "no";
                    }
                    if let Some(value) = attr("startFunc") {
                        config.start_func = first_char(value, '(');
                    }
                    if let Some(value) = attr("stopFunc") {
                        config.stop_func = first_char(value, ')');
                    }
                    if let Some(value) = attr("paramSeparator") {
                        config.param_separator = first_char(value, ',');
                    }
                    if let Some(value) = attr("terminal") {
                        config.terminal = first_char(value, ';');
                    }
                    if let Some(value) = attr("additionalWordChar") {
                        config.additional_word_char = value.to_string();
                    }
                }
                "KeyWord" => {
                    if let Some(keyword) = current_keyword.take() {
                        if !keyword.name.is_empty() {
                            config.keywords.push(keyword);
                        }
                    }
                    let name = attr("name").unwrap_or("").to_string();
                    let function = attr("func").map(|value| value == "yes").unwrap_or(false);
                    current_keyword = Some(CompletionItem {
                        name,
                        function,
                        overloads: Vec::new(),
                    });
                    if self_closing {
                        if let Some(keyword) = current_keyword.take() {
                            if !keyword.name.is_empty() {
                                config.keywords.push(keyword);
                            }
                        }
                    }
                }
                "Overload" => {
                    if self_closing {
                        continue;
                    }
                    let Some(ret_val) = attr("retVal") else {
                        current_overload = Some(CallTipOverload {
                            ret_val: String::new(),
                            description: String::new(),
                            params: Vec::new(),
                        });
                        continue;
                    };
                    current_overload = Some(CallTipOverload {
                        ret_val: ret_val.to_string(),
                        description: attr("descr").unwrap_or("").to_string(),
                        params: Vec::new(),
                    });
                }
                "Param" => {
                    if let (Some(overload), Some(param)) =
                        (current_overload.as_mut(), attr("name"))
                    {
                        overload.params.push(param.to_string());
                    }
                }
                _ => {}
            }
            let _ = bytes;
        }
        if current_keyword.is_some() && saw_keyword_container {
            // Malformed XML without a closing tag still exposes its keywords.
            while let Some(overload) = current_overload.take() {
                if let Some(keyword) = current_keyword.as_mut() {
                    keyword.overloads.push(overload);
                }
            }
            if let Some(keyword) = current_keyword.take() {
                if !keyword.name.is_empty() {
                    config.keywords.push(keyword);
                }
            }
        }
        if !saw_keyword_container || config.keywords.is_empty() {
            return None;
        }
        Some(config)
    }

    pub fn load(language: Language) -> Option<Self> {
        let name = language.autocomplete_file_name()?;
        let mut directories = Vec::new();
        if let Some(directory) = std::env::var_os("RNP_AUTOCOMPLETION_DIR") {
            directories.push(PathBuf::from(directory));
        }
        if let Ok(executable) = std::env::current_exe() {
            if let Some(parent) = executable.parent() {
                directories.push(parent.join("autoCompletion"));
                if let Some(grandparent) = parent.parent() {
                    directories.push(grandparent.join("autoCompletion"));
                }
            }
        }
        for directory in directories {
            let path = directory.join(format!("{name}.xml"));
            if let Ok(xml) = std::fs::read_to_string(path) {
                if let Some(config) = Self::parse(&xml) {
                    return Some(config);
                }
            }
        }
        None
    }

    /// Notepad++ sorts keyword entries ignoring case using `towupper` on each
    /// character; keys with equal folded text keep their relative order.
    pub fn sorted_keywords(&self) -> Vec<CompletionItem> {
        let mut items = self.keywords.clone();
        if self.ignore_case {
            items.sort_by(|a, b| {
                let folded = |value: &str| {
                    value
                        .chars()
                        .map(|ch| ch.to_ascii_uppercase())
                        .collect::<String>()
                };
                folded(&a.name)
                    .cmp(&folded(&b.name))
                    .then_with(|| a.name.cmp(&b.name))
            });
        } else {
            items.sort_by(|a, b| a.name.cmp(&b.name));
        }
        items
    }

    pub fn max_keyword_len(&self) -> usize {
        self.keywords
            .iter()
            .map(|item| item.name.chars().count())
            .max()
            .unwrap_or(0)
    }

    /// Sorted autocomplete list passed to `SCI_AUTOCSHOW`: each entry is the
    /// keyword plus `\\x1E` and the Notepad++ image id (1000 function or 1001
    /// box), separated by spaces with a trailing space.
    pub fn api_completion_list(&self) -> (String, Vec<CompletionItem>) {
        let items = self.sorted_keywords();
        let mut list = String::new();
        for item in &items {
            list.push_str(&item.name);
            list.push('\u{1e}');
            list.push_str(if item.function { "1000" } else { "1001" });
            list.push(' ');
        }
        (list, items)
    }

    pub fn match_prefix(&self, name: &str, prefix: &str) -> bool {
        if self.ignore_case {
            name.to_ascii_lowercase()
                .starts_with(&prefix.to_ascii_lowercase())
        } else {
            name.starts_with(prefix)
        }
    }

    pub fn first_match(&self, items: &[CompletionItem], prefix: &str) -> Option<usize> {
        items
            .iter()
            .position(|item| self.match_prefix(&item.name, prefix))
    }

    pub fn function(&self, name: &str) -> Option<&CompletionItem> {
        for item in &self.keywords {
            let matches = if self.ignore_case {
                item.name.eq_ignore_ascii_case(name)
            } else {
                item.name == name
            };
            if matches {
                if item.function && !item.overloads.is_empty() {
                    return Some(item);
                }
                return None;
            }
        }
        None
    }

    pub fn is_word_char(&self, ch: char) -> bool {
        ch.is_ascii_alphanumeric()
            || ch == '_'
            || self.additional_word_char.contains(ch)
    }
}

impl Language {
    /// File stem under Notepad++'s `autoCompletion/` directory.
    pub fn autocomplete_file_name(self) -> Option<&'static str> {
        Some(match self {
            Self::Cpp => "cpp",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Java => "java",
            Self::CSharp => "cs",
            Self::Ruby => "ruby",
            Self::Php => "php",
            Self::Lua => "lua",
            Self::Sql => "sql",
            Self::Go => "go",
            Self::Html => "html",
            Self::Css => "css",
            _ => return None,
        })
    }
}

/// A word/API completion popup state matching the values Scintilla exposes
/// through `SCI_AUTOC*` messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionList {
    pub active: bool,
    pub list_text: String,
    pub items: Vec<String>,
    pub selected_index: Option<usize>,
    pub selected_text: Option<String>,
    pub pos_start: usize,
    pub entered_length: usize,
    pub separator: char,
    pub type_separator: char,
    pub ignore_case: bool,
    pub case_insensitive_behaviour: bool,
}

impl CompletionList {
    pub fn from_items(
        items: Vec<String>,
        prefix: &str,
        pos_start: usize,
        entered_length: usize,
        separator: char,
        ignore_case: bool,
    ) -> Self {
        let list_text = items.join(&separator.to_string());
        let selected = items.iter().position(|item| {
            if ignore_case {
                item.to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
            } else {
                item.starts_with(prefix)
            }
        });
        Self {
            active: true,
            list_text,
            selected_text: selected.map(|index| items[index].clone()),
            selected_index: selected,
            items,
            pos_start,
            entered_length,
            separator,
            type_separator: '\u{1e}',
            ignore_case,
            case_insensitive_behaviour: ignore_case,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallTip {
    pub text: String,
    pub highlight: Option<(usize, usize)>,
    pub overload: usize,
    pub total: usize,
    pub pos_start: usize,
    pub current_param: usize,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCallContext {
    pub config: AutocompleteConfig,
    pub function: String,
    pub current_param: usize,
    pub overloads: Vec<CallTipOverload>,
    pub overload: usize,
    pub pos_start: usize,
    pub active: bool,
}

fn whitespace(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r')
}

fn tokenize_line(line: &str, config: &AutocompleteConfig) -> Vec<(String, bool)> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if config.is_word_char(ch) {
            let start = index;
            while index < chars.len() && config.is_word_char(chars[index]) {
                index += 1;
            }
            tokens.push((chars[start..index].iter().collect(), true));
        } else {
            if !whitespace(ch) {
                tokens.push((ch.to_string(), false));
            }
            index += 1;
        }
    }
    tokens
}

impl AutocompleteConfig {
    /// Reproduce `FunctionCallTip::getCursorFunction` token parsing for the
    /// text on the caret line before the caret.
    pub fn function_context_at(&self, line_prefix: &str, caret: usize) -> Option<FunctionCallContext> {
        let chars: Vec<char> = line_prefix.chars().collect();
        if chars.len() < 2 || chars.len() >= 256 {
            return None;
        }
        let tokens = tokenize_line(line_prefix, self);
        #[derive(Clone, Copy)]
        struct Values {
            last_identifier: isize,
            last_function_identifier: isize,
            param: usize,
            scope_level: isize,
        }
        impl Default for Values {
            fn default() -> Self {
                Self {
                    last_identifier: -1,
                    last_function_identifier: -1,
                    param: 0,
                    scope_level: -1,
                }
            }
        }
        let mut current = Values::default();
        let mut stack: Vec<Values> = Vec::new();
        let mut scope_level = 0isize;
        for (index, (token, identifier)) in tokens.iter().enumerate() {
            if *identifier {
                current.last_identifier = index as isize;
                continue;
            }
            let Some(ch) = token.chars().next() else {
                continue;
            };
            if ch == self.start_func {
                scope_level += 1;
                stack.push(current);
                current.scope_level = scope_level;
                if index > 0 && current.last_identifier == index as isize - 1 {
                    current.last_function_identifier = current.last_identifier;
                    current.param = 0;
                } else {
                    current.last_function_identifier = -1;
                }
            } else if ch == self.param_separator && current.last_function_identifier > -1 {
                current.param += 1;
            } else if ch == self.stop_func {
                if scope_level != 0 {
                    scope_level -= 1;
                }
                if let Some(value) = stack.pop() {
                    current = value;
                } else {
                    current = Values::default();
                }
            } else if ch == self.terminal {
                stack.clear();
                current = Values::default();
            }
        }
        while current.last_function_identifier == -1 {
            match stack.pop() {
                Some(value) => current = value,
                None => break,
            }
        }
        if current.last_function_identifier > -1 {
            let function_index = current.last_function_identifier as usize;
            let function = tokens.get(function_index)?.0.clone();
            let keyword = match self.function(&function) {
                Some(keyword) => keyword,
                None => return None,
            };
            return Some(FunctionCallContext {
                config: self.clone(),
                function,
                current_param: current.param,
                overloads: keyword.overloads.clone(),
                overload: 0,
                pos_start: caret,
                active: true,
            });
        }
        None
    }
}

impl FunctionCallContext {
    fn show(&self) -> CallTip {
        let mut overload = self.overload;
        let mut params = self
            .overloads
            .get(overload)
            .map(|overload| overload.params.clone())
            .unwrap_or_default();
        let mut size = params.len() + 1;
        if self.current_param >= size {
            for (index, candidate) in self.overloads.iter().enumerate() {
                size = candidate.params.len() + 1;
                if self.current_param < size {
                    overload = index;
                    params = candidate.params.clone();
                    break;
                }
            }
        }
        let selected = &self.overloads[overload];
        let total = self.overloads.len();
        let mut text = String::new();
        if total > 1 {
            text.push('\u{1}');
            text.push_str(&(overload + 1).to_string());
            text.push_str(" of ");
            text.push_str(&total.to_string());
            text.push('\u{2}');
        }
        text.push_str(&selected.ret_val);
        text.push(' ');
        text.push_str(&self.function);
        text.push(' ');
        text.push(self.config.start_func);
        let mut highlight = None;
        for (index, param) in params.iter().enumerate() {
            if index == self.current_param {
                let start = text.len();
                highlight = Some((start, start + param.len()));
            }
            text.push_str(param);
            if index + 1 < params.len() {
                text.push(self.config.param_separator);
                text.push(' ');
            }
        }
        text.push(self.config.stop_func);
        if !selected.description.is_empty() {
            text.push('\n');
            text.push_str(&selected.description);
        }
        CallTip {
            text,
            highlight,
            overload,
            total,
            pos_start: self.pos_start,
            current_param: self.current_param,
            active: true,
        }
    }

    pub fn call_tip(&self) -> CallTip {
        self.show()
    }

    pub fn next(&mut self) -> CallTip {
        if self.active && !self.overloads.is_empty() {
            self.overload = (self.overload + 1) % self.overloads.len();
        }
        self.show()
    }

    pub fn previous(&mut self) -> CallTip {
        if self.active && !self.overloads.is_empty() {
            let len = self.overloads.len();
            self.overload = if self.overload > 0 {
                self.overload - 1
            } else {
                len - 1
            };
        }
        self.show()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8" ?>
<NotepadPlus>
  <AutoComplete language="Fixture">
    <Environment ignoreCase="no" startFunc="(" stopFunc=")" paramSeparator="," terminal=";" additionalWordChar=""/>
    <KeyWord name="alignas" />
    <KeyWord name="alpha" />
    <KeyWord name="printf" func="yes">
      <Overload retVal="int" descr="formatted output">
        <Param name="const char *format" />
        <Param name="..." />
      </Overload>
    </KeyWord>
  </AutoComplete>
</NotepadPlus>"#;

    #[test]
    fn parses_environment_keywords_and_overloads() {
        let config = AutocompleteConfig::parse(XML).unwrap();
        assert!(!config.ignore_case);
        assert_eq!(config.start_func, '(');
        assert_eq!(config.keywords.len(), 3);
        let printf = config.function("printf").unwrap();
        assert_eq!(printf.overloads.len(), 1);
        assert_eq!(printf.overloads[0].ret_val, "int");
        assert_eq!(printf.overloads[0].description, "formatted output");
        assert_eq!(printf.overloads[0].params, vec!["const char *format", "..."]);
    }

    #[test]
    fn builds_sorted_api_list_and_first_prefix_selection() {
        let config = AutocompleteConfig::parse(XML).unwrap();
        let (list, items) = config.api_completion_list();
        assert!(list.starts_with("alignas\u{1e}1001 alpha\u{1e}1001 printf\u{1e}1000 "));
        let index = config.first_match(&items, "al").unwrap();
        assert_eq!(items[index].name, "alignas");
    }

    #[test]
    fn builds_function_calltip_highlight_and_cycles_overloads() {
        let config = AutocompleteConfig::parse(XML).unwrap();
        let context = config.function_context_at("printf(\"x\",", 11).unwrap();
        let tip = context.call_tip();
        assert_eq!(
            tip.text,
            "int printf (const char *format, ...)\nformatted output"
        );
        assert_eq!(tip.highlight, Some((32, 35)));
        assert_eq!(tip.pos_start, 11);
        assert_eq!(tip.current_param, 1);
    }
}

/// Path completion port of Notepad++ `AutoCompletion::showPathCompletion`:
/// the fragment must contain a drive-letter path (`X:` / `X:\...`) preceded by
/// start, whitespace, quote, apostrophe or `(`. Existing files are suggested
/// with the full raw prefix; directories get a trailing `\\`. Maximum 2000
/// entries are returned in filesystem enumeration order.
pub fn path_completion_entries(text: &str, caret: usize) -> Vec<String> {
    path_completion(text, caret).1
}

/// Return `(raw_path_length_in_chars, entries)` for path completion.
pub fn path_completion(text: &str, caret: usize) -> (usize, Vec<String>) {
    let caret = caret.min(text.len());
    let window_start = caret.saturating_sub(260);
    let mut start = window_start;
    while start < caret && !text.is_char_boundary(start) {
        start += 1;
    }
    let current = &text[start..caret];
    let Some(colon) = current.rfind(':') else {
        return (0, Vec::new());
    };
    if colon == 0 {
        return (0, Vec::new());
    }
    let chars: Vec<char> = current[..colon].chars().collect();
    let Some(&drive) = chars.last() else {
        return (0, Vec::new());
    };
    if !drive.is_ascii_alphabetic() {
        return (0, Vec::new());
    }
    if chars.len() >= 2 {
        let before = chars[chars.len() - 2];
        if !(before == '\'' || before == '"' || before == '(' || before.is_whitespace()) {
            return (0, Vec::new());
        }
    }
    let raw_path: String = chars[chars.len() - 1..].iter().collect::<String>() + &current[colon..];
    let raw_len = raw_path.chars().count();
    let filesystem_path = raw_path.replace('\\', "/");
    let trimmed = filesystem_path.trim_end_matches('/');
    if std::path::Path::new(trimmed).is_file() {
        return (0, Vec::new());
    }
    let (raw_match, path_to_match) = if std::path::Path::new(&filesystem_path).is_dir() {
        (raw_path.clone(), filesystem_path.clone())
    } else {
        let Some(slash) = filesystem_path.rfind('/') else {
            return (0, Vec::new());
        };
        let Some(raw_slash) = raw_path.rfind(['/', '\\']) else {
            return (0, Vec::new());
        };
        (
            raw_path[..raw_slash].to_string(),
            filesystem_path[..slash].to_string(),
        )
    };
    let lookup = if path_to_match.is_empty() {
        "/".to_string()
    } else {
        path_to_match.clone()
    };
    let Ok(entries) = std::fs::read_dir(&lookup) else {
        return (0, Vec::new());
    };
    let prefix = if raw_match.ends_with(['/', '\\']) {
        raw_match.clone()
    } else {
        format!("{raw_match}\\")
    };
    let mut output = Vec::new();
    for entry in entries.flatten().take(2000) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "." || name == ".." {
            continue;
        }
        let directory = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
        let mut line = format!("{prefix}{name}");
        if directory {
            line.push('\\');
        }
        output.push(line);
    }
    (raw_len, output)
}
