use eframe::egui;
use crate::classify_files;
use std::fs;

pub struct FileClassifierApp {
    target_dir: String,
    rules_content: String,
    status_message: String,
}

impl Default for FileClassifierApp {
    fn default() -> Self {
        Self {
            target_dir: "./".to_owned(),
            rules_content: fs::read_to_string("rules.toml").unwrap_or_default(),
            status_message: "".to_owned(),
        }
    }
}

impl eframe::App for FileClassifierApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("File Classifier");
            ui.horizontal(|ui| {
                ui.label("Target Directory:");
                ui.text_edit_singleline(&mut self.target_dir);
                if ui.button("Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.target_dir = path.display().to_string();
                    }
                }
            });

            ui.separator();

            ui.heading("Rules");
            ui.add(
                egui::TextEdit::multiline(&mut self.rules_content)
                    .font(egui::FontId::monospace(14.0))
                    .code_editor()
            );

            if ui.button("Save Rules").clicked() {
                if fs::write("rules.toml", &self.rules_content).is_ok() {
                    self.status_message = "Rules saved successfully.".to_owned();
                } else {
                    self.status_message = "Error saving rules.".to_owned();
                }
            }

            if ui.button("Classify").clicked() {
                match classify_files(&self.target_dir, &self.rules_content) {
                    Ok(_) => self.status_message = "Classification complete.".to_owned(),
                    Err(e) => self.status_message = format!("Error: {}", e),
                }
            }

            ui.label(&self.status_message);
        });
    }
}