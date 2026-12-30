//! Окно: боковая панель, карточки разделов и поиск. Цвета темы «Глина».

#[path = "programs_page.rs"]
mod programs_page;
#[path = "things_page.rs"]
mod things_page;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id, Key, Margin, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::catalog::{self, Icon, Target};
use crate::i18n::{Text, tr};
use crate::pages::{self, Kind, Knob, Own};
use crate::search::{self, Entry};
use crate::sys::Shell;
use crate::{Computer, icons, recent, sys};

const BG: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
const SIDE: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const CARD: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x2C);
const LINE: Color32 = Color32::from_rgb(0x4C, 0x4C, 0x49);
const HOVER: Color32 = Color32::from_rgb(0x3C, 0x3C, 0x3A);
const TEXT: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
/// Поле ввода приложения Claude: серая заливка и тонкая рамка чуть светлее.
const FIELD: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const FIELD_LINE: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
const FIELD_FOCUS: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x5A);
const DIM: Color32 = Color32::from_rgb(0xC2, 0xC0, 0xBA);
const ACCENT: Color32 = Color32::from_rgb(0xD9, 0x77, 0x57);
/// Тонкая кромка карточки, чтобы она не сливалась с фоном.
const EDGE: Stroke = Stroke { width: 1.0, color: Color32::from_rgb(0x42, 0x42, 0x40) };

/// Цвета, которые сочетаются с терракотой: у каждого раздела свой, чтобы их было видно сразу.
const HUES: [Color32; 8] = [
    Color32::from_rgb(0x9C, 0xC4, 0x8A),
    Color32::from_rgb(0x8A, 0xB4, 0xD8),
    Color32::from_rgb(0xE0, 0xB3, 0x6A),
    Color32::from_rgb(0xE0, 0x86, 0x68),
    Color32::from_rgb(0xC3, 0xA0, 0xDC),
    Color32::from_rgb(0xE3, 0x9A, 0xAE),
    Color32::from_rgb(0x74, 0xC2, 0xB4),
    Color32::from_rgb(0xC5, 0xC4, 0x78),
];

const SEARCH: &str = "search";
const SHOWN: usize = 60;

const HOME: Text = ("Главная", "Home", "Acasă");
const EXTRA: Text = ("Другие панели", "Other panels", "Alte panouri");
const OLD: Text = ("старое окно", "classic window", "fereastră clasică");
const OLD_LIST: Text = ("Старые окна Windows", "Classic Windows dialogs", "Ferestre clasice Windows");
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

/// Открытая своя страница.
struct OwnPage {
    page: Own,
    title: String,
    battery: bool,
    values: HashMap<Knob, Option<i64>>,
    options: HashMap<Knob, Vec<(i64, String)>>,
    /// Что меняли и что было до этого. Возвращаем с конца: сроки сна относятся к той схеме питания,
    /// которая действовала в ту минуту.
    journal: Vec<(Knob, i64)>,
    /// Ползунок под пальцем: Windows узнает значение, когда его отпустят.
    draft: Option<(Knob, i64)>,
    /// Квадрат для двойного щелчка: когда щёлкнули и сменился ли цвет.
    click: Option<Instant>,
    lit: bool,
    text: String,
}

impl OwnPage {
    fn new(page: Own, title: String) -> Self {
        let mut new = Self {
            page,
            title,
            battery: sys::battery(),
            values: HashMap::new(),
            options: HashMap::new(),
            journal: Vec::new(),
            draft: None,
            click: None,
            lit: false,
            text: String::new(),
        };
        for row in pages::groups(page, new.battery).into_iter().flat_map(|g| g.rows) {
            if matches!(row.kind, Kind::List) {
                new.options.insert(row.knob, sys::options(row.knob));
            }
            new.values.insert(row.knob, sys::get(row.knob));
        }
        new
    }

    fn reread(&mut self) {
        for (knob, value) in &mut self.values {
            *value = sys::get(*knob);
        }
    }
}

