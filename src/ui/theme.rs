//! Colors, fonts, icons and shared widgets of the redesign.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, ImageSource,
    Response, RichText, Sense, Stroke, TextStyle, Vec2,
};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x12, 0x13, 0x17);
pub const PANEL: Color32 = Color32::from_rgb(0x1a, 0x1c, 0x21);
pub const RAIL: Color32 = Color32::from_rgb(0x16, 0x18, 0x1c);
pub const CANVAS: Color32 = Color32::from_rgb(0x14, 0x15, 0x19);
pub const DOT: Color32 = Color32::from_rgb(0x23, 0x26, 0x2c);
pub const BORDER: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x34);
pub const CONTROL: Color32 = Color32::from_rgb(0x23, 0x26, 0x2d);
pub const CONTROL_HOVER: Color32 = Color32::from_rgb(0x2c, 0x30, 0x38);
pub const CONTROL_BORDER: Color32 = Color32::from_rgb(0x31, 0x35, 0x3d);
pub const CARD: Color32 = Color32::from_rgb(0x20, 0x23, 0x2a);
pub const ROW_HOVER: Color32 = Color32::from_rgb(0x22, 0x25, 0x2b);
pub const SEGMENT_ON: Color32 = Color32::from_rgb(0x30, 0x34, 0x3d);
pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe8, 0xeb);
pub const TEXT_2: Color32 = Color32::from_rgb(0xc3, 0xc8, 0xd0);
pub const SUBTLE: Color32 = Color32::from_rgb(0xa3, 0xaa, 0xb4);
pub const MUTED: Color32 = Color32::from_rgb(0x8f, 0x96, 0xa1);
pub const ACCENT: Color32 = Color32::from_rgb(0xf0, 0xa6, 0x3a);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xf6, 0xbe, 0x6c);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xff, 0xd4, 0x9a);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1b, 0x14, 0x06);
pub const SELECTED_BG: Color32 = Color32::from_rgba_unmultiplied_const(240, 166, 58, 41);
pub const CHECK_A: Color32 = Color32::from_rgb(0x1f, 0x21, 0x26);
pub const CHECK_B: Color32 = Color32::from_rgb(0x2b, 0x2e, 0x35);

pub const ROW_HEIGHT: f32 = 32.0;

pub const ICON_LOGO: ImageSource<'static> = egui::include_image!("../../assets/icons/logo.svg");
pub const ICON_FOLDER: ImageSource<'static> = egui::include_image!("../../assets/icons/folder.svg");
pub const ICON_RANDOM: ImageSource<'static> = egui::include_image!("../../assets/icons/random.svg");
pub const ICON_RESET: ImageSource<'static> = egui::include_image!("../../assets/icons/reset.svg");
pub const ICON_EXPORT: ImageSource<'static> = egui::include_image!("../../assets/icons/export.svg");
pub const ICON_BODY: ImageSource<'static> = egui::include_image!("../../assets/icons/body.svg");
pub const ICON_HEAD: ImageSource<'static> = egui::include_image!("../../assets/icons/head.svg");
pub const ICON_WEAPON: ImageSource<'static> = egui::include_image!("../../assets/icons/weapon.svg");
pub const ICON_HEADGEAR: ImageSource<'static> =
    egui::include_image!("../../assets/icons/headgear.svg");
pub const ICON_BODY_PAL: ImageSource<'static> =
    egui::include_image!("../../assets/icons/body_pal.svg");
pub const ICON_HEAD_PAL: ImageSource<'static> =
    egui::include_image!("../../assets/icons/head_pal.svg");
pub const ICON_SEARCH: ImageSource<'static> = egui::include_image!("../../assets/icons/search.svg");
pub const ICON_CLOSE: ImageSource<'static> = egui::include_image!("../../assets/icons/close.svg");
pub const ICON_REWIND: ImageSource<'static> = egui::include_image!("../../assets/icons/rewind.svg");
pub const ICON_PLAY: ImageSource<'static> = egui::include_image!("../../assets/icons/play.svg");
pub const ICON_PAUSE: ImageSource<'static> = egui::include_image!("../../assets/icons/pause.svg");

pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Installs fonts and the dark amber style. Call once at startup.
pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        ("Inter", &include_bytes!("../../assets/fonts/Inter-Regular.ttf")[..]),
        ("Inter-SemiBold", &include_bytes!("../../assets/fonts/Inter-SemiBold.ttf")[..]),
        ("JetBrainsMono", &include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf")[..]),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "Inter".into());
    let fallbacks = proportional.clone();
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "JetBrainsMono".into());
    let mut bold = vec!["Inter-SemiBold".to_string()];
    bold.extend(fallbacks);
    fonts.families.insert(semibold(), bold);
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        use TextStyle::*;
        style.text_styles = [
            (Small, FontId::proportional(11.0)),
            (Body, FontId::proportional(13.0)),
            (Button, FontId::proportional(13.0)),
            (Heading, FontId::new(14.0, semibold())),
            (Monospace, FontId::monospace(12.0)),
        ]
        .into();

        let s = &mut style.spacing;
        s.item_spacing = Vec2::new(8.0, 6.0);
        s.button_padding = Vec2::new(12.0, 6.0);
        // Also sets slider handle size; buttons and rows set their own height.
        s.interact_size.y = 22.0;
        s.slider_rail_height = 4.0;

        let v = &mut style.visuals;
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.extreme_bg_color = BG;
        v.faint_bg_color = CARD;
        v.override_text_color = None;
        v.hyperlink_color = ACCENT_SOFT;
        v.selection.bg_fill = SELECTED_BG;
        v.selection.stroke = Stroke::new(1.0, ACCENT_TEXT);
        v.slider_trailing_fill = true;
        v.collapsing_header_frame = false;

        let radius = CornerRadius::same(7);
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_2);
        w.noninteractive.corner_radius = radius;
        for (state, fill) in [
            (&mut w.inactive, CONTROL),
            (&mut w.hovered, CONTROL_HOVER),
            (&mut w.active, CONTROL_HOVER),
            (&mut w.open, CONTROL_HOVER),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, CONTROL_BORDER);
            state.fg_stroke = Stroke::new(1.0, TEXT);
            state.corner_radius = radius;
            state.expansion = 0.0;
        }
        // Slider handle and checkbox tick use the accent.
        w.active.bg_fill = ACCENT;
        w.hovered.fg_stroke = Stroke::new(1.5, TEXT);
    });
}

