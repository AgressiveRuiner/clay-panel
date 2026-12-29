//! Не Windows: только посмотреть на окно.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::Computer;
use crate::catalog::Target;
use crate::pages::Knob;

pub fn language() -> String {
    std::env::var("CLAYPANEL_LANG").unwrap_or("ru".into())
}

pub fn already_running() -> bool {
    false
}

pub fn window_ready() {}

pub fn computer() -> Computer {
    Computer {
        name: "MY-PC".into(),
        windows: "Windows 11 Pro 25H2".into(),
        disk: Some((412 << 30, 931 << 30)),
        memory: Some((13 << 30, 32 << 30)),
    }
}

pub struct Shell;

impl Shell {
    pub fn start(_: impl Fn() + Send + 'static) -> Self {
        Self
    }

    pub fn found(&self) -> Option<crate::Found> {
        None
    }

    pub fn open(&self, target: &Target) {
        println!("{}", target.key());
    }

    pub fn set(&self, knob: Knob, value: i64) {
        println!("{knob:?} = {value}");
        VALUES.with_borrow_mut(|v| v.insert(knob, value));
    }

    pub fn stuck(&self) -> Option<&'static str> {
        std::env::var_os("CLAYPANEL_STUCK").map(|_| "personalization-colors")
    }

    pub fn restart_settings(&self, page: &'static str) {
        println!("restart {page}");
    }

    pub fn changed(&self) -> bool {
        false
    }

    pub fn error(&self) -> Option<String> {
        None
    }
}

pub fn report(_: &str) {}

pub fn open(_: &str) -> Result<(), String> {
    Ok(())
}

pub fn selftest(_: &str, _: bool) {}

thread_local! {
    static VALUES: RefCell<HashMap<Knob, i64>> = RefCell::new(HashMap::new());
}

pub fn battery() -> bool {
    std::env::var_os("CLAYPANEL_BATTERY").is_some()
}

pub fn get(knob: Knob) -> Option<i64> {
    let usual = match knob {
        Knob::DoubleClick => 500,
        Knob::ClickLockTime => 1200,
        Knob::Speed => 10,
        Knob::Lines | Knob::Chars => 3,
        Knob::RepeatSpeed => 31,
        Knob::Blink => 530,
        Knob::ScreenOff(_) => 600,
        Knob::Sleep(_) => 1500,
        Knob::PowerButton(_) => 3,
        Knob::LaunchTo => 2,
        Knob::Precision | Knob::Shadow | Knob::Inactive | Knob::Recent | Knob::Plan => 1,
        _ => 0,
    };
    Some(VALUES.with_borrow(|v| v.get(&knob).copied()).unwrap_or(usual))
}

pub fn options(knob: Knob) -> Vec<(i64, String)> {
    let names: &[&str] = match knob {
        Knob::Plan => &["Экономия энергии", "Сбалансированная", "Высокая производительность"],
        Knob::Pointers => &["Windows по умолчанию", "Windows чёрная", "Windows инверсная", "Увеличенная"],
        _ => &[],
    };
    names.iter().enumerate().map(|(i, n)| (i as i64, n.to_string())).collect()
}
