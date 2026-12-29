//! Не Windows: только посмотреть на окно.

use crate::Computer;
use crate::catalog::Target;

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

    pub fn error(&self) -> Option<String> {
        None
    }
}

pub fn report(_: &str) {}

pub fn open(_: &str) -> Result<(), String> {
    Ok(())
}
