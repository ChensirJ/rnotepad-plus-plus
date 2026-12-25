use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Document {
    pub title: String,
    pub path: Option<PathBuf>,
    pub text: String,
    pub dirty: bool,
    pub encoding: String,
    pub newline: String,
}
impl Document {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            path: None,
            text: String::new(),
            dirty: false,
            encoding: "UTF-8".into(),
            newline: "LF".into(),
        }
    }
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let text = fs::read_to_string(&path)?;
        let title = path
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("untitled")
            .to_string();
        Ok(Self {
            title,
            path: Some(path),
            newline: if text.contains("\r\n") {
                "CRLF".into()
            } else {
                "LF".into()
            },
            text,
            dirty: false,
            encoding: "UTF-8".into(),
        })
    }
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?;
        fs::write(path, &self.text)?;
        self.dirty = false;
        Ok(())
    }
    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        self.path = Some(path.as_ref().to_path_buf());
        self.title = path
            .as_ref()
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("untitled")
            .to_string();
        self.save()
    }
}

#[derive(Default)]
pub struct EditorState {
    pub documents: Vec<Document>,
    pub active: usize,
    undo: Vec<Vec<String>>,
    redo: Vec<Vec<String>>,
}
impl EditorState {
    pub fn new() -> Self {
        Self {
            documents: vec![Document::new("Untitled")],
            ..Default::default()
        }
    }
    pub fn active_document(&self) -> &Document {
        &self.documents[self.active]
    }
    pub fn active_document_mut(&mut self) -> &mut Document {
        &mut self.documents[self.active]
    }
    pub fn new_document(&mut self) {
        self.save_undo();
        self.documents.push(Document::new(format!(
            "Untitled {}",
            self.documents.len() + 1
        )));
        self.active = self.documents.len() - 1;
    }
    pub fn close_document(&mut self, index: usize) {
        if self.documents.len() > 1 {
            self.documents.remove(index);
            self.active = self.active.min(self.documents.len() - 1);
        }
    }
    pub fn open_document(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        self.documents.push(Document::open(path)?);
        self.active = self.documents.len() - 1;
        Ok(())
    }
    pub fn save_undo(&mut self) {
        self.undo
            .push(self.documents.iter().map(|d| d.text.clone()).collect());
        self.redo.clear();
    }
    pub fn undo(&mut self) {
        if let Some(snapshot) = self.undo.pop() {
            self.redo
                .push(self.documents.iter().map(|d| d.text.clone()).collect());
            for (d, text) in self.documents.iter_mut().zip(snapshot) {
                d.text = text;
                d.dirty = true;
            }
        }
    }
    pub fn redo(&mut self) {
        if let Some(snapshot) = self.redo.pop() {
            self.undo
                .push(self.documents.iter().map(|d| d.text.clone()).collect());
            for (d, text) in self.documents.iter_mut().zip(snapshot) {
                d.text = text;
                d.dirty = true;
            }
        }
    }
    pub fn replace_all(&mut self, query: &str, replacement: &str) -> usize {
        if query.is_empty() {
            return 0;
        }
        let count = self.active_document().text.matches(query).count();
        if count > 0 {
            self.save_undo();
            let doc = self.active_document_mut();
            doc.text = doc.text.replace(query, replacement);
            doc.dirty = true;
        }
        count
    }

    pub fn find_next(&self, query: &str, from: usize) -> Option<usize> {
        if query.is_empty() {
            None
        } else {
            self.active_document().text[from..]
                .find(query)
                .map(|i| from + i)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs_and_undo() {
        let mut e = EditorState::new();
        e.active_document_mut().text = "abc".into();
        e.save_undo();
        e.active_document_mut().text = "abcd".into();
        e.undo();
        assert_eq!(e.active_document().text, "abc");
        e.redo();
        assert_eq!(e.active_document().text, "abcd");
        e.new_document();
        assert_eq!(e.documents.len(), 2);
    }
}
