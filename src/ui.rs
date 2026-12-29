//! Окно: боковая панель, карточки разделов и поиск. Цвета темы «Глина».

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id, Key, Margin, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::catalog::{self, Icon, Target};
use crate::i18n::{Text, tr};
use crate::search::{self, Entry};
use crate::sys::Shell;
use crate::{Computer, icons, recent, sys};

const BG: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
const SIDE: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const CARD: Color32 = Color32::from_rgb(0x24, 0x24, 0x23);
const LINE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x38);
const HOVER: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2C);
const TEXT: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
/// Поле ввода приложения Claude: серая заливка и тонкая рамка чуть светлее.
const FIELD: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const FIELD_LINE: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
const FIELD_FOCUS: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x5A);
const DIM: Color32 = Color32::from_rgb(0x9C, 0x9C, 0x9C);
const ACCENT: Color32 = Color32::from_rgb(0xD9, 0x77, 0x57);

const SEARCH: &str = "search";
const SHOWN: usize = 60;

const HOME: Text = ("Главная", "Home", "Acasă");
const EXTRA: Text = ("Другие панели", "Other panels", "Alte panouri");
const ADMIN: Text = ("Откроется с правами администратора", "Opens as administrator", "Se deschide ca administrator");

#[derive(Clone)]
struct Row {
    name: String,
    hint: String,
    to: Target,
    admin: bool,
}

struct Section {
    icon: Icon,
    name: &'static str,
    rows: Vec<usize>,
}

pub struct Window {
    shell: Shell,
    /// Все пункты: из каталога, потом найденные в Windows.
    rows: Vec<Row>,
    entries: Vec<Entry>,
    sections: Vec<Section>,
    page: Option<usize>,
    query: String,
    results: Vec<usize>,
    selected: usize,
    /// Выбор сдвинули клавишами: строку нужно показать.
    follow: bool,
    recent: Vec<String>,
    computer: Computer,
    updated: Instant,
}

pub fn style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let onest = FontData::from_static(include_bytes!("../assets/Onest.ttf"));
    fonts.font_data.insert("onest".into(), std::sync::Arc::new(onest));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "onest".into());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    let v = &mut style.visuals;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, TEXT);
    for (w, fill) in [
        (&mut v.widgets.noninteractive, CARD),
        (&mut v.widgets.inactive, HOVER),
        (&mut v.widgets.hovered, LINE),
        (&mut v.widgets.active, LINE),
    ] {
        w.corner_radius = CornerRadius::same(8);
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.0, TEXT);
        w.expansion = 0.0;
    }
    style.spacing.item_spacing = vec2(10.0, 10.0);
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
    ctx.set_style_of(egui::Theme::Dark, style);
}

/// Строка текста, обрезанная многоточием по ширине. Возвращает занятое место.
fn line(ui: &Ui, at: egui::Pos2, text: &str, size: f32, color: Color32, width: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    let galley = ui.painter().layout_job(job);
    let rect = Rect::from_min_size(at - vec2(0.0, galley.size().y / 2.0), galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

fn name_for_reader(response: &Response, name: &str) {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
}

fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: u8) {
    if response.has_focus() {
        ui.painter().rect_stroke(rect, CornerRadius::same(radius), Stroke::new(1.5, ACCENT), StrokeKind::Inside);
    }
}

fn gigabytes(bytes: u64) -> String {
    let gb = bytes as f64 / (1u64 << 30) as f64;
    if gb < 10.0 { format!("{gb:.1}") } else { format!("{gb:.0}") }
}

fn meter(ui: &mut Ui, name: &str, value: Option<(u64, u64)>) {
    let Some((used, total)) = value.filter(|v| v.1 > 0) else { return };
    let part = (used as f32 / total as f32).clamp(0.0, 1.0);
    let free = tr(("свободно", "free", "liber"));
    let unit = tr(("ГБ", "GB", "GB"));
    ui.label(RichText::new(name).size(13.0));
    ui.add_space(-6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), LINE);
    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * part, rect.height()));
    ui.painter().rect_filled(fill, CornerRadius::same(3), ACCENT);
    ui.add_space(-6.0);
    let left = gigabytes(total.saturating_sub(used));
    ui.label(RichText::new(format!("{free} {left} {unit}")).size(12.5).color(DIM));
}

impl Window {
    pub fn new(shell: Shell) -> Self {
        let mut window = Self {
            shell,
            rows: Vec::new(),
            entries: Vec::new(),
            sections: Vec::new(),
            page: None,
            query: String::new(),
            results: Vec::new(),
            selected: 0,
            follow: false,
            recent: recent::load(),
            computer: sys::computer(),
            updated: Instant::now(),
        };
        for s in catalog::sections() {
            let name = tr(s.name);
            let rows = s
                .items
                .into_iter()
                .map(|i| {
                    let row = Row { name: tr(i.name).into(), hint: tr(i.hint).into(), to: i.to, admin: i.admin };
                    // Английское название помогает найти пункт по памяти или по чужой инструкции.
                    window.push(row, &format!("{} {} {name}", i.keys, i.name.1))
                })
                .collect();
            window.sections.push(Section { icon: s.icon, name, rows });
        }
        window
    }

