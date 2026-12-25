use crate::editor::EditorState;
use eframe::egui;

pub struct RNotepadApp {
    state: EditorState,
    search: String,
    status: String,
}
impl Default for RNotepadApp {
    fn default() -> Self {
        Self {
            state: EditorState::new(),
            search: String::new(),
            status: String::from("Ready"),
        }
    }
}
impl eframe::App for RNotepadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("New").clicked() {
                    self.state.new_document();
                }
                if ui.button("Save").clicked() {
                    match self.state.active_document_mut().save() {
                        Ok(()) => self.status = "Saved".into(),
                        Err(e) => self.status = e.to_string(),
                    }
                }
                if ui.button("Undo").clicked() {
                    self.state.undo();
                }
                if ui.button("Redo").clicked() {
                    self.state.redo();
                }
                ui.separator();
                ui.label("Find:");
                ui.text_edit_singleline(&mut self.search);
                if ui.button("Find next").clicked() {
                    self.status = if self.state.find_next(&self.search, 0).is_some() {
                        "Match found"
                    } else {
                        "No match"
                    }
                    .into();
                }
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, doc) in self.state.documents.iter().enumerate() {
                    let label = if doc.dirty {
                        format!("{} *", doc.title)
                    } else {
                        doc.title.clone()
                    };
                    if ui.selectable_label(i == self.state.active, label).clicked() {
                        self.state.active = i;
                    }
                }
            });
            ui.separator();
            let doc = self.state.active_document_mut();
            let response = egui::TextEdit::multiline(&mut doc.text)
                .desired_rows(40)
                .code_editor()
                .show(ui);
            if response.response.changed() {
                doc.dirty = true;
            }
        });
    }
}
pub fn run() -> eframe::Result {
    eframe::run_native(
        "rnotepad++",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::<RNotepadApp>::default())),
    )
}
