use crate::app::SpriteEditorApp;
use crate::ui::theme;
use eframe::egui::{self, RichText, Vec2};
use sprite_editor::strings;

impl SpriteEditorApp {
    pub(crate) fn draw_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add(egui::Image::new(theme::ICON_LOGO).fit_to_exact_size(Vec2::splat(18.0)));
            ui.label(RichText::new(strings::APP_NAME).family(theme::semibold()));
            ui.add_space(10.0);

            if theme::icon_button(ui, theme::ICON_FOLDER, strings::BTN_OPEN_FOLDER).clicked() {
                self.open_folder();
            }
            let ready = self.data_ready();
            if ui
                .add_enabled_ui(ready, |ui| theme::icon_button(ui, theme::ICON_RANDOM, strings::BTN_RANDOM))
                .inner
                .clicked()
            {
                self.load_random();
            }
            if ui
                .add_enabled_ui(self.has_selection(), |ui| {
                    theme::icon_button(ui, theme::ICON_RESET, strings::BTN_RESET_ALL)
                })
                .inner
                .clicked()
            {
                self.reset_selection();
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            ui.spacing_mut().item_spacing.x = 14.0;
            ui.checkbox(&mut self.show_anchors, strings::CHK_ANCHORS);
            ui.checkbox(&mut self.show_origin, strings::CHK_ORIGIN);
            ui.checkbox(&mut self.show_checker, strings::CHK_CHECKER);
            ui.spacing_mut().item_spacing.x = 8.0;

            ui.label(RichText::new(strings::SLIDER_ZOOM).color(theme::TEXT_2));
            ui.spacing_mut().slider_width = 110.0;
            ui.add(
                egui::Slider::new(&mut self.zoom, 1.0..=8.0)
                    .step_by(0.5)
                    .show_value(false),
            );
            theme::badge(ui, zoom_text(self.zoom));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled_ui(self.base.is_some(), |ui| {
                        theme::accent_button(ui, Some(theme::ICON_EXPORT), strings::BTN_EXPORT_SHEET)
                    })
                    .inner
                    .clicked()
                {
                    self.open_export_dialog();
                }
            });
        });
    }

    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            let task = self.current_task();
            if task.is_some() {
                ui.add(egui::Spinner::new().size(12.0).color(theme::ACCENT));
            } else {
                let (r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 3.0, egui::Color32::from_rgb(0x6b, 0x72, 0x80));
            }
            ui.add(
                egui::Label::new(RichText::new(&self.status).size(12.0).color(theme::TEXT_2)).truncate(),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let small = |s: String| RichText::new(s).font(theme::mono(12.0));
                match task {
                    Some((label, done, total)) if total > 0 => {
                        ui.label(small(format!("{} / {}", theme::fmt_n(done), theme::fmt_n(total))).color(theme::TEXT_2));
                        theme::progress_bar(ui, done, total, 160.0);
                        ui.label(RichText::new(label).size(12.0).color(theme::TEXT_2));
                    }
                    Some(_) => {}
                    None => {
                        let meta = match &self.base {
                            Some(base) => strings::idle_meta(
                                &zoom_text(self.zoom),
                                self.action_idx,
                                self.frame_idx,
                                base.act
                                    .actions
                                    .get(self.action_idx)
                                    .map_or(0, |a| a.frames.len().saturating_sub(1)),
                            ),
                            None => strings::idle_zoom(&zoom_text(self.zoom)),
                        };
                        ui.label(small(meta).color(theme::MUTED));
                    }
                }
            });
        });
    }
}

pub(crate) fn zoom_text(zoom: f32) -> String {
    format!("{zoom:.1}×")
}
