//! Настройки для своих страниц: чтение и запись через Windows.

use std::sync::Mutex;

use windows::Win32::Foundation::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PWSTR, Result, w};

#[path = "knobs_more.rs"]
mod more;

use crate::pages::Knob;

const CURSORS: &str = "Control Panel\\Cursors";
const SCHEMES: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Control Panel\\Cursors\\Schemes";
/// Порядок путей в наборе указателей.
const ROLES: [&str; 17] = [
    "Arrow",
    "Help",
    "AppStarting",
    "Wait",
    "Crosshair",
    "IBeam",
    "NWPen",
    "No",
    "SizeNS",
    "SizeWE",
    "SizeNWSE",
    "SizeNESW",
    "SizeAll",
    "UpArrow",
    "Hand",
    "Pin",
    "Person",
];
const EXPLORER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer";
const ADVANCED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
const CABINET: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CabinetState";

const VIDEO: GUID = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
const VIDEO_IDLE: GUID = GUID::from_u128(0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e);
const SLEEP: GUID = GUID::from_u128(0x238c9fa8_0aad_41ed_83f4_97be242c8f20);
const SLEEP_IDLE: GUID = GUID::from_u128(0x29f6c1db_86da_48c5_9fdb_f2b67b1f44da);
const BUTTONS: GUID = GUID::from_u128(0x4f971e89_eebd_4455_a8de_9e59040e7347);
const POWER_BUTTON: GUID = GUID::from_u128(0x7648efa3_dd9c_4e3e_b566_50f929386280);
const SLEEP_BUTTON: GUID = GUID::from_u128(0x96996bc0_ad50_47ec_923b_6f41874dd9eb);
const LID: GUID = GUID::from_u128(0x5ca83367_6e45_459f_a27b_476b1d01c936);

const SAVE: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS =
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(SPIF_UPDATEINIFILE.0 | SPIF_SENDCHANGE.0);

fn system(action: SYSTEM_PARAMETERS_INFO_ACTION) -> Option<i64> {
    let mut value = 0u32;
    unsafe { SystemParametersInfoW(action, 0, Some((&raw mut value).cast()), Default::default()) }.ok()?;
    Some(value.into())
}

/// Одни параметры Windows берёт из числа, другие из указателя, в котором лежит число.
fn set_number(action: SYSTEM_PARAMETERS_INFO_ACTION, value: i64) -> Result<()> {
    unsafe { SystemParametersInfoW(action, value as u32, None, SAVE) }
}

fn set_pointer(action: SYSTEM_PARAMETERS_INFO_ACTION, value: i64) -> Result<()> {
    unsafe { SystemParametersInfoW(action, 0, Some(value as usize as *mut _), SAVE) }
}

/// Пороги ускорения указателя. Включено или выключено решает третье число.
fn acceleration() -> Option<[i32; 3]> {
    let mut value = [0i32; 3];
    unsafe { SystemParametersInfoW(SPI_GETMOUSE, 0, Some(value.as_mut_ptr().cast()), Default::default()) }.ok()?;
    Some(value)
}

fn dword(key: &str, name: &str) -> Option<i64> {
    let (mut value, mut size) = (0u32, 4u32);
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    }
    .is_ok()
    .then_some(value.into())
}

fn write(key: &str, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<()> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, &name, kind.0, Some(data.as_ptr().cast()), data.len() as u32) }
        .ok()
}

fn set_dword(key: &str, name: &str, value: i64) -> Result<()> {
    write(key, name, REG_DWORD, &(value as u32).to_le_bytes())
}

fn set_text(key: &str, name: &str, kind: REG_VALUE_TYPE, text: &str) -> Result<()> {
    let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    write(key, name, kind, &bytes)
}

/// Ключ, имя, число без записи, числа «включено» и «выключено».
type Place = (&'static str, &'static str, i64, Option<(i64, i64)>);

