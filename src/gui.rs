use crate::config::Config;
use crate::editor::EditorState;
use crate::highlighter;
use eframe::egui;

pub struct RNotepadApp {
    state: EditorState,
    search: String,
    replacement: String,
    config: Config,
    status: String,
}
impl Default for RNotepadApp {
    fn default() -> Self {
        Self {
            state: EditorState::new(),
            search: String::new(),
            replacement: String::new(),
            config: Config::load(),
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
                ui.label("Replace:");
                ui.text_edit_singleline(&mut self.replacement);
                if ui.button("Replace all").clicked() {
                    let count = self.state.replace_all(&self.search, &self.replacement);
                    self.status = format!("Replaced {count} match(es)");
                }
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
            let font_size = self.config.font_size;
            let dark = self.config.theme == "dark";
            let doc = self.state.active_document_mut();
            let mut layouter = move |ui: &egui::Ui, text: &str, _wrap_width: f32| {
                ui.fonts(|fonts| fonts.layout_job(highlighter::layout(text, font_size, dark)))
            };
            let response = egui::TextEdit::multiline(&mut doc.text)
                .desired_rows(40)
                .layouter(&mut layouter)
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