pub struct Window {
    shell: Shell,
    own: Option<OwnPage>,
    programs: programs_page::Programs,
    things: things_page::Things,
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
    ui.label(RichText::new(name).size(14.0));
    ui.add_space(-6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), LINE);
    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * part, rect.height()));
    ui.painter().rect_filled(fill, CornerRadius::same(3), ACCENT);
    ui.add_space(-6.0);
    let left = gigabytes(total.saturating_sub(used));
    ui.label(RichText::new(format!("{free} {left} {unit}")).size(13.5).color(DIM));
}

impl Window {
    pub fn new(shell: Shell) -> Self {
        let mut window = Self {
            shell,
            own: None,
            programs: Default::default(),
            things: Default::default(),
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
        // Раздел на языке системы и пункт, который его заменил.
        let replaced: Vec<(String, usize)> = found
            .names
            .iter()
            .filter_map(|(canonical, name)| {
                let (_, key, _) = catalog::REPLACED.iter().find(|r| r.0 == canonical && r.2)?;
                Some((name.clone(), self.rows.iter().position(|r| r.to.key() == *key)?))
            })
            .collect();
        let mut extra = Vec::new();
        for (native, is_extra) in
            found.extra.into_iter().map(|n| (n, true)).chain(found.tasks.into_iter().map(|n| (n, false)))
        {
            // Задача ведёт в старое окно, у которого есть замена: её слова находят замену.
            if let Some((_, index)) = replaced.iter().find(|r| r.0 == native.group) {
                let rest = &mut self.entries[*index].rest;
                rest.push(' ');
                rest.push_str(&search::fold(&native.name));
                continue;
            }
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
        if let Target::Own(page) = to {
            let title = self.rows[index].name.clone();
            // Раздел в боковой панели остаётся выбранным: видно, где находится страница.
            self.page = self.sections.iter().position(|s| s.rows.contains(&index));
            self.query.clear();
            self.results.clear();
            self.shell.forget_error();
            self.own = Some(OwnPage::new(page, title));
            self.things = Default::default();
            self.read_list();
        } else {
            self.shell.open(&to);
        }
        recent::add(&mut self.recent, to.key());
        recent::save(&self.recent);
    }

    fn read_list(&self) {
        match self.list_page() {
            Some(Own::Programs) => self.shell.read_programs(self.programs.known()),
            Some(page) => self.shell.read_things(page),
            None => {}
        }
    }

    /// Открыт список: верхнее поле ищет в нём.
    fn list_page(&self) -> Option<Own> {
        self.own.as_ref().map(|o| o.page).filter(|p| p.is_list())
    }

    fn take_list(&mut self, ctx: &egui::Context) {
        let Some(page) = self.list_page() else { return };
        if page == Own::Programs {
            let (all, pictures) = self.shell.programs();
            if all.is_some() {
                self.programs.all = all;
            }
            self.programs.add_icons(ctx, pictures);
        } else if let Some((from, all)) = self.shell.things()
            && from == page
        {
            self.things.all = Some(all);
        }
    }

    fn go(&mut self, page: Option<usize>) {
        self.shell.forget_error();
        self.page = page;
        self.own = None;
        self.query.clear();
        self.results.clear();
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(&self.computer.name).size(17.0)).truncate());
        ui.add_space(-6.0);
        ui.add(egui::Label::new(RichText::new(&self.computer.windows).size(14.0).color(DIM)).truncate());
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
                icons::draw(ui.painter(), sign, icon, ink, page.map_or(ACCENT, |i| HUES[i % HUES.len()]));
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
        let need = 136.0;
        if ui.available_height() > need {
            ui.add_space(ui.available_height() - need);
            meter(ui, tr(("Системный диск", "System drive", "Disc de sistem")), self.computer.disk);
            meter(ui, tr(("Память", "Memory", "Memorie")), self.computer.memory);
            ui.label(RichText::new(concat!("ClayPanel ", env!("CARGO_PKG_VERSION"))).size(13.0).color(DIM));
        }
    }

