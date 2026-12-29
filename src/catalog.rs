//! Всё, что есть в панели управления: разделы, пункты и что они открывают.
//!
//! Если у Windows 11 есть современная страница с тем же содержимым, пункт ведёт на неё: она тёмная.
//! Классическое окно открывается там, где замены нет.

use crate::i18n::Text;
use crate::pages::Own;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Своя страница внутри программы.
    Own(Own),
    /// Ссылка другого приложения Windows.
    Link(&'static str),
    /// Страница «Параметров»: `ms-settings:` без приставки.
    Settings(&'static str),
    /// Классический раздел по каноническому имени без «Microsoft.» и его страница.
    Applet(&'static str, &'static str),
    /// Программа из папки Windows и её аргументы.
    Run(&'static str, &'static str),
    /// Пункт, который нашёлся в самой Windows: путь объекта оболочки.
    Shell(String),
}

impl Target {
    /// Постоянное имя пункта для списка недавних.
    pub fn key(&self) -> String {
        match self {
            Target::Own(page) => format!("own:{}", page.key()),
            Target::Link(link) => (*link).into(),
            Target::Settings(page) => format!("ms-settings:{page}"),
            Target::Applet(name, page) => format!("applet:{name}/{page}"),
            Target::Run(exe, args) => format!("run:{exe} {args}"),
            Target::Shell(path) => format!("shell:{path}"),
        }
    }

    /// Старое светлое окно: его рисует сама Windows, тёмным оно не бывает.
    pub fn classic(&self) -> bool {
        matches!(self, Target::Applet(..) | Target::Run(..) | Target::Shell(_))
    }
}

pub struct Item {
    pub name: Text,
    pub hint: Text,
    /// Слова для поиска, которых нет в названии.
    pub keys: &'static str,
    pub to: Target,
    /// Windows запустит окно с правами администратора.
    pub admin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Shield,
    Network,
    Printer,
    Programs,
    Person,
    Palette,
    Clock,
    Access,
    Extra,
}

pub struct Section {
    pub icon: Icon,
    pub name: Text,
    /// Первые три пункта видны на главной.
    pub items: Vec<Item>,
}

fn item(name: Text, hint: Text, keys: &'static str, to: Target) -> Item {
    Item { name, hint, keys, to, admin: false }
}

fn admin(name: Text, hint: Text, keys: &'static str, to: Target) -> Item {
    Item { admin: true, ..item(name, hint, keys, to) }
}

pub fn sections() -> Vec<Section> {
    use Target::{Applet, Link, Own as Page, Run, Settings};
    vec![
        Section {
            icon: Icon::Shield,
            name: ("Система и безопасность", "System and security", "Sistem și securitate"),
            items: vec![
                item(
                    ("Центр обновления Windows", "Windows Update", "Windows Update"),
                    ("Обновления и их история", "Updates and their history", "Actualizări și istoricul lor"),
                    "апдейт",
                    Settings("windowsupdate"),
                ),
                item(
                    ("Электропитание", "Power options", "Opțiuni de alimentare"),
                    ("Схемы питания, кнопки, сон", "Power plans, buttons, sleep", "Planuri, butoane, repaus"),
                    "производительность гибернация батарея план power plan powercfg",
                    Page(Own::Power),
                ),
                item(
                    ("О компьютере", "About this PC", "Despre computer"),
                    (
                        "Имя, процессор, память, версия Windows",
                        "Name, processor, memory, Windows version",
                        "Nume, procesor, memorie, versiunea Windows",
                    ),
                    "система свойства system характеристики",
                    Settings("about"),
                ),
                admin(
                    ("Дополнительные параметры системы", "Advanced system settings", "Setări de sistem avansate"),
                    (
                        "Быстродействие, профили, файл подкачки, переменные среды",
                        "Performance, profiles, page file, environment variables",
                        "Performanță, profiluri, fișier de paginare, variabile de mediu",
                    ),
                    "path виртуальная память environment",
                    Run("SystemPropertiesAdvanced.exe", ""),
                ),
                item(
                    ("Безопасность Windows", "Windows Security", "Securitate Windows"),
                    ("Антивирус и защита", "Antivirus and protection", "Antivirus și protecție"),
                    "defender защитник вирус",
                    Settings("windowsdefender"),
                ),
                item(
                    ("Брандмауэр", "Firewall", "Paravan de protecție"),
                    ("Что пускать в сеть", "What may use the network", "Ce poate folosi rețeaua"),
                    "firewall фаервол порты",
                    Link("windowsdefender://network"),
                ),
                admin(
                    ("Правила брандмауэра", "Firewall rules", "Reguli de paravan"),
                    (
                        "Входящие и исходящие, по портам",
                        "Inbound and outbound, by port",
                        "Intrare și ieșire, pe porturi",
                    ),
                    "firewall wf.msc порт",
                    Run("mmc.exe", "wf.msc"),
                ),
                item(
                    ("История файлов", "File History", "Istoric fișiere"),
                    ("Резервные копии файлов", "Backup copies of files", "Copii de rezervă ale fișierelor"),
                    "backup бэкап резервное копирование",
                    Applet("FileHistory", ""),
                ),
                admin(
                    ("Архивация и восстановление", "Backup and Restore", "Backup și restaurare"),
                    (
                        "Образ системы, архивы Windows 7",
                        "System image, Windows 7 backups",
                        "Imagine de sistem, copii Windows 7",
                    ),
                    "backup бэкап образ",
                    Run("sdclt.exe", ""),
                ),
                item(
                    ("Восстановление", "Recovery", "Recuperare"),
                    (
                        "Сброс, откат, особый запуск",
                        "Reset, roll back, advanced startup",
                        "Resetare, revenire, pornire avansată",
                    ),
                    "reset recovery",
                    Settings("recovery"),
                ),
                admin(
                    ("Точки восстановления", "Restore points", "Puncte de restaurare"),
                    (
                        "Создать точку или вернуться к ней",
                        "Create a point or go back to one",
                        "Creați un punct sau reveniți la el",
                    ),
                    "restore point защита системы откат",
                    Run("SystemPropertiesProtection.exe", ""),
                ),
                item(
                    ("Память устройства", "Storage", "Stocare"),
                    (
                        "Чем занят диск и что удалить",
                        "What fills the disk and what to delete",
                        "Ce ocupă discul și ce se poate șterge",
                    ),
                    "диск место очистка storage",
                    Settings("storagesense"),
                ),
                admin(
                    ("Управление дисками", "Disk Management", "Gestionare discuri"),
                    (
                        "Разделы, буквы, форматирование",
                        "Partitions, letters, formatting",
                        "Partiții, litere, formatare",
                    ),
                    "том раздел diskmgmt ssd hdd",
                    Run("mmc.exe", "diskmgmt.msc"),
                ),
                item(
                    ("Дисковые пространства", "Storage Spaces", "Spații de stocare"),
                    ("Несколько дисков как один", "Several drives as one", "Mai multe discuri ca unul"),
                    "raid зеркало",
                    Applet("StorageSpaces", ""),
                ),
                item(
                    ("Шифрование BitLocker", "BitLocker encryption", "Criptare BitLocker"),
                    ("Защита дисков паролем", "Protect drives with a password", "Protejarea discurilor cu parolă"),
                    "",
                    Applet("BitLockerDriveEncryption", ""),
                ),
                item(
                    ("Устранение неполадок", "Troubleshooting", "Depanare"),
                    ("Windows ищет и чинит сама", "Windows finds and fixes problems", "Windows caută și repară singur"),
                    "troubleshoot ошибка починить",
                    Settings("troubleshoot"),
                ),
                item(
                    ("Безопасность и обслуживание", "Security and Maintenance", "Securitate și întreținere"),
                    (
                        "Сообщения о проблемах, монитор надёжности",
                        "Problem reports, reliability monitor",
                        "Rapoarte de probleme, monitor de fiabilitate",
                    ),
                    "состояние компьютера проверка центр action center",
                    Applet("ActionCenter", ""),
                ),
                item(
                    ("Брандмауэр, старое окно", "Firewall, classic window", "Paravan, fereastra clasică"),
                    (
                        "Включение по сетям и список программ",
                        "Per-network switches and the app list",
                        "Comutare pe rețele și lista de programe",
                    ),
                    "firewall",
                    Applet("WindowsFirewall", ""),
                ),
                item(
                    ("Инструменты Windows", "Windows Tools", "Instrumente Windows"),
                    ("Папка с администрированием", "The administrative tools folder", "Dosarul de administrare"),
                    "администрирование administrative tools",
                    Applet("AdministrativeTools", ""),
                ),
                admin(
                    ("Службы", "Services", "Servicii"),
                    ("Что работает в фоне", "What runs in the background", "Ce rulează în fundal"),
                    "services.msc",
                    Page(Own::Services),
                ),
                item(
                    ("Планировщик заданий", "Task Scheduler", "Planificator de activități"),
                    ("Запуск по времени и событиям", "Start by time and events", "Pornire după oră și evenimente"),
                    "taskschd автозапуск",
                    Run("mmc.exe", "taskschd.msc"),
                ),
                item(
                    ("Просмотр событий", "Event Viewer", "Vizualizator evenimente"),
                    ("Журналы ошибок", "Error logs", "Jurnale de erori"),
                    "eventvwr лог",
                    Run("mmc.exe", "eventvwr.msc"),
                ),
                item(
                    ("Индексирование", "Indexing options", "Opțiuni de indexare"),
                    ("Где ищет поиск Windows", "Where Windows search looks", "Unde caută Windows"),
                    "поиск search index",
                    Applet("IndexingOptions", ""),
                ),
                item(
                    ("Рабочие папки", "Work Folders", "Foldere de lucru"),
                    ("Файлы с сервера организации", "Files from a company server", "Fișiere de pe serverul firmei"),
                    "",
                    Applet("WorkFolders", ""),
                ),
            ],
        },
        Section {
            icon: Icon::Network,
            name: ("Сеть и Интернет", "Network and Internet", "Rețea și internet"),
            items: vec![
                item(
                    ("Состояние сети", "Network status", "Starea rețelei"),
                    (
                        "Подключение и его свойства",
                        "The connection and its properties",
                        "Conexiunea și proprietățile ei",
                    ),
                    "интернет ip адрес dns",
                    Settings("network-status"),
                ),
                item(
                    ("Сетевые подключения", "Network connections", "Conexiuni de rețea"),
                    ("Все адаптеры", "All adapters", "Toate adaptoarele"),
                    "ncpa.cpl адаптер ethernet wi-fi dns ip",
                    Settings("network-advancedsettings"),
                ),
                item(
                    ("Wi-Fi", "Wi-Fi", "Wi-Fi"),
                    ("Беспроводные сети", "Wireless networks", "Rețele fără fir"),
                    "вай-фай вайфай беспроводная",
                    Settings("network-wifi"),
                ),
                item(
                    ("Подключения и адреса", "Connections and addresses", "Conexiuni și adrese"),
                    (
                        "Адаптеры, IP, DNS, включение и отключение",
                        "Adapters, IP, DNS, enable and disable",
                        "Adaptoare, IP, DNS, activare și dezactivare",
                    ),
                    "центр управления сетями network and sharing center ncpa mac",
                    Page(Own::Network),
                ),
                item(
                    ("Общий доступ", "Sharing", "Partajare"),
                    (
                        "Видимость в сети, общие папки",
                        "Discovery and shared folders",
                        "Vizibilitate și foldere partajate",
                    ),
                    "sharing обнаружение smb",
                    Applet("NetworkAndSharingCenter", "Advanced"),
                ),
                item(
                    ("VPN", "VPN", "VPN"),
                    ("Частные сети", "Private networks", "Rețele private"),
                    "впн",
                    Settings("network-vpn"),
                ),
                item(
                    ("Прокси", "Proxy", "Proxy"),
                    ("Прокси-сервер для Windows", "Proxy server for Windows", "Server proxy pentru Windows"),
                    "",
                    Settings("network-proxy"),
                ),
                item(
                    ("Мобильный хот-спот", "Mobile hotspot", "Hotspot mobil"),
                    ("Раздать интернет", "Share the connection", "Partajați conexiunea"),
                    "раздача точка доступа",
                    Settings("network-mobilehotspot"),
                ),
                item(
                    ("Свойства браузера", "Internet options", "Opțiuni internet"),
                    ("Сертификаты, зоны, протоколы", "Certificates, zones, protocols", "Certificate, zone, protocoale"),
                    "internet explorer tls inetcpl",
                    Applet("InternetOptions", ""),
                ),
                item(
                    ("Удалённый рабочий стол", "Remote Desktop", "Desktop la distanță"),
                    ("Подключения к этому компьютеру", "Connections to this PC", "Conexiuni la acest computer"),
                    "rdp",
                    Settings("remotedesktop"),
                ),
                item(
                    ("Удалённые приложения", "RemoteApp and desktops", "RemoteApp și desktopuri"),
                    ("Программы с рабочего сервера", "Programs from a work server", "Programe de pe un server"),
                    "remoteapp",
                    Applet("RemoteAppAndDesktopConnections", ""),
                ),
                item(
                    ("Центр синхронизации", "Sync Center", "Centru de sincronizare"),
                    ("Автономные файлы", "Offline files", "Fișiere offline"),
                    "sync",
                    Applet("SyncCenter", ""),
                ),
            ],
        },
        Section {
            icon: Icon::Printer,
            name: ("Оборудование и звук", "Hardware and sound", "Hardware și sunet"),
            items: vec![
                item(
                    ("Звук", "Sound", "Sunet"),
                    (
                        "Устройства, уровни, звуковые схемы",
                        "Devices, levels, sound schemes",
                        "Dispozitive, niveluri, scheme de sunete",
                    ),
                    "динамики микрофон наушники mmsys audio громкость",
                    Settings("sound"),
                ),
                item(
                    ("Bluetooth и устройства", "Bluetooth and devices", "Bluetooth și dispozitive"),
                    (
                        "Подключить или убрать устройство",
                        "Add or remove a device",
                        "Adăugați sau eliminați un dispozitiv",
                    ),
                    "блютуз добавить устройство",
                    Settings("bluetooth"),
                ),
                item(
                    ("Принтеры и сканеры", "Printers and scanners", "Imprimante și scanere"),
                    (
                        "Печать, очередь, новый принтер",
                        "Printing, queue, new printer",
                        "Imprimare, coadă, imprimantă nouă",
                    ),
                    "печать",
                    Settings("printers"),
                ),
                item(
                    ("Мышь", "Mouse", "Mouse"),
                    (
                        "Кнопки, указатели, скорость, колесо",
                        "Buttons, pointers, speed, wheel",
                        "Butoane, indicatori, viteză, rotiță",
                    ),
                    "курсор ускорение main.cpl",
                    Page(Own::Mouse),
                ),
                item(
                    ("Микшер громкости", "Volume mixer", "Mixer de volum"),
                    ("Громкость каждой программы", "Volume of each program", "Volumul fiecărui program"),
                    "звук",
                    Settings("apps-volume"),
                ),
                admin(
                    ("Диспетчер устройств", "Device Manager", "Manager dispozitive"),
                    ("Драйверы и всё железо", "Drivers and all hardware", "Drivere și tot hardware-ul"),
                    "devmgmt драйвер видеокарта",
                    Run("mmc.exe", "devmgmt.msc"),
                ),
                item(
                    ("Звуковые схемы", "Sound schemes", "Scheme de sunete"),
                    ("Звуки уведомлений и ошибок", "Notification and error sounds", "Sunete de notificare și eroare"),
                    "mmsys.cpl системные звуки без звука",
                    Page(Own::Sounds),
                ),
                item(
                    ("Устройства и принтеры", "Devices and printers", "Dispozitive și imprimante"),
                    ("Классическое окно", "The classic window", "Fereastra clasică"),
                    "",
                    Applet("DevicesAndPrinters", ""),
                ),
                item(
                    ("Клавиатура", "Keyboard", "Tastatură"),
                    (
                        "Повтор клавиш и мигание курсора",
                        "Key repeat and cursor blink",
                        "Repetarea tastelor și clipirea cursorului",
                    ),
                    "",
                    Page(Own::Keyboard),
                ),
                item(
                    ("Экран", "Display", "Ecran"),
                    (
                        "Разрешение, масштаб, частота, HDR",
                        "Resolution, scale, refresh rate, HDR",
                        "Rezoluție, scalare, frecvență, HDR",
                    ),
                    "монитор герц hz",
                    Settings("display"),
                ),
                item(
                    ("Графика", "Graphics", "Grafică"),
                    ("Видеокарта для каждой программы", "GPU for each program", "Placa video pentru fiecare program"),
                    "gpu игры видеокарта",
                    Settings("display-advancedgraphics"),
                ),
                item(
                    ("Управление цветом", "Color management", "Gestionarea culorilor"),
                    ("Профили монитора", "Monitor profiles", "Profiluri de monitor"),
                    "icc калибровка",
                    Applet("ColorManagement", ""),
                ),
                item(
                    ("Автозапуск дисков", "AutoPlay", "Redare automată"),
                    (
                        "Что делать с флешкой и телефоном",
                        "What to do with a flash drive or phone",
                        "Ce se face cu un stick sau telefon",
                    ),
                    "autoplay usb",
                    Settings("autoplay"),
                ),
                item(
                    ("Игровые устройства", "Game controllers", "Controlere de joc"),
                    (
                        "Проверка и калибровка геймпада",
                        "Test and calibrate a gamepad",
                        "Testarea și calibrarea gamepadului",
                    ),
                    "геймпад джойстик joy.cpl",
                    Run("control.exe", "joy.cpl"),
                ),
                item(
                    ("Перо и сенсорный ввод", "Pen and touch", "Stilou și atingere"),
                    ("Жесты и нажатия", "Gestures and taps", "Gesturi și atingeri"),
                    "планшет",
                    Settings("pen"),
                ),
                item(
                    ("Планшетный ПК", "Tablet PC settings", "Setări Tablet PC"),
                    ("Калибровка пера и экрана", "Pen and screen calibration", "Calibrarea stiloului și ecranului"),
                    "",
                    Applet("TabletPCSettings", ""),
                ),
                item(
                    ("Телефон и модем", "Phone and modem", "Telefon și modem"),
                    ("Правила набора", "Dialing rules", "Reguli de apelare"),
                    "",
                    Applet("PhoneAndModem", ""),
                ),
            ],
        },
        Section {
            icon: Icon::Programs,
            name: ("Программы", "Programs", "Programe"),
            items: vec![
                item(
                    ("Удаление программы", "Uninstall a program", "Dezinstalarea unui program"),
                    ("Список с размером и датой", "The list with size and date", "Lista cu dimensiune și dată"),
                    "удалить appwiz изменить восстановить программы и компоненты programs and features",
                    Page(Own::Programs),
                ),
                item(
                    ("Автозагрузка", "Startup apps", "Aplicații la pornire"),
                    ("Что включается вместе с Windows", "What starts with Windows", "Ce pornește odată cu Windows"),
                    "автозапуск startup",
                    Settings("startupapps"),
                ),
                item(
                    ("Программы по умолчанию", "Default apps", "Aplicații implicite"),
                    (
                        "Чем открывать файлы и ссылки",
                        "What opens files and links",
                        "Cu ce se deschid fișierele și linkurile",
                    ),
                    "браузер ассоциации default",
                    Settings("defaultapps"),
                ),
                item(
                    ("Приложения из магазина", "Store apps", "Aplicații din magazin"),
                    ("Их нет в списке программ", "They are not in the program list", "Nu apar în lista de programe"),
                    "microsoft store appx приложения удалить",
                    Settings("appsfeatures"),
                ),
                admin(
                    ("Компоненты Windows", "Windows features", "Caracteristici Windows"),
                    (
                        "Hyper-V, WSL, .NET 3.5 и другие",
                        "Hyper-V, WSL, .NET 3.5 and others",
                        "Hyper-V, WSL, .NET 3.5 și altele",
                    ),
                    "optionalfeatures включение отключение песочница sandbox",
                    Run("OptionalFeatures.exe", ""),
                ),
                item(
                    ("Дополнительные компоненты", "Optional features", "Caracteristici opționale"),
                    (
                        "Языковые пакеты, OpenSSH, шрифты",
                        "Language packs, OpenSSH, fonts",
                        "Pachete lingvistice, OpenSSH, fonturi",
                    ),
                    "",
                    Settings("optionalfeatures"),
                ),
                item(
                    ("Установленные обновления", "Installed updates", "Actualizări instalate"),
                    ("Удалить обновление", "Remove an update", "Eliminați o actualizare"),
                    "kb",
                    Settings("windowsupdate-history"),
                ),
                item(
                    ("Для разработчиков", "For developers", "Pentru dezvoltatori"),
                    ("Режим разработчика, sudo", "Developer mode, sudo", "Mod dezvoltator, sudo"),
                    "developer",
                    Settings("developers"),
                ),
            ],
        },
        Section {
            icon: Icon::Person,
            name: ("Учётные записи", "User accounts", "Conturi de utilizator"),
            items: vec![
                item(
                    ("Другие пользователи", "Other users", "Alți utilizatori"),
                    (
                        "Добавить человека, сменить тип записи",
                        "Add a person, change the account type",
                        "Adăugați o persoană, schimbați tipul contului",
                    ),
                    "изменение права администратор тип учетной записи семья family",
                    Settings("otherusers"),
                ),
                item(
                    ("Варианты входа", "Sign-in options", "Opțiuni de conectare"),
                    ("Пароль, ПИН-код, лицо, палец", "Password, PIN, face, fingerprint", "Parolă, PIN, față, amprentă"),
                    "windows hello пароль",
                    Settings("signinoptions"),
                ),
                item(
                    ("Ваши данные", "Your info", "Informațiile dvs."),
                    (
                        "Имя, фото, учётная запись Microsoft",
                        "Name, picture, Microsoft account",
                        "Nume, fotografie, cont Microsoft",
                    ),
                    "аватар",
                    Settings("yourinfo"),
                ),
                item(
                    ("Сохранённые пароли", "Saved passwords", "Parole salvate"),
                    ("Диспетчер учётных данных", "Credential Manager", "Manager acreditări"),
                    "credential учетные данные",
                    Page(Own::Passwords),
                ),
                item(
                    ("Почта и учётные записи", "Email and accounts", "E-mail și conturi"),
                    ("Для приложений Windows", "For Windows apps", "Pentru aplicațiile Windows"),
                    "",
                    Settings("emailandaccounts"),
                ),
                item(
                    ("Учётные записи, старое окно", "User accounts, classic window", "Conturi, fereastra clasică"),
                    (
                        "Имя, рисунок и тип записи",
                        "Account name, picture and type",
                        "Numele, imaginea și tipul contului",
                    ),
                    "",
                    Applet("UserAccounts", ""),
                ),
                admin(
                    ("Контроль учётных записей", "User Account Control", "Controlul contului de utilizator"),
                    ("Когда спрашивать разрешение", "When to ask for permission", "Când se cere permisiunea"),
                    "uac",
                    Run("UserAccountControlSettings.exe", ""),
                ),
            ],
        },
        Section {
            icon: Icon::Palette,
            name: ("Оформление", "Appearance", "Aspect"),
            items: vec![
                item(
                    ("Темы", "Themes", "Teme"),
                    ("Весь вид Windows сразу", "The whole look of Windows", "Tot aspectul Windows"),
                    "персонализация оформление значки рабочего стола",
                    Settings("themes"),
                ),
                item(
                    ("Цвета", "Colors", "Culori"),
                    ("Тёмный режим и цвет акцента", "Dark mode and accent color", "Mod întunecat și culoare de accent"),
                    "темная тема",
                    Settings("personalization-colors"),
                ),
                item(
                    ("Фон рабочего стола", "Desktop background", "Fundal desktop"),
                    ("Обои и слайд-шоу", "Wallpaper and slideshow", "Tapet și diapozitive"),
                    "картинка заставка",
                    Settings("personalization-background"),
                ),
                item(
                    ("Экран блокировки", "Lock screen", "Ecran de blocare"),
                    ("Картинка до входа", "The picture before sign-in", "Imaginea dinaintea conectării"),
                    "",
                    Settings("lockscreen"),
                ),
                item(
                    ("Панель задач", "Taskbar", "Bară de activități"),
                    ("Значки и поведение", "Icons and behavior", "Pictograme și comportament"),
                    "трей уведомления",
                    Settings("taskbar"),
                ),
                item(
                    ("Меню «Пуск»", "Start menu", "Meniul Start"),
                    (
                        "Папки, рекомендации, недавнее",
                        "Folders, recommendations, recent",
                        "Foldere, recomandări, recente",
                    ),
                    "start",
                    Settings("personalization-start"),
                ),
                item(
                    ("Шрифты", "Fonts", "Fonturi"),
                    ("Посмотреть и установить", "View and install", "Vizualizați și instalați"),
                    "",
                    Settings("fonts"),
                ),
                item(
                    ("Сглаживание ClearType", "ClearType text", "Text ClearType"),
                    ("Чёткость букв на экране", "How sharp text looks", "Claritatea textului"),
                    "cttune",
                    Run("cttune.exe", ""),
                ),
                item(
                    ("Параметры Проводника", "File Explorer options", "Opțiuni Explorer"),
                    (
                        "Скрытые файлы, расширения, щелчки",
                        "Hidden files, extensions, clicks",
                        "Fișiere ascunse, extensii, clicuri",
                    ),
                    "папок folder options",
                    Page(Own::Explorer),
                ),
                item(
                    ("Визуальные эффекты", "Visual effects", "Efecte vizuale"),
                    (
                        "Анимация, тени, сглаживание шрифтов",
                        "Animation, shadows, font smoothing",
                        "Animație, umbre, netezirea fonturilor",
                    ),
                    "быстродействие performance cleartype",
                    Page(Own::Effects),
                ),
            ],
        },
        Section {
            icon: Icon::Clock,
            name: ("Часы и регион", "Clock and region", "Ceas și regiune"),
            items: vec![
                item(
                    ("Дата и время", "Date and time", "Dată și oră"),
                    ("Часовой пояс и синхронизация", "Time zone and sync", "Fus orar și sincronizare"),
                    "часы",
                    Settings("dateandtime"),
                ),
                item(
                    ("Язык и раскладки", "Language and layouts", "Limbă și tastaturi"),
                    ("Язык Windows и клавиатуры", "Windows language and keyboards", "Limba Windows și tastaturile"),
                    "раскладка клавиатура русский",
                    Settings("regionlanguage"),
                ),
                item(
                    ("Форматы даты и чисел", "Date and number formats", "Formate de dată și numere"),
                    ("Региональные стандарты", "Region", "Regiune"),
                    "регион валюта intl",
                    Settings("regionformatting"),
                ),
                item(
                    ("Форматы и часы городов", "Formats and city clocks", "Formate și ceasuri din orașe"),
                    (
                        "Дата, время, начало недели, второй часовой пояс",
                        "Date, time, first weekday, second time zone",
                        "Dată, oră, prima zi, al doilea fus orar",
                    ),
                    "региональные стандарты дополнительные часы region intl",
                    Page(Own::Region),
                ),
                item(
                    ("Ввод", "Typing", "Tastare"),
                    ("Подсказки и автозамена", "Suggestions and autocorrect", "Sugestii și corectare automată"),
                    "",
                    Settings("typing"),
                ),
            ],
        },
        Section {
            icon: Icon::Access,
            name: ("Специальные возможности", "Accessibility", "Accesibilitate"),
            items: vec![
                item(
                    ("Размер текста", "Text size", "Dimensiunea textului"),
                    ("Крупнее во всей Windows", "Larger across Windows", "Mai mare în tot Windows"),
                    "экран крупный",
                    Settings("easeofaccess-display"),
                ),
                item(
                    ("Указатель мыши", "Mouse pointer", "Indicatorul mouse-ului"),
                    ("Размер и цвет", "Size and color", "Dimensiune și culoare"),
                    "курсор",
                    Settings("easeofaccess-mousepointer"),
                ),
                item(
                    ("Экранная лупа", "Magnifier", "Lupă"),
                    ("Увеличить часть экрана", "Zoom in on the screen", "Măriți o parte a ecranului"),
                    "",
                    Settings("easeofaccess-magnifier"),
                ),
                item(
                    ("Контрастные темы", "Contrast themes", "Teme de contrast"),
                    ("Для слабого зрения", "For low vision", "Pentru vedere slabă"),
                    "",
                    Settings("easeofaccess-highcontrast"),
                ),
                item(
                    ("Цветовые фильтры", "Color filters", "Filtre de culoare"),
                    ("Дальтонизм, оттенки серого", "Color blindness, grayscale", "Daltonism, nuanțe de gri"),
                    "",
                    Settings("easeofaccess-colorfilter"),
                ),
                item(
                    ("Экранный диктор", "Narrator", "Narator"),
                    ("Читает экран вслух", "Reads the screen aloud", "Citește ecranul cu voce tare"),
                    "",
                    Settings("easeofaccess-narrator"),
                ),
                item(
                    ("Залипание клавиш", "Sticky keys", "Taste adezive"),
                    ("И экранная клавиатура", "And the on-screen keyboard", "Și tastatura de pe ecran"),
                    "shift клавиатура",
                    Settings("easeofaccess-keyboard"),
                ),
                item(
                    ("Субтитры", "Captions", "Subtitrări"),
                    ("Живые субтитры и их вид", "Live captions and their style", "Subtitrări live și stilul lor"),
                    "",
                    Settings("easeofaccess-closedcaptioning"),
                ),
                item(
                    ("Распознавание речи", "Speech recognition", "Recunoaștere vocală"),
                    ("Голосовое управление и диктовка", "Voice control and dictation", "Control vocal și dictare"),
                    "голос",
                    Settings("easeofaccess-speechrecognition"),
                ),
                item(
                    ("Залипание и фильтрация клавиш", "Sticky and filter keys", "Taste adezive și filtrare"),
                    (
                        "Чтобы пять раз Shift ничего не включал",
                        "So that Shift five times turns nothing on",
                        "Ca Shift de cinci ori să nu pornească nimic",
                    ),
                    "центр специальных возможностей ease of access sticky",
                    Page(Own::Assist),
                ),
            ],
        },
    ]
}

/// Старые разделы без своего пункта: имя у Microsoft, ключ пункта, который их заменил, и заменяет ли он
/// все их задачи в поиске.
pub const REPLACED: [(&str, &str, bool); 24] = [
    ("Mouse", "own:mouse", true),
    ("Keyboard", "own:keyboard", true),
    ("PowerOptions", "own:power", true),
    ("FolderOptions", "own:explorer", true),
    ("ProgramsAndFeatures", "own:programs", true),
    ("NetworkAndSharingCenter", "own:network", false),
    ("CredentialManager", "own:passwords", true),
    ("Sound", "own:sounds", false),
    ("DateAndTime", "ms-settings:dateandtime", false),
    ("RegionAndLanguage", "own:region", true),
    ("EaseOfAccessCenter", "own:assist", true),
    ("AutoPlay", "ms-settings:autoplay", true),
    ("DefaultPrograms", "ms-settings:defaultapps", true),
    ("DeviceManager", "run:mmc.exe devmgmt.msc", false),
    ("Display", "ms-settings:display", false),
    ("Fonts", "ms-settings:fonts", true),
    ("Personalization", "ms-settings:themes", true),
    ("PenAndTouch", "ms-settings:pen", true),
    ("Recovery", "ms-settings:recovery", false),
    ("System", "ms-settings:about", false),
    ("SpeechRecognition", "ms-settings:easeofaccess-speechrecognition", true),
    ("Taskbar", "ms-settings:taskbar", true),
    ("Troubleshooting", "ms-settings:troubleshoot", false),
    ("DevicesAndPrinters", "ms-settings:printers", false),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Разделы панели управления Windows 11 по списку Microsoft, без снятых и серверных.
    const CLASSIC: [&str; 37] = [
        "ActionCenter",
        "AdministrativeTools",
        "AutoPlay",
        "BitLockerDriveEncryption",
        "ColorManagement",
        "CredentialManager",
        "DateAndTime",
        "DefaultPrograms",
        "DeviceManager",
        "DevicesAndPrinters",
        "Display",
        "EaseOfAccessCenter",
        "FileHistory",
        "FolderOptions",
        "Fonts",
        "IndexingOptions",
        "InternetOptions",
        "Keyboard",
        "Mouse",
        "NetworkAndSharingCenter",
        "PenAndTouch",
        "Personalization",
        "PhoneAndModem",
        "PowerOptions",
        "ProgramsAndFeatures",
        "Recovery",
        "RegionAndLanguage",
        "RemoteAppAndDesktopConnections",
        "Sound",
        "SpeechRecognition",
        "StorageSpaces",
        "SyncCenter",
        "System",
        "TabletPCSettings",
        "Taskbar",
        "Troubleshooting",
        "UserAccounts",
    ];

    #[test]
    fn nothing_from_the_standard_panel_is_lost() {
        let all: Vec<Target> = sections().into_iter().flat_map(|s| s.items).map(|i| i.to).collect();
        for name in CLASSIC {
            let direct = all.iter().any(|t| matches!(t, Target::Applet(n, _) if *n == name));
            let replaced = REPLACED.iter().any(|(old, new, _)| *old == name && all.iter().any(|t| t.key() == *new));
            assert!(direct || replaced, "нет пункта {name}");
        }
    }

    #[test]
    fn items_are_unique_and_complete() {
        let mut seen = HashSet::new();
        for s in sections() {
            assert!(s.items.len() >= 3, "{}: на главной три ссылки", s.name.0);
            assert!(s.items.iter().take(3).all(|i| !i.to.classic()), "{}: на главной старое окно", s.name.0);
            for i in s.items {
                assert!(seen.insert(i.to.key()), "повтор {}", i.to.key());
                for t in [i.name.0, i.name.1, i.name.2, i.hint.0, i.hint.1, i.hint.2] {
                    assert!(!t.is_empty(), "{}: пустая надпись", i.to.key());
                }
            }
        }
    }
}
