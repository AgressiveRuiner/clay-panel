//! Эффекты, звуковые схемы, форматы, часы и специальные возможности.

use std::sync::Mutex;

use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PWSTR, Result, w};

use super::{SAVE, dword, set_dword, set_number, set_pointer, set_text, system, translated};
use crate::i18n::tr;
use crate::pages::Knob;
use crate::sys::{read, read_expandable};

type Action = SYSTEM_PARAMETERS_INFO_ACTION;

/// Эффекты: чем читать и чем писать. Число передаётся на месте указателя.
fn effect(knob: Knob) -> Option<(Action, Action)> {
    Some(match knob {
        Knob::Animations => (SPI_GETCLIENTAREAANIMATION, SPI_SETCLIENTAREAANIMATION),
        Knob::MenuAnimate => (SPI_GETMENUANIMATION, SPI_SETMENUANIMATION),
        Knob::TipAnimate => (SPI_GETTOOLTIPANIMATION, SPI_SETTOOLTIPANIMATION),
        Knob::ComboAnimate => (SPI_GETCOMBOBOXANIMATION, SPI_SETCOMBOBOXANIMATION),
        Knob::ListSmooth => (SPI_GETLISTBOXSMOOTHSCROLLING, SPI_SETLISTBOXSMOOTHSCROLLING),
        Knob::MenuShadow => (SPI_GETDROPSHADOW, SPI_SETDROPSHADOW),
        Knob::Underline => (SPI_GETKEYBOARDCUES, SPI_SETKEYBOARDCUES),
        _ => return None,
    })
}

/// Структуры, где первое число это размер, второе флаги: чем читать, чем писать, размер и бит.
/// У специальных возможностей бит 1 включает, бит 4 разрешает включать клавишами.
fn flags(knob: Knob) -> Option<(Action, Action, u32, u32)> {
    let sticky = |bit| (SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, 8, bit);
    let filter = |bit| (SPI_GETFILTERKEYS, SPI_SETFILTERKEYS, 24, bit);
    let toggle = |bit| (SPI_GETTOGGLEKEYS, SPI_SETTOGGLEKEYS, 8, bit);
    let mouse = |bit| (SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS, 28, bit);
    Some(match knob {
        Knob::Sticky => sticky(1),
        Knob::StickyKey => sticky(4),
        Knob::Filter => filter(1),
        Knob::FilterKey => filter(4),
        Knob::Beep => toggle(1),
        Knob::BeepKey => toggle(4),
        Knob::MouseKeys => mouse(1),
        Knob::MouseKeysKey => mouse(4),
        Knob::MinAnimate => (SPI_GETANIMATION, SPI_SETANIMATION, 8, 1),
        _ => return None,
    })
}

fn structure(get: Action, size: u32) -> Result<[u32; 8]> {
    let mut data = [0u32; 8];
    data[0] = size;
    unsafe { SystemParametersInfoW(get, size, Some(data.as_mut_ptr().cast()), Default::default()) }?;
    Ok(data)
}

fn subkeys(root: HKEY, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut handle = HKEY::default();
        if RegOpenKeyExW(root, &HSTRING::from(key), None, KEY_READ, &mut handle).is_err() {
            return out;
        }
        for index in 0.. {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            let name_at = Some(PWSTR(name.as_mut_ptr()));
            if RegEnumKeyExW(handle, index, name_at, &mut len, None, None, None, None).is_err() {
                break;
            }
            out.push(String::from_utf16_lossy(&name[..len as usize]));
        }
        let _ = RegCloseKey(handle);
    }
    out
}

const SCHEMES: &str = "AppEvents\\Schemes";

/// События со звуком: ключ каждого.
fn events() -> Vec<String> {
    let apps = format!("{SCHEMES}\\Apps");
    let mut out = Vec::new();
    for app in subkeys(HKEY_CURRENT_USER, &apps) {
        let app = format!("{apps}\\{app}");
        out.extend(subkeys(HKEY_CURRENT_USER, &app).into_iter().map(|e| format!("{app}\\{e}")));
    }
    out
}

/// Звуки событий в одной схеме, по порядку событий.
fn sounds(events: &[String], scheme: &str) -> Vec<String> {
    let one = |e: &String| read_expandable(HKEY_CURRENT_USER, &format!("{e}\\{scheme}"), "");
    events.iter().map(|e| one(e).unwrap_or_default()).collect()
}

struct SoundScheme {
    id: String,
    name: String,
    sounds: Vec<String>,
}

fn current_sounds() -> String {
    read(HKEY_CURRENT_USER, SCHEMES, "").unwrap_or_default()
}

