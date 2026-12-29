//! Службы, сетевые подключения и сохранённые пароли: чтение и действия.

use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::NetworkManagement::Ndis::*;
use windows::Win32::Networking::WinSock::*;
use windows::Win32::Security::Credentials::*;
use windows::Win32::System::Services::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

use crate::i18n::tr;
use crate::pages::Own;
use crate::things::*;

pub fn list(page: Own) -> Vec<Thing> {
    let mut all = match page {
        Own::Services => services(),
        Own::Network => adapters(),
        Own::Passwords => passwords(),
        _ => Vec::new(),
    };
    all.sort_by_cached_key(|t| (page == Own::Network && !t.on, t.name.to_lowercase()));
    all
}

pub fn act(page: Own, id: &str, key: &str) -> Result<()> {
    match page {
        Own::Services => {
            let args = match key {
                "start" | "stop" => format!("{key} {}", quoted(id)?),
                _ => format!("config {} start= {key}", quoted(id)?),
            };
            elevated("sc.exe", &args)
        }
        Own::Network => elevated("netsh.exe", &format!("interface set interface name={} admin={key}d", quoted(id)?)),
        Own::Passwords => {
            let (kind, name) = id.split_once('|').ok_or(windows::core::Error::from(ERROR_INVALID_PARAMETER))?;
            unsafe { CredDeleteW(&HSTRING::from(name), CRED_TYPE(kind.parse().unwrap_or(0)), None) }
        }
        _ => Err(ERROR_NOT_SUPPORTED.into()),
    }
}

/// Имя в кавычках. Кавычка внутри имени превратила бы остаток в отдельные аргументы.
fn quoted(name: &str) -> Result<String> {
    if name.contains('"') || name.ends_with('\\') {
        return Err(ERROR_INVALID_NAME.into());
    }
    Ok(format!("\"{name}\""))
}

/// Команда Windows с правами администратора. Ждём конца, чтобы знать, вышло ли.
fn elevated(exe: &str, args: &str) -> Result<()> {
    let file: HSTRING = super::system_file(exe).as_os_str().into();
    let args = HSTRING::from(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info)?;
        WaitForSingleObject(info.hProcess, 60_000);
        let mut code = 0;
        let done = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        done?;
        // sc.exe возвращает код ошибки Windows.
        if code == 0 { Ok(()) } else { Err(windows::core::Error::from_hresult(WIN32_ERROR(code).to_hresult())) }
    }
}

unsafe fn string(text: PWSTR) -> String {
    if text.is_null() { String::new() } else { unsafe { text.to_string() }.unwrap_or_default() }
}

/// Буфер, выровненный под структуры Windows.
fn buffer(bytes: u32) -> Vec<u64> {
    vec![0; bytes as usize / 8 + 1]
}

fn services() -> Vec<Thing> {
    let mut out = Vec::new();
    unsafe {
        let Ok(manager) = OpenSCManagerW(None, None, SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE) else {
            return out;
        };
        let (mut need, mut count) = (0, 0);
        let mut ask = |data: Option<&mut [u8]>, count: &mut u32| {
            EnumServicesStatusExW(
                manager,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                data,
                &mut need,
                count,
                None,
                None,
            )
            .map_err(|_| need)
        };
        let size = ask(None, &mut count).err().unwrap_or(0) + 4096;
        let mut data = buffer(size);
        let bytes = std::slice::from_raw_parts_mut(data.as_mut_ptr().cast::<u8>(), data.len() * 8);
        if ask(Some(bytes), &mut count).is_ok() {
            let all = std::slice::from_raw_parts(data.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), count as usize);
            out = all.iter().map(|s| service(manager, s)).collect();
        }
        let _ = CloseServiceHandle(manager);
    }
    out
}

