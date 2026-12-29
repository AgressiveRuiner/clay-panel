//! Установленные программы: порядок в списке, подписи и разбор команды удаления.

use crate::i18n::{Text, tr};
use crate::search::fold;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    /// Ветка и имя раздела реестра: имена программ повторяются.
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// Год, месяц, день.
    pub date: Option<(u16, u8, u8)>,
    /// Килобайты.
    pub size: Option<u64>,
    /// Файл значка и номер внутри файла, как записано в Windows.
    pub icon: String,
    pub remove: Option<String>,
    pub change: Option<String>,
    pub repair: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Remove,
    Change,
    Repair,
}

impl Program {
    pub fn command(&self, action: Action) -> Option<&str> {
        match action {
            Action::Remove => self.remove.as_deref(),
            Action::Change => self.change.as_deref(),
            Action::Repair => self.repair.as_deref(),
        }
    }
}

/// Значок программы: сторона квадрата и точки RGBA.
pub struct Picture {
    pub id: String,
    pub side: usize,
    pub rgba: Vec<u8>,
}

pub const ORDERS: [(i64, Text); 4] = [
    (0, ("Имя", "Name", "Nume")),
    (1, ("Размер", "Size", "Dimensiune")),
    (2, ("Дата", "Date", "Dată")),
    (3, ("Издатель", "Publisher", "Editor")),
];

/// Номера программ, подходящих под запрос, в нужном порядке.
pub fn arrange(all: &[Program], query: &str, order: i64) -> Vec<usize> {
    let query = fold(query);
    let mut rows: Vec<usize> = (0..all.len())
        .filter(|i| {
            let text = fold(&format!("{} {}", all[*i].name, all[*i].publisher));
            query.split_whitespace().all(|w| text.contains(w))
        })
        .collect();
    rows.sort_by_cached_key(|i| {
        let p = &all[*i];
        let name = fold(&p.name);
        match order {
            1 => (u64::MAX - p.size.unwrap_or(0), String::new(), name),
            2 => {
                let day = p.date.map_or(0, |(y, m, d)| y as u64 * 10_000 + m as u64 * 100 + d as u64);
                (u64::MAX - day, String::new(), name)
            }
            // Без издателя в конце.
            3 => (p.publisher.is_empty().into(), fold(&p.publisher), name),
            _ => (0, name, String::new()),
        }
    });
    rows
}

pub fn size(kilobytes: u64) -> String {
    let mb = kilobytes as f64 / 1024.0;
    let number = |v: f64| if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
    if mb >= 1024.0 {
        format!("{} {}", number(mb / 1024.0), tr(("ГБ", "GB", "GB")))
    } else {
        format!("{} {}", number(mb.max(0.1)), tr(("МБ", "MB", "MB")))
    }
}

pub fn date((y, m, d): (u16, u8, u8)) -> String {
    if tr(("", "en", "")).is_empty() { format!("{d:02}.{m:02}.{y}") } else { format!("{y}-{m:02}-{d:02}") }
}

/// `20261229`. Другие записи программы делают как попало, им не верим.
#[cfg(any(windows, test))]
pub fn parse_date(text: &str) -> Option<(u16, u8, u8)> {
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let date = (text[..4].parse().ok()?, text[4..6].parse().ok()?, text[6..].parse().ok()?);
    ((1990..2200).contains(&date.0) && (1..=12).contains(&date.1) && (1..=31).contains(&date.2)).then_some(date)
}

/// Файл и аргументы. Путь с пробелами часто записан без кавычек, тогда верна самая короткая часть,
/// которая есть на диске.
#[cfg(any(windows, test))]
pub fn split(command: &str, exists: impl Fn(&str) -> bool) -> (String, String) {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"')
        && let Some(end) = rest.find('"')
    {
        return (rest[..end].into(), rest[end + 1..].trim().into());
    }
    let ends = command.match_indices(' ').map(|m| m.0).chain([command.len()]);
    for end in ends {
        let file = &command[..end];
        // Без расширения Windows сама добавляет .exe.
        for file in [file.to_string(), format!("{file}.exe")] {
            if exists(&file) {
                return (file, command[end..].trim().into());
            }
        }
    }
    let end = command.find(' ').unwrap_or(command.len());
    (command[..end].into(), command[end..].trim().into())
}