    fn push(&mut self, row: Row, keys: &str) -> usize {
        self.entries.push(Entry::new(&row.name, &format!("{} {keys}", row.hint)));
        self.rows.push(row);
        self.rows.len() - 1
    }

    /// Windows дочитала свои пункты: чужие панели получают раздел, задачи попадают в поиск.
    fn take_found(&mut self) {
        let Some(found) = self.shell.found() else { return };
        let mut extra = Vec::new();
        for (native, is_extra) in
            found.extra.into_iter().map(|n| (n, true)).chain(found.tasks.into_iter().map(|n| (n, false)))
        {
            let name = search::fold(&native.name);
            if self.entries.iter().any(|e| e.name == name) {
                continue;
            }
            let row = Row { name: native.name, hint: native.group, to: Target::Shell(native.path), admin: false };
            let index = self.push(row, "");
            if is_extra {
                extra.push(index);
            }
        }
        if !extra.is_empty() {
            self.sections.push(Section { icon: Icon::Extra, name: tr(EXTRA), rows: extra });
        }
        self.results = search::find(&self.entries, &self.query);
    }

    fn open(&mut self, index: usize) {
        let to = self.rows[index].to.clone();
        self.shell.open(&to);
        recent::add(&mut self.recent, to.key());
        recent::save(&self.recent);
    }

