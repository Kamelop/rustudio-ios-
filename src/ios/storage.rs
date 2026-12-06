//! A small document picker for the app's shared Documents directory.
//!
//! iOS exposes this directory in Files when file sharing is enabled in the
//! app's Info.plist. This keeps the editor's existing path-based import,
//! export and save flows working without desktop file-dialog APIs.
use std::path::{Path, PathBuf};

use egui::{Context, RichText};

use crate::file_dialog::{Kind, Request};

pub struct Picker {
    request: Request,
    kind: Kind,
    current: PathBuf,
    selected: Vec<PathBuf>,
    multi: bool,
    file_name: String,
    error: Option<String>,
}

impl Picker {
    pub fn new(request: Request, kind: Kind, multi: bool) -> Self {
        let root = documents_dir();
        // The Documents directory is what iOS exposes as this app's folder
        // under Files > On My iPad when file sharing is enabled. Create it
        // before the picker tries to enumerate it; don't silently fall back
        // to a temporary directory if the directory cannot be created.
        let error = std::fs::create_dir_all(&root)
            .err()
            .map(|e| format!("Cannot create the Rustudio Documents folder: {e}"));
        let current = request.directory.clone().filter(|p| p.is_dir()).unwrap_or_else(|| root.clone());
        let file_name = request.file_name.clone().unwrap_or_default();
        Self { request, kind, current, selected: Vec::new(), multi, file_name, error }
    }

    /// Draws the picker and returns Some(None) on cancellation or Some(Some(paths))
    /// after the user confirms a selection.
    pub fn show(&mut self, ctx: &Context) -> Option<Option<Vec<PathBuf>>> {
        let mut open = true;
        let mut answer: Option<Option<Vec<PathBuf>>> = None;
        egui::Window::new(self.request.title.as_deref().unwrap_or(match self.kind {
            Kind::PickFile => "Open file",
            Kind::PickFolder => "Choose folder",
            Kind::SaveFile => "Save file",
        }))
        .id(egui::Id::new("ios-document-picker"))
        .collapsible(false)
        .resizable(true)
        .default_size([520.0, 440.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("‹ Back").clicked() {
                    if let Some(parent) = self.current.parent() {
                        if parent.starts_with(documents_dir()) {
                            self.current = parent.to_path_buf();
                            self.selected.clear();
                        }
                    }
                }
                ui.label(RichText::new(self.current.strip_prefix(documents_dir()).unwrap_or(&self.current).display().to_string()).weak());
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                match std::fs::read_dir(&self.current) {
                    Ok(entries) => {
                        let mut entries: Vec<_> = entries.flatten().collect();
                        entries.sort_by_key(|entry| (!entry.path().is_dir(), entry.file_name()));
                        for entry in entries {
                            let path = entry.path();
                            let is_dir = path.is_dir();
                            if !is_dir && !self.request.accepts(&path) { continue; }
                            let label = format!("{} {}", if is_dir { "▸" } else { " " }, entry.file_name().to_string_lossy());
                            let selected = self.selected.contains(&path);
                            let response = ui.selectable_label(selected, label);
                            if response.clicked() {
                                if is_dir && self.kind != Kind::PickFolder {
                                    self.current = path.clone();
                                    self.selected.clear();
                                } else {
                                    if self.multi {
                                        if let Some(index) = self.selected.iter().position(|item| item == &path) {
                                            self.selected.remove(index);
                                        } else {
                                            self.selected.push(path.clone());
                                        }
                                    } else {
                                        self.selected.clear();
                                        self.selected.push(path.clone());
                                    }
                                }
                            }
                            // In folder mode, a single tap selects a folder
                            // and a double tap enters it, matching Files.
                            if is_dir && self.kind == Kind::PickFolder && response.double_clicked() {
                                self.current = path.clone();
                                self.selected.clear();
                            }
                        }
                    }
                    Err(error) => self.error = Some(error.to_string()),
                }
            });
            if self.kind == Kind::SaveFile {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut self.file_name);
                });
            }
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() { answer = Some(None); }
                let can_confirm = match self.kind {
                    Kind::PickFile => !self.selected.is_empty(),
                    Kind::PickFolder => true,
                    Kind::SaveFile => {
                        let name = self.file_name.trim();
                        !name.is_empty() && name != "." && name != ".."
                            && !name.contains('/') && !name.contains('\\')
                    },
                };
                if ui.add_enabled(can_confirm, egui::Button::new(match self.kind {
                    Kind::PickFile => "Open",
                    Kind::PickFolder => "Choose",
                    Kind::SaveFile => "Save here",
                })).clicked() {
                    let path = match self.kind {
                        Kind::PickFile => Some(self.selected.clone()),
                        Kind::PickFolder => Some(vec![self.selected.iter().find(|p| p.is_dir()).cloned().unwrap_or_else(|| self.current.clone())]),
                        Kind::SaveFile => Some(vec![self.current.join(self.file_name.trim())]),
                    };
                    answer = Some(path);
                }
            });
        });
        if !open { return Some(None); }
        answer
    }
}

pub fn documents_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Documents")
}

#[allow(dead_code)]
fn _within_documents(path: &Path) -> bool {
    path.starts_with(documents_dir())
}
