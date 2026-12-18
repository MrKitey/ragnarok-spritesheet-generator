use crate::app::{ClassKind, SideTab, SpriteEditorApp};
use crate::ui::theme;
use eframe::egui::{self, RichText, Vec2};
use sprite_editor::palette::PaletteList;
use sprite_editor::render::action_frame;
use sprite_editor::strings;

/// What the X button of an Outfit slot clears.
#[derive(Clone, Copy)]
enum Slot {
    Sprite(ClassKind),
    Palette(ClassKind),
}

impl SpriteEditorApp {
    pub(crate) fn draw_details(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 14))
                    .show(ui, |ui| self.draw_outfit(ui));
                ui.separator();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 4))
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new(RichText::new(strings::SPRITE_DETAILS).heading())
                            .id_salt("sprite_details")
                            .default_open(false)
                            .show(ui, |ui| self.draw_sprite_details(ui));
                        egui::CollapsingHeader::new(RichText::new(strings::FACT_ACTIONS).heading())
                            .id_salt("actions")
                            .default_open(false)
                            .show(ui, |ui| self.draw_actions(ui));
                    });
            });
    }

    fn draw_outfit(&mut self, ui: &mut egui::Ui) {
        let name = |p: &Option<sprite_editor::compose::SpritePair>| p.as_ref().map(|p| p.name.clone());
        let slots = [
            (strings::TAB_BODY, SideTab::Body, Slot::Sprite(ClassKind::Body), name(&self.base)),
            (strings::TAB_HEAD, SideTab::Head, Slot::Sprite(ClassKind::Head), name(&self.attach)),
            (strings::TAB_WEAPONS, SideTab::Weapons, Slot::Sprite(ClassKind::Weapon), name(&self.weapon)),
            (strings::TAB_HEADGEARS, SideTab::Headgears, Slot::Sprite(ClassKind::Headgear), name(&self.headgear)),
            (strings::TITLE_BODY_PAL, SideTab::BodyPal, Slot::Palette(ClassKind::Body), palette_name(&self.body_palettes)),
            (strings::TITLE_HEAD_PAL, SideTab::HeadPal, Slot::Palette(ClassKind::Head), palette_name(&self.head_palettes)),
        ];
        let set = slots.iter().filter(|s| s.3.is_some()).count();
        theme::section_title(ui, strings::OUTFIT, &strings::outfit_count(set, slots.len()));
        ui.add_space(4.0);

        let mut go = None;
        let mut clear = None;
        for (label, tab, slot, value) in slots {
            egui::Frame::new()
                .fill(theme::CARD)
                .corner_radius(8)
                .inner_margin(egui::Margin { left: 12, right: 4, top: 6, bottom: 6 })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // X first on the right, then the text takes exactly what is left.
                    // Fixed 40 px row: with_layout alone would take the whole panel height.
                    let row = Vec2::new(ui.available_width(), 40.0);
                    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if value.is_some()
                            && theme::icon_only(ui, theme::ICON_CLOSE, &strings::remove_label(label), Vec2::splat(32.0))
                                .clicked()
                        {
                            clear = Some(slot);
                        }
                        let available = self.tab_available(tab);
                        let resp = ui
                            .with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.label(RichText::new(label).size(11.0).color(theme::MUTED));
                                    let (text, color) = match &value {
                                        Some(v) => (v.as_str(), theme::TEXT),
                                        None => (strings::NONE, theme::MUTED),
                                    };
                                    ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        let resp = if available {
                            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                        } else {
                            resp
                        };
                        if available && resp.clicked() {
                            go = Some(tab);
                        }
                    });
                });
        }

        if let Some(tab) = go {
            self.set_side_tab(tab);
        }
        match clear {
            Some(Slot::Sprite(kind)) => self.unload_class_sprite(kind),
            Some(Slot::Palette(kind)) => self.reset_palette(kind),
            None => {}
        }
    }

    fn draw_sprite_details(&mut self, ui: &mut egui::Ui) {
        let Some(base) = &self.base else {
            ui.label(RichText::new(strings::SPRITE_NONE).color(theme::MUTED));
            return;
        };
        let mut reset_anchor = false;
        let mut new_offset: Option<(i32, i32)> = None;
        let frame = action_frame(&base.act, self.action_idx, self.frame_idx);

        ui.label(RichText::new(&base.name).size(15.0));
        ui.add_space(6.0);
        let facts = [
            (strings::FACT_SPR, format!("v{:.1}", base.spr.version)),
            (strings::FACT_ACT, format!("v{:.1}", base.act.version)),
            (strings::FACT_IMAGES, strings::images_counts(base.spr.palette_count, base.spr.rgba_count)),
            (strings::FACT_ACTIONS, base.act.actions.len().to_string()),
            (strings::FACT_LAYERS, frame.map_or(0, |f| f.layers.len()).to_string()),
            (strings::FACT_ANCHORS, frame.map_or(0, |f| f.anchors.len()).to_string()),
        ];
        egui::Grid::new("facts")
            .num_columns(2)
            .spacing(Vec2::new(12.0, 10.0))
            .show(ui, |ui| {
                for (i, (k, v)) in facts.iter().enumerate() {
                    fact(ui, k, v);
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        ui.add_space(10.0);

        if let Some(frame) = frame {
            ui.label(RichText::new(strings::anchors_label(self.action_idx)).size(11.0).color(theme::MUTED));
            for (i, a) in frame.anchors.iter().enumerate() {
                ui.monospace(format!("#{i}  ({}, {})  attr {}", a.x, a.y, a.attr));
            }
            if frame.event_id >= 0 {
                let name = base
                    .act
                    .events
                    .get(frame.event_id as usize)
                    .map(|s| s.as_str())
                    .unwrap_or("?");
                ui.label(strings::event_label(frame.event_id, name));
            }
            ui.add_space(10.0);
        }

        ui.label(RichText::new(strings::anchor_offset_label(self.action_idx)).size(11.0).color(theme::MUTED));
        let (mut dx, mut dy) = self.current_anchor_offset();
        ui.horizontal(|ui| {
            let mut changed = false;
            ui.label("X");
            changed |= ui.add(egui::DragValue::new(&mut dx).speed(1.0)).changed();
            ui.label("Y");
            changed |= ui.add(egui::DragValue::new(&mut dy).speed(1.0)).changed();
            if ui.button(strings::BTN_RESET).clicked() {
                reset_anchor = true;
            }
            if changed {
                new_offset = Some((dx, dy));
            }
        });
        ui.add_space(10.0);

        ui.label(RichText::new(strings::ATTACHED_LAYERS).size(11.0).color(theme::MUTED));
        for (k, layer) in [
            (strings::TAB_HEAD, &self.attach),
            (strings::TAB_WEAPONS, &self.weapon),
            (strings::TAB_HEADGEARS, &self.headgear),
        ] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(k).size(12.0).color(theme::SUBTLE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match layer {
                        Some(p) => ui.label(RichText::new(&p.name).size(12.0)),
                        None => ui.label(RichText::new("-").size(12.0).color(theme::MUTED)),
                    };
                });
            });
        }

        if reset_anchor {
            let action = self.action_idx;
            self.reset_anchor_offset();
            self.status = strings::status_anchor_origin(action);
        } else if let Some((dx, dy)) = new_offset {
            let action = self.action_idx;
            self.set_anchor_offset(dx, dy);
            self.show_anchors = true;
            self.status = strings::status_anchor_offset(action, dx, dy);
        }
    }
}

