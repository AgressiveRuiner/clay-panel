//! Свои страницы вместо старых окон Windows: что на них есть и какие значения бывают.
//! Каждая настройка это число, читает и меняет её Windows.

use crate::i18n::Text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    Mouse,
    Keyboard,
    Power,
    Explorer,
    Programs,
}

/// Страницы с настройками.
#[cfg(any(windows, test))]
pub const ALL: [Own; 4] = [Own::Mouse, Own::Keyboard, Own::Power, Own::Explorer];

impl Own {
    pub fn key(self) -> &'static str {
        match self {
            Own::Mouse => "mouse",
            Own::Keyboard => "keyboard",
            Own::Power => "power",
            Own::Explorer => "explorer",
            Own::Programs => "programs",
        }
    }

    /// Старое окно с тем, чего здесь нет.
    pub fn classic(self) -> (&'static str, Text) {
        match self {
            Own::Mouse => (
                "Mouse",
                (
                    "Свои указатели из файлов и сведения о мыши",
                    "Pointers from your own files and mouse details",
                    "Indicatori din fișiere proprii și detalii despre mouse",
                ),
            ),
            Own::Keyboard => ("Keyboard", ("Сведения о клавиатуре", "Keyboard details", "Detalii despre tastatură")),
            Own::Power => (
                "PowerOptions",
                ("Новая схема и тонкие параметры", "New plan and fine tuning", "Plan nou și parametri detaliați"),
            ),
            Own::Explorer => (
                "FolderOptions",
                ("Остальные параметры папок", "The rest of the folder options", "Celelalte opțiuni pentru foldere"),
            ),
            Own::Programs => {
                ("ProgramsAndFeatures", ("Прежний список программ", "The old program list", "Vechea listă"))
            }
        }
    }
}

/// `true` у питания: от батареи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Knob {
    Swap,
    DoubleClick,
    ClickLock,
    ClickLockTime,
    Speed,
    Precision,
    SnapTo,
    Trails,
    HideTyping,
    Locate,
    Shadow,
    Lines,
    Chars,
    Inactive,
    Pointers,
    RepeatDelay,
    RepeatSpeed,
    Blink,
    Plan,
    ScreenOff(bool),
    Sleep(bool),
    PowerButton(bool),
    SleepButton(bool),
    Lid(bool),
    Hidden,
    Extensions,
    Protected,
    LaunchTo,
    CheckBoxes,
    FullPath,
    ExpandTree,
    Compact,
    Recent,
    Frequent,
    Restore,
}

pub enum Kind {
    Toggle,
    /// Границы и подписи по краям. Если левая граница больше правой, ползунок идёт в обратную сторону.
    Slider(i64, i64, Text, Text),
    Choice(Vec<(i64, Text)>),
    /// Варианты знает Windows.
    List,
}

pub struct Row {
    pub knob: Knob,
    pub name: Text,
    pub hint: Text,
    pub kind: Kind,
    /// Показывать, только когда включена другая настройка.
    pub when: Option<Knob>,
}

pub struct Group {
    pub name: Text,
    pub rows: Vec<Row>,
}

const NONE: Text = ("", "", "");
const SLOW: Text = ("Медленнее", "Slower", "Mai lent");
const FAST: Text = ("Быстрее", "Faster", "Mai rapid");
const SHORT: Text = ("Короче", "Shorter", "Mai scurt");
const LONG: Text = ("Дольше", "Longer", "Mai lung");

fn row(knob: Knob, name: Text, hint: Text, kind: Kind) -> Row {
    Row { knob, name, hint, kind, when: None }
}

/// Режим «прокрутка на экран» у колеса.
pub const PAGE: i64 = u32::MAX as i64;

