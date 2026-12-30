//! Страница «Программы»: список, порядок, удаление и изменение.

use std::collections::HashMap;

use eframe::egui::{self, Color32, CornerRadius, Margin, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};

use super::*;
use crate::programs::{self, Action, Picture, Program};

#[derive(Default)]
pub struct Programs {
    pub all: Option<Vec<Program>>,
    icons: HashMap<String, egui::TextureHandle>,
    order: i64,
    chosen: Option<String>,
    /// Спросили, точно ли удалить.
    sure: bool,
}

impl Programs {
    pub fn add_icons(&mut self, ctx: &egui::Context, pictures: Vec<Picture>) {
        for p in pictures {
            let image = egui::ColorImage::from_rgba_unmultiplied([p.side, p.side], &p.rgba);
            let texture = ctx.load_texture(&p.id, image, egui::TextureOptions::LINEAR);
            self.icons.insert(p.id, texture);
        }
    }

    pub fn known(&self) -> Vec<String> {
        self.icons.keys().cloned().collect()
    }

    pub fn show(&mut self, ui: &mut Ui, query: &str) -> Option<(Program, Action)> {
        let Some(all) = &self.all else {
            ui.label(
                RichText::new(tr(("Читаю список программ…", "Reading the list…", "Se citește lista…"))).color(DIM),
            );
            return None;
        };
        let rows = programs::arrange(all, query, self.order);
        ui.horizontal_wrapped(|ui| {
            let orders = programs::ORDERS.map(|(v, t)| (v, tr(t).to_string()));
            if let Some(order) = segments(ui, Some(self.order), &orders) {
                self.order = order;
            }
            let total: u64 = rows.iter().filter_map(|i| all[*i].size).sum();
            let count = tr(("Программ", "Programs", "Programe"));
            ui.label(
                RichText::new(format!("{count}: {}, {}", rows.len(), programs::size(total))).size(14.0).color(DIM),
            );
        });
        if rows.is_empty() {
            ui.label(RichText::new(tr(("Ничего не нашлось", "Nothing found", "Nu s-a găsit nimic"))).size(16.0));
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
                for program in rows.into_iter().map(|i| &all[i]) {
                    let open = self.chosen.as_ref() == Some(&program.id);
                    if row(ui, program, self.icons.get(&program.id), open) {
                        self.chosen = (!open).then(|| program.id.clone());
                        self.sure = false;
                    }
                    if open && let Some(action) = buttons(ui, program, &mut self.sure) {
                        picked = Some((program.clone(), action));
                    }
                }
            });
        picked
    }
}

fn row(ui: &mut Ui, program: &Program, icon: Option<&egui::TextureHandle>, open: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    name_for_reader(&response, &program.name);
    if response.hovered() || open {
        ui.painter().rect_filled(rect, CornerRadius::same(10), HOVER);
    }
    focus_ring(ui, &response, rect, 10);
    let place = Rect::from_center_size(rect.left_center() + vec2(28.0, 0.0), Vec2::splat(30.0));
    match icon {
        Some(icon) => {
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(icon.id(), place, whole, Color32::WHITE);
        }
        None => icons::draw(ui.painter(), place.shrink(4.0), Icon::Programs, DIM, DIM),
    }
    // Размер и дата справа, пока им хватает места.
    let mut right = rect.right() - 14.0;
    let mut column = |text: Option<String>, wide: f32| {
        if rect.width() > 460.0 {
            let at = pos2(right, rect.center().y);
            let text = text.unwrap_or_default();
            ui.painter().text(at, egui::Align2::RIGHT_CENTER, text, FontId::proportional(14.0), DIM);
            right -= wide;
        }
    };
    column(program.date.map(programs::date), 90.0);
    column(program.size.map(programs::size), 80.0);
    let left = rect.left() + 56.0;
    let note = [&program.publisher, &program.version].map(|t| t.as_str());
    let note: Vec<&str> = note.into_iter().filter(|t| !t.is_empty()).collect();
    let y = if note.is_empty() { rect.center().y } else { rect.top() + 19.0 };
    line(ui, pos2(left, y), &program.name, 14.5, TEXT, right - left);
    line(ui, pos2(left, rect.top() + 38.0), &note.join(" · "), 13.5, DIM, right - left);
    response.clicked()
}

fn buttons(ui: &mut Ui, program: &Program, sure: &mut bool) -> Option<Action> {
    let mut picked = None;
    egui::Frame::new().inner_margin(Margin { left: 56, right: 14, top: 4, bottom: 10 }).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = vec2(14.0, 7.0);
            // Надпись стоит вровень с кнопками.
            ui.spacing_mut().interact_size.y = 32.0;
            if *sure {
                // Многие программы удаляются сразу, без своего вопроса.
                ui.label(tr(("Удалить эту программу?", "Uninstall this program?", "Dezinstalați acest program?")));
                let yes = RichText::new(tr(("Да, удалить", "Yes, uninstall", "Da, dezinstalează"))).color(BG);
                if ui.add(egui::Button::new(yes).fill(ACCENT)).clicked() {
                    *sure = false;
                    picked = Some(Action::Remove);
                }
                if ui.button(tr(("Отмена", "Cancel", "Anulare"))).clicked() {
                    *sure = false;
                }
                return;
            }
            if program.remove.is_some() && ui.button(tr(("Удалить", "Uninstall", "Dezinstalează"))).clicked() {
                *sure = true;
            }
            for (action, name) in [
                (Action::Change, ("Изменить", "Change", "Modifică")),
                (Action::Repair, ("Исправить", "Repair", "Repară")),
            ] {
                if program.command(action).is_some() && ui.button(tr(name)).clicked() {
                    picked = Some(action);
                }
            }
            if program.remove.is_none() {
                let text = tr((
                    "Отсюда эту программу удалить нельзя",
                    "This program cannot be uninstalled from here",
                    "Acest program nu poate fi dezinstalat de aici",
                ));
                ui.label(RichText::new(text).size(14.0).color(DIM));
            }
        });
    });
    picked
}
