use crate::app::SpriteEditorApp;
use crate::ui::header::zoom_text;
use crate::ui::theme;
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};
use sprite_editor::strings;

impl SpriteEditorApp {
    /// Center area: dotted canvas with empty, indexing, pick-a-body or sprite state.
    pub(crate) fn draw_center(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        paint_dots(ui.painter(), rect);

        if self.folder.is_none() {
            centered(ui, 230.0, |ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 14, theme::CONTROL);
                egui::Image::new(theme::ICON_FOLDER)
                    .tint(theme::ACCENT)
                    .paint_at(ui, egui::Rect::from_center_size(r.center(), Vec2::splat(28.0)));
                ui.add_space(6.0);
                ui.label(RichText::new(strings::EMPTY_TITLE).size(20.0).family(theme::semibold()));
                ui.allocate_ui(Vec2::new(380.0, 0.0), |ui| {
                    ui.label(RichText::new(strings::EMPTY_BODY).color(theme::SUBTLE));
                });
                ui.add_space(6.0);
                if theme::accent_button(ui, None, strings::BTN_OPEN_FOLDER).clicked() {
                    self.open_folder();
                }
                ui.label(RichText::new(strings::EMPTY_HINT).font(theme::mono(12.0)).color(theme::MUTED));
            });
            return;
        }

        if self.base.is_none() {
            if let Some((label, done, total)) = self.current_task().filter(|_| self.busy.is_none()) {
                centered(ui, 140.0, |ui| {
                    ui.add(egui::Spinner::new().size(32.0).color(theme::ACCENT));
                    ui.label(RichText::new(format!("{label}…")).size(15.0).color(theme::TEXT));
                    ui.label(RichText::new(strings::INDEXING_HINT).size(12.0).color(theme::SUBTLE));
                    theme::progress_bar(ui, done, total, 240.0);
                    ui.label(
                        RichText::new(strings::progress_text(
                            &theme::fmt_n(done),
                            &theme::fmt_n(total),
                            strings::NOUN_FOLDERS,
                        ))
                        .font(theme::mono(12.0))
                        .color(theme::SUBTLE),
                    );
                });
            } else {
                centered(ui, 90.0, |ui| {
                    ui.add(
                        egui::Image::new(theme::ICON_BODY)
                            .fit_to_exact_size(Vec2::splat(32.0))
                            .tint(theme::SUBTLE),
                    );
                    ui.label(RichText::new(strings::PICK_TITLE).size(15.0).color(theme::TEXT));
                    ui.label(RichText::new(strings::PICK_HINT).size(12.0).color(theme::SUBTLE));
                });
            }
            return;
        }

        self.draw_preview(ui);
    }

    fn draw_preview(&mut self, ui: &mut egui::Ui) {
        let Some(rendered) = self.current_render() else {
            return;
        };

        let (adx, ady) = self.current_anchor_offset();
        let action_key = format!(
            "{}:{}:{}:{}:{}:{}:{}",
            self.base.as_ref().map(|b| b.name.as_str()).unwrap_or(""),
            self.attach.as_ref().map(|a| a.name.as_str()).unwrap_or(""),
            self.weapon.as_ref().map(|w| w.name.as_str()).unwrap_or(""),
            self.headgear.as_ref().map(|h| h.name.as_str()).unwrap_or(""),
            self.action_idx,
            adx,
            ady
        );
        let key = format!("{action_key}:{}", self.frame_idx);

        // Union of every frame of the action, so the cell keeps one size while playing.
        if self.action_box.as_ref().is_none_or(|(k, _)| *k != action_key) {
            let mut b = [0.0f32; 4];
            let mut f = 0;
            while let Some(rf) = self.render_frame_at(f) {
                b[0] = b[0].max(rf.origin_x);
                b[1] = b[1].max(rf.origin_y);
                b[2] = b[2].max(rf.width as f32 - rf.origin_x);
                b[3] = b[3].max(rf.height as f32 - rf.origin_y);
                f += 1;
            }
            self.action_box = Some((action_key, b));
        }
        let [left, top, right, bottom] = self.action_box.as_ref().map_or([0.0; 4], |(_, b)| *b);

        if self.texture_key != key || self.texture.is_none() {
            let color = egui::ColorImage::from_rgba_unmultiplied(
                [rendered.width as usize, rendered.height as usize],
                &rendered.pixels,
            );
            self.texture = Some(ui.ctx().load_texture(
                "preview",
                color,
                egui::TextureOptions::NEAREST,
            ));
            self.texture_key = key;
        }

        let tex = self.texture.as_ref().unwrap();
        let z = self.zoom;
        let size = egui::vec2(rendered.width as f32, rendered.height as f32) * z;
        let cell_size = egui::vec2(left + right, top + bottom) * z;

        let (rect, resp) = ui.allocate_exact_size(
            ui.available_size().max(cell_size + egui::vec2(40.0, 40.0)),
            egui::Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);

        let cell = egui::Rect::from_center_size(rect.center(), cell_size);
        // Origin stays at the same screen point for every frame of the action.
        let start = cell.min + egui::vec2(left - rendered.origin_x, top - rendered.origin_y) * z;
        let img_rect = egui::Rect::from_min_size(start, size);
        if self.show_checker {
            paint_checker(&painter, cell, 8.0 * z);
        }
        painter.rect_stroke(cell, 0, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Outside);

        painter.image(
            tex.id(),
            img_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );

        if self.show_origin {
            let ox = img_rect.min.x + rendered.origin_x * self.zoom;
            let oy = img_rect.min.y + rendered.origin_y * self.zoom;
            let s = Stroke::new(1.0, Color32::WHITE.gamma_multiply(0.55));
            painter.extend(egui::Shape::dashed_line(
                &[Pos2::new(ox, cell.min.y), Pos2::new(ox, cell.max.y)],
                s,
                3.0,
                3.0,
            ));
            painter.extend(egui::Shape::dashed_line(
                &[Pos2::new(cell.min.x, oy), Pos2::new(cell.max.x, oy)],
                s,
                3.0,
                3.0,
            ));
        }

        let body_screen = rendered.body_anchor.map(|(ax, ay)| {
            egui::pos2(
                img_rect.min.x + ax * self.zoom,
                img_rect.min.y + ay * self.zoom,
            )
        });

        if self.show_anchors {
            let s = Stroke::new(1.5, theme::ACCENT);
            for (ax, ay) in &rendered.anchors {
                let p = egui::pos2(
                    img_rect.min.x + *ax * self.zoom,
                    img_rect.min.y + *ay * self.zoom,
                );
                painter.rect_stroke(
                    egui::Rect::from_center_size(p, Vec2::splat(8.0)),
                    0,
                    s,
                    egui::StrokeKind::Middle,
                );
            }
            if let Some(p) = body_screen {
                painter.circle_filled(p, 3.0, theme::ACCENT_SOFT);
            }
        }

        // Overlays: zoom badge, sprite badge, 10 px ruler.
        let n_frames = self
            .base
            .as_ref()
            .and_then(|b| b.act.actions.get(self.action_idx))
            .map_or(0, |a| a.frames.len());
        let name = self.base.as_ref().map(|b| b.name.as_str()).unwrap_or("");
        paint_badge(
            &painter,
            rect.left_top() + Vec2::new(12.0, 12.0),
            egui::Align2::LEFT_TOP,
            &strings::zoom_badge(&zoom_text(self.zoom)),
        );
        paint_badge(
            &painter,
            rect.right_top() + Vec2::new(-12.0, 12.0),
            egui::Align2::RIGHT_TOP,
            &strings::sprite_badge(name, self.action_idx, self.frame_idx, n_frames.saturating_sub(1)),
        );
        let base = rect.left_bottom() + Vec2::new(16.0, -30.0);
        let w = 10.0 * self.zoom;
        let s = Stroke::new(1.0, theme::MUTED);
        painter.line(
            vec![base, base + Vec2::new(0.0, 6.0), base + Vec2::new(w, 6.0), base + Vec2::new(w, 0.0)],
            s,
        );
        painter.text(
            base + Vec2::new(0.0, 10.0),
            egui::Align2::LEFT_TOP,
            strings::RULER_10PX,
            theme::mono(11.0),
            theme::MUTED,
        );

        // Drag body anchor.
        let hit_r = 12.0;
        let near_handle = body_screen
            .zip(resp.hover_pos())
            .is_some_and(|(p, h)| (h - p).length() <= hit_r);

        if near_handle {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if resp.drag_started() && near_handle {
            self.dragging_anchor = true;
            self.show_anchors = true;
        }
        if resp.drag_stopped() {
            self.dragging_anchor = false;
        }
        if self.dragging_anchor && resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            let d = resp.drag_delta() / self.zoom;
            let (ox, oy) = self.current_anchor_offset();
            self.set_anchor_offset(ox + d.x.round() as i32, oy + d.y.round() as i32);
        }
    }
}