/// Toolbar button: 16 px icon + label, icon follows text color.
pub fn icon_button(ui: &mut egui::Ui, icon: ImageSource<'static>, label: &str) -> Response {
    ui.add(
        egui::Button::image_and_text(egui::Image::new(icon).fit_to_exact_size(Vec2::splat(16.0)), label)
            .image_tint_follows_text_color(true)
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

/// Primary amber button.
pub fn accent_button(ui: &mut egui::Ui, icon: Option<ImageSource<'static>>, label: &str) -> Response {
    let text = RichText::new(label).color(ON_ACCENT).family(semibold());
    let button = match icon {
        Some(icon) => egui::Button::image_and_text(
            egui::Image::new(icon).fit_to_exact_size(Vec2::splat(16.0)),
            text,
        ),
        None => egui::Button::new(text),
    };
    ui.add(
        button
            .image_tint_follows_text_color(true)
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(0.0, 34.0)),
    )
}

/// Square icon-only button with an accessible label.
pub fn icon_only(ui: &mut egui::Ui, icon: ImageSource<'static>, label: &str, size: Vec2) -> Response {
    let resp = ui
        .add(
            egui::Button::image(egui::Image::new(icon).fit_to_exact_size(Vec2::splat(16.0)))
                .image_tint_follows_text_color(true)
                .min_size(size),
        )
        .on_hover_text(label);
    let label = label.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    resp
}

/// Small rounded badge with mono text.
pub fn badge(ui: &mut egui::Ui, text: impl Into<String>) {
    egui::Frame::new()
        .fill(Color32::from_rgb(0x1f, 0x21, 0x26))
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text.into()).font(mono(12.0)).color(TEXT_2));
        });
}

/// One row of a browser list. `chevron`: None = leaf, Some(open) = group.
pub fn list_row(
    ui: &mut egui::Ui,
    indent: f32,
    chevron: Option<bool>,
    label: &str,
    meta: &str,
    selected: bool,
) -> Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let painter = ui.painter_at(rect);
    let bg = if selected {
        SELECTED_BG
    } else if resp.hovered() {
        ROW_HOVER
    } else {
        Color32::TRANSPARENT
    };
    painter.rect_filled(rect, 6, bg);

    let group = chevron.is_some();
    let fg = if selected {
        ACCENT_TEXT
    } else if group {
        TEXT
    } else {
        TEXT_2
    };
    let mut x = rect.min.x + 10.0 + indent;
    let cy = rect.center().y;
    if let Some(open) = chevron {
        let s = Stroke::new(1.6, SUBTLE);
        let pts = if open {
            [egui::pos2(x, cy - 2.0), egui::pos2(x + 4.0, cy + 2.0), egui::pos2(x + 8.0, cy - 2.0)]
        } else {
            [egui::pos2(x + 2.0, cy - 4.0), egui::pos2(x + 6.0, cy), egui::pos2(x + 2.0, cy + 4.0)]
        };
        painter.line(pts.to_vec(), s);
    }
    x += 20.0;

    let meta_w = if meta.is_empty() {
        0.0
    } else {
        let g = painter.layout_no_wrap(meta.to_owned(), FontId::proportional(11.0), ACCENT_SOFT);
        let w = g.size().x;
        painter.galley(egui::pos2(rect.max.x - 10.0 - w, cy - g.size().y / 2.0), g, ACCENT_SOFT);
        w + 8.0
    };

    let font = if group {
        FontId::new(13.0, semibold())
    } else {
        FontId::proportional(13.0)
    };
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_owned(), font, fg);
    job.wrap = egui::text::TextWrapping::truncate_at_width((rect.max.x - 10.0 - meta_w - x).max(0.0));
    let g = painter.layout_job(job);
    painter.galley(egui::pos2(x, cy - g.size().y / 2.0), g, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Section title with a muted right-aligned meta.
pub fn section_title(ui: &mut egui::Ui, title: &str, meta: &str) {
    ui.horizontal(|ui| {
        ui.heading(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(meta).size(12.0).color(MUTED));
        });
    });
}

/// Thin amber progress bar.
pub fn progress_bar(ui: &mut egui::Ui, done: usize, total: usize, width: f32) {
    let frac = if total == 0 { 0.0 } else { done as f32 / total as f32 };
    ui.add(
        egui::ProgressBar::new(frac)
            .desired_width(width)
            .desired_height(6.0)
            .fill(ACCENT)
            .corner_radius(3),
    );
}

/// "1,284" style thousands separator.
pub fn fmt_n(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn fmt_n_groups_thousands() {
        assert_eq!(super::fmt_n(0), "0");
        assert_eq!(super::fmt_n(999), "999");
        assert_eq!(super::fmt_n(1284), "1,284");
        assert_eq!(super::fmt_n(1234567), "1,234,567");
    }
}