/// Свой несохранённый набор звуков стоит первым и не теряется, пока программа открыта.
fn sound_schemes(events: &[String]) -> Vec<SoundScheme> {
    type Own = Option<(String, Vec<String>)>;
    static OWN: Mutex<Option<Own>> = Mutex::new(None);
    let names = format!("{SCHEMES}\\Names");
    let mut all: Vec<SoundScheme> = subkeys(HKEY_CURRENT_USER, &names)
        .into_iter()
        .map(|id| {
            let name = read(HKEY_CURRENT_USER, &format!("{names}\\{id}"), "").unwrap_or(id.clone());
            SoundScheme { name: translated(&name), sounds: sounds(events, &id), id }
        })
        .collect();
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    let own = own.get_or_insert_with(|| {
        let now = sounds(events, ".Current");
        (!all.iter().any(|s| s.sounds == now)).then(|| (current_sounds(), now))
    });
    if let Some((id, sounds)) = own.clone() {
        all.insert(0, SoundScheme { id, name: tr(("Как сейчас", "Current", "Actuală")).into(), sounds });
    }
    all
}

fn locale(kind: u32) -> Option<String> {
    let mut data = [0u16; 128];
    let n = unsafe { GetLocaleInfoW(LOCALE_USER_DEFAULT, kind, Some(&mut data)) };
    (n > 0).then(|| String::from_utf16_lossy(&data[..n as usize - 1]))
}

fn set_locale(kind: u32, value: &str) -> Result<()> {
    unsafe { SetLocaleInfoW(LOCALE_USER_DEFAULT, kind, &HSTRING::from(value)) }
}

fn say_locale_changed() {
    let text = w!("intl");
    unsafe {
        let _ = SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(text.as_ptr() as isize));
    }
}

/// Готовые форматы: запись Windows и пример.
fn formats(knob: Knob) -> Option<(u32, Vec<(String, String)>)> {
    static OWN: Mutex<Vec<(u32, String)>> = Mutex::new(Vec::new());
    let (kind, list): (u32, &[(&str, &str)]) = match knob {
        Knob::DateFormat => (
            LOCALE_SSHORTDATE,
            &[
                ("dd.MM.yyyy", "31.12.2026"),
                ("dd/MM/yyyy", "31/12/2026"),
                ("yyyy-MM-dd", "2026-12-31"),
                ("M/d/yyyy", "12/31/2026"),
            ],
        ),
        Knob::TimeFormat => (LOCALE_SSHORTTIME, &[("HH:mm", "09:05"), ("H:mm", "9:05"), ("h:mm tt", "9:05 AM")]),
        Knob::Decimal => (LOCALE_SDECIMAL, &[(",", "3,14"), (".", "3.14")]),
        _ => return None,
    };
    let mut all: Vec<(String, String)> = list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    if !own.iter().any(|o| o.0 == kind) {
        own.push((kind, locale(kind)?));
    }
    // Прежний формат человека остаётся в списке.
    let was = own.iter().filter(|o| o.0 == kind && !list.iter().any(|l| l.0 == o.1));
    all.extend(was.map(|o| (o.1.clone(), o.1.clone())));
    Some((kind, all))
}

const ZONES: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Time Zones";

fn clock_key(second: bool) -> String {
    format!("Control Panel\\TimeDate\\AdditionalClocks\\{}", 1 + i32::from(second))
}

/// Имя в реестре и имя для человека, с запада на восток.
fn zones() -> Vec<(String, String)> {
    let mut all: Vec<(i32, String, String)> = subkeys(HKEY_LOCAL_MACHINE, ZONES)
        .into_iter()
        .filter_map(|id| {
            let key = format!("{ZONES}\\{id}");
            let text = |name| read(HKEY_LOCAL_MACHINE, &key, name).map(|t| translated(&t));
            let name = text("MUI_Display").filter(|n| !n.starts_with('@')).or_else(|| text("Display"))?;
            // «(UTC+02:00) Кишинёв»: сдвиг стоит прямо в имени.
            let shift = name.strip_prefix("(UTC").and_then(|t| t.split_once(')')).map_or("", |t| t.0);
            let (h, m) = shift.trim_start_matches(['+', '-']).split_once(':').unwrap_or(("0", "0"));
            let minutes = h.parse::<i32>().unwrap_or(0) * 60 + m.parse::<i32>().unwrap_or(0);
            Some((if shift.starts_with('-') { -minutes } else { minutes }, id, name))
        })
        .collect();
    all.sort_by(|a, b| (a.0, &a.2).cmp(&(b.0, &b.2)));
    all.into_iter().map(|(_, id, name)| (id, name)).collect()
}

fn set_zone(second: bool, value: i64) -> Result<()> {
    let key = clock_key(second);
    let Some((id, name)) = usize::try_from(value).ok().and_then(|v| zones().into_iter().nth(v)) else {
        // Пояса не было и раньше.
        for name in ["TzRegKeyName", "DisplayName"] {
            let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(&key), &HSTRING::from(name)) };
        }
        return Ok(());
    };
    set_text(&key, "TzRegKeyName", REG_SZ, &id)?;
    // Подпись часов: города из названия пояса.
    set_text(&key, "DisplayName", REG_SZ, name.split_once(") ").map_or(name.as_str(), |n| n.1))
}

fn missing() -> windows::core::Error {
    ERROR_NOT_FOUND.into()
}

