#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod catalog;
mod i18n;
mod icons;
mod pages;
mod programs;
mod recent;
mod search;
#[cfg(windows)]
#[path = "win.rs"]
mod sys;
#[cfg(not(windows))]
#[path = "other.rs"]
mod sys;
mod things;
mod ui;

use eframe::egui;

pub const TITLE: i18n::Text = ("Панель управления", "Control Panel", "Panou de control");

/// Сведения для боковой панели. Диск и память: занято и всего, в байтах.
#[derive(Default, Clone)]
pub struct Computer {
    pub name: String,
    pub windows: String,
    pub disk: Option<(u64, u64)>,
    pub memory: Option<(u64, u64)>,
}

/// Пункт, найденный в самой Windows.
pub struct Native {
    pub name: String,
    pub path: String,
    /// Раздел панели, к которому Windows относит задачу.
    pub group: String,
}

pub struct Found {
    /// Панели других программ: драйверы звука, видеокарты и подобное.
    pub extra: Vec<Native>,
    /// Разделы самой Windows: каноническое имя и имя на языке системы.
    pub names: Vec<(String, String)>,
    /// Все задачи панели управления, только для поиска.
    pub tasks: Vec<Native>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    i18n::set(&sys::language());
    // Проверка без окна: что из каталога есть в этой Windows.
    if let [flag, path] = args.as_slice()
        && flag == "--report"
    {
        sys::report(path);
        return;
    }
    if let [flag, key] = args.as_slice()
        && flag == "--open"
    {
        if let Err(e) = sys::open(key) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let [flag, page, id, key] = args.as_slice()
        && flag == "--act"
    {
        if let Err(e) = sys::act(page, id, key) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    match args.as_slice() {
        [flag, path] if flag == "--selftest" => return sys::selftest(path, false),
        [flag, path, all] if flag == "--selftest" && all == "--all" => return sys::selftest(path, true),
        _ => {}
    }
    if sys::already_running() {
        return;
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("значок");
    let viewport = egui::ViewportBuilder::default()
        .with_title(i18n::tr(TITLE))
        .with_inner_size([1100.0, 760.0])
        .with_min_inner_size([760.0, 560.0])
        .with_icon(icon);
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let result = eframe::run_native(
        "ClayPanel",
        options,
        Box::new(|cc| {
            ui::style(&cc.egui_ctx);
            sys::window_ready();
            let ctx = cc.egui_ctx.clone();
            let shell = sys::Shell::start(move || ctx.request_repaint());
            Ok(Box::new(ui::Window::new(shell)))
        }),
    );
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
