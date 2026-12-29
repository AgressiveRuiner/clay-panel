//! Windows: запуск пунктов, чтение панели управления из оболочки, сведения о компьютере.

#[path = "installed.rs"]
mod installed;
#[path = "knobs.rs"]
mod knobs;
#[path = "lists.rs"]
mod lists;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::*;
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

use crate::catalog::{self, Target};
use crate::i18n::tr;
use crate::pages::{self, Kind, Knob, Own};
use crate::programs::{Action, Picture, Program};
use crate::things::Thing;
pub use knobs::{battery, get, options};

use crate::{Computer, Found, Native, TITLE};

/// Все значки классической панели.
const ALL_ITEMS: PCWSTR = w!("shell:::{21EC2020-3AEA-1069-A2DD-08002B30309D}");
/// Все задачи панели одним списком.
const ALL_TASKS: PCWSTR = w!("shell:::{ED7BA470-8E54-465E-825C-99712043E01C}");
const TASKS_ID: &str = "{ED7BA470-8E54-465E-825C-99712043E01C}";
const NAMESPACE: PCWSTR = w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\ControlPanel\\NameSpace");
const APPLICATION_NAME: PROPERTYKEY =
    PROPERTYKEY { fmtid: GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9), pid: 18 };

pub fn language() -> String {
    // Младшие 10 бит обозначают язык.
    match unsafe { GetUserDefaultUILanguage() } & 0x3FF {
        0x19 => "ru",
        0x18 => "ro",
        _ => "en",
    }
    .into()
}

fn find_window() -> Option<HWND> {
    // Класс winit: у окна Проводника с панелью управления тот же заголовок.
    unsafe { FindWindowW(w!("Window Class"), &HSTRING::from(tr(TITLE))) }.ok()
}

/// Вторая копия показывает окно первой.
pub fn already_running() -> bool {
    unsafe {
        // Описатель живёт до конца процесса.
        let _mutex = CreateMutexW(None, false, w!("Local\\ClayPanel"));
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        if let Some(hwnd) = find_window() {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
        }
        true
    }
}

/// Красит заголовок под окно.
pub fn window_ready() {
    let Some(hwnd) = find_window() else { return };
    let set = |attribute, value: u32| unsafe {
        let _ = DwmSetWindowAttribute(hwnd, attribute, (&raw const value).cast(), 4);
    };
    set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
    // COLORREF: 0x00BBGGRR, здесь серые.
    set(DWMWA_CAPTION_COLOR, 0x141414);
    set(DWMWA_BORDER_COLOR, 0x383A3A);
    set(DWMWA_TEXT_COLOR, 0xEFEFEF);
}

fn read(root: HKEY, key: &str, value: &str) -> Option<String> {
    read_as(root, key, value, RRF_RT_REG_SZ)
}

/// Как записано, без подстановки %SystemRoot%.
fn read_expandable(root: HKEY, key: &str, value: &str) -> Option<String> {
    read_as(root, key, value, RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND)
}

fn read_as(root: HKEY, key: &str, value: &str, kind: REG_ROUTINE_FLAGS) -> Option<String> {
    let mut data = [0u16; 512];
    let mut size = size_of_val(&data) as u32;
    let (key, value) = (HSTRING::from(key), HSTRING::from(value));
    let done = unsafe { RegGetValueW(root, &key, &value, kind, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) };
    done.is_ok().then(|| {
        let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
        String::from_utf16_lossy(&data[..end])
    })
}

pub fn computer() -> Computer {
    const VERSION: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let version = |name| read(HKEY_LOCAL_MACHINE, VERSION, name).unwrap_or_default();
    let mut product = version("ProductName");
    // Windows 11 в реестре до сих пор называет себя десятой.
    if version("CurrentBuildNumber").parse::<u32>().is_ok_and(|b| b >= 22000) {
        product = product.replace("Windows 10", "Windows 11");
    }
    let root = std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\";
    let (mut total, mut free) = (0, 0);
    let disk = unsafe { GetDiskFreeSpaceExW(&HSTRING::from(root), None, Some(&mut total), Some(&mut free)) };
    let mut memory = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let known = unsafe { GlobalMemoryStatusEx(&mut memory) };
    Computer {
        name: std::env::var("COMPUTERNAME").unwrap_or_default(),
        windows: format!("{product} {}", version("DisplayVersion")).trim().into(),
        disk: disk.is_ok().then(|| (total.saturating_sub(free), total)),
        memory: known.is_ok().then(|| (memory.ullTotalPhys - memory.ullAvailPhys, memory.ullTotalPhys)),
    }
}

