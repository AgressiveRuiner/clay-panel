//! Список установленных программ из реестра, как его собирает «Программы и компоненты».

use std::path::Path;

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Time::FileTimeToSystemTime;
use windows::Win32::UI::Shell::SHDefExtractIconW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PWSTR};

use crate::programs::{self, Picture, Program};

const PLACES: [(HKEY, &str, &str); 3] = [
    (HKEY_LOCAL_MACHINE, "pc", "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
    (HKEY_LOCAL_MACHINE, "pc32", "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
    (HKEY_CURRENT_USER, "user", "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
];

/// Строка, пути вроде %ProgramFiles% уже подставлены.
fn text(root: HKEY, key: &str, value: &str) -> Option<String> {
    let mut data = vec![0u16; 4096];
    let mut size = (data.len() * 2) as u32;
    let (key, value) = (HSTRING::from(key), HSTRING::from(value));
    let buffer = Some(data.as_mut_ptr().cast());
    unsafe { RegGetValueW(root, &key, &value, RRF_RT_REG_SZ, None, buffer, Some(&mut size)) }.ok().ok()?;
    let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
    let text = String::from_utf16_lossy(&data[..end]).trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn number(root: HKEY, key: &str, value: &str) -> Option<u32> {
    let (mut data, mut size) = (0u32, 4u32);
    let (key, value) = (HSTRING::from(key), HSTRING::from(value));
    let buffer = Some((&raw mut data).cast());
    let done = unsafe { RegGetValueW(root, &key, &value, RRF_RT_REG_DWORD, None, buffer, Some(&mut size)) };
    done.is_ok().then_some(data)
}

fn day(time: FILETIME) -> Option<(u16, u8, u8)> {
    let mut date = SYSTEMTIME::default();
    unsafe { FileTimeToSystemTime(&time, &mut date) }.ok()?;
    Some((date.wYear, date.wMonth as u8, date.wDay as u8))
}

fn program(root: HKEY, place: &str, path: &str, id: &str, written: FILETIME) -> Option<Program> {
    let key = format!("{path}\\{id}");
    let text = |value| text(root, &key, value);
    let flag = |value| number(root, &key, value) == Some(1);
    let name = text("DisplayName")?;
    // Части других программ и обновления Windows показывает в других местах.
    let update = text("ReleaseType").is_some_and(|t| t.contains("Update") || t == "Hotfix");
    if flag("SystemComponent") || update || text("ParentKeyName").is_some() {
        return None;
    }
    let product = flag("WindowsInstaller") && programs::is_product(id);
    let msi = |key: &str| Some(format!("msiexec.exe /{key}{id}"));
    let remove = if product { msi("x") } else { text("UninstallString") };
    if remove.is_none() && !product {
        return None;
    }
    let icon = text("DisplayIcon").or_else(|| {
        let key = format!("Installer\\Products\\{}", programs::packed(id)?);
        self::text(HKEY_CLASSES_ROOT, &key, "ProductIcon")
    });
    // Без своего значка подойдёт значок удалителя: у Discord и многих других он тот же.
    let icon = icon.or_else(|| {
        let file = command(remove.as_deref().filter(|_| !product)?).0;
        Path::new(&file).is_file().then_some(file)
    });
    Some(Program {
        id: format!("{place}\\{id}"),
        name,
        publisher: text("Publisher").unwrap_or_default(),
        version: text("DisplayVersion").unwrap_or_default(),
        date: text("InstallDate").and_then(|d| programs::parse_date(&d)).or_else(|| day(written)),
        size: number(root, &key, "EstimatedSize").filter(|s| *s > 0).map(u64::from),
        icon: icon.unwrap_or_default(),
        remove: remove.filter(|_| !flag("NoRemove")),
        change: if product { msi("i") } else { text("ModifyPath") }.filter(|_| !flag("NoModify")),
        repair: if product { msi("f") } else { None }.filter(|_| !flag("NoRepair")),
    })
}

pub fn list() -> Vec<Program> {
    let mut all: Vec<Program> = Vec::new();
    for (root, place, path) in PLACES {
        let mut key = HKEY::default();
        if unsafe { RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut key) }.is_err() {
            continue;
        }
        for index in 0.. {
            let mut id = [0u16; 256];
            let mut size = id.len() as u32;
            let mut written = FILETIME::default();
            let name = Some(PWSTR(id.as_mut_ptr()));
            let next = unsafe { RegEnumKeyExW(key, index, name, &mut size, None, None, None, Some(&mut written)) };
            if next.is_err() {
                break;
            }
            let id = String::from_utf16_lossy(&id[..size as usize]);
            if let Some(new) = program(root, place, path, &id, written) {
                // Некоторые записывают себя в обе ветки сразу.
                if !all.iter().any(|p| (&p.name, &p.version, &p.remove) == (&new.name, &new.version, &new.remove)) {
                    all.push(new);
                }
            }
        }
        let _ = unsafe { RegCloseKey(key) };
    }
    all
}

/// Файл и аргументы команды программы.
pub fn command(line: &str) -> (String, String) {
    programs::split(line, |f| f.contains(['\\', '/']) && Path::new(f).is_file())
}

/// Существует ли то, что запустит команда: для проверки без запуска.
pub fn runnable(line: &str) -> bool {
    let (file, _) = command(line);
    Path::new(&file).is_file() || super::system_file(&file).is_file()
}

pub fn picture(program: &Program) -> Option<Picture> {
    if program.icon.is_empty() {
        return None;
    }
    let (file, index) = programs::split_icon(&program.icon);
    let mut icon = HICON::default();
    unsafe {
        let done = SHDefExtractIconW(&HSTRING::from(file), index, 0, Some(&mut icon), None, 48);
        // S_FALSE: такого значка в файле нет.
        if done != S_OK || icon.is_invalid() {
            return None;
        }
        let points = pixels(icon);
        let _ = DestroyIcon(icon);
        let (side, rgba) = points?;
        Some(Picture { id: program.id.clone(), side, rgba })
    }
}

unsafe fn pixels(icon: HICON) -> Option<(usize, Vec<u8>)> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let mut color = BITMAP::default();
        let size = size_of::<BITMAP>() as i32;
        let known = GetObjectW(info.hbmColor.into(), size, Some((&raw mut color).cast())) != 0;
        let side = color.bmWidth;
        let mut result = None;
        if known && side > 0 && side <= 256 && side == color.bmHeight {
            let mut points = bits(info.hbmColor, side);
            // У старых значков прозрачность лежит отдельно.
            if points.iter().skip(3).step_by(4).all(|a| *a == 0) {
                let mask = bits(info.hbmMask, side);
                for (point, mask) in points.as_chunks_mut::<4>().0.iter_mut().zip(mask.as_chunks::<4>().0) {
                    point[3] = if mask[0] == 0 { 255 } else { 0 };
                }
            }
            for point in points.as_chunks_mut::<4>().0 {
                point.swap(0, 2);
            }
            result = Some((side as usize, points));
        }
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        result
    }
}

/// Точки BGRA сверху вниз.
unsafe fn bits(bitmap: HBITMAP, side: i32) -> Vec<u8> {
    let mut points = vec![0u8; (side * side * 4) as usize];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let screen = GetDC(None);
        GetDIBits(screen, bitmap, 0, side as u32, Some(points.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, screen);
    }
    points
}
