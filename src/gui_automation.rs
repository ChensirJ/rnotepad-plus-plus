use crate::editor::EditorState;

/// Deterministic GUI-level commands used by automated menu, shortcut and
/// accessibility drivers. The same commands are safe to replay in headless CI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuiAction {
    NewDocument,
    Insert(String),
    /// A typed character sequence delivered through the focused editor widget.
    Type(String),
    /// A menu item selected by its stable command identifier.
    MenuCommand(MenuCommand),
    /// A pointer click at client coordinates. Coordinates are retained in the
    /// replay trace so real-driver and headless runs exercise the same script.
    MouseClick {
        x: u32,
        y: u32,
    },
    Replace {
        query: String,
        value: String,
    },
    Undo,
    Redo,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MenuCommand {
    New,
    Undo,
    Redo,
}

pub fn replay(actions: &[GuiAction], editor: &mut EditorState) -> usize {
    let mut changed = 0;
    for action in actions {
        match action {
            GuiAction::NewDocument => editor.new_document(),
            GuiAction::Insert(value) => {
                let end = editor.active_document().text.len();
                editor.active_document_mut().text.insert_str(end, value);
                editor.active_document_mut().dirty = true;
                changed += 1;
            }
            GuiAction::Type(value) => {
                let end = editor.active_document().text.len();
                editor.active_document_mut().text.insert_str(end, value);
                editor.active_document_mut().dirty = true;
                changed += 1;
            }
            GuiAction::MenuCommand(command) => match command {
                MenuCommand::New => editor.new_document(),
                MenuCommand::Undo => editor.undo(),
                MenuCommand::Redo => editor.redo(),
            },
            GuiAction::MouseClick { .. } => {}
            GuiAction::Replace { query, value } => changed += editor.replace_all(query, value),
            GuiAction::Undo => editor.undo(),
            GuiAction::Redo => editor.redo(),
        }
    }
    changed
}