fn windows_dir() -> PathBuf {
    std::env::var_os("SystemRoot").map_or_else(|| "C:\\Windows".into(), PathBuf::from)
}

/// Полный путь: чужая программа с тем же именем рядом с нашей не запустится.
fn system_file(exe: &str) -> PathBuf {
    windows_dir().join("System32").join(exe)
}

/// Что и с чем запустить.
fn command(target: &Target) -> (HSTRING, HSTRING) {
    match target {
        // Свою страницу показывает окно, сюда она не доходит.
        Target::Own(page) => command(&page.old_window()),
        Target::Link(link) => ((*link).into(), HSTRING::new()),
        Target::Settings(page) => (format!("ms-settings:{page}").into(), HSTRING::new()),
        Target::Applet(name, page) => {
            let page = if page.is_empty() { String::new() } else { format!(" /page {page}") };
            (system_file("control.exe").as_os_str().into(), format!("/name Microsoft.{name}{page}").into())
        }
        Target::Run(exe, args) => (system_file(exe).as_os_str().into(), (*args).into()),
        // Такие пункты выполняет `invoke`.
        Target::Shell(path) => (path.as_str().into(), HSTRING::new()),
    }
}

fn execute(target: &Target, show: SHOW_WINDOW_CMD) -> windows::core::Result<()> {
    if let Target::Shell(path) = target {
        return invoke(path, show);
    }
    let (file, args) = command(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: show.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
}

/// Задача или чужая панель: выполняет её обычное действие. Путь задачи разобрать обратно нельзя, Windows
/// отвечает «параметр задан неверно», поэтому берём сам пункт из папки.
fn invoke(path: &str, show: SHOW_WINDOW_CMD) -> windows::core::Result<()> {
    unsafe {
        let folder = if path.contains(TASKS_ID) { ALL_TASKS } else { ALL_ITEMS };
        let same = |i: &IShellItem| take(i.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)).as_deref() == Some(path);
        let item = match items(folder).into_iter().find(same) {
            Some(item) => item,
            None => SHCreateItemFromParsingName(&HSTRING::from(path), None)?,
        };
        let actions: IContextMenu = item.BindToHandler(None, &BHID_SFUIObject)?;
        let menu = CreatePopupMenu()?;
        const FIRST: u32 = 1;
        let filled = actions.QueryContextMenu(menu, 0, FIRST, 0x7FFF, CMF_DEFAULTONLY).ok();
        let usual = GetMenuDefaultItem(menu, 0, GMDI_USEDISABLED);
        let _ = DestroyMenu(menu);
        filled?;
        if usual == u32::MAX {
            return Err(ERROR_NO_ASSOCIATION.into());
        }
        let command = CMINVOKECOMMANDINFO {
            cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32,
            // Поток сразу закончится, поэтому Windows должна всё сделать до возврата.
            fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
            // Вместо имени действия его номер.
            lpVerb: windows::core::PCSTR((usual - FIRST) as usize as *const u8),
            nShow: show.0,
            ..Default::default()
        };
        actions.InvokeCommand(&command)
    }
}

/// Запускает штатный удалитель программы. Права администратора он просит сам.
fn run_program(program: &Program, action: Action) -> windows::core::Result<()> {
    let Some(line) = program.command(action) else { return Ok(()) };
    let (file, args) = installed::command(line);
    let own = system_file(&file);
    let file = if own.is_file() { own.as_os_str().into() } else { HSTRING::from(file) };
    let args = HSTRING::from(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
}

fn take(text: windows::core::Result<PWSTR>) -> Option<String> {
    let text = text.ok()?;
    unsafe {
        let copy = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        copy.filter(|t| !t.trim().is_empty())
    }
}

fn items(folder: PCWSTR) -> Vec<IShellItem> {
    let mut found = Vec::new();
    unsafe {
        let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(folder, None) else { return found };
        let Ok(items) = folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else { return found };
        loop {
            let mut next = [None];
            if items.Next(&mut next, None).is_err() {
                break;
            }
            let [Some(item)] = next else { break };
            found.push(item);
        }
    }
    found
}

fn list(folder: PCWSTR) -> Vec<Native> {
    let read = |item: IShellItem| unsafe {
        let name = take(item.GetDisplayName(SIGDN_NORMALDISPLAY));
        let path = take(item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING))?;
        let group = item.cast::<IShellItem2>().ok().and_then(|i| take(i.GetString(&APPLICATION_NAME)));
        // Безымянные пункты Windows называет их же путём.
        let name = name.filter(|n| !n.starts_with("::{"))?;
        Some(Native { name, path, group: group.unwrap_or_default() })
    };
    items(folder).into_iter().filter_map(read).collect()
}

