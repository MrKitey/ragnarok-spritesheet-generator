use crate::app::{ClassKind, SideTab, SpriteEditorApp};
use crate::ui::theme;
use eframe::egui::{self, ImageSource, RichText, Sense, Vec2};
use sprite_editor::names::Gender;
use sprite_editor::strings;

const TABS: &[(SideTab, ImageSource<'static>, &str)] = &[
    (SideTab::Folder, theme::ICON_FOLDER, strings::TAB_FOLDER),
    (SideTab::Body, theme::ICON_BODY, strings::TAB_BODY),
    (SideTab::Head, theme::ICON_HEAD, strings::TAB_HEAD),
    (SideTab::Weapons, theme::ICON_WEAPON, strings::TAB_WEAPONS),
    (SideTab::Headgears, theme::ICON_HEADGEAR, strings::TAB_HEADGEARS),
    (SideTab::BodyPal, theme::ICON_BODY_PAL, strings::TAB_BODY_PAL),
    (SideTab::HeadPal, theme::ICON_HEAD_PAL, strings::TAB_HEAD_PAL),
];

/// (list title, plural noun) of a browser tab.
pub(crate) fn tab_title(tab: SideTab) -> (&'static str, &'static str) {
    match tab {
        SideTab::Folder => (strings::TAB_FOLDER, strings::NOUN_FOLDERS),
        SideTab::Body => (strings::TAB_BODY, strings::NOUN_CLASSES),
        SideTab::Head => (strings::TAB_HEAD, strings::NOUN_HEADS),
        SideTab::Weapons => (strings::TAB_WEAPONS, strings::NOUN_WEAPONS),
        SideTab::Headgears => (strings::TAB_HEADGEARS, strings::NOUN_HEADGEARS),
        SideTab::BodyPal => (strings::TITLE_BODY_PAL, strings::NOUN_PALETTES),
        SideTab::HeadPal => (strings::TITLE_HEAD_PAL, strings::NOUN_PALETTES),
    }
}

impl SpriteEditorApp {
    pub(crate) fn draw_rail(&mut self, ui: &mut egui::Ui) {
        self.ensure_side_tab();
        ui.spacing_mut().item_spacing.y = 4.0;
        for (tab, icon, label) in TABS {
            let enabled = self.tab_available(*tab) && ui.is_enabled();
            if rail_button(ui, icon.clone(), label, self.side_tab == *tab, enabled).clicked() {
                self.set_side_tab(*tab);
            }
        }
    }

    pub(crate) fn draw_browser(&mut self, ui: &mut egui::Ui) {
        if self.folder.is_none() {
            self.draw_list_header(ui, None);
            ui.label(RichText::new(strings::FOLDER_NONE).color(theme::MUTED));
            return;
        }
        match self.side_tab {
            SideTab::Folder => self.draw_folder_panel(ui),
            SideTab::Body => self.draw_class_panel(ui, ClassKind::Body),
            SideTab::Head => self.draw_class_panel(ui, ClassKind::Head),
            SideTab::Weapons => self.draw_class_panel(ui, ClassKind::Weapon),
            SideTab::Headgears => self.draw_class_panel(ui, ClassKind::Headgear),
            SideTab::BodyPal => self.draw_palette_panel(ui, ClassKind::Body),
            SideTab::HeadPal => self.draw_palette_panel(ui, ClassKind::Head),
        }
    }

    /// Title + count, search box, gender filter, weapon note.
    pub(crate) fn draw_list_header(&mut self, ui: &mut egui::Ui, count: Option<usize>) {
        let (title, noun) = tab_title(self.side_tab);
        egui::Frame::new()
            .inner_margin(egui::Margin { left: 4, right: 4, top: 0, bottom: 10 })
            .show(ui, |ui| {
                let meta = count.map(|n| format!("{n} {noun}")).unwrap_or_default();
                theme::section_title(ui, title, &meta);
                ui.add_space(4.0);

                egui::Frame::new()
                    .fill(theme::BG)
                    .stroke(egui::Stroke::new(1.0, theme::CONTROL_BORDER))
                    .corner_radius(7)
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Image::new(theme::ICON_SEARCH)
                                    .fit_to_exact_size(Vec2::splat(15.0))
                                    .tint(theme::MUTED),
                            );
                            let hint = strings::search_hint(noun);
                            ui.add_enabled(
                                count.is_some(),
                                egui::TextEdit::singleline(&mut self.filter.query)
                                    .hint_text(hint)
                                    .frame(egui::Frame::NONE)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                    });

                let gendered = matches!(
                    self.side_tab,
                    SideTab::Body | SideTab::Head | SideTab::Headgears
                );
                if gendered && count.is_some() {
                    ui.add_space(4.0);
                    self.draw_gender_filter(ui);
                }
                if self.side_tab == SideTab::Weapons
                    && let Some(base) = &self.base
                {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(strings::FILTERED_FOR).size(12.0).color(theme::MUTED));
                        ui.label(RichText::new(&base.name).size(12.0));
                    });
                }
            });
    }

    fn draw_gender_filter(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(theme::BG)
            .stroke(egui::Stroke::new(1.0, theme::BORDER))
            .corner_radius(7)
            .inner_margin(2)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let w = (ui.available_width() - 4.0) / 3.0;
                ui.horizontal(|ui| {
                    for (value, label) in [
                        (None, strings::LABEL_ALL),
                        (Some(Gender::Male), strings::LABEL_MALE),
                        (Some(Gender::Female), strings::LABEL_FEMALE),
                    ] {
                        let on = self.filter.gender == value;
                        let text = RichText::new(label)
                            .size(12.0)
                            .color(if on { theme::TEXT } else { theme::SUBTLE });
                        let resp = ui.add(
                            egui::Button::selectable(on, text)
                                .fill(if on { theme::SEGMENT_ON } else { egui::Color32::TRANSPARENT })
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(5)
                                .min_size(Vec2::new(w, 26.0)),
                        );
                        if resp.clicked() {
                            self.filter.gender = value;
                        }
                    }
                });
            });
    }
}

fn rail_button(
    ui: &mut egui::Ui,
    icon: ImageSource<'static>,
    label: &str,
    on: bool,
    enabled: bool,
) -> egui::Response {
    let size = Vec2::new(ui.available_width(), 54.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, enabled, on, label)
    });
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let bg = if on {
        theme::SELECTED_BG
    } else if enabled && resp.hovered() {
        theme::ROW_HOVER
    } else {
        egui::Color32::TRANSPARENT
    };
    let mut fg = if on { theme::ACCENT_SOFT } else { theme::SUBTLE };
    if !enabled {
        fg = fg.gamma_multiply(0.45);
    }
    ui.painter().rect_filled(rect, 8, bg);
    egui::Image::new(icon).tint(fg).paint_at(
        ui,
        egui::Rect::from_center_size(rect.center() - Vec2::new(0.0, 8.0), Vec2::splat(20.0)),
    );
    ui.painter().text(
        rect.center() + Vec2::new(0.0, 14.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(10.5),
        fg,
    );
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}
