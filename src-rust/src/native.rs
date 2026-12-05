use std::mem::size_of;
use std::sync::OnceLock;

use windows::core::{s, w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, BOOL, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWCP_ROUND, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, DEVMODEW, ENUM_CURRENT_SETTINGS,
    HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::Media::Audio::{waveInGetDevCapsW, waveInGetNumDevs, WAVEINCAPSW};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
use windows::Win32::System::Threading::{
    CreateMutexW, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, RegisterWindowMessageW, SetForegroundWindow, ShowWindow,
    HWND_BROADCAST, SW_RESTORE, SW_SHOWNORMAL,
};

use crate::types::MonitorInfo;

pub const MOD_NONE: u32 = 0x0000;
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

const MONITORINFOF_PRIMARY_FLAG: u32 = 1;

static SHOWME_MSG_ID: OnceLock<u32> = OnceLock::new();
static JOB_HANDLE: OnceLock<isize> = OnceLock::new();

pub fn showme_message_id() -> u32 {
    *SHOWME_MSG_ID.get_or_init(|| unsafe {
        RegisterWindowMessageW(w!("REWIND_WM_SHOWME"))
    })
}

pub fn ensure_single_instance_or_activate() -> Option<isize> {
    unsafe {
        let mut handle = CreateMutexW(None, true, w!("Global\\Rewind_SingleInstance_App"))
            .unwrap_or(HANDLE::default());
        let mut last_err = GetLastError();

        if handle.is_invalid() || handle.0.is_null() {
            handle = CreateMutexW(None, true, w!("Local\\Rewind_SingleInstance_App"))
                .unwrap_or(HANDLE::default());
            last_err = GetLastError();
        }

        if handle.is_invalid() || handle.0.is_null() {
            // If mutex creation failed altogether, allow running
            return Some(0);
        }

        if last_err == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);

            let msg = showme_message_id();
            if msg != 0 {
                let _ = PostMessageW(HWND_BROADCAST, msg, WPARAM(0), LPARAM(0));
            }

            if let Ok(hwnd) = FindWindowW(None, w!("Rewind")) {
                if !hwnd.0.is_null() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
            }

            return None;
        }

        Some(handle.0 as isize)
    }
}

pub fn parse_hotkey(spec: &str) -> Option<(u32, u32)> {
    let clean = spec.trim().to_ascii_uppercase();
    if clean.is_empty() {
        return None;
    }

    match clean.as_str() {
        "F7" => return Some((MOD_NOREPEAT, 0x76)),
        "F8" => return Some((MOD_NOREPEAT, 0x77)),
        "F9" => return Some((MOD_NOREPEAT, 0x78)),
        "F10" => return Some((MOD_NOREPEAT, 0x79)),
        "F11" => return Some((MOD_NOREPEAT, 0x7A)),
        "F12" => return Some((MOD_NOREPEAT, 0x7B)),
        "ALT+C" | "ALT + C" => return Some((MOD_ALT | MOD_NOREPEAT, 0x43)),
        _ => {}
    }

    let parts: Vec<&str> = clean
        .split(|c| c == '+' || c == ' ')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }

    let mut mods = MOD_NONE;
    let mut key_vk = 0u32;

    for p in parts {
        match p {
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "ALT" => mods |= MOD_ALT,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "WINDOWS" | "SUPER" => mods |= MOD_WIN,
            _ => {
                let parsed_key = if let Some(rest) = p.strip_prefix('F') {
                    if !rest.is_empty() && rest.len() <= 2 {
                        if let Ok(f_num) = rest.parse::<u32>() {
                            if (1..=24).contains(&f_num) {
                                0x70 + (f_num - 1)
                            } else {
                                0
                            }
                        } else {
                            0
                        }
                    } else {
                        0
                    }
                } else if p.len() == 2 && p.starts_with('D') {
                    let b = p.as_bytes()[1];
                    if b.is_ascii_digit() {
                        b as u32
                    } else {
                        0
                    }
                } else if let Some(rest) = p.strip_prefix("NUMPAD") {
                    if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
                        0x60 + (rest.as_bytes()[0] - b'0') as u32
                    } else {
                        0
                    }
                } else {
                    match p {
                        "INSERT" | "INS" => 0x2D,
                        "DELETE" | "DEL" => 0x2E,
                        "HOME" => 0x24,
                        "END" => 0x23,
                        "PAGEUP" | "PGUP" => 0x21,
                        "PAGEDOWN" | "PGDN" => 0x22,
                        "PAUSE" => 0x13,
                        "PRINTSCREEN" | "PRTSC" | "SNAPSHOT" => 0x2C,
                        "SPACE" | "SPACEBAR" => 0x20,
                        "ENTER" | "RETURN" => 0x0D,
                        "TAB" => 0x09,
                        "ESC" | "ESCAPE" => 0x1B,
                        "BACKSPACE" | "BACK" => 0x08,
                        "UP" => 0x26,
                        "DOWN" => 0x28,
                        "LEFT" => 0x25,
                        "RIGHT" => 0x27,
                        "`" | "~" | "OEM3" | "OEMTILDE" => 0xC0,
                        "-" | "OEMMINUS" => 0xBD,
                        "=" | "OEMPLUS" => 0xBB,
                        "[" | "OEMOPENBRACKETS" => 0xDB,
                        "]" | "OEMCLOSEBRACKETS" => 0xDD,
                        ";" | "OEMSEMICOLON" => 0xBA,
                        "'" | "OEMQUOTES" => 0xDE,
                        "," | "OEMCOMMA" => 0xBC,
                        "." | "OEMPERIOD" => 0xBE,
                        "/" | "OEMQUESTION" => 0xBF,
                        "\\" | "OEMPIPE" => 0xDC,
                        _ if p.len() == 1 => {
                            let b = p.as_bytes()[0];
                            if b.is_ascii_uppercase() || b.is_ascii_digit() {
                                b as u32
                            } else {
                                0
                            }
                        }
                        _ => 0,
                    }
                };

                if parsed_key == 0 || key_vk != 0 {
                    return None;
                }
                key_vk = parsed_key;
            }
        }
    }

    if key_vk != 0 {
        Some((mods | MOD_NOREPEAT, key_vk))
    } else {
        None
    }
}