    fn search_box(&mut self, ui: &mut Ui) {
        let id = Id::unique(SEARCH);
        let list = self.list_page();
        // На странице со списком поле ищет в нём, запрос хранит сама страница.
        let mut query = match &mut self.own {
            Some(own) if list.is_some() => std::mem::take(&mut own.text),
            _ => std::mem::take(&mut self.query),
        };
        let focused = ui.memory(|m| m.has_focus(id));
        // Можно просто начать печатать.
        let typed = ui.input(|i| {
            let find = i.modifiers.command && i.key_pressed(Key::F);
            find || i.events.iter().any(|e| matches!(e, egui::Event::Text(t) if !t.trim().is_empty()))
        });
        let mut changed = false;
        if typed && !focused {
            ui.memory_mut(|m| m.request_focus(id));
            let text: String = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| if let egui::Event::Text(t) = e { Some(t.as_str()) } else { None })
                    .collect()
            });
            query.push_str(&text);
            changed = true;
            // Курсор в конец, иначе следующая буква встанет перед первой.
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            let end = egui::text::CCursor::new(query.chars().count());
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
        let hint = tr(match list {
            Some(Own::Programs) => ("Найти программу", "Find a program", "Căutați un program"),
            Some(_) => ("Найти в списке", "Find in the list", "Căutați în listă"),
            None => ("Найти настройку", "Find a setting", "Căutați o setare"),
        });
        let edit = egui::TextEdit::singleline(&mut query)
            .id(id)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(15.0))
            .hint_text(RichText::new(hint).color(DIM))
            .align(egui::Align2::LEFT_CENTER)
            .desired_width(inner.width());
        let response = ui.put(inner, edit);
        changed |= response.changed();
        match &mut self.own {
            Some(own) if list.is_some() => own.text = query,
            _ => {
                self.query = query;
                if changed {
                    self.results = search::find(&self.entries, &self.query);
                    self.selected = 0;
                }
            }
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
            if !self.query.is_empty() {
                self.query.clear();
                self.results.clear();
            } else if self.list_page().is_some() && self.own.as_ref().is_some_and(|o| !o.text.is_empty()) {
                self.own.iter_mut().for_each(|o| o.text.clear());
            } else if self.own.take().is_none() {
                self.page = None;
            }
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
        let width = rect.width() - if row.to.classic() { 176.0 } else { 76.0 };
        let y = if row.hint.is_empty() { rect.center().y } else { rect.top() + 19.0 };
        line(ui, pos2(rect.left() + 14.0, y), &row.name, 14.5, TEXT, width);
        line(ui, pos2(rect.left() + 14.0, rect.top() + 38.0), &row.hint, 13.5, DIM, width);
        let end = rect.right_center() - vec2(18.0, 0.0);
        let arrow = Stroke::new(1.6, if hot { ACCENT } else { DIM });
        ui.painter().line_segment([end + vec2(-2.5, -4.5), end + vec2(2.0, 0.0)], arrow);
        ui.painter().line_segment([end + vec2(2.0, 0.0), end + vec2(-2.5, 4.5)], arrow);
        if row.to.classic() {
            let place = end - vec2(if row.admin { 44.0 } else { 18.0 }, 0.0);
            ui.painter().text(place, egui::Align2::RIGHT_CENTER, tr(OLD), FontId::proportional(13.0), DIM);
        }
        if row.admin {
            icons::admin(ui.painter(), Rect::from_center_size(end - vec2(26.0, 0.0), Vec2::splat(16.0)), DIM);
            return response.on_hover_text(tr(ADMIN));
        }
        response
    }

    fn list(&mut self, ui: &mut Ui, rows: &[usize], chosen: Option<usize>) {
        let mut clicked = None;
        egui::Frame::new()
            .fill(CARD)
            .stroke(EDGE)
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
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
            });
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
            let wide = ui.painter().layout_no_wrap(title.into(), FontId::proportional(14.0), DIM).size().x;
            let (rect, _) = ui.allocate_exact_size(vec2(wide + 4.0, 31.0), Sense::hover());
            line(ui, rect.left_center(), title, 14.0, DIM, wide + 4.0);
            for index in rows {
                let text = RichText::new(&self.rows[index].name).size(14.0);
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
            ui.painter().rect_stroke(rect, CornerRadius::same(14), EDGE, StrokeKind::Inside);
            focus_ring(ui, &card, rect, 14);
            let tile = Rect::from_min_size(rect.min + vec2(18.0, 18.0), Vec2::splat(44.0));
            ui.painter().rect_filled(tile, CornerRadius::same(12), BG);
            icons::draw(ui.painter(), tile.shrink(9.0), section.icon, TEXT, HUES[i % HUES.len()]);
            let left = rect.left() + 78.0;
            let room = rect.right() - 16.0 - left;
            line(ui, pos2(left, rect.top() + 29.0), section.name, 17.0, TEXT, room);
            for (n, &index) in section.rows.iter().take(3).enumerate() {
                let y = rect.top() + 59.0 + 26.0 * n as f32;
                let name = &self.rows[index].name;
                let font = FontId::proportional(14.0);
                let wide = ui.painter().layout_no_wrap(name.clone(), font, DIM).size().x.min(room);
                let hit = Rect::from_min_size(pos2(left - 6.0, y - 13.0), vec2(wide + 12.0, 26.0));
                let link = ui.interact(hit, Id::unique(("link", i, n)), Sense::click());
                name_for_reader(&link, name);
                let lit = link.hovered() || link.has_focus();
                let shown = line(ui, pos2(left, y), name, 14.0, if lit { ACCENT } else { DIM }, room);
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

/// Ряд кнопок, выбрана одна.
fn segments(ui: &mut Ui, current: Option<i64>, items: &[(i64, String)]) -> Option<i64> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        ui.spacing_mut().button_padding = vec2(14.0, 7.0);
        for (value, name) in items {
            let on = current == Some(*value);
            let (fill, ink) = if on { (ACCENT, BG) } else { (HOVER, TEXT) };
            let button = egui::Button::new(RichText::new(name).color(ink)).fill(fill);
            if ui.add_enabled(current.is_some(), button).clicked() && !on {
                picked = Some(*value);
            }
        }
    });
    picked
}