/// Vertically centers a column of `height` px in the remaining space.
fn centered(ui: &mut egui::Ui, height: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.vertical_centered(|ui| {
        ui.add_space(((ui.available_height() - height) / 2.0).max(0.0));
        ui.spacing_mut().item_spacing.y = 10.0;
        add(ui);
    });
}

fn paint_dots(painter: &egui::Painter, rect: egui::Rect) {
    let step = 24.0;
    let mut y = rect.min.y + step / 2.0;
    while y < rect.max.y {
        let mut x = rect.min.x + step / 2.0;
        while x < rect.max.x {
            painter.circle_filled(Pos2::new(x, y), 1.0, theme::DOT);
            x += step;
        }
        y += step;
    }
}

fn paint_badge(painter: &egui::Painter, pos: Pos2, align: egui::Align2, text: &str) {
    let galley = painter.layout_no_wrap(text.to_owned(), theme::mono(12.0), theme::TEXT_2);
    let size = galley.size() + Vec2::new(16.0, 8.0);
    let rect = align.anchor_size(pos, size);
    painter.rect(
        rect,
        6,
        Color32::from_rgb(0x1f, 0x21, 0x26),
        Stroke::new(1.0, theme::BORDER),
        egui::StrokeKind::Inside,
    );
    painter.galley(rect.min + Vec2::new(8.0, 4.0), galley, theme::TEXT_2);
}

fn paint_checker(painter: &egui::Painter, rect: egui::Rect, cell: f32) {
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;
    for y in 0..rows {
        for x in 0..cols {
            let color = if (x + y) % 2 == 0 { theme::CHECK_A } else { theme::CHECK_B };
            let min = rect.min + egui::vec2(x as f32 * cell, y as f32 * cell);
            let max = (min + egui::vec2(cell, cell)).min(rect.max);
            painter.rect_filled(egui::Rect::from_min_max(min, max), 0.0, color);
        }
    }
}
