use crate::app::SpriteEditorApp;
use crate::ui::theme;
use eframe::egui::{self, RichText, Vec2};
use sprite_editor::strings;
use std::time::Instant;

impl SpriteEditorApp {
    pub(crate) fn draw_playback(&mut self, ui: &mut egui::Ui) {
        let (n_actions, n_frames, ms) = match &self.base {
            Some(base) => {
                let action = base.act.actions.get(self.action_idx);
                (
                    base.act.actions.len(),
                    action.map_or(0, |a| a.frames.len()),
                    action.map_or(0.0, |a| a.frame_ms),
                )
            }
            None => (0, 0, 0.0),
        };
        if self.frame_idx >= n_frames {
            self.frame_idx = 0;
        }
        let enabled = n_actions > 0;
        if !enabled {
            ui.disable();
            ui.set_opacity(0.5);
        }

        ui.horizontal(|ui| {
            // Fixed row height keeps every item vertically centered.
            ui.set_min_height(44.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            if theme::icon_only(ui, theme::ICON_REWIND, strings::BTN_REWIND, Vec2::splat(36.0)).clicked() {
                self.frame_idx = 0;
            }
            let (icon, label) = if self.playing {
                (theme::ICON_PAUSE, strings::BTN_PAUSE)
            } else {
                (theme::ICON_PLAY, strings::BTN_PLAY)
            };
            if theme::icon_only(ui, icon, label, Vec2::new(48.0, 36.0)).clicked() {
                self.playing = !self.playing;
                self.last_tick = Instant::now();
            }
            ui.add_space(14.0);

            let interval_w = 130.0;
            let col_w = ((ui.available_width() - interval_w - 40.0) / 2.0).max(120.0);
            let max_action = n_actions.saturating_sub(1);
            let max_frame = n_frames.saturating_sub(1);
            if slider_column(ui, col_w, strings::LABEL_ACTION, &mut self.action_idx, max_action) {
                self.frame_idx = 0;
            }
            ui.add_space(14.0);
            if slider_column(ui, col_w, strings::LABEL_FRAME, &mut self.frame_idx, max_frame) {
                self.playing = false;
            }
            ui.add_space(14.0);
            ui.label(RichText::new(strings::LABEL_INTERVAL).size(12.0).color(theme::TEXT_2));
            ui.label(RichText::new(format!("{ms:.0}")).font(theme::mono(12.0)));
            ui.label(RichText::new(strings::UNIT_MS).size(12.0).color(theme::MUTED));
        });
    }
}

/// Label row "Action      11 / 103" above a full-width slider. Returns true on change.
fn slider_column(ui: &mut egui::Ui, width: f32, label: &str, value: &mut usize, max: usize) -> bool {
    ui.allocate_ui(Vec2::new(width, 44.0), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let label_id = ui.horizontal(|ui| {
                ui.set_width(width);
                let id = ui.label(RichText::new(label).size(12.0).color(theme::TEXT_2)).id;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{value} / {max}")).font(theme::mono(12.0)));
                });
                id
            })
            .inner;
            ui.spacing_mut().slider_width = width;
            ui.add(egui::Slider::new(value, 0..=max).show_value(false))
                .labelled_by(label_id)
                .changed()
        })
        .inner
    })
    .inner
}
