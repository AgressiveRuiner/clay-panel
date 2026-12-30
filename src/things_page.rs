//! Страница со списком: службы, подключения, сохранённые пароли.

use eframe::egui::{self, CornerRadius, Margin, RichText, Sense, Ui, pos2, vec2};

use super::*;
use crate::things::{Act, Thing};

#[derive(Default)]
pub struct Things {
    pub all: Option<Vec<Thing>>,
    chosen: Option<String>,
    ask: Option<Act>,
}

impl Things {
    /// Возвращает, что сделать и с чем.
    pub fn show(&mut self, ui: &mut Ui, query: &str) -> Option<(String, &'static str)> {
        let Some(all) = &self.all else {
            ui.label(RichText::new(tr(("Читаю список…", "Reading the list…", "Se citește lista…"))).color(DIM));
            return None;
        };
        let query = search::fold(query);
        let rows: Vec<&Thing> = all
            .iter()
            .filter(|t| {
                let text = search::fold(&format!("{} {} {}", t.name, t.note, t.id));
                query.split_whitespace().all(|w| text.contains(w))
            })
            .collect();
        if rows.is_empty() {
            let text = if all.is_empty() {
                ("Здесь пусто", "Nothing here", "Nimic aici")
            } else {
                ("Ничего не нашлось", "Nothing found", "Nu s-a găsit nimic")
            };
            ui.label(RichText::new(tr(text)).size(16.0));
            return None;
        }
        let mut picked = None;
        egui::Frame::new()
            .fill(CARD)
            .stroke(EDGE)
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for thing in rows {
                    let open = self.chosen.as_ref() == Some(&thing.id);
                    if row(ui, thing, open) {
                        self.chosen = (!open).then(|| thing.id.clone());
                        self.ask = None;
                    }
                    if open && let Some(key) = more(ui, thing, &mut self.ask) {
                        picked = Some((thing.id.clone(), key));
                    }
                }
            });
        picked
    }
}

fn row(ui: &mut Ui, thing: &Thing, open: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    name_for_reader(&response, &thing.name);
    if response.hovered() || open {
        ui.painter().rect_filled(rect, CornerRadius::same(10), HOVER);
    }
    focus_ring(ui, &response, rect, 10);
    let ink = if thing.on { ACCENT } else { DIM };
    let at = pos2(rect.right() - 14.0, rect.center().y);
    let state = ui.painter().text(at, egui::Align2::RIGHT_CENTER, &thing.state, FontId::proportional(14.0), ink);
    let left = rect.left() + 16.0;
    let room = state.left() - 14.0 - left;
    let y = if thing.note.is_empty() { rect.center().y } else { rect.top() + 19.0 };
    line(ui, pos2(left, y), &thing.name, 14.5, TEXT, room);
    line(ui, pos2(left, rect.top() + 38.0), &thing.note, 13.5, DIM, room);
    response.clicked()
}

fn more(ui: &mut Ui, thing: &Thing, ask: &mut Option<Act>) -> Option<&'static str> {
    let mut picked = None;
    egui::Frame::new().inner_margin(Margin { left: 16, right: 14, top: 4, bottom: 10 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (name, value) in thing.details.iter().filter(|d| !d.1.is_empty()) {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr(*name)).size(14.0).color(DIM));
                ui.add(egui::Label::new(RichText::new(value).size(14.0)).selectable(true));
            });
        }
        if let Some(text) = ask.and_then(|a| a.ask) {
            ui.label(tr(text));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = vec2(14.0, 7.0);
            if let Some(act) = *ask {
                let yes = RichText::new(tr(act.name)).color(BG);
                if ui.add(egui::Button::new(yes).fill(ACCENT)).clicked() {
                    picked = Some(act.key);
                    *ask = None;
                }
                if ui.button(tr(("Отмена", "Cancel", "Anulare"))).clicked() {
                    *ask = None;
                }
                return;
            }
            for act in &thing.acts {
                if ui.button(tr(act.name)).clicked() {
                    if act.ask.is_some() {
                        *ask = Some(*act);
                    } else {
                        picked = Some(act.key);
                    }
                }
            }
        });
    });
    picked
}
