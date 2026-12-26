use crate::editor::{CursorSet, EditorState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacroAction {
    Insert(String),
    DeleteBackward,
}

#[derive(Clone, Debug, Default)]
pub struct EditorMacro {
    actions: Vec<MacroAction>,
}

impl EditorMacro {
    pub fn record_insert(&mut self, text: impl Into<String>) {
        self.actions.push(MacroAction::Insert(text.into()));
    }

    pub fn record_delete_backward(&mut self) {
        self.actions.push(MacroAction::DeleteBackward);
    }

    pub fn actions(&self) -> &[MacroAction] {
        &self.actions
    }

    pub fn replay(&self, editor: &mut EditorState, cursors: &mut CursorSet) {
        for action in &self.actions {
            match action {
                MacroAction::Insert(text) => {
                    let mut positions: Vec<usize> =
                        cursors.positions.iter().map(|(_, p)| *p).collect();
                    editor.insert_at_cursors(&mut positions, text);
                    for ((_, position), updated) in cursors.positions.iter_mut().zip(positions) {
                        *position = updated;
                    }
                }
                MacroAction::DeleteBackward => {
                    editor.backspace_at_cursors(cursors);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EditorMacro;
    use crate::editor::{CursorSet, EditorState};

    #[test]
    fn records_and_replays_edit_actions() {
        let mut macro_recording = EditorMacro::default();
        macro_recording.record_insert("!");
        macro_recording.record_delete_backward();
        assert_eq!(macro_recording.actions().len(), 2);

        let mut editor = EditorState::new();
        editor.active_document_mut().text = "Hi".into();
        let mut cursors = CursorSet::primary(2);
        macro_recording.replay(&mut editor, &mut cursors);
        assert_eq!(editor.active_document().text, "Hi");
    }
}