/// Где лежит настройка Проводника, что считать без записи и какое число значит «включено» и «выключено».
fn explorer(knob: Knob) -> Option<Place> {
    let flag = Some((1, 0));
    Some(match knob {
        Knob::Hidden => (ADVANCED, "Hidden", 2, Some((1, 2))),
        Knob::Extensions => (ADVANCED, "HideFileExt", 1, Some((0, 1))),
        Knob::Protected => (ADVANCED, "ShowSuperHidden", 0, flag),
        Knob::LaunchTo => (ADVANCED, "LaunchTo", 2, None),
        Knob::CheckBoxes => (ADVANCED, "AutoCheckSelect", 0, flag),
        Knob::Compact => (ADVANCED, "UseCompactMode", 0, flag),
        Knob::ExpandTree => (ADVANCED, "NavPaneExpandToCurrentFolder", 0, flag),
        Knob::Restore => (ADVANCED, "PersistBrowsers", 0, flag),
        Knob::FullPath => (CABINET, "FullPath", 0, flag),
        Knob::Recent => (EXPLORER, "ShowRecent", 1, flag),
        Knob::Frequent => (EXPLORER, "ShowFrequent", 1, flag),
        Knob::TaskbarAnimate => (ADVANCED, "TaskbarAnimations", 1, flag),
        Knob::IconShadow => (ADVANCED, "ListviewShadow", 1, flag),
        Knob::GlassSelect => (ADVANCED, "ListviewAlphaSelect", 1, flag),
        Knob::Thumbnails => (ADVANCED, "IconsOnly", 0, Some((0, 1))),
        _ => return None,
    })
}

fn power(knob: Knob) -> Option<(GUID, GUID, bool)> {
    Some(match knob {
        Knob::ScreenOff(dc) => (VIDEO, VIDEO_IDLE, dc),
        Knob::Sleep(dc) => (SLEEP, SLEEP_IDLE, dc),
        Knob::PowerButton(dc) => (BUTTONS, POWER_BUTTON, dc),
        Knob::SleepButton(dc) => (BUTTONS, SLEEP_BUTTON, dc),
        Knob::Lid(dc) => (BUTTONS, LID, dc),
        _ => return None,
    })
}

fn active_plan() -> Option<GUID> {
    let mut plan = std::ptr::null_mut();
    unsafe {
        PowerGetActiveScheme(None, &mut plan).ok().ok()?;
        let value = *plan;
        let _ = LocalFree(Some(HLOCAL(plan.cast())));
        Some(value)
    }
}

fn plans() -> Vec<(GUID, String)> {
    let mut out = Vec::new();
    for index in 0.. {
        let mut plan = GUID::zeroed();
        let mut size = size_of::<GUID>() as u32;
        let buffer = Some((&raw mut plan).cast());
        let found = unsafe { PowerEnumerate(None, None, None, ACCESS_SCHEME, index, buffer, &mut size) };
        if found.is_err() {
            break;
        }
        let mut name = [0u16; 256];
        let mut size = size_of_val(&name) as u32;
        let read =
            unsafe { PowerReadFriendlyName(None, Some(&plan), None, None, Some(name.as_mut_ptr().cast()), &mut size) };
        if read.is_ok() {
            let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
            out.push((plan, String::from_utf16_lossy(&name[..end])));
        }
    }
    out
}

pub fn battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    // 128: батареи нет, 255: неизвестно.
    unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.BatteryFlag & 128 == 0
}

#[derive(Clone, PartialEq)]
struct Scheme {
    /// Имя в реестре и имя для человека.
    id: String,
    name: String,
    /// 0 своя, 1 набор пользователя, 2 набор Windows.
    source: i64,
    paths: Vec<String>,
}

/// Имена вида «@main.cpl,-1020» Windows хранит ссылкой на перевод.
fn translated(name: &str) -> String {
    if !name.starts_with('@') {
        return name.into();
    }
    let mut out = [0u16; 256];
    match unsafe { SHLoadIndirectString(&HSTRING::from(name), &mut out, None) } {
        Ok(()) => String::from_utf16_lossy(&out[..out.iter().position(|c| *c == 0).unwrap_or(out.len())]),
        Err(_) => name.into(),
    }
}

fn schemes_in(root: HKEY, key: &str, source: i64) -> Vec<Scheme> {
    let mut out = Vec::new();
    unsafe {
        let mut handle = HKEY::default();
        if RegOpenKeyExW(root, &HSTRING::from(key), None, KEY_READ, &mut handle).is_err() {
            return out;
        }
        for index in 0.. {
            let mut name = [0u16; 512];
            let mut data = vec![0u8; 16384];
            let (mut name_len, mut size) = (name.len() as u32, data.len() as u32);
            let result = RegEnumValueW(
                handle,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &mut name_len,
                None,
                None,
                Some(data.as_mut_ptr()),
                Some(&mut size),
            );
            if result.is_err() {
                break;
            }
            let id = String::from_utf16_lossy(&name[..name_len as usize]);
            let wide: Vec<u16> =
                data[..size as usize].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
            let text = String::from_utf16_lossy(&wide);
            let paths: Vec<String> = text.trim_end_matches('\0').split(',').map(|p| p.trim().into()).collect();
            if !id.is_empty() && paths.len() >= 13 {
                out.push(Scheme { name: translated(&id), id, source, paths });
            }
        }
        let _ = RegCloseKey(handle);
    }
    out
}

