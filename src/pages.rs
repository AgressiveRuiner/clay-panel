//! Свои страницы вместо старых окон Windows: что на них есть и какие значения бывают.
//! Каждая настройка это число, читает и меняет её Windows.

use crate::catalog::Target;
use crate::i18n::Text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Own {
    Mouse,
    Keyboard,
    Power,
    Explorer,
    Programs,
    Effects,
    Sounds,
    Region,
    Assist,
    Services,
    Network,
    Passwords,
}

/// Страницы с настройками.
#[cfg(any(windows, test))]
pub const ALL: [Own; 8] =
    [Own::Mouse, Own::Keyboard, Own::Power, Own::Explorer, Own::Effects, Own::Sounds, Own::Region, Own::Assist];

impl Own {
    pub fn key(self) -> &'static str {
        match self {
            Own::Mouse => "mouse",
            Own::Keyboard => "keyboard",
            Own::Power => "power",
            Own::Explorer => "explorer",
            Own::Programs => "programs",
            Own::Effects => "effects",
            Own::Sounds => "sounds",
            Own::Region => "region",
            Own::Assist => "assist",
            Own::Services => "services",
            Own::Network => "network",
            Own::Passwords => "passwords",
        }
    }

    /// Не настройки, а список: верхнее поле ищет в нём.
    pub fn is_list(self) -> bool {
        matches!(self, Own::Programs | Own::Services | Own::Network | Own::Passwords)
    }

    /// Чем открыть старое окно.
    pub fn old_window(self) -> Target {
        let name = self.classic().0;
        match name.strip_prefix("run:").map(|r| r.split_once(' ').unwrap_or((r, ""))) {
            Some((exe, args)) => Target::Run(exe, args),
            None => Target::Applet(name, ""),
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
            Own::Effects => (
                "run:SystemPropertiesPerformance.exe",
                (
                    "Файл подкачки и ещё несколько эффектов",
                    "Paging file and a few more effects",
                    "Fișierul de paginare",
                ),
            ),
            Own::Sounds => ("Sound", ("Звук каждого события", "The sound of each event", "Sunetul fiecărui eveniment")),
            Own::Region => (
                "RegionAndLanguage",
                (
                    "Остальные форматы и язык системы",
                    "Other formats and system language",
                    "Alte formate și limba sistemului",
                ),
            ),
            Own::Assist => {
                ("EaseOfAccessCenter", ("Остальные возможности", "The rest of the options", "Celelalte opțiuni"))
            }
            Own::Services => (
                "run:mmc.exe services.msc",
                ("Зависимости и вход служб", "Dependencies and service logon", "Dependențe și conectarea serviciilor"),
            ),
            Own::Network => {
                ("NetworkAndSharingCenter", ("Мастера и общий доступ", "Wizards and sharing", "Asistenți și partajare"))
            }
            Own::Passwords => (
                "CredentialManager",
                ("Посмотреть или добавить пароль", "View or add a password", "Vedeți sau adăugați o parolă"),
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
    Animations,
    MinAnimate,
    TaskbarAnimate,
    MenuAnimate,
    TipAnimate,
    ComboAnimate,
    ListSmooth,
    DragFull,
    MenuShadow,
    IconShadow,
    GlassSelect,
    Thumbnails,
    Smoothing,
    ClearType,
    SoundScheme,
    DateFormat,
    TimeFormat,
    FirstDay,
    Metric,
    Decimal,
    /// Дополнительные часы: `true` у вторых.
    ClockOn(bool),
    ClockZone(bool),
    Sticky,
    StickyKey,
    Filter,
    FilterKey,
    Beep,
    BeepKey,
    MouseKeys,
    MouseKeysKey,
    Underline,
    ShowSounds,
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
        // Здесь список, а не настройки: programs_page.rs и things_page.rs.
        Own::Programs | Own::Services | Own::Network | Own::Passwords => Vec::new(),
        Own::Effects => effects(),
        Own::Sounds => vec![Group {
            name: ("Звуковая схема", "Sound scheme", "Schemă de sunete"),
            rows: vec![row(
                Knob::SoundScheme,
                NONE,
                (
                    "Звуки уведомлений, ошибок и других событий",
                    "Sounds of notifications, errors and other events",
                    "Sunetele notificărilor, erorilor și ale altor evenimente",
                ),
                List,
            )],
        }],
        Own::Region => region(),
        Own::Assist => assist(),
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

fn effects() -> Vec<Group> {
    let on = |knob, name| row(knob, name, NONE, Kind::Toggle);
    vec![
        Group {
            name: ("Движение", "Motion", "Mișcare"),
            rows: vec![
                on(Knob::Animations, ("Анимация внутри окон", "Animation inside windows", "Animații în ferestre")),
                on(
                    Knob::MinAnimate,
                    ("Плавно сворачивать окна", "Animate minimizing windows", "Animație la minimizarea ferestrelor"),
                ),
                on(
                    Knob::TaskbarAnimate,
                    ("Анимация панели задач", "Taskbar animation", "Animația barei de activități"),
                ),
                on(Knob::MenuAnimate, ("Плавные меню", "Animate menus", "Meniuri animate")),
                on(Knob::TipAnimate, ("Плавные подсказки", "Animate tooltips", "Indicii animate")),
                on(
                    Knob::ComboAnimate,
                    ("Плавные выпадающие списки", "Animate drop-down lists", "Liste derulante animate"),
                ),
                on(Knob::ListSmooth, ("Плавная прокрутка списков", "Smooth-scroll lists", "Derulare lină a listelor")),
            ],
        },
        Group {
            name: ("Вид", "Look", "Aspect"),
            rows: vec![
                row(
                    Knob::DragFull,
                    (
                        "Содержимое окна при перетаскивании",
                        "Window contents while dragging",
                        "Conținutul ferestrei la tragere",
                    ),
                    ("Иначе видна только рамка", "Otherwise only a frame is shown", "Altfel se vede doar cadrul"),
                    Kind::Toggle,
                ),
                on(Knob::MenuShadow, ("Тени под меню", "Shadows under menus", "Umbre sub meniuri")),
                on(
                    Knob::IconShadow,
                    (
                        "Тени у подписей на рабочем столе",
                        "Shadows for desktop labels",
                        "Umbre la etichetele de pe desktop",
                    ),
                ),
                on(
                    Knob::GlassSelect,
                    ("Прозрачная рамка выделения", "Translucent selection box", "Selecție translucidă"),
                ),
                on(
                    Knob::Thumbnails,
                    ("Эскизы картинок вместо значков", "Thumbnails instead of icons", "Miniaturi în loc de pictograme"),
                ),
            ],
        },
        Group {
            name: ("Шрифты", "Fonts", "Fonturi"),
            rows: vec![
                on(Knob::Smoothing, ("Сглаживать шрифты", "Smooth font edges", "Netezește fonturile")),
                Row {
                    when: Some(Knob::Smoothing),
                    ..row(
                        Knob::ClearType,
                        ("ClearType", "ClearType", "ClearType"),
                        (
                            "Чётче на обычных мониторах",
                            "Sharper on ordinary monitors",
                            "Mai clar pe monitoare obișnuite",
                        ),
                        Kind::Toggle,
                    )
                },
            ],
        },
    ]
}

fn region() -> Vec<Group> {
    use Kind::{Choice, List, Toggle};
    let clock = |second: bool, name: Text| {
        let zone = row(Knob::ClockZone(second), ("Часовой пояс", "Time zone", "Fus orar"), NONE, List);
        [row(Knob::ClockOn(second), name, NONE, Toggle), Row { when: Some(Knob::ClockOn(second)), ..zone }]
    };
    let mut clocks = Vec::new();
    clocks.extend(clock(false, ("Вторые часы", "Second clock", "Al doilea ceas")));
    clocks.extend(clock(true, ("Третьи часы", "Third clock", "Al treilea ceas")));
    vec![
        Group {
            name: ("Форматы", "Formats", "Formate"),
            rows: vec![
                row(Knob::DateFormat, ("Дата", "Date", "Dată"), NONE, List),
                row(Knob::TimeFormat, ("Время", "Time", "Oră"), NONE, List),
                row(
                    Knob::FirstDay,
                    ("Неделя начинается", "The week starts on", "Săptămâna începe"),
                    NONE,
                    Choice(vec![
                        (0, ("С понедельника", "Monday", "Luni")),
                        (5, ("С субботы", "Saturday", "Sâmbătă")),
                        (6, ("С воскресенья", "Sunday", "Duminică")),
                    ]),
                ),
                row(
                    Knob::Metric,
                    ("Система мер", "Measurement", "Sistem de măsură"),
                    NONE,
                    Choice(vec![(0, ("Метрическая", "Metric", "Metric")), (1, ("Американская", "U.S.", "S.U.A."))]),
                ),
                row(Knob::Decimal, ("Дробная часть", "Decimal symbol", "Separator zecimal"), NONE, List),
            ],
        },
        Group {
            name: ("Часы других городов", "Clocks of other cities", "Ceasuri din alte orașe"), rows: clocks
        },
    ]
}

fn assist() -> Vec<Group> {
    let hot = |knob, hint| {
        let name = ("Включать клавишами", "Turn on from the keyboard", "Pornire de la tastatură");
        row(knob, name, hint, Kind::Toggle)
    };
    vec![
        Group {
            name: ("Залипание клавиш", "Sticky Keys", "Taste adezive"),
            rows: vec![
                row(
                    Knob::Sticky,
                    ("Залипание", "Sticky Keys", "Taste adezive"),
                    (
                        "Сочетания нажимаются по одной клавише",
                        "Press shortcuts one key at a time",
                        "Combinațiile se apasă pe rând",
                    ),
                    Kind::Toggle,
                ),
                hot(Knob::StickyKey, ("Пять раз Shift", "Shift five times", "Shift de cinci ori")),
            ],
        },
        Group {
            name: ("Фильтрация ввода", "Filter Keys", "Filtrare taste"),
            rows: vec![
                row(
                    Knob::Filter,
                    ("Фильтрация", "Filter Keys", "Filtrare taste"),
                    (
                        "Пропускает случайные и повторные нажатия",
                        "Ignores brief and repeated presses",
                        "Ignoră apăsările scurte și repetate",
                    ),
                    Kind::Toggle,
                ),
                hot(
                    Knob::FilterKey,
                    ("Правый Shift на 8 секунд", "Right Shift for 8 seconds", "Shift dreapta 8 secunde"),
                ),
            ],
        },
        Group {
            name: ("Озвучивание переключателей", "Toggle Keys", "Taste comutatoare"),
            rows: vec![
                row(
                    Knob::Beep,
                    ("Сигнал", "Sound", "Semnal"),
                    (
                        "При нажатии Caps Lock, Num Lock и Scroll Lock",
                        "On Caps Lock, Num Lock and Scroll Lock",
                        "La Caps Lock, Num Lock și Scroll Lock",
                    ),
                    Kind::Toggle,
                ),
                hot(Knob::BeepKey, ("Num Lock на 5 секунд", "Num Lock for 5 seconds", "Num Lock 5 secunde")),
            ],
        },
        Group {
            name: ("Указатель с клавиатуры", "Mouse Keys", "Indicator din tastatură"),
            rows: vec![
                row(
                    Knob::MouseKeys,
                    (
                        "Двигать указатель цифрами справа",
                        "Move the pointer with the number pad",
                        "Mută indicatorul cu tastatura numerică",
                    ),
                    NONE,
                    Kind::Toggle,
                ),
                hot(
                    Knob::MouseKeysKey,
                    ("Левые Alt, Shift и Num Lock", "Left Alt, Shift and Num Lock", "Alt stânga, Shift și Num Lock"),
                ),
            ],
        },
        Group {
            name: ("Подсказки", "Hints", "Indicii"),
            rows: vec![
                row(
                    Knob::Underline,
                    ("Подчёркивать буквы быстрого доступа", "Underline access keys", "Subliniază tastele de acces"),
                    ("В меню старых программ", "In menus of older programs", "În meniurile programelor vechi"),
                    Kind::Toggle,
                ),
                row(
                    Knob::ShowSounds,
                    ("Показывать текст вместо звуков", "Show text instead of sounds", "Arată text în loc de sunete"),
                    ("Если программа это умеет", "If the program supports it", "Dacă programul permite"),
                    Kind::Toggle,
                ),
            ],
        },
    ]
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