/// Каноническое имя раздела, если это раздел самой Windows.
fn microsoft_name(path: &str) -> Option<String> {
    let id = &path[path.rfind("::{")? + 2..];
    let id = &id[..=id.find('}')?];
    let name = read(HKEY_CLASSES_ROOT, &format!("CLSID\\{id}"), "System.ApplicationName")?;
    name.strip_prefix("Microsoft.").map(String::from)
}

/// Разделы, которые Windows держит файлами `.cpl` в своей папке: у них нет канонического имени.
fn windows_file(path: &str) -> bool {
    const OWN: [&str; 6] = ["joy.cpl", "irprops.cpl", "infocardcpl.cpl", "tabletpc.cpl", "telephon.cpl", "wscui.cpl"];
    let path = path.to_lowercase();
    OWN.iter().any(|f| path.ends_with(f))
}

fn found() -> Found {
    let all = list(ALL_ITEMS);
    let names = all.iter().filter_map(|n| Some((microsoft_name(&n.path)?, n.name.clone()))).collect();
    let extra = all
        .into_iter()
        .filter(|n| {
            let own = n.group.starts_with("Microsoft.") || microsoft_name(&n.path).is_some();
            !own && !windows_file(&n.path)
        })
        // Здесь это техническое имя вроде «Lenovo.System Update», людям оно ни к чему.
        .map(|n| Native { group: String::new(), ..n })
        .collect();
    Found { extra, names, tasks: list(ALL_TASKS) }
}

#[derive(Default)]
struct Shared {
    found: Option<Found>,
    error: Option<(String, Instant)>,
    /// Windows закончила менять настройку.
    changed: bool,
    /// Страница, которую «Параметры» так и не показали.
    stuck: Option<&'static str>,
    programs: Option<Vec<Program>>,
    pictures: Vec<Picture>,
    things: Option<(Own, Vec<Thing>)>,
}

/// Оболочка живёт в своём потоке: чтение задач занимает заметное время, а запуск может ждать ответа Windows.
pub struct Shell {
    shared: Arc<Mutex<Shared>>,
    send: Sender<Job>,
}

enum Job {
    Open(Target),
    /// Завершить зависшие «Параметры» и открыть страницу снова.
    Restart(&'static str),
    Set(Knob, i64),
    /// Прочитать программы. Значки тех, что уже показаны, не нужны.
    Programs(Vec<String>),
    Program(Program, Action),
    Things(Own),
    /// Что сделать с пунктом списка.
    Act(Own, String, &'static str),
}

/// Процессы «Параметров» этого сеанса.
fn settings_processes() -> Vec<u32> {
    let mut found = Vec::new();
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return found };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list, &mut entry).is_ok();
        while more {
            let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            if String::from_utf16_lossy(&entry.szExeFile[..end]).eq_ignore_ascii_case("SystemSettings.exe") {
                found.push(entry.th32ProcessID);
            }
            more = Process32NextW(list, &mut entry).is_ok();
        }
        let _ = CloseHandle(list);
    }
    found
}

struct Search {
    pids: Vec<u32>,
    found: bool,
}

/// Содержимое «Параметров» лежит дочерним окном в общей рамке приложений.
unsafe extern "system" fn inner(hwnd: HWND, search: LPARAM) -> BOOL {
    unsafe {
        let search = &mut *(search.0 as *mut Search);
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        search.found |= search.pids.contains(&pid);
        (!search.found).into()
    }
}