unsafe fn service(manager: SC_HANDLE, item: &ENUM_SERVICE_STATUS_PROCESSW) -> Thing {
    unsafe {
        let id = string(item.lpServiceName);
        let state = item.ServiceStatusProcess.dwCurrentState;
        let (mut start, mut note) = (None, String::new());
        if let Ok(handle) = OpenServiceW(manager, &HSTRING::from(&id), SERVICE_QUERY_CONFIG) {
            let mut need = 0;
            let mut data = buffer(8192);
            let config = data.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
            if QueryServiceConfigW(handle, Some(config), 8192, &mut need).is_ok() {
                start = Some((*config).dwStartType);
            }
            let bytes = std::slice::from_raw_parts_mut(data.as_mut_ptr().cast::<u8>(), 8192);
            if QueryServiceConfig2W(handle, SERVICE_CONFIG_DESCRIPTION, Some(bytes), &mut need).is_ok() {
                note = string((*data.as_ptr().cast::<SERVICE_DESCRIPTIONW>()).lpDescription);
            }
            let _ = CloseServiceHandle(handle);
        }
        let on = state != SERVICE_STOPPED;
        let begins = match start {
            Some(SERVICE_AUTO_START) => AUTO,
            Some(SERVICE_DEMAND_START) => MANUAL,
            Some(SERVICE_DISABLED) => NEVER,
            _ => ("", "", ""),
        };
        let mut acts = Vec::new();
        if on && item.ServiceStatusProcess.dwControlsAccepted & SERVICE_ACCEPT_STOP != 0 {
            acts.push(STOP);
        } else if !on && start != Some(SERVICE_DISABLED) {
            acts.push(START);
        }
        if start.is_some() {
            let set =
                [(SERVICE_AUTO_START, SET_AUTO), (SERVICE_DEMAND_START, SET_MANUAL), (SERVICE_DISABLED, SET_NEVER)];
            acts.extend(set.into_iter().filter(|s| Some(s.0) != start).map(|s| s.1));
        }
        Thing {
            name: string(item.lpDisplayName),
            note,
            state: tr(if on {
                RUNS
            } else if start == Some(SERVICE_DISABLED) {
                NEVER
            } else {
                STOPPED
            })
            .into(),
            on,
            details: vec![(STARTS, tr(begins).into()), (("Имя", "Name", "Nume"), id.clone())],
            acts,
            id,
        }
    }
}

struct Address {
    index: u32,
    ip: Vec<String>,
    gate: Vec<String>,
    dns: Vec<String>,
}

unsafe fn ip(address: SOCKET_ADDRESS) -> Option<String> {
    unsafe {
        let sa = address.lpSockaddr;
        match (*sa).sa_family {
            AF_INET => {
                let v4 = &*sa.cast::<SOCKADDR_IN>();
                Some(std::net::Ipv4Addr::from(v4.sin_addr.S_un.S_addr.to_ne_bytes()).to_string())
            }
            AF_INET6 => {
                let v6 = &*sa.cast::<SOCKADDR_IN6>();
                let ip = std::net::Ipv6Addr::from(v6.sin6_addr.u.Byte);
                // Служебные адреса внутри сети человеку не нужны.
                (!ip.is_unicast_link_local() && ip.segments()[0] != 0xfec0).then(|| ip.to_string())
            }
            _ => None,
        }
    }
}

fn addresses() -> Vec<Address> {
    let mut out = Vec::new();
    unsafe {
        let mut size = 65_536u32;
        let mut data = buffer(size);
        for _ in 0..3 {
            let first = data.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
            let done =
                GetAdaptersAddresses(AF_UNSPEC.0.into(), GAA_FLAG_INCLUDE_GATEWAYS, None, Some(first), &mut size);
            if done == ERROR_BUFFER_OVERFLOW.0 {
                data = buffer(size);
                continue;
            }
            if done != 0 {
                break;
            }
            let mut next: *const IP_ADAPTER_ADDRESSES_LH = first;
            while let Some(a) = next.as_ref() {
                let mut new = Address { index: a.Anonymous1.Anonymous.IfIndex, ip: vec![], gate: vec![], dns: vec![] };
                let mut item = a.FirstUnicastAddress;
                while let Some(i) = item.as_ref() {
                    new.ip.extend(ip(i.Address));
                    item = i.Next;
                }
                let mut item = a.FirstGatewayAddress;
                while let Some(i) = item.as_ref() {
                    new.gate.extend(ip(i.Address));
                    item = i.Next;
                }
                let mut item = a.FirstDnsServerAddress;
                while let Some(i) = item.as_ref() {
                    new.dns.extend(ip(i.Address));
                    item = i.Next;
                }
                out.push(new);
                next = a.Next;
            }
            break;
        }
    }
    out
}

