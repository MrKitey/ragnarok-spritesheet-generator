use crate::app::{ClassAction, ClassKind, SpriteEditorApp};
use crate::ui::theme;
use eframe::egui::{self, RichText};
use sprite_editor::names::Gender;
use sprite_editor::scan::{build_class_rows, ClassRow};
use sprite_editor::strings;
use std::path::PathBuf;

impl SpriteEditorApp {
    /// Body, Head, Headgear (tree) and Weapon (flat list filtered by body).
    pub(crate) fn draw_class_panel(&mut self, ui: &mut egui::Ui, kind: ClassKind) {
        if kind == ClassKind::Headgear && self.headgear_rx.is_some() {
            self.draw_list_header(ui, None);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(strings::HEADGEAR_INDEXING).color(theme::MUTED));
            });
            return;
        }
        if kind == ClassKind::Weapon {
            self.draw_weapon_list(ui);
            return;
        }

        let rows = match self.class_browser(kind) {
            Some(b) => build_class_rows(b, &self.filter),
            None => Vec::new(),
        };
        let count = rows
            .iter()
            .filter(|r| matches!(r, ClassRow::Class { .. }))
            .count();
        self.draw_list_header(ui, Some(count));
        if rows.is_empty() {
            empty_note(ui, self.empty_text(kind));
            return;
        }

        let mut action = nav_keys(ui);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, theme::ROW_HEIGHT, rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for row in &rows[range] {
                    match row {
                        ClassRow::Class {
                            stem,
                            label,
                            expanded,
                            held,
                        } => {
                            let meta = match held {
                                Some(m) if !expanded => gender_label(*m),
                                _ => "",
                            };
                            if theme::list_row(ui, 0.0, Some(*expanded), label, meta, false).clicked() {
                                action = Some(ClassAction::ToggleClass(stem.clone()));
                            }
                        }
                        ClassRow::Gender {
                            stem,
                            is_male,
                            multi,
                            expanded,
                            selected,
                            path,
                        } => {
                            let chevron = multi.then_some(*expanded);
                            let r = theme::list_row(ui, 22.0, chevron, gender_label(*is_male), "", *selected);
                            if r.clicked() {
                                if *multi {
                                    action = Some(ClassAction::ToggleGender((stem.clone(), *is_male)));
                                } else if let Some(p) = path {
                                    action = Some(ClassAction::Open(p.clone()));
                                }
                            }
                        }
                        ClassRow::Variant {
                            path,
                            label,
                            selected,
                        } => {
                            if theme::list_row(ui, 44.0, None, label, "", *selected).clicked() {
                                action = Some(ClassAction::Open(path.clone()));
                            }
                        }
                    }
                }
            });

        self.apply_class_action(kind, action);
    }

    fn draw_weapon_list(&mut self, ui: &mut egui::Ui) {
        let Some(sel) = &self.body_sel else {
            self.draw_list_header(ui, Some(0));
            empty_note(ui, strings::CLASS_SELECT_BODY);
            return;
        };
        let (stem, gender) = (sel.stem.clone(), sel.gender);
        let items: Vec<(String, PathBuf, bool)> = match &self.weapon_classes {
            Some(b) => b
                .entries
                    .iter()
                    .filter(|e| e.stem == stem)
                    .flat_map(|e| match gender {
                        Gender::Male => &e.male,
                        Gender::Female => &e.female,
                    })
                .filter(|v| self.filter.matches(&v.label))
                .map(|v| (v.label.clone(), v.path.clone(), b.selected.as_ref() == Some(&v.path)))
                .collect(),
            None => Vec::new(),
        };
        self.draw_list_header(ui, Some(items.len()));
        if items.is_empty() {
            empty_note(ui, self.empty_text(ClassKind::Weapon));
            return;
        }

        let mut action = nav_keys(ui);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for (label, path, selected) in &items {
                    if theme::list_row(ui, 0.0, None, label, "", *selected).clicked() {
                        action = Some(ClassAction::Open(path.clone()));
                    }
                }
            });
        self.apply_class_action(ClassKind::Weapon, action);
    }

    fn empty_text(&self, kind: ClassKind) -> String {
        if !self.filter.query.trim().is_empty() {
            return strings::no_match(&self.filter.query);
        }
        match kind {
            ClassKind::Weapon => strings::CLASS_NO_WEAPON.into(),
            ClassKind::Headgear => strings::HEADGEAR_NONE.into(),
            _ => strings::CLASS_NO_SPRITE.into(),
        }
    }

    fn apply_class_action(&mut self, kind: ClassKind, action: Option<ClassAction>) {
        match action {
            Some(ClassAction::ToggleClass(stem)) => {
                if let Some(b) = self.class_browser_mut(kind)
                    && !b.expanded.remove(&stem)
                {
                    b.expanded.insert(stem);
                }
            }
            Some(ClassAction::ToggleGender(key)) => {
                if let Some(b) = self.class_browser_mut(kind)
                    && !b.expanded_gender.remove(&key)
                {
                    b.expanded_gender.insert(key);
                }
            }
            // Clicking the current selection again deselects it.
            Some(ClassAction::Open(path)) if self.is_class_selected(kind, &path) => {
                self.unload_class_sprite(kind)
            }
            Some(ClassAction::Open(path)) => self.open_class_sprite(kind, &path),
            Some(ClassAction::Navigate(delta)) => self.navigate_class_sprites(kind, delta),
            None => {}
        }
    }
}

/// Arrow up/down steps through the visible list.
pub(crate) fn nav_keys(ui: &mut egui::Ui) -> Option<ClassAction> {
    let down = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
    let up = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
    if down {
        Some(ClassAction::Navigate(1))
    } else if up {
        Some(ClassAction::Navigate(-1))
    } else {
        None
    }
}

pub(crate) fn empty_note(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).color(theme::MUTED)).wrap());
}

fn gender_label(is_male: bool) -> &'static str {
    if is_male {
        strings::LABEL_MALE
    } else {
        strings::LABEL_FEMALE
    }
}