/// `C:\a.exe,-3`: файл и номер значка.
#[cfg(any(windows, test))]
pub fn split_icon(text: &str) -> (String, i32) {
    let (file, index) = match text.rsplit_once(',') {
        Some((file, n)) if n.trim().parse::<i32>().is_ok() => (file, n.trim().parse().unwrap_or(0)),
        _ => (text, 0),
    };
    (file.trim().trim_matches('"').into(), index)
}

/// Код установщика Windows.
#[cfg(any(windows, test))]
pub fn is_product(id: &str) -> bool {
    let shape = |(i, b): (usize, u8)| match i {
        0 => b == b'{',
        37 => b == b'}',
        9 | 14 | 19 | 24 => b == b'-',
        _ => b.is_ascii_hexdigit(),
    };
    id.len() == 38 && id.bytes().enumerate().all(shape)
}

/// Тот же код, как его хранит сам установщик: первые три части задом наперёд, дальше пары знаков наоборот.
#[cfg(any(windows, test))]
pub fn packed(id: &str) -> Option<String> {
    if !is_product(id) {
        return None;
    }
    let hex: Vec<char> = id.chars().filter(char::is_ascii_hexdigit).collect();
    let parts = [8, 4, 4, 2, 2, 2, 2, 2, 2, 2, 2];
    let mut from = 0;
    let mut text = String::new();
    for n in parts {
        text.extend(hex[from..from + n].iter().rev());
        from += n;
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_commands_like_windows() {
        let disk = |f: &str| {
            [r"C:\Program Files\A B\un.exe", r"C:\Program Files\A B\un", r"C:\x.exe"].contains(&f)
                && f != r"C:\Program Files\A B\un"
        };
        let go = |c: &str| split(c, disk);
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            go(r#""C:\Program Files\A B\un.exe" /S "q w""#),
            pair(r"C:\Program Files\A B\un.exe", r#"/S "q w""#)
        );
        assert_eq!(go(r"C:\Program Files\A B\un.exe -x y"), pair(r"C:\Program Files\A B\un.exe", "-x y"));
        assert_eq!(go(r"C:\Program Files\A B\un /q"), pair(r"C:\Program Files\A B\un.exe", "/q"));
        assert_eq!(go("MsiExec.exe /X{1}"), pair("MsiExec.exe", "/X{1}"));
        assert_eq!(go(r"C:\x.exe"), pair(r"C:\x.exe", ""));
    }

    #[test]
    fn reads_windows_records() {
        assert_eq!(parse_date("20261229"), Some((2026, 12, 29)));
        assert_eq!(parse_date("29/12/26"), None);
        assert_eq!(parse_date("20261329"), None);
        assert_eq!(split_icon(r#""C:\a, b.exe",-3"#), (r"C:\a, b.exe".into(), -3));
        assert_eq!(split_icon(r"C:\a, b.ico"), (r"C:\a, b.ico".into(), 0));
        assert_eq!(
            packed("{90150000-008C-0000-1000-0000000FF1CE}").as_deref(),
            Some("00005109C80000000100000000F01FEC")
        );
        assert_eq!(packed("Git_is1"), None);
    }

    #[test]
    fn sorts_and_filters() {
        let p = |name: &str, size, date, publisher: &str| Program {
            name: name.into(),
            size,
            date,
            publisher: publisher.into(),
            ..Default::default()
        };
        let all = [
            p("Ёлка", None, Some((2026, 1, 2)), ""),
            p("Git", Some(5), None, "The Git"),
            p("амд", Some(9), Some((2026, 2, 1)), "AMD"),
        ];
        assert_eq!(arrange(&all, "", 0), [1, 2, 0]);
        assert_eq!(arrange(&all, "", 1), [2, 1, 0]);
        assert_eq!(arrange(&all, "", 2), [2, 0, 1]);
        assert_eq!(arrange(&all, "", 3), [2, 1, 0]);
        assert_eq!(arrange(&all, "елк", 0), [0]);
        assert_eq!(arrange(&all, "the git", 0), [1]);
    }
}