fn wide(text: &[u16]) -> String {
    String::from_utf16_lossy(&text[..text.iter().position(|c| *c == 0).unwrap_or(text.len())])
}

fn adapters() -> Vec<Thing> {
    let addresses = addresses();
    let mut out = Vec::new();
    unsafe {
        let mut table = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() {
            return out;
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        for row in rows {
            // Бит 0: настоящее устройство, бит 1: фильтр поверх него.
            let flags = row.InterfaceAndOperStatusFlags._bitfield;
            let known = addresses.iter().find(|a| a.index == row.InterfaceIndex);
            let loopback = row.Type == 24;
            if flags & 2 != 0 || loopback || (flags & 1 == 0 && known.is_none_or(|a| a.ip.is_empty())) {
                continue;
            }
            let name = wide(&row.Alias);
            let enabled = row.AdminStatus == NET_IF_ADMIN_STATUS_UP;
            let on = enabled && row.OperStatus == IfOperStatusUp;
            let state = if on {
                ("Подключено", "Connected", "Conectat")
            } else if enabled {
                ("Нет связи", "Not connected", "Fără conexiune")
            } else {
                ("Отключено", "Disabled", "Dezactivat")
            };
            let join = |f: fn(&Address) -> &Vec<String>| known.map(|a| f(a).join(", ")).unwrap_or_default();
            let mac: Vec<String> = row.PhysicalAddress[..(row.PhysicalAddressLength as usize).min(32)]
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect();
            let fast = row.ReceiveLinkSpeed > 0 && row.ReceiveLinkSpeed < u64::MAX;
            out.push(Thing {
                id: name.clone(),
                name,
                note: wide(&row.Description),
                state: tr(state).into(),
                on,
                details: vec![
                    (("Адрес", "Address", "Adresă"), join(|a| &a.ip)),
                    (("Шлюз", "Gateway", "Gateway"), join(|a| &a.gate)),
                    (("DNS", "DNS", "DNS"), join(|a| &a.dns)),
                    (
                        ("Скорость", "Speed", "Viteză"),
                        if on && fast { speed(row.ReceiveLinkSpeed) } else { String::new() },
                    ),
                    (("MAC", "MAC", "MAC"), mac.join("-")),
                ],
                acts: vec![if enabled { LINK_OFF } else { LINK_ON }],
            });
        }
        FreeMibTable(table.cast());
    }
    out
}

/// Только названия и имена пользователей: сами пароли программа не читает.
fn passwords() -> Vec<Thing> {
    let mut out = Vec::new();
    unsafe {
        let (mut count, mut list) = (0, std::ptr::null_mut());
        if CredEnumerateW(None, None, &mut count, &mut list).is_err() {
            return out;
        }
        for item in std::slice::from_raw_parts(list, count as usize) {
            let c = &**item;
            let target = string(c.TargetName);
            let kind = if c.Type == CRED_TYPE_GENERIC {
                ("Программа", "Program", "Program")
            } else {
                ("Windows", "Windows", "Windows")
            };
            out.push(Thing {
                id: format!("{}|{target}", c.Type.0),
                name: target,
                note: string(c.UserName),
                state: tr(kind).into(),
                acts: vec![FORGET],
                ..Default::default()
            });
        }
        CredFree(list.cast());
    }
    out
}