impl SpriteEditorApp {
    /// One row per action: index selects it, the text field renames it.
    fn draw_actions(&mut self, ui: &mut egui::Ui) {
        let n = self.base.as_ref().map_or(0, |b| b.act.actions.len());
        if n == 0 {
            ui.label(RichText::new(strings::SPRITE_NONE).color(theme::MUTED));
            return;
        }
        for i in 0..n {
            let mut name = self.action_name(i);
            ui.horizontal(|ui| {
                let idx = RichText::new(format!("{i:>3}")).font(theme::mono(12.0));
                if ui.selectable_label(i == self.action_idx, idx).clicked() {
                    self.action_idx = i;
                    self.frame_idx = 0;
                }
                let edit = egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY);
                if ui.add(edit).changed() {
                    self.action_names.insert(i, name);
                }
            });
        }
    }
}

fn fact(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(k).size(11.0).color(theme::MUTED));
        ui.label(RichText::new(v).font(theme::mono(12.0)));
    });
}

/// Label of the applied palette, None when the SPR default is in use.
fn palette_name(list: &PaletteList) -> Option<String> {
    let path = list.selected.as_ref()?;
    list.entries
        .iter()
        .find(|e| &e.path == path)
        .map(|e| e.label.clone())
        .or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()))
}