fn current_scheme() -> Scheme {
    let read = |name| super::read_expandable(HKEY_CURRENT_USER, CURSORS, name).unwrap_or_default();
    let id = read("");
    Scheme {
        name: translated(&id),
        id,
        source: dword(CURSORS, "Scheme Source").unwrap_or(0),
        paths: ROLES.iter().map(|r| read(r)).collect(),
    }
}

/// Наборы указателей. Свой несохранённый набор стоит первым и не теряется, пока программа открыта.
fn schemes() -> Vec<Scheme> {
    static OWN: Mutex<Option<Option<Scheme>>> = Mutex::new(None);
    let mut all = schemes_in(HKEY_LOCAL_MACHINE, SCHEMES, 2);
    all.extend(schemes_in(HKEY_CURRENT_USER, "Control Panel\\Cursors\\Schemes", 1));
    all.sort_by_key(|s| s.name.to_lowercase());
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    let own = own.get_or_insert_with(|| {
        let now = current_scheme();
        (!all.iter().any(|s| same(s, &now))).then_some(now)
    });
    if let Some(mut own) = own.clone() {
        own.name = crate::i18n::tr(("Как сейчас", "Current", "Actuală")).into();
        all.insert(0, own);
    }
    all
}

fn same(a: &Scheme, b: &Scheme) -> bool {
    a.name == b.name && !a.name.is_empty()
}

fn apply_scheme(scheme: &Scheme) -> Result<()> {
    for (i, role) in ROLES.iter().enumerate() {
        set_text(CURSORS, role, REG_EXPAND_SZ, scheme.paths.get(i).map_or("", String::as_str))?;
    }
    set_text(CURSORS, "", REG_SZ, &scheme.id)?;
    set_dword(CURSORS, "Scheme Source", scheme.source)?;
    unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE) }
}

/// Варианты, которые знает только Windows.
pub fn options(knob: Knob) -> Vec<(i64, String)> {
    let names: Vec<String> = match knob {
        Knob::Plan => plans().into_iter().map(|p| p.1).collect(),
        Knob::Pointers => schemes().into_iter().map(|s| s.name).collect(),
        _ => more::options(knob),
    };
    names.into_iter().enumerate().map(|(i, n)| (i as i64, n)).collect()
}

pub fn get(knob: Knob) -> Option<i64> {
    if let Some((key, name, default, flag)) = explorer(knob) {
        let value = dword(key, name).unwrap_or(default);
        return Some(flag.map_or(value, |(on, _)| i64::from(value == on)));
    }
    if let Some((group, setting, dc)) = power(knob) {
        let plan = active_plan()?;
        let mut value = 0u32;
        let done = unsafe {
            if dc {
                WIN32_ERROR(PowerReadDCValueIndex(None, Some(&plan), Some(&group), Some(&setting), &mut value))
            } else {
                PowerReadACValueIndex(None, Some(&plan), Some(&group), Some(&setting), &mut value)
            }
        };
        return done.is_ok().then_some(value.into());
    }
    match knob {
        Knob::Swap => Some(i64::from(unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0)),
        Knob::DoubleClick => Some(unsafe { GetDoubleClickTime() }.into()),
        Knob::ClickLock => system(SPI_GETMOUSECLICKLOCK),
        Knob::ClickLockTime => system(SPI_GETMOUSECLICKLOCKTIME),
        Knob::Speed => system(SPI_GETMOUSESPEED),
        Knob::Precision => acceleration().map(|a| i64::from(a[2] != 0)),
        Knob::SnapTo => system(SPI_GETSNAPTODEFBUTTON),
        // 0 и 1 значат одно и то же: следа нет.
        Knob::Trails => system(SPI_GETMOUSETRAILS).map(|v| if v < 2 { 0 } else { v }),
        Knob::HideTyping => system(SPI_GETMOUSEVANISH),
        Knob::Locate => system(SPI_GETMOUSESONAR),
        Knob::Shadow => system(SPI_GETCURSORSHADOW),
        Knob::Lines => system(SPI_GETWHEELSCROLLLINES),
        Knob::Chars => system(SPI_GETWHEELSCROLLCHARS),
        Knob::Inactive => system(SPI_GETMOUSEWHEELROUTING).map(|v| i64::from(v != 0)),
        Knob::RepeatDelay => system(SPI_GETKEYBOARDDELAY),
        Knob::RepeatSpeed => system(SPI_GETKEYBOARDSPEED),
        Knob::Blink => Some(unsafe { GetCaretBlinkTime() }.into()),
        Knob::Plan => {
            let active = active_plan()?;
            plans().iter().position(|p| p.0 == active).map(|i| i as i64)
        }
        Knob::Pointers => {
            let now = current_scheme();
            let all = schemes();
            let exact = all.iter().position(|s| s.id == now.id && s.paths == now.paths);
            exact.or_else(|| all.iter().position(|s| same(s, &now))).map(|i| i as i64)
        }
        _ => more::get(knob),
    }
}