unsafe extern "system" fn frame(hwnd: HWND, search: LPARAM) -> BOOL {
    unsafe {
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        // Скрытое DWM окно считается видимым для остальной Windows, а человек его не видит.
        if IsWindowVisible(hwnd).as_bool() && cloaked == 0 && inner(hwnd, search).as_bool() {
            let _ = EnumChildWindows(Some(hwnd), Some(inner), search);
        }
        (!(*(search.0 as *const Search)).found).into()
    }
}

/// Дождаться, пока окно «Параметров» действительно появится на экране.
fn settings_shown(limit: Duration) -> bool {
    let start = Instant::now();
    loop {
        let mut search = Search { pids: settings_processes(), found: false };
        if !search.pids.is_empty() {
            let _ = unsafe { EnumWindows(Some(frame), LPARAM(&raw mut search as isize)) };
        }
        if search.found || start.elapsed() > limit {
            return search.found;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Только по кнопке в окне: человек сам решил перезапустить «Параметры».
fn end_settings() {
    for pid in settings_processes() {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
                let _ = TerminateProcess(process, 0);
                WaitForSingleObject(process, 3000);
                let _ = CloseHandle(process);
            }
        }
    }
}

fn finish(state: &Mutex<Shared>, result: windows::core::Result<()>, text: crate::i18n::Text) {
    let mut state = lock(state);
    state.changed = true;
    state.error = match result {
        Ok(()) => None,
        // Человек сам отказался в запросе прав.
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => None,
        Err(e) => Some((format!("{}: {}", tr(text), e.message().trim()), Instant::now())),
    };
}

fn apartment() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    }
}

impl Shell {
    pub fn start(changed: impl Fn() + Send + 'static) -> Self {
        let (send, jobs): (Sender<Job>, Receiver<Job>) = channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let changed = Arc::new(Mutex::new(changed));
        let (state, wake) = (shared.clone(), changed.clone());
        std::thread::spawn(move || {
            apartment();
            let result = found();
            lock(&state).found = Some(result);
            lock(&wake)();
        });
        let (state, again) = (shared.clone(), send.clone());
        std::thread::spawn(move || {
            apartment();
            for job in jobs {
                let (state, changed) = (state.clone(), changed.clone());
                match job {
                    // Каждое окно открывает свой поток: зависшие «Параметры» не держат остальные пункты.
                    Job::Open(target) => {
                        std::thread::spawn(move || {
                            apartment();
                            lock(&state).stuck = None;
                            let result = execute(&target, SW_SHOWNORMAL);
                            if let (Ok(()), Target::Settings(page)) = (&result, &target)
                                && !settings_shown(Duration::from_secs(8))
                            {
                                lock(&state).stuck = Some(page);
                            }
                            finish(&state, result, ("Не открылось", "Did not open", "Nu s-a deschis"));
                            lock(&changed)();
                        });
                    }
                    Job::Restart(page) => {
                        lock(&state).stuck = None;
                        end_settings();
                        let _ = again.send(Job::Open(Target::Settings(page)));
                    }
                    Job::Programs(known) => {
                        std::thread::spawn(move || {
                            apartment();
                            let all = installed::list();
                            lock(&state).programs = Some(all.clone());
                            lock(&changed)();
                            let new = all.iter().filter(|p| !known.contains(&p.id));
                            let pictures: Vec<Picture> = new.filter_map(installed::picture).collect();
                            if !pictures.is_empty() {
                                lock(&state).pictures.extend(pictures);
                                lock(&changed)();
                            }
                        });
                    }
                    Job::Program(program, action) => {
                        std::thread::spawn(move || {
                            apartment();
                            let result = run_program(&program, action);
                            finish(&state, result, ("Не запустилось", "Did not start", "Nu a pornit"));
                            lock(&changed)();
                        });
                    }
                    Job::Things(page) => {
                        std::thread::spawn(move || {
                            let all = lists::list(page);
                            lock(&state).things = Some((page, all));
                            lock(&changed)();
                        });
                    }
                    Job::Act(page, id, key) => {
                        std::thread::spawn(move || {
                            apartment();
                            let result = lists::act(page, &id, key);
                            finish(&state, result, ("Не вышло", "Did not work", "Nu a reușit"));
                            lock(&changed)();
                        });
                    }
                    // Перемены идут по порядку.
                    Job::Set(knob, value) => {
                        let result = knobs::set(knob, value);
                        finish(&state, result, ("Не изменилось", "Did not change", "Nu s-a schimbat"));
                        lock(&changed)();
                    }
                }
            }
        });
        Self { shared, send }
    }