pub fn groups(page: Own, battery: bool) -> Vec<Group> {
    use Kind::{Choice, List, Slider, Toggle};
    match page {
        Own::Mouse => vec![
            Group {
                name: ("Кнопки", "Buttons", "Butoane"),
                rows: vec![
                    row(
                        Knob::Swap,
                        ("Основная кнопка", "Primary button", "Butonul principal"),
                        NONE,
                        Choice(vec![(0, ("Левая", "Left", "Stânga")), (1, ("Правая", "Right", "Dreapta"))]),
                    ),
                    row(
                        Knob::DoubleClick,
                        ("Двойной щелчок", "Double-click", "Dublu clic"),
                        (
                            "Дважды щёлкните по квадрату справа: он сменит цвет, если скорость вам подходит",
                            "Double-click the square on the right: it changes color if the speed suits you",
                            "Dublu clic pe pătratul din dreapta: își schimbă culoarea dacă viteza vi se potrivește",
                        ),
                        Slider(900, 200, SLOW, FAST),
                    ),
                    row(
                        Knob::ClickLock,
                        ("Залипание кнопки", "ClickLock", "Blocare clic"),
                        (
                            "Выделять и перетаскивать, не держа кнопку",
                            "Select and drag without holding the button",
                            "Selectați și trageți fără a ține butonul",
                        ),
                        Toggle,
                    ),
                    Row {
                        when: Some(Knob::ClickLock),
                        ..row(
                            Knob::ClickLockTime,
                            ("Сколько держать до залипания", "Hold before it locks", "Cât se ține până la blocare"),
                            NONE,
                            Slider(200, 2200, SHORT, LONG),
                        )
                    },
                ],
            },
            Group {
                name: ("Движение", "Motion", "Mișcare"),
                rows: vec![
                    row(
                        Knob::Speed,
                        ("Скорость указателя", "Pointer speed", "Viteza indicatorului"),
                        NONE,
                        Slider(1, 20, SLOW, FAST),
                    ),
                    row(
                        Knob::Precision,
                        ("Повышенная точность", "Enhance pointer precision", "Precizie sporită"),
                        (
                            "Ускоряет указатель при резком движении. В играх обычно выключают",
                            "Accelerates the pointer on fast moves. Usually off for games",
                            "Accelerează indicatorul la mișcări rapide. În jocuri se oprește de obicei",
                        ),
                        Toggle,
                    ),
                    row(
                        Knob::SnapTo,
                        ("Прыгать к кнопке по умолчанию", "Snap to the default button", "Salt la butonul implicit"),
                        ("В окнах с вопросом", "In dialog boxes", "În casetele de dialog"),
                        Toggle,
                    ),
                ],
            },
            Group {
                name: ("Указатель", "Pointer", "Indicator"),
                rows: vec![
                    row(Knob::Pointers, ("Набор указателей", "Pointer scheme", "Schema de indicatori"), NONE, List),
                    row(
                        Knob::Trails,
                        ("След за указателем", "Pointer trail", "Urma indicatorului"),
                        NONE,
                        Choice(vec![
                            (0, ("Нет", "None", "Fără")),
                            (2, ("Короткий", "Short", "Scurtă")),
                            (4, ("Средний", "Medium", "Medie")),
                            (7, ("Длинный", "Long", "Lungă")),
                        ]),
                    ),
                    row(Knob::Shadow, ("Тень", "Shadow", "Umbră"), NONE, Toggle),
                    row(
                        Knob::HideTyping,
                        ("Прятать, пока печатаете", "Hide while typing", "Ascunde la tastare"),
                        NONE,
                        Toggle,
                    ),
                    row(
                        Knob::Locate,
                        ("Находить по Ctrl", "Find with Ctrl", "Găsește cu Ctrl"),
                        (
                            "Круги вокруг указателя по нажатию Ctrl",
                            "Circles around the pointer when you press Ctrl",
                            "Cercuri în jurul indicatorului la apăsarea Ctrl",
                        ),
                        Toggle,
                    ),
                ],
            },
            Group {
                name: ("Колесо", "Wheel", "Rotiță"),
                rows: vec![
                    row(
                        Knob::Lines,
                        ("За один щелчок", "One notch scrolls", "O treaptă derulează"),
                        NONE,
                        Choice(vec![
                            (1, ("1 строка", "1 line", "1 rând")),
                            (3, ("3 строки", "3 lines", "3 rânduri")),
                            (5, ("5 строк", "5 lines", "5 rânduri")),
                            (10, ("10 строк", "10 lines", "10 rânduri")),
                            (PAGE, ("Экран", "A page", "O pagină")),
                        ]),
                    ),
                    row(
                        Knob::Chars,
                        ("Наклон вбок, знаков", "Tilt, characters", "Înclinare, caractere"),
                        NONE,
                        Slider(1, 20, SLOW, FAST),
                    ),
                    row(
                        Knob::Inactive,
                        (
                            "Прокручивать окна под указателем",
                            "Scroll windows under the pointer",
                            "Derulează ferestrele de sub indicator",
                        ),
                        (
                            "Даже если окно не впереди",
                            "Even when the window is not in front",
                            "Chiar dacă fereastra nu e în față",
                        ),
                        Toggle,
                    ),
                ],
            },
        ],
        Own::Keyboard => vec![
            Group {
                name: ("Повтор клавиш", "Key repeat", "Repetarea tastelor"),
                rows: vec![
                    row(
                        Knob::RepeatDelay,
                        ("Задержка перед повтором", "Delay before repeat", "Pauză înainte de repetare"),
                        NONE,
                        Slider(0, 3, SHORT, LONG),
                    ),
                    row(
                        Knob::RepeatSpeed,
                        ("Скорость повтора", "Repeat speed", "Viteza de repetare"),
                        NONE,
                        Slider(0, 31, SLOW, FAST),
                    ),
                ],
            },
            Group {
                name: ("Курсор в тексте", "Text cursor", "Cursorul de text"),
                rows: vec![row(Knob::Blink, ("Мигание", "Blinking", "Clipire"), NONE, Slider(1200, 200, SLOW, FAST))],
            },
        ],
        Own::Power => {
            let mut all = vec![Group {
                name: ("Схема питания", "Power plan", "Plan de alimentare"),
                rows: vec![row(Knob::Plan, NONE, NONE, List)],
            }];
            let minutes = || {
                Choice(vec![
                    (0, ("Никогда", "Never", "Niciodată")),
                    (300, ("5 мин", "5 min", "5 min")),
                    (600, ("10 мин", "10 min", "10 min")),
                    (900, ("15 мин", "15 min", "15 min")),
                    (1800, ("30 мин", "30 min", "30 min")),
                    (3600, ("1 час", "1 hour", "1 oră")),
                    (7200, ("2 часа", "2 hours", "2 ore")),
                ])
            };
            let action = || {
                Choice(vec![
                    (0, ("Ничего", "Nothing", "Nimic")),
                    (1, ("Сон", "Sleep", "Repaus")),
                    (2, ("Гибернация", "Hibernate", "Hibernare")),
                    (3, ("Выключение", "Shut down", "Închidere")),
                ])
            };
            for dc in [false, true] {
                if dc && !battery {
                    continue;
                }
                let mut rows = vec![
                    row(
                        Knob::ScreenOff(dc),
                        ("Погасить экран через", "Turn the screen off after", "Stinge ecranul după"),
                        NONE,
                        minutes(),
                    ),
                    row(Knob::Sleep(dc), ("Уснуть через", "Sleep after", "Repaus după"), NONE, minutes()),
                    row(
                        Knob::PowerButton(dc),
                        ("Кнопка питания", "Power button", "Butonul de pornire"),
                        NONE,
                        action(),
                    ),
                    row(Knob::SleepButton(dc), ("Кнопка сна", "Sleep button", "Butonul de repaus"), NONE, action()),
                ];
                if battery {
                    rows.push(row(
                        Knob::Lid(dc),
                        ("Закрытие крышки", "Closing the lid", "Închiderea capacului"),
                        NONE,
                        action(),
                    ));
                }
                let name = match (dc, battery) {
                    (true, _) => ("От батареи", "On battery", "Pe baterie"),
                    (false, true) => ("От сети", "Plugged in", "La priză"),
                    (false, false) => ("Экран, сон и кнопки", "Screen, sleep and buttons", "Ecran, repaus și butoane"),
                };
                all.push(Group { name, rows });
            }
            all
        }
        // Здесь список, а не настройки: programs_page.rs.
        Own::Programs => Vec::new(),
        Own::Explorer => vec![
            Group {
                name: ("Файлы", "Files", "Fișiere"),
                rows: vec![
                    row(
                        Knob::Hidden,
                        ("Показывать скрытые файлы", "Show hidden files", "Arată fișierele ascunse"),
                        NONE,
                        Toggle,
                    ),
                    row(
                        Knob::Extensions,
                        ("Показывать расширения", "Show extensions", "Arată extensiile"),
                        (
                            "Например, «отчёт.pdf» вместо «отчёт»",
                            "Such as “report.pdf” instead of “report”",
                            "De exemplu, „raport.pdf” în loc de „raport”",
                        ),
                        Toggle,
                    ),
                    row(
                        Knob::Protected,
                        ("Показывать системные файлы", "Show system files", "Arată fișierele de sistem"),
                        (
                            "Удалять их опасно: Windows может не запуститься",
                            "Deleting them is dangerous: Windows may not start",
                            "Ștergerea lor e periculoasă: Windows poate să nu pornească",
                        ),
                        Toggle,
                    ),
                    row(
                        Knob::CheckBoxes,
                        ("Флажки для выбора", "Selection check boxes", "Casete de selectare"),
                        NONE,
                        Toggle,
                    ),
                    row(Knob::Compact, ("Плотный список", "Compact list", "Listă compactă"), NONE, Toggle),
                ],
            },
            Group {
                name: ("Окна", "Windows", "Ferestre"),
                rows: vec![
                    row(
                        Knob::LaunchTo,
                        ("Открывать Проводник на", "Open File Explorer to", "Deschide Explorer la"),
                        NONE,
                        Choice(vec![
                            (2, ("Главной", "Home", "Acasă")),
                            (1, ("Этом компьютере", "This PC", "Acest PC")),
                            (3, ("Загрузках", "Downloads", "Descărcări")),
                        ]),
                    ),
                    row(
                        Knob::FullPath,
                        ("Полный путь в заголовке", "Full path in the title", "Calea completă în titlu"),
                        NONE,
                        Toggle,
                    ),
                    row(
                        Knob::ExpandTree,
                        (
                            "Раскрывать дерево до текущей папки",
                            "Expand the tree to the current folder",
                            "Extinde arborele până la folderul curent",
                        ),
                        NONE,
                        Toggle,
                    ),
                    row(
                        Knob::Restore,
                        (
                            "Открывать прежние папки при входе",
                            "Reopen folders at sign-in",
                            "Redeschide folderele la conectare",
                        ),
                        NONE,
                        Toggle,
                    ),
                ],
            },
            Group {
                name: ("На главной Проводника", "On the Explorer home page", "Pe pagina principală Explorer"),
                rows: vec![
                    row(Knob::Recent, ("Недавние файлы", "Recent files", "Fișiere recente"), NONE, Toggle),
                    row(Knob::Frequent, ("Частые папки", "Frequent folders", "Foldere frecvente"), NONE, Toggle),
                ],
            },
        ],
    }
}

/// Подпись значения, которого нет среди готовых вариантов.
pub fn other_value(knob: Knob, value: i64) -> String {
    match knob {
        Knob::ScreenOff(_) | Knob::Sleep(_) => {
            format!("{} {}", value / 60, crate::i18n::tr(("мин", "min", "min")))
        }
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_knob_appears_once_and_choices_differ() {
        for page in ALL {
            let mut seen = HashSet::new();
            for r in groups(page, true).into_iter().flat_map(|g| g.rows) {
                assert!(seen.insert(r.knob), "повтор {:?}", r.knob);
                match r.kind {
                    Kind::Choice(items) => {
                        let values: HashSet<i64> = items.iter().map(|i| i.0).collect();
                        assert_eq!(values.len(), items.len(), "{:?}", r.knob);
                    }
                    Kind::Slider(a, b, ..) => assert_ne!(a, b),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn desktop_has_no_battery_rows() {
        let rows = groups(Own::Power, false).into_iter().flat_map(|g| g.rows);
        assert!(rows.map(|r| r.knob).all(|k| !matches!(k, Knob::Lid(_) | Knob::Sleep(true) | Knob::ScreenOff(true))));
    }
}