fn drop_down(ui: &mut Ui, knob: Knob, value: Option<i64>, items: &[(i64, String)]) -> Option<i64> {
    let mut picked = None;
    let current = items.iter().find(|i| Some(i.0) == value).map(|i| i.1.as_str());
    let shown = current.unwrap_or(tr(("Выберите", "Choose", "Alegeți")));
    ui.spacing_mut().button_padding = vec2(14.0, 7.0);
    let width = ui.available_width().min(460.0);
    egui::ComboBox::from_id_salt(knob).width(width).height(320.0).truncate().selected_text(shown).show_ui(ui, |ui| {
        for (id, name) in items {
            if ui.selectable_label(Some(*id) == value, name).clicked() && Some(*id) != value {
                picked = Some(*id);
            }
        }
    });
    picked
}

fn toggle(ui: &mut Ui, on: Option<bool>, title: &str) -> Option<bool> {
    let sense = if on.is_some() { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(40.0, 24.0), sense);
    let value = on.unwrap_or(false);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, on.is_some(), value, title));
    let t = ui.ctx().animate_bool(response.id, value);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), LINE.lerp_to_gamma(ACCENT, t));
    if response.has_focus() {
        p.rect_stroke(rect.expand(2.0), CornerRadius::same(14), Stroke::new(1.5, TEXT), StrokeKind::Outside);
    }
    let ink = if on.is_some() { TEXT } else { DIM };
    p.circle_filled(pos2(rect.left() + 12.0 + 16.0 * t, rect.center().y), 9.0, ink);
    response.clicked().then_some(!value)
}