    pub fn found(&self) -> Option<Found> {
        lock(&self.shared).found.take()
    }

    pub fn open(&self, target: &Target) {
        let _ = self.send.send(Job::Open(target.clone()));
    }

    pub fn read_things(&self, page: Own) {
        let _ = self.send.send(Job::Things(page));
    }

    pub fn things(&self) -> Option<(Own, Vec<Thing>)> {
        lock(&self.shared).things.take()
    }

    pub fn act(&self, page: Own, id: String, key: &'static str) {
        let _ = self.send.send(Job::Act(page, id, key));
    }

    pub fn read_programs(&self, known: Vec<String>) {
        let _ = self.send.send(Job::Programs(known));
    }

    pub fn programs(&self) -> (Option<Vec<Program>>, Vec<Picture>) {
        let mut shared = lock(&self.shared);
        (shared.programs.take(), std::mem::take(&mut shared.pictures))
    }

    pub fn program(&self, program: Program, action: Action) {
        let _ = self.send.send(Job::Program(program, action));
    }

    /// Рассылка о перемене ждёт ответа всех окон, поэтому не в потоке нашего окна.
    pub fn set(&self, knob: Knob, value: i64) {
        let _ = self.send.send(Job::Set(knob, value));
    }

    pub fn stuck(&self) -> Option<&'static str> {
        lock(&self.shared).stuck
    }

    pub fn restart_settings(&self, page: &'static str) {
        let _ = self.send.send(Job::Restart(page));
    }

    pub fn changed(&self) -> bool {
        std::mem::take(&mut lock(&self.shared).changed)
    }

    /// Человек ушёл на другую страницу: прежняя ошибка к ней не относится.
    pub fn forget_error(&self) {
        let mut shared = lock(&self.shared);
        (shared.error, shared.stuck) = (None, None);
    }

    pub fn error(&self) -> Option<String> {
        let shared = lock(&self.shared);
        shared.error.as_ref().filter(|e| e.1.elapsed() < Duration::from_secs(10)).map(|e| e.0.clone())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Имена разделов, зарегистрированных в этой Windows.
fn registered() -> Vec<String> {
    let mut names = Vec::new();
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, NAMESPACE, None, KEY_READ, &mut key).is_err() {
            return names;
        }
        for index in 0.. {
            let mut id = [0u16; 128];
            let mut size = id.len() as u32;
            if RegEnumKeyExW(key, index, Some(PWSTR(id.as_mut_ptr())), &mut size, None, None, None, None).is_err() {
                break;
            }
            names.extend(microsoft_name(&format!("::{}", String::from_utf16_lossy(&id[..size as usize]))));
        }
        let _ = RegCloseKey(key);
    }
    names
}

/// Только читает: каких пунктов каталога нет в этой Windows и что она нашла сама.
pub fn report(path: &str) {
    apartment();
    let names = registered();
    let mut missing = Vec::new();
    for item in catalog::sections().into_iter().flat_map(|s| s.items) {
        let there = match &item.to {
            Target::Applet(name, _) => names.iter().any(|n| n == name),
            Target::Run(exe, args) => {
                let file = args.split(' ').next().filter(|a| a.contains('.'));
                system_file(exe).exists() && file.is_none_or(|f| system_file(f).exists())
            }
            _ => true,
        };
        if !there {
            missing.push(item.to.key());
        }
    }
    let found = found();
    let native = |list: &[Native]| -> Vec<_> {
        list.iter().map(|n| serde_json::json!({"name": n.name, "group": n.group, "path": n.path})).collect()
    };
    let computer = computer();
    let all_knobs = pages::ALL.into_iter().flat_map(|p| pages::groups(p, battery())).flat_map(|g| g.rows);
    let values: Vec<_> = all_knobs
        .map(|r| {
            let options: Vec<String> = options(r.knob).into_iter().map(|o| o.1).collect();
            serde_json::json!({"knob": format!("{:?}", r.knob), "value": get(r.knob), "options": options})
        })
        .collect();
    let programs: Vec<_> = installed::list()
        .iter()
        .map(|p| {
            // Команды только разбираем, ничего не запускаем.
            let can = |a| p.command(a).map(installed::runnable);
            serde_json::json!({
                "name": p.name, "publisher": p.publisher, "version": p.version, "date": p.date, "size": p.size,
                "remove": p.remove, "remove_found": can(Action::Remove), "change_found": can(Action::Change),
                "icon": p.icon, "icon_found": installed::picture(p).is_some(),
            })
        })
        .collect();
    let value = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "programs": programs,
        "services": lists::list(Own::Services).len(),
        "adapters": lists::list(Own::Network).iter().map(|t| format!("{}: {}", t.name, t.state)).collect::<Vec<_>>(),
        // Имена паролей в отчёт не попадают.
        "passwords": lists::list(Own::Passwords).len(),
        "knobs": values,
        "names": found.names,
        "missing": missing,
        "registered": names,
        "extra": native(&found.extra),
        "tasks": native(&found.tasks),
        "windows": computer.windows,
        "disk": computer.disk,
        "memory": computer.memory,
    });
    let _ = std::fs::write(path, serde_json::to_string_pretty(&value).unwrap_or_default());
}