unsafe extern "system" fn monitor_enum_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
    let mut mi_ex = MONITORINFOEXW::default();
    mi_ex.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;

    if GetMonitorInfoW(hmonitor, &mut mi_ex as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool() {
        let rc = mi_ex.monitorInfo.rcMonitor;
        let width = rc.right - rc.left;
        let height = rc.bottom - rc.top;
        let is_primary = (mi_ex.monitorInfo.dwFlags & MONITORINFOF_PRIMARY_FLAG) != 0;

        let len = mi_ex
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(mi_ex.szDevice.len());
        let device_name = String::from_utf16_lossy(&mi_ex.szDevice[..len]);

        let index = list.len() as i32;
        let label = format!("Ekran {} ({}x{})", index + 1, width, height);

        list.push(MonitorInfo {
            index,
            device_name,
            label,
            width,
            height,
            left: rc.left,
            top: rc.top,
            is_primary,
        });
    }
    BOOL(1)
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let ptr = &mut list as *mut Vec<MonitorInfo> as isize;
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(monitor_enum_proc), LPARAM(ptr));
    }
    list
}

pub fn get_monitor_refresh_rate(device_name: Option<&str>) -> i32 {
    unsafe {
        let mut dm = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let wide_dev = device_name
            .filter(|s| !s.is_empty())
            .map(HSTRING::from);
        let pcwstr = match &wide_dev {
            Some(h) => PCWSTR(h.as_ptr()),
            None => PCWSTR::null(),
        };
        if EnumDisplaySettingsW(pcwstr, ENUM_CURRENT_SETTINGS, &mut dm).as_bool() {
            if dm.dmDisplayFrequency > 0 {
                return dm.dmDisplayFrequency as i32;
            }
        }
    }
    60
}

pub fn enumerate_microphones() -> Vec<String> {
    let mut devices = vec!["default".to_string()];
    unsafe {
        let count = waveInGetNumDevs();
        for i in 0..count {
            let mut caps = WAVEINCAPSW::default();
            if waveInGetDevCapsW(i as usize, &mut caps, size_of::<WAVEINCAPSW>() as u32) == 0 {
                let sz_pname = caps.szPname;
                let len = sz_pname
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(sz_pname.len());
                let name = String::from_utf16_lossy(&sz_pname[..len]).trim().to_string();
                if !name.is_empty() && !devices.iter().any(|d| d.eq_ignore_ascii_case(&name)) {
                    devices.push(name);
                }
            }
        }
    }
    devices
}

