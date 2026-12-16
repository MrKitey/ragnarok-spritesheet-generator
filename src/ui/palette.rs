use crate::app::{ClassKind, PaletteAction, SpriteEditorApp};
use crate::ui::class::empty_note;
use crate::ui::theme;
use eframe::egui;
use sprite_editor::strings;
use std::path::PathBuf;

impl SpriteEditorApp {
    pub(crate) fn draw_palette_panel(&mut self, ui: &mut egui::Ui, kind: ClassKind) {
        let list = match kind {
            ClassKind::Body => &self.body_palettes,
            ClassKind::Head => &self.head_palettes,
            ClassKind::Weapon | ClassKind::Headgear => return,
        };
        let default_selected = list.selected.is_none();
        let show_default = self.filter.matches(strings::PALETTE_DEFAULT);
        let items: Vec<(String, PathBuf, bool)> = list
            .entries
            .iter()
            .filter(|e| self.filter.matches(&e.label))
            .map(|e| (e.label.clone(), e.path.clone(), list.selected.as_ref() == Some(&e.path)))
            .collect();
        let no_entries = list.entries.is_empty();
        self.draw_list_header(ui, Some(items.len() + usize::from(show_default)));

        let mut action: Option<PaletteAction> = None;
        let down = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
        let up = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
        if down {
            action = Some(PaletteAction::Navigate(1));
        } else if up {
            action = Some(PaletteAction::Navigate(-1));
        }

        ui.spacing_mut().item_spacing.y = 1.0;
        if show_default
            && theme::list_row(ui, 0.0, None, strings::PALETTE_DEFAULT, "", default_selected)
                .clicked()
        {
            action = Some(PaletteAction::Reset);
        }

        if no_entries {
            let text = if self.palette_index_rx.is_some() {
                strings::PALETTE_INDEXING
            } else {
                strings::PALETTE_NONE
            };
            empty_note(ui, text);
        } else if items.is_empty() {
            empty_note(ui, strings::no_match(&self.filter.query));
        } else {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, theme::ROW_HEIGHT, items.len(), |ui, range| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for (label, path, selected) in &items[range] {
                        if theme::list_row(ui, 0.0, None, label, "", *selected).clicked() {
                            action = Some(PaletteAction::Apply(path.clone()));
                        }
                    }
                });
        }

        match action {
            Some(PaletteAction::Reset) => self.reset_palette(kind),
            Some(PaletteAction::Apply(path)) => self.apply_palette(kind, &path),
            Some(PaletteAction::Navigate(delta)) => self.navigate_palettes(kind, delta),
            None => {}
        }
    }
}
