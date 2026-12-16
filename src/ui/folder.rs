use crate::app::{FolderAction, SpriteEditorApp};
use crate::ui::class::empty_note;
use crate::ui::theme;
use eframe::egui;
use sprite_editor::strings;

impl SpriteEditorApp {
    pub(crate) fn draw_folder_panel(&mut self, ui: &mut egui::Ui) {
        let Some(folder) = &self.folder else {
            return;
        };
        // Row indices that match the search box.
        let visible: Vec<usize> = (0..folder.rows.len())
            .filter(|&i| self.filter.matches(&folder.rows[i].name))
            .collect();
        self.draw_list_header(ui, Some(visible.len()));
        let Some(folder) = &self.folder else {
            return;
        };
        if visible.is_empty() {
            let text = if folder.rows.is_empty() {
                strings::FOLDER_EMPTY.to_string()
            } else {
                strings::no_match(&self.filter.query)
            };
            empty_note(ui, text);
            return;
        }

        let mut action: Option<FolderAction> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, theme::ROW_HEIGHT, visible.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for &index in &visible[range] {
                    let row = &folder.rows[index];
                    let selected = folder.selected.as_ref() == Some(&row.path);
                    let chevron = row
                        .is_dir
                        .then(|| folder.expanded.contains(&row.path));
                    let indent = row.depth as f32 * 14.0;
                    if theme::list_row(ui, indent, chevron, &row.name, "", selected).clicked() {
                        action = Some(if row.is_dir {
                            FolderAction::Toggle(row.path.clone())
                        } else {
                            FolderAction::Open(row.path.clone())
                        });
                    }
                }
            });

        match action {
            Some(FolderAction::Toggle(path)) => self.toggle_dir(&path),
            Some(FolderAction::Open(path)) => self.load_from_folder(&path),
            None => {}
        }
    }
}