pub fn set(knob: Knob, value: i64) -> Result<()> {
    if let Some((key, name, _, flag)) = explorer(knob) {
        let raw = flag.map_or(value, |(on, off)| if value != 0 { on } else { off });
        set_dword(key, name, raw)?;
        unsafe {
            // Открытые окна Проводника перечитывают настройки по этим двум сообщениям.
            let text = w!("ShellState");
            let _ = SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(text.as_ptr() as isize));
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
        }
        return Ok(());
    }
    if let Some((group, setting, dc)) = power(knob) {
        let plan = active_plan().ok_or_else(|| windows::core::Error::from(ERROR_NOT_FOUND))?;
        return unsafe {
            if dc {
                WIN32_ERROR(PowerWriteDCValueIndex(None, &plan, Some(&group), Some(&setting), value as u32)).ok()?;
            } else {
                PowerWriteACValueIndex(None, &plan, Some(&group), Some(&setting), value as u32).ok()?;
            }
            PowerSetActiveScheme(None, Some(&plan)).ok()
        };
    }
    match knob {
        Knob::Swap => set_number(SPI_SETMOUSEBUTTONSWAP, value),
        Knob::DoubleClick => set_number(SPI_SETDOUBLECLICKTIME, value),
        Knob::ClickLock => set_pointer(SPI_SETMOUSECLICKLOCK, value),
        Knob::ClickLockTime => set_pointer(SPI_SETMOUSECLICKLOCKTIME, value),
        Knob::Speed => set_pointer(SPI_SETMOUSESPEED, value),
        Knob::Precision => {
            let mut numbers = if value != 0 { [6i32, 10, 1] } else { [0; 3] };
            unsafe { SystemParametersInfoW(SPI_SETMOUSE, 0, Some(numbers.as_mut_ptr().cast()), SAVE) }
        }
        Knob::SnapTo => set_number(SPI_SETSNAPTODEFBUTTON, value),
        Knob::Trails => set_number(SPI_SETMOUSETRAILS, value),
        Knob::HideTyping => set_pointer(SPI_SETMOUSEVANISH, value),
        Knob::Locate => set_pointer(SPI_SETMOUSESONAR, value),
        Knob::Shadow => set_pointer(SPI_SETCURSORSHADOW, value),
        Knob::Lines => set_number(SPI_SETWHEELSCROLLLINES, value),
        Knob::Chars => set_number(SPI_SETWHEELSCROLLCHARS, value),
        Knob::Inactive => set_pointer(SPI_SETMOUSEWHEELROUTING, if value != 0 { 2 } else { 0 }),
        Knob::RepeatDelay => set_number(SPI_SETKEYBOARDDELAY, value),
        Knob::RepeatSpeed => set_number(SPI_SETKEYBOARDSPEED, value),
        Knob::Blink => {
            unsafe { SetCaretBlinkTime(value as u32) }?;
            // Функция меняет только текущий сеанс.
            set_text("Control Panel\\Desktop", "CursorBlinkRate", REG_SZ, &value.to_string())
        }
        Knob::Plan => match plans().get(value as usize) {
            Some(plan) => unsafe { PowerSetActiveScheme(None, Some(&plan.0)) }.ok(),
            None => Err(ERROR_NOT_FOUND.into()),
        },
        Knob::Pointers => match schemes().get(value as usize) {
            Some(scheme) => apply_scheme(scheme),
            None => Err(ERROR_NOT_FOUND.into()),
        },
        _ => more::set(knob, value),
    }
}