pub fn options(knob: Knob) -> Vec<String> {
    match knob {
        Knob::SoundScheme => sound_schemes(&events()).into_iter().map(|s| s.name).collect(),
        Knob::DateFormat | Knob::TimeFormat | Knob::Decimal => {
            formats(knob).into_iter().flat_map(|f| f.1).map(|f| f.1).collect()
        }
        Knob::ClockZone(_) => zones().into_iter().map(|z| z.1).collect(),
        _ => Vec::new(),
    }
}

/// Место в списке, -1: сейчас стоит то, чего в списке нет.
fn place(at: Option<usize>) -> Option<i64> {
    Some(at.map_or(-1, |i| i as i64))
}

pub fn get(knob: Knob) -> Option<i64> {
    if let Some((get, _)) = effect(knob) {
        return system(get).map(|v| i64::from(v != 0));
    }
    if let Some((get, _, size, bit)) = flags(knob) {
        return structure(get, size).ok().map(|d| i64::from(d[1] & bit != 0));
    }
    match knob {
        Knob::DragFull => system(SPI_GETDRAGFULLWINDOWS).map(|v| i64::from(v != 0)),
        Knob::Smoothing => system(SPI_GETFONTSMOOTHING).map(|v| i64::from(v != 0)),
        Knob::ClearType => system(SPI_GETFONTSMOOTHINGTYPE).map(|v| i64::from(v == 2)),
        Knob::ShowSounds => Some(i64::from(unsafe { GetSystemMetrics(SM_SHOWSOUNDS) } != 0)),
        Knob::SoundScheme => {
            let events = events();
            let (now, id, all) = (sounds(&events, ".Current"), current_sounds(), sound_schemes(&events));
            let exact = all.iter().position(|s| s.id == id && s.sounds == now);
            place(exact.or_else(|| all.iter().position(|s| s.sounds == now)))
        }
        Knob::DateFormat | Knob::TimeFormat | Knob::Decimal => {
            let (kind, all) = formats(knob)?;
            let now = locale(kind)?;
            place(all.iter().position(|f| f.0 == now))
        }
        Knob::FirstDay => locale(LOCALE_IFIRSTDAYOFWEEK)?.parse().ok(),
        Knob::Metric => locale(LOCALE_IMEASURE)?.parse().ok(),
        Knob::ClockOn(second) => Some(dword(&clock_key(second), "Enable").unwrap_or(0)),
        Knob::ClockZone(second) => {
            let now = read(HKEY_CURRENT_USER, &clock_key(second), "TzRegKeyName");
            place(zones().iter().position(|z| Some(&z.0) == now.as_ref()))
        }
        _ => None,
    }
}

pub fn set(knob: Knob, value: i64) -> Result<()> {
    if let Some((_, set)) = effect(knob) {
        return set_pointer(set, value);
    }
    if let Some((get, set, size, bit)) = flags(knob) {
        let mut data = structure(get, size)?;
        data[1] = if value != 0 { data[1] | bit } else { data[1] & !bit };
        return unsafe { SystemParametersInfoW(set, size, Some(data.as_mut_ptr().cast()), SAVE) };
    }
    match knob {
        Knob::DragFull => set_number(SPI_SETDRAGFULLWINDOWS, value),
        Knob::Smoothing => set_number(SPI_SETFONTSMOOTHING, value),
        Knob::ClearType => set_pointer(SPI_SETFONTSMOOTHINGTYPE, if value != 0 { 2 } else { 1 }),
        Knob::ShowSounds => set_number(SPI_SETSHOWSOUNDS, value),
        Knob::SoundScheme => {
            let events = events();
            let all = sound_schemes(&events);
            let scheme = all.get(value as usize).ok_or_else(missing)?;
            for (event, sound) in events.iter().zip(&scheme.sounds) {
                set_text(&format!("{event}\\.Current"), "", REG_EXPAND_SZ, sound)?;
            }
            set_text(SCHEMES, "", REG_SZ, &scheme.id)
        }
        Knob::DateFormat | Knob::TimeFormat | Knob::Decimal => {
            let (kind, all) = formats(knob).ok_or_else(missing)?;
            let format = &all.get(value as usize).ok_or_else(missing)?.0;
            set_locale(kind, format)?;
            if knob == Knob::TimeFormat {
                // Часы с секундами должны выглядеть так же.
                set_locale(LOCALE_STIMEFORMAT, &format.replacen("mm", "mm:ss", 1))?;
            }
            say_locale_changed();
            Ok(())
        }
        Knob::FirstDay | Knob::Metric => {
            let kind = if knob == Knob::Metric { LOCALE_IMEASURE } else { LOCALE_IFIRSTDAYOFWEEK };
            set_locale(kind, &value.to_string())?;
            say_locale_changed();
            Ok(())
        }
        Knob::ClockOn(second) => set_dword(&clock_key(second), "Enable", value),
        Knob::ClockZone(second) => set_zone(second, value),
        _ => Err(ERROR_NOT_SUPPORTED.into()),
    }
}