/// Открывает один пункт свёрнутым, без окна программы: для проверки. Возвращает ошибку Windows.
pub fn open(key: &str) -> Result<(), String> {
    apartment();
    let target = match key.strip_prefix("shell:") {
        Some(path) => Some(Target::Shell(path.into())),
        None => catalog::sections().into_iter().flat_map(|s| s.items).map(|i| i.to).find(|t| t.key() == key),
    };
    let target = target.ok_or_else(|| format!("нет пункта {key}"))?;
    execute(&target, SW_SHOWMINNOACTIVE).map_err(|e| e.message())?;
    if matches!(target, Target::Settings(_)) && !settings_shown(Duration::from_secs(8)) {
        return Err("«Параметры» Windows не показали окно".into());
    }
    Ok(())
}

/// Одно действие из списка, для проверки.
pub fn act(page: &str, id: &str, key: &str) -> Result<(), String> {
    apartment();
    let all = [Own::Services, Own::Network, Own::Passwords];
    let page = all.into_iter().find(|p| p.key() == page).ok_or("нет такого списка")?;
    let there = lists::list(page).into_iter().find(|t| t.id == id).ok_or("нет такого пункта")?;
    let act = there.acts.iter().find(|a| a.key == key).ok_or("сейчас это невозможно")?;
    lists::act(page, id, act.key).map_err(|e| e.message())
}

/// Меняет каждую настройку своих страниц, читает обратно и возвращает прежнюю.
/// Схему питания, указатели, кнопки мыши и Проводник не трогает без `--all`: их перемена заметна.
pub fn selftest(path: &str, all: bool) {
    apartment();
    let mut lines = Vec::new();
    for page in pages::ALL {
        for row in pages::groups(page, battery()).into_iter().flat_map(|g| g.rows) {
            let visible = !matches!(page, Own::Mouse | Own::Keyboard | Own::Power)
                || matches!(row.knob, Knob::Plan | Knob::Pointers | Knob::Swap);
            let Some(before) = get(row.knob) else {
                lines.push(format!("{:?}: не читается", row.knob));
                continue;
            };
            if visible && !all {
                lines.push(format!("{:?}: {before}, не менял", row.knob));
                continue;
            }
            let choices: Vec<i64> = match row.kind {
                Kind::Toggle => vec![0, 1],
                Kind::Slider(a, b, ..) => vec![a, b],
                Kind::Choice(items) => items.into_iter().map(|i| i.0).collect(),
                Kind::List => options(row.knob).into_iter().map(|o| o.0).collect(),
            };
            let Some(other) = choices.into_iter().find(|v| *v != before) else {
                lines.push(format!("{:?}: {before}, выбора нет", row.knob));
                continue;
            };
            let changed = knobs::set(row.knob, other).map(|()| get(row.knob));
            let back = knobs::set(row.knob, before).map(|()| get(row.knob));
            let ok = matches!(&changed, Ok(Some(v)) if *v == other) && matches!(&back, Ok(Some(v)) if *v == before);
            let word = if ok { "верно" } else { "ОШИБКА" };
            lines.push(format!("{:?}: {word}, было {before}, ставил {other}: {changed:?}, вернул: {back:?}", row.knob));
        }
    }
    let _ = std::fs::write(path, lines.join("\n"));
}