    fn go(&mut self, page: Option<usize>) {
        self.page = page;
        self.query.clear();
        self.results.clear();
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(&self.computer.name).size(17.0)).truncate());
        ui.add_space(-6.0);
        ui.add(egui::Label::new(RichText::new(&self.computer.windows).size(13.0).color(DIM)).truncate());
        ui.add_space(12.0);
        let mut target = None;
        let pages: Vec<(Option<usize>, Icon, &str)> = std::iter::once((None, Icon::Home, tr(HOME)))
            .chain(self.sections.iter().enumerate().map(|(i, s)| (Some(i), s.icon, s.name)))
            .collect();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for (page, icon, name) in pages {
                let on = self.page == page && self.query.is_empty();
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, name));
                if on || response.hovered() {
                    ui.painter().rect_filled(rect, CornerRadius::same(10), if on { HOVER } else { CARD });
                }
                focus_ring(ui, &response, rect, 10);
                let ink = if on { TEXT } else { DIM };
                let sign = Rect::from_center_size(rect.left_center() + vec2(22.0, 0.0), Vec2::splat(19.0));
                icons::draw(ui.painter(), sign, icon, ink, if on { ACCENT } else { ink });
                line(ui, rect.left_center() + vec2(42.0, 0.0), name, 14.0, ink, rect.width() - 48.0);
                if response.clicked() {
                    target = Some(page);
                }
            }
        });
        if let Some(page) = target {
            self.go(page);
        }
        // Внизу, если хватает высоты.
        let need = 104.0;
        if ui.available_height() > need {
            ui.add_space(ui.available_height() - need);
            meter(ui, tr(("Системный диск", "System drive", "Disc de sistem")), self.computer.disk);
            meter(ui, tr(("Память", "Memory", "Memorie")), self.computer.memory);
        }
    }

    fn search_box(&mut self, ui: &mut Ui) {
        let id = Id::unique(SEARCH);
        let focused = ui.memory(|m| m.has_focus(id));
        // Можно просто начать печатать.
        let typed = ui.input(|i| {
            let find = i.modifiers.command && i.key_pressed(Key::F);
            find || i.events.iter().any(|e| matches!(e, egui::Event::Text(t) if !t.trim().is_empty()))
        });
        if typed && !focused {
            ui.memory_mut(|m| m.request_focus(id));
            let text: String = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| if let egui::Event::Text(t) = e { Some(t.as_str()) } else { None })
                    .collect()
            });
            self.query.push_str(&text);
            self.results = search::find(&self.entries, &self.query);
            self.selected = 0;
            // Курсор в конец, иначе следующая буква встанет перед первой.
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            let end = egui::text::CCursor::new(self.query.chars().count());
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
            state.store(ui.ctx(), id);
            ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(_))));
        }
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(14), FIELD);
        let edge = Stroke::new(1.0, if focused { FIELD_FOCUS } else { FIELD_LINE });
        ui.painter().rect_stroke(rect, CornerRadius::same(14), edge, StrokeKind::Inside);
        let lens = rect.left_center() + vec2(23.0, -1.0);
        ui.painter().circle_stroke(lens, 5.5, Stroke::new(1.7, DIM));
        ui.painter().line_segment([lens + vec2(4.0, 4.0), lens + vec2(8.0, 8.0)], Stroke::new(1.7, DIM));
        let inner = Rect::from_min_max(pos2(rect.left() + 42.0, rect.top()), rect.max - vec2(14.0, 0.0));
        let hint = tr(("Найти настройку", "Find a setting", "Căutați o setare"));
        let edit = egui::TextEdit::singleline(&mut self.query)
            .id(id)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(15.0))
            .hint_text(RichText::new(hint).color(DIM))
            .align(egui::Align2::LEFT_CENTER)
            .desired_width(inner.width());
        let response = ui.put(inner, edit);
        if response.changed() {
            self.results = search::find(&self.entries, &self.query);
            self.selected = 0;
        }
        self.search_keys(ui, response.has_focus() || response.lost_focus());
    }

    fn search_keys(&mut self, ui: &Ui, active: bool) {
        let (escape, enter, down, up) = ui.input(|i| {
            let n = |k| i.num_presses(k);
            (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter), n(Key::ArrowDown), n(Key::ArrowUp))
        });
        if escape {
            // Сначала очистить поиск, потом вернуться на главную.
            if self.query.is_empty() { self.page = None } else { self.go(self.page) }
        }
        if !active || self.results.is_empty() {
            return;
        }
        let last = self.results.len().min(SHOWN) - 1;
        if down + up > 0 {
            self.selected = (self.selected + down).saturating_sub(up).min(last);
            self.follow = true;
        }
        if enter {
            self.open(self.results[self.selected.min(last)]);
        }
    }

    /// Строка списка. Возвращает, щёлкнули ли по ней.
    fn row(&self, ui: &mut Ui, index: usize, chosen: bool) -> Response {
        let row = &self.rows[index];
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        name_for_reader(&response, &row.name);
        let hot = response.hovered() || chosen;
        if hot {
            ui.painter().rect_filled(rect, CornerRadius::same(10), HOVER);
        }
        focus_ring(ui, &response, rect, 10);
        let width = rect.width() - 76.0;
        let y = if row.hint.is_empty() { rect.center().y } else { rect.top() + 19.0 };
        line(ui, pos2(rect.left() + 14.0, y), &row.name, 14.5, TEXT, width);
        line(ui, pos2(rect.left() + 14.0, rect.top() + 38.0), &row.hint, 12.5, DIM, width);
        let end = rect.right_center() - vec2(18.0, 0.0);
        let arrow = Stroke::new(1.6, if hot { ACCENT } else { DIM });
        ui.painter().line_segment([end + vec2(-2.5, -4.5), end + vec2(2.0, 0.0)], arrow);
        ui.painter().line_segment([end + vec2(2.0, 0.0), end + vec2(-2.5, 4.5)], arrow);
        if row.admin {
            icons::admin(ui.painter(), Rect::from_center_size(end - vec2(26.0, 0.0), Vec2::splat(16.0)), DIM);
            return response.on_hover_text(tr(ADMIN));
        }
        response
    }

    fn list(&mut self, ui: &mut Ui, rows: &[usize], chosen: Option<usize>) {
        let mut clicked = None;
        egui::Frame::new().fill(CARD).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(6)).show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (n, &index) in rows.iter().enumerate() {
                    let response = self.row(ui, index, chosen == Some(n));
                    if chosen == Some(n) && self.follow {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        clicked = Some(index);
                    }
                }
            },
        );
        self.follow = false;
        if let Some(index) = clicked {
            self.open(index);
        }
    }

    fn results(&mut self, ui: &mut Ui) {
        if self.results.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(tr(("Ничего не нашлось", "Nothing found", "Nu s-a găsit nimic"))).size(16.0));
            let hint = tr((
                "Попробуйте одно слово, например «звук» или «сеть»",
                "Try one word, such as “sound” or “network”",
                "Încercați un singur cuvânt, de exemplu „sunet” sau „rețea”",
            ));
            ui.label(RichText::new(hint).color(DIM));
            return;
        }
        let rows: Vec<usize> = self.results.iter().copied().take(SHOWN).collect();
        self.list(ui, &rows, Some(self.selected.min(rows.len() - 1)));
    }

    fn recent(&mut self, ui: &mut Ui) {
        let rows: Vec<usize> =
            self.recent.iter().filter_map(|k| self.rows.iter().position(|r| r.to.key() == *k)).collect();
        if rows.is_empty() {
            return;
        }
        let mut clicked = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = vec2(14.0, 7.0);
            ui.spacing_mut().interact_size.y = 31.0;
            let title = tr(("Недавние", "Recent", "Recente"));
            let wide = ui.painter().layout_no_wrap(title.into(), FontId::proportional(13.0), DIM).size().x;
            let (rect, _) = ui.allocate_exact_size(vec2(wide + 4.0, 31.0), Sense::hover());
            line(ui, rect.left_center(), title, 13.0, DIM, wide + 4.0);
            for index in rows {
                let text = RichText::new(&self.rows[index].name).size(13.0);
                if ui.add(egui::Button::new(text).corner_radius(CornerRadius::same(16))).clicked() {
                    clicked = Some(index);
                }
            }
        });
        if let Some(index) = clicked {
            self.open(index);
        }
    }

    fn home(&mut self, ui: &mut Ui) {
        self.recent(ui);
        const GAP: f32 = 12.0;
        const HEIGHT: f32 = 142.0;
        let columns = if ui.available_width() > 620.0 { 2 } else { 1 };
        let width = (ui.available_width() - GAP * (columns as f32 - 1.0)) / columns as f32;
        let count = self.sections.len();
        let (area, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), count.div_ceil(columns) as f32 * (HEIGHT + GAP) - GAP),
            Sense::hover(),
        );
        let (mut page, mut open) = (None, None);
        for (i, section) in self.sections.iter().enumerate() {
            let cell = vec2((i % columns) as f32 * (width + GAP), (i / columns) as f32 * (HEIGHT + GAP));
            let rect = Rect::from_min_size(area.min + cell, vec2(width, HEIGHT));
            let card = ui.interact(rect, Id::unique(("card", i)), Sense::click());
            name_for_reader(&card, section.name);
            let hot = card.contains_pointer();
            ui.painter().rect_filled(rect, CornerRadius::same(14), if hot { HOVER } else { CARD });
            focus_ring(ui, &card, rect, 14);
            let tile = Rect::from_min_size(rect.min + vec2(18.0, 18.0), Vec2::splat(44.0));
            ui.painter().rect_filled(tile, CornerRadius::same(12), BG);
            icons::draw(ui.painter(), tile.shrink(9.0), section.icon, TEXT, ACCENT);
            let left = rect.left() + 78.0;
            let room = rect.right() - 16.0 - left;
            line(ui, pos2(left, rect.top() + 29.0), section.name, 17.0, TEXT, room);
            for (n, &index) in section.rows.iter().take(3).enumerate() {
                let y = rect.top() + 59.0 + 26.0 * n as f32;
                let name = &self.rows[index].name;
                let font = FontId::proportional(13.5);
                let wide = ui.painter().layout_no_wrap(name.clone(), font, DIM).size().x.min(room);
                let hit = Rect::from_min_size(pos2(left - 6.0, y - 13.0), vec2(wide + 12.0, 26.0));
                let link = ui.interact(hit, Id::unique(("link", i, n)), Sense::click());
                name_for_reader(&link, name);
                let lit = link.hovered() || link.has_focus();
                let shown = line(ui, pos2(left, y), name, 13.5, if lit { ACCENT } else { DIM }, room);
                if lit {
                    ui.painter().hline(shown.x_range(), shown.bottom(), Stroke::new(1.0, ACCENT));
                }
                if link.clicked() {
                    open = Some(index);
                }
            }
            if card.clicked() {
                page = Some(i);
            }
        }
        if let Some(index) = open {
            self.open(index);
        } else if page.is_some() {
            self.go(page);
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.take_found();
        // Числа внизу обновляются, только пока окно впереди.
        if ui.input(|i| i.focused) {
            let period = Duration::from_secs(5);
            if self.updated.elapsed() >= period {
                self.computer = sys::computer();
                self.updated = Instant::now();
            }
            ui.ctx().request_repaint_after(period);
        }
        let side = egui::Frame::new().fill(SIDE).inner_margin(Margin::symmetric(16, 14));
        egui::Panel::left("side")
            .exact_size(266.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side)
            .show(ui, |ui| self.sidebar(ui));
        let main = egui::Frame::new().fill(BG).inner_margin(Margin { left: 20, right: 6, top: 16, bottom: 0 });
        egui::CentralPanel::no_frame().frame(main).show(ui, |ui| {
            let width = (ui.available_width() - 16.0).min(960.0);
            ui.scope(|ui| {
                ui.set_max_width(width);
                self.search_box(ui);
                if let Some(error) = self.shell.error() {
                    egui::Frame::new()
                        .fill(ACCENT.gamma_multiply(0.14))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(error);
                        });
                }
            });
            let place = (self.page, self.query.is_empty());
            egui::ScrollArea::vertical().id_salt(place).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(width);
                if !self.query.trim().is_empty() {
                    self.results(ui);
                } else if let Some(page) = self.page {
                    ui.add_space(2.0);
                    ui.label(RichText::new(self.sections[page].name).size(20.0));
                    let rows = self.sections[page].rows.clone();
                    self.list(ui, &rows, None);
                } else {
                    self.home(ui);
                }
                ui.add_space(16.0);
            });
        });
    }
}