pub fn apply_win32_preferred_app_mode(is_dark: bool) {
    // uxtheme.dll ordinals 135 (SetPreferredAppMode) and 136 (FlushMenuThemes)
    // ensure native Win32 context menus (e.g. tray right-click menu) honor Rewind's theme.
    // PreferredAppMode: ForceDark = 2, ForceLight = 3.
    type SetPreferredAppModeFn = unsafe extern "system" fn(i32) -> i32;
    type FlushMenuThemesFn = unsafe extern "system" fn();
    static UXTHEME_FNS: OnceLock<(Option<SetPreferredAppModeFn>, Option<FlushMenuThemesFn>)> =
        OnceLock::new();

    unsafe {
        let (set_fn, flush_fn) = *UXTHEME_FNS.get_or_init(|| {
            let Ok(hmod) = LoadLibraryA(s!("uxtheme.dll")) else {
                return (None, None);
            };
            let set_fn = GetProcAddress(hmod, windows::core::PCSTR(135usize as *const u8))
                .map(|p| std::mem::transmute::<_, SetPreferredAppModeFn>(p));
            let flush_fn = GetProcAddress(hmod, windows::core::PCSTR(136usize as *const u8))
                .map(|p| std::mem::transmute::<_, FlushMenuThemesFn>(p));
            (set_fn, flush_fn)
        });
        if let Some(f) = set_fn {
            let _ = f(if is_dark { 2 } else { 3 });
        }
        if let Some(f) = flush_fn {
            f();
        }
    }
}

pub fn apply_dwm_attributes(hwnd: isize, is_dark: bool) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd as *mut core::ffi::c_void);
        let dark_val: i32 = if is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const i32 as *const _,
            size_of::<i32>() as u32,
        );

        let corner_pref: i32 = DWMWCP_ROUND.0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const i32 as *const _,
            size_of::<i32>() as u32,
        );
    }
}

pub fn open_file_default(path: &str) {
    if path.is_empty() {
        return;
    }
    unsafe {
        let file = HSTRING::from(path);
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            &file,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn reveal_in_explorer(path: &str) {
    if path.is_empty() {
        return;
    }
    let normalized = path.replace('/', "\\");
    let args = format!("/select,\"{}\"", normalized);
    unsafe {
        let arg_h = HSTRING::from(args);
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            w!("explorer.exe"),
            &arg_h,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn open_folder(path: &str) {
    if path.is_empty() {
        return;
    }
    let normalized = path.replace('/', "\\");
    let _ = std::fs::create_dir_all(&normalized);
    unsafe {
        let dir_h = HSTRING::from(normalized);
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            &dir_h,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn assign_process_to_job_kill_on_close(raw_handle: isize) {
    if raw_handle == 0 {
        return;
    }
    let job_raw = *JOB_HANDLE.get_or_init(|| unsafe {
        match CreateJobObjectW(None, PCWSTR::null()) {
            Ok(h) if !h.is_invalid() && !h.0.is_null() => {
                let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let _ = SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                h.0 as isize
            }
            _ => 0,
        }
    });

    if job_raw != 0 {
        unsafe {
            let job = HANDLE(job_raw as *mut core::ffi::c_void);
            let proc = HANDLE(raw_handle as *mut core::ffi::c_void);
            let _ = AssignProcessToJobObject(job, proc);
        }
    }
}

#[allow(dead_code)]
pub fn set_process_below_normal(raw_handle: isize) {
    if raw_handle == 0 {
        return;
    }
    unsafe {
        let proc = HANDLE(raw_handle as *mut core::ffi::c_void);
        let _ = SetPriorityClass(proc, BELOW_NORMAL_PRIORITY_CLASS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_parsing_matches_native_methods() {
        assert_eq!(parse_hotkey("F8"), Some((MOD_NOREPEAT, 0x77)));
        assert_eq!(parse_hotkey("f7"), Some((MOD_NOREPEAT, 0x76)));
        assert_eq!(parse_hotkey("F24"), Some((MOD_NOREPEAT, 0x87)));
        assert_eq!(parse_hotkey("Alt+C"), Some((MOD_ALT | MOD_NOREPEAT, 0x43)));
        assert_eq!(
            parse_hotkey("Ctrl+Shift+S"),
            Some((MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, b'S' as u32))
        );
        assert_eq!(
            parse_hotkey("Win+Space"),
            Some((MOD_WIN | MOD_NOREPEAT, 0x20))
        );
        assert_eq!(parse_hotkey("Numpad5"), Some((MOD_NOREPEAT, 0x65)));
        assert_eq!(parse_hotkey("PageUp"), Some((MOD_NOREPEAT, 0x21)));
        assert_eq!(parse_hotkey("PageDown"), Some((MOD_NOREPEAT, 0x22)));
        assert_eq!(parse_hotkey(""), None);
        assert_eq!(parse_hotkey("Ctrl+"), None);
    }
}
