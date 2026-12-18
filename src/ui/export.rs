use crate::app::{ExportMode, SpriteEditorApp};
use crate::ui::theme;
use eframe::egui::{self, RichText};
use sprite_editor::strings;

impl SpriteEditorApp {
    /// Export popup: mode, action selection, Cancel / Export.
    pub(crate) fn draw_export_dialog(&mut self, ctx: &egui::Context) {
        let names: Vec<String> = match &self.export {
            Some(d) => (0..d.selected.len()).map(|i| self.action_name(i)).collect(),
            None => return,
        };
        let mut close = false;
        let mut run = None;

        let modal = egui::Modal::new(egui::Id::unique("export_dialog")).show(ctx, |ui| {
            let Some(dialog) = self.export.as_mut() else {
                return;
            };
            ui.set_width(380.0);
            ui.label(RichText::new(strings::EXPORT_TITLE).size(16.0).family(theme::semibold()));
            ui.add_space(8.0);
            for (mode, label) in [
                (ExportMode::Single, strings::EXPORT_MODE_SINGLE),
                (ExportMode::Zip, strings::EXPORT_MODE_ZIP),
                (ExportMode::Folder, strings::EXPORT_MODE_FOLDER),
            ] {
                ui.radio_value(&mut dialog.mode, mode, label);
            }
            ui.add_space(8.0);
            ui.separator();

            let n = dialog.selected.iter().filter(|s| **s).count();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(strings::export_selected(n, dialog.selected.len()))
                        .size(12.0)
                        .color(theme::SUBTLE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(strings::BTN_NONE).clicked() {
                        dialog.selected.fill(false);
                    }
                    if ui.button(strings::BTN_ALL).clicked() {
                        dialog.selected.fill(true);
                    }
                });
            });
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (i, (sel, name)) in dialog.selected.iter_mut().zip(&names).enumerate() {
                    ui.checkbox(sel, format!("{i:>3}  {name}"));
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let export = ui
                        .add_enabled_ui(n > 0, |ui| theme::accent_button(ui, None, strings::BTN_EXPORT))
                        .inner;
                    if export.clicked() {
                        let actions = (0..dialog.selected.len()).filter(|&i| dialog.selected[i]).collect();
                        run = Some((actions, dialog.mode));
                    }
                    if ui.button(strings::BTN_CANCEL).clicked() {
                        close = true;
                    }
                });
            });
        });

        if close || run.is_some() || modal.should_close() {
            self.export = None;
        }
        if let Some((actions, mode)) = run {
            self.export_spritesheet(actions, mode);
        }
    }
}
