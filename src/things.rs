//! Списки того, что есть в Windows: службы, подключения, сохранённые пароли.

use crate::i18n::Text;

#[derive(Debug, Clone, Default)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub note: String,
    /// Коротко справа: работает, отключено.
    pub state: String,
    pub on: bool,
    pub details: Vec<(Text, String)>,
    pub acts: Vec<Act>,
}

#[derive(Debug, Clone, Copy)]
pub struct Act {
    pub key: &'static str,
    pub name: Text,
    /// Вопрос перед делом, которое может навредить.
    pub ask: Option<Text>,
}

pub const RUNS: Text = ("Работает", "Running", "Rulează");
pub const STOPPED: Text = ("Остановлена", "Stopped", "Oprit");
pub const AUTO: Text = ("Вместе с Windows", "With Windows", "Odată cu Windows");
pub const MANUAL: Text = ("По необходимости", "When needed", "La nevoie");
pub const NEVER: Text = ("Отключена", "Disabled", "Dezactivat");
pub const STARTS: Text = ("Запуск", "Startup", "Pornire");

pub const START: Act = Act { key: "start", name: ("Запустить", "Start", "Pornește"), ask: None };
pub const STOP: Act = Act {
    key: "stop",
    name: ("Остановить", "Stop", "Oprește"),
    ask: Some((
        "Остановить службу? То, что от неё зависит, перестанет работать",
        "Stop the service? Anything that depends on it will stop working",
        "Opriți serviciul? Ce depinde de el nu va mai funcționa",
    )),
};
pub const SET_AUTO: Act =
    Act {
        key: "auto", name: ("Запускать с Windows", "Start with Windows", "Pornește cu Windows"), ask: None
    };
pub const SET_MANUAL: Act =
    Act { key: "demand", name: ("По необходимости", "When needed", "La nevoie"), ask: None };
pub const SET_NEVER: Act = Act {
    key: "disabled",
    name: ("Отключить", "Disable", "Dezactivează"),
    ask: Some((
        "Отключить службу? Она не запустится, даже если понадобится",
        "Disable the service? It will not start even when needed",
        "Dezactivați serviciul? Nu va porni nici când e nevoie",
    )),
};
pub const LINK_ON: Act = Act { key: "enable", name: ("Включить", "Enable", "Activează"), ask: None };
pub const LINK_OFF: Act = Act {
    key: "disable",
    name: ("Отключить", "Disable", "Dezactivează"),
    ask: Some((
        "Отключить подключение? Интернет через него пропадёт",
        "Disable the connection? The internet through it will stop",
        "Dezactivați conexiunea? Internetul prin ea se va opri",
    )),
};
pub const FORGET: Act = Act {
    key: "forget",
    name: ("Удалить", "Remove", "Șterge"),
    ask: Some((
        "Удалить запись? Программа спросит пароль заново",
        "Remove the entry? The program will ask for the password again",
        "Ștergeți înregistrarea? Programul va cere din nou parola",
    )),
};

#[cfg(any(windows, test))]
pub fn speed(bits: u64) -> String {
    let (value, unit) = if bits >= 1_000_000_000 {
        (bits as f64 / 1e9, ("Гбит/с", "Gbps", "Gbps"))
    } else {
        (bits as f64 / 1e6, ("Мбит/с", "Mbps", "Mbps"))
    };
    let number = if value.fract() < 0.05 { format!("{value:.0}") } else { format!("{value:.1}") };
    format!("{number} {}", crate::i18n::tr(unit))
}

#[cfg(test)]
mod tests {
    #[test]
    fn speeds_are_short() {
        assert_eq!(super::speed(2_500_000_000), "2.5 Гбит/с");
        assert_eq!(super::speed(1_000_000_000), "1 Гбит/с");
        assert_eq!(super::speed(866_700_000), "866.7 Мбит/с");
    }
}