/// Ползунок с подписями по краям. Второе значение: палец отпущен, можно применять.
fn slider(ui: &mut Ui, knob: Knob, value: Option<i64>, (from, to): (i64, i64), title: &str) -> Option<(i64, bool)> {
    let width = ui.available_width().min(460.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let sense = if value.is_some() { Sense::click_and_drag() } else { Sense::hover() };
    let response = ui.interact(rect, Id::unique(("slider", knob)), sense);
    let shown = value.unwrap_or(from);
    let span = (rect.left() + 9.0, rect.right() - 9.0);
    let mut new = shown;
    if let Some(at) = response.interact_pointer_pos() {
        let part = ((at.x - span.0) / (span.1 - span.0)).clamp(0.0, 1.0);
        new = from + ((to - from) as f32 * part).round() as i64;
    }
    let mut key = false;
    if response.has_focus() {
        ui.memory_mut(|m| {
            let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            m.set_focus_lock_filter(response.id, filter);
        });
        let steps = ui.input(|i| {
            let n = |k| i.num_presses(k) as i64;
            n(Key::ArrowRight) + n(Key::ArrowUp) - n(Key::ArrowLeft) - n(Key::ArrowDown)
        });
        // Двадцать шагов на весь ход, но не меньше единицы.
        let step = ((to - from).abs() / 20).max(1) * (to - from).signum();
        new = (new + steps * step).clamp(from.min(to), from.max(to));
        key = steps != 0;
    }
    response.widget_info(|| egui::WidgetInfo::slider(value.is_some(), new as f64, title));
    let part = ((new - from) as f32 / (to - from) as f32).clamp(0.0, 1.0);
    let (x, y) = (span.0 + (span.1 - span.0) * part, rect.center().y);
    let bar = |a: f32, b: f32| Rect::from_min_max(pos2(a, y - 3.0), pos2(b, y + 3.0));
    let p = ui.painter();
    p.rect_filled(bar(rect.left(), rect.right()), CornerRadius::same(3), LINE);
    if value.is_some() {
        p.rect_filled(bar(rect.left(), x), CornerRadius::same(3), ACCENT);
        p.circle_filled(pos2(x, y), if response.hovered() || response.has_focus() { 9.0 } else { 8.0 }, TEXT);
    }
    let done = response.drag_stopped() || response.clicked() || key;
    (done || new != shown).then_some((new, done))
}

impl Window {
    /// Страница вместо старого окна. Каждая перемена действует сразу.
    fn own_page(&mut self, ui: &mut Ui) {
        let Some(own) = &mut self.own else { return };
        let mut apply: Vec<(Knob, i64)> = Vec::new();
        let mut undo = Vec::new();
        let mut back = false;
        ui.horizontal(|ui| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
            name_for_reader(&response, tr(("Назад", "Back", "Înapoi")));
            if response.hovered() {
                ui.painter().rect_filled(rect, CornerRadius::same(10), HOVER);
            }
            focus_ring(ui, &response, rect, 10);
            let c = rect.center();
            let pen = Stroke::new(1.8, TEXT);
            ui.painter().line_segment([c + vec2(2.5, -5.5), c + vec2(-3.0, 0.0)], pen);
            ui.painter().line_segment([c + vec2(-3.0, 0.0), c + vec2(2.5, 5.5)], pen);
            back = response.clicked();
            ui.label(RichText::new(&own.title).size(20.0));
            if !own.journal.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().button_padding = vec2(14.0, 7.0);
                    let name = tr(("Вернуть как было", "Undo changes", "Anulează modificările"));
                    if ui.button(RichText::new(name).size(14.0)).clicked() {
                        undo = std::mem::take(&mut own.journal);
                    }
                });
            }
        });
        if own.page == Own::Programs
            && let Some((program, action)) = self.programs.show(ui, &own.text)
        {
            self.shell.program(program, action);
        }
        if own.page.is_list()
            && own.page != Own::Programs
            && let Some((id, key)) = self.things.show(ui, &own.text)
        {
            self.shell.act(own.page, id, key);
        }
        for group in pages::groups(own.page, own.battery) {
            // Чего нет в этой Windows, того не показываем.
            let rows: Vec<pages::Row> = group
                .rows
                .into_iter()
                .filter(|r| own.values.get(&r.knob).is_some_and(|v| v.is_some()))
                .filter(|r| r.when.is_none_or(|w| own.values.get(&w) == Some(&Some(1))))
                .collect();
            if rows.is_empty() {
                continue;
            }
            egui::Frame::new()
                .fill(CARD)
                .stroke(EDGE)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr(group.name)).size(16.0));
                    for row in rows {
                        ui.add_space(4.0);
                        apply.extend(own.row(ui, &row));
                    }
                    if own.page == Own::Keyboard && group.name.1 == "Key repeat" {
                        ui.add_space(4.0);
                        let hint = tr(("Подержите клавишу здесь", "Hold a key here", "Țineți apăsată o tastă aici"));
                        let frame = egui::Frame::new()
                            .fill(FIELD)
                            .stroke(Stroke::new(1.0, FIELD_LINE))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(14, 9));
                        ui.add(
                            egui::TextEdit::singleline(&mut own.text)
                                .frame(frame)
                                .hint_text(RichText::new(hint).color(DIM))
                                .desired_width(432.0),
                        );
                    }
                });
        }
        let (_, rest) = own.page.classic();
        let mut open_old = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = vec2(14.0, 7.0);
            open_old = ui.button(tr(("Старое окно", "Classic window", "Fereastra clasică"))).clicked();
            ui.label(RichText::new(tr(rest)).size(14.0).color(DIM));
        });
        for (knob, value) in apply {
            if let Some(Some(old)) = own.values.get(&knob) {
                own.journal.push((knob, *old));
            }
            // Показываем сразу, а что вышло на самом деле, прочитаем после ответа Windows.
            own.values.insert(knob, Some(value));
            self.shell.set(knob, value);
        }
        for (knob, value) in undo.into_iter().rev() {
            own.values.insert(knob, Some(value));
            self.shell.set(knob, value);
        }
        if open_old {
            self.shell.open(&own.page.old_window());
        }
        if back {
            self.own = None;
        }
    }
}

impl OwnPage {
    fn row(&mut self, ui: &mut Ui, row: &pages::Row) -> Option<(Knob, i64)> {
        let knob = row.knob;
        let value = self.values.get(&knob).copied().flatten();
        let (name, hint) = (tr(row.name), tr(row.hint));
        let label = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            if !name.is_empty() {
                ui.label(name);
            }
            if !hint.is_empty() {
                ui.label(RichText::new(hint).size(13.5).color(DIM));
            }
        };
        let picked = match &row.kind {
            Kind::Toggle => {
                ui.horizontal(|ui| {
                    let picked = toggle(ui, value.map(|v| v != 0), name);
                    ui.vertical(|ui| {
                        // Одна строка стоит вровень с серединой переключателя.
                        if hint.is_empty() {
                            ui.add_space(3.0);
                        }
                        label(ui);
                    });
                    picked.map(i64::from)
                })
                .inner
            }
            Kind::Slider(from, to, left, right) => {
                let mut picked = None;
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 70.0).min(460.0));
                        label(ui);
                        let draft = self.draft.filter(|d| d.0 == knob).map(|d| d.1);
                        if let Some((new, done)) = slider(ui, knob, draft.or(value), (*from, *to), name) {
                            self.draft = (!done).then_some((knob, new));
                            picked = (done && Some(new) != value).then_some(new);
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tr(*left)).size(13.5).color(DIM));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(tr(*right)).size(13.5).color(DIM));
                            });
                        });
                    });
                    if knob == Knob::DoubleClick {
                        self.double_click_test(ui, value.unwrap_or(500));
                    }
                });
                picked
            }
            Kind::Choice(items) => {
                ui.vertical(label);
                let mut items: Vec<(i64, String)> = items.iter().map(|(v, t)| (*v, tr(*t).to_string())).collect();
                if let Some(v) = value.filter(|v| !items.iter().any(|i| i.0 == *v)) {
                    items.push((v, pages::other_value(knob, v)));
                    items.sort_by_key(|i| i.0);
                }
                segments(ui, value, &items)
            }
            Kind::List => {
                if !name.is_empty() {
                    ui.vertical(label);
                }
                let empty = Vec::new();
                let options = self.options.get(&knob).unwrap_or(&empty);
                // Часовых поясов полторы сотни, для кнопок это много.
                if matches!(knob, Knob::ClockZone(_)) {
                    drop_down(ui, knob, value, options)
                } else {
                    segments(ui, value, options)
                }
            }
        };
        picked.map(|v| (knob, v))
    }

    fn double_click_test(&mut self, ui: &mut Ui, limit: i64) {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::click());
        name_for_reader(&response, tr(("Проверка двойного щелчка", "Double-click test", "Test dublu clic")));
        // Считаем нажатия сами: у egui свой, постоянный предел.
        let pressed = response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed());
        if pressed {
            let quick = self.click.is_some_and(|t| t.elapsed() <= Duration::from_millis(limit as u64));
            if quick {
                self.lit = !self.lit;
            }
            self.click = (!quick).then(Instant::now);
        }
        ui.painter().rect_filled(rect, CornerRadius::same(12), if self.lit { ACCENT } else { BG });
        let ink = if self.lit { BG } else { DIM };
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "×2", FontId::proportional(17.0), ink);
        focus_ring(ui, &response, rect, 12);
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.take_found();
        self.take_list(ui.ctx());
        if self.shell.changed() || ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true))))
        {
            // Настройку могли поменять и в другом окне.
            if let Some(own) = &mut self.own {
                own.reread();
            }
            self.read_list();
        }
        // Числа внизу обновляются, только пока окно впереди.
        if ui.input(|i| i.focused) {
            let period = Duration::from_secs(5);
            if self.updated.elapsed() >= period {
                self.computer = sys::computer();
                self.updated = Instant::now();
                // Удалитель закончил работу сам по себе, список должен это заметить.
                self.read_list();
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
                let notice = egui::Frame::new()
                    .fill(ACCENT.gamma_multiply(0.14))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(16, 10));
                if let Some(page) = self.shell.stuck() {
                    notice.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(tr((
                            "«Параметры» Windows не показали окно. Похоже, они зависли",
                            "Windows Settings did not show its window. It seems to be stuck",
                            "Setările Windows nu și-au afișat fereastra. Se pare că s-au blocat",
                        )));
                        ui.spacing_mut().button_padding = vec2(14.0, 7.0);
                        let name = tr(("Перезапустить «Параметры»", "Restart Settings", "Repornește Setările"));
                        if ui.button(name).clicked() {
                            self.shell.restart_settings(page);
                        }
                    });
                } else if let Some(error) = self.shell.error() {
                    notice.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(error);
                    });
                }
            });
            let place = (self.page, self.own.is_some(), self.query.is_empty());
            egui::ScrollArea::vertical().id_salt(place).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(width);
                if !self.query.trim().is_empty() {
                    self.results(ui);
                } else if self.own.is_some() {
                    self.own_page(ui);
                } else if let Some(page) = self.page {
                    ui.add_space(2.0);
                    ui.label(RichText::new(self.sections[page].name).size(20.0));
                    let (old, new): (Vec<usize>, Vec<usize>) =
                        self.sections[page].rows.iter().partition(|i| self.rows[**i].to.classic());
                    if !new.is_empty() {
                        self.list(ui, &new, None);
                    }
                    if !old.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new(tr(OLD_LIST)).size(15.0).color(DIM));
                        self.list(ui, &old, None);
                    }
                } else {
                    self.home(ui);
                }
                ui.add_space(16.0);
            });
        });
    }
}
