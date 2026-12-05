use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use windows::core::{w, Interface, GUID, HSTRING, PCWSTR, PROPVARIANT};
use windows::Win32::Foundation::{BOOL, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READWRITE,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE,
    KEY_WRITE, REG_BINARY, REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, PROPERTYKEY};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_LocalAppData, FOLDERID_Programs,
    FOLDERID_Startup, FOLDERID_Videos, SHChangeNotify, SHGetKnownFolderPath, IShellLinkW,
    ShellLink, KF_FLAG_DEFAULT, SHCNE_ASSOCCHANGED, SHCNE_UPDATEDIR, SHCNF_IDLIST, SHCNF_PATHW,
};

use crate::native;
use crate::types::AppSettings;

static CONFIG_LOCK: Mutex<()> = Mutex::new(());
static CACHED_CONFIG_PATH: OnceLock<PathBuf> = OnceLock::new();

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_APPROVED_RUN_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
const APP_NAME: &str = "Rewind";
const OLD_APP_NAMES: &[&str] = &["Flashback", "ClipFlow"];

const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
    pid: 5,
};

fn known_folder_path(folder_id: &GUID) -> Option<PathBuf> {
    unsafe {
        if let Ok(pwstr) = SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None) {
            if !pwstr.0.is_null() {
                let s = pwstr.to_string().ok();
                CoTaskMemFree(Some(pwstr.0 as *const _));
                if let Some(path_str) = s {
                    if !path_str.is_empty() {
                        return Some(PathBuf::from(path_str));
                    }
                }
            }
        }
    }
    None
}

pub fn local_app_data_dir() -> PathBuf {
    if let Some(p) = known_folder_path(&FOLDERID_LocalAppData) {
        return p;
    }
    if let Ok(v) = std::env::var("LOCALAPPDATA") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    std::env::temp_dir()
}

pub fn documents_dir() -> PathBuf {
    if let Some(p) = known_folder_path(&FOLDERID_Documents) {
        return p;
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        if !home.is_empty() {
            return PathBuf::from(home).join("Documents");
        }
    }
    local_app_data_dir()
}

pub fn default_clips_folder() -> PathBuf {
    let videos = known_folder_path(&FOLDERID_Videos).unwrap_or_else(|| {
        let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join("Videos")
    });
    let dir = videos.join("Rewind");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn exe_path() -> PathBuf {
    let raw = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("Rewind.exe"));
    strip_extended_path_prefix(&raw)
}

fn strip_extended_path_prefix(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix("\\\\?\\UNC\\") {
        PathBuf::from(format!("\\\\{}", rest))
    } else if let Some(rest) = s.strip_prefix("\\\\?\\") {
        PathBuf::from(rest)
    } else {
        p.to_path_buf()
    }
}

pub fn exe_dir() -> PathBuf {
    exe_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let test_file = dir.join(format!(".write_test_{}_{}", std::process::id(), nonce));
    if fs::write(&test_file, b"1").is_ok() {
        let _ = fs::remove_file(&test_file);
        true
    } else {
        false
    }
}

fn get_config_path() -> PathBuf {
    CACHED_CONFIG_PATH
        .get_or_init(|| {
            let docs_dir = documents_dir().join("Rewind");
            if is_dir_writable(&docs_dir) {
                return docs_dir.join("rewind_settings.json");
            }

            let app_data_dir = local_app_data_dir().join("Rewind");
            let _ = fs::create_dir_all(&app_data_dir);
            app_data_dir.join("rewind_settings.json")
        })
        .clone()
}

pub fn gdrive_state_path() -> PathBuf {
    get_config_path().with_file_name("gdrive_state.json")
}

fn validate_hotkey_or_default(hotkey: &str, default_hotkey: &str) -> String {
    let trimmed = hotkey.trim();
    if trimmed.is_empty() || native::parse_hotkey(trimmed).is_none() {
        return default_hotkey.to_string();
    }
    trimmed.to_string()
}

fn normalize_and_validate_settings(s: &mut AppSettings) {
    if s.system_volume_percent < 0 || s.system_volume_percent > 1000 {
        s.system_volume_percent = 100;
    }
    if s.mic_volume_percent < 0 || s.mic_volume_percent > 1000 {
        s.mic_volume_percent = 100;
    }
    if s.selected_mic_id.is_empty() {
        s.selected_mic_id = "default".to_string();
    }
    if s.selected_display_index < 0 {
        s.selected_display_index = 0;
    }
    if s.theme.is_empty() {
        s.theme = "Dark".to_string();
    }
    if s.sound_preset.is_empty() {
        s.sound_preset = "Default".to_string();
    }
    if s.performance_profile.is_empty() {
        s.performance_profile = "Balanced".to_string();
    }
    if s.clip_duration < 5 || s.clip_duration > 600 {
        s.clip_duration = 30;
    }
    if s.fps < 15 || s.fps > 360 {
        s.fps = 60;
    }
    if s.bitrate.is_empty() {
        s.bitrate = "12M".to_string();
    }
    s.hotkey = validate_hotkey_or_default(&s.hotkey, "F8");
    s.secondary_hotkey = validate_hotkey_or_default(&s.secondary_hotkey, "F7");
    if s.secondary_hotkey.eq_ignore_ascii_case(&s.hotkey) {
        s.secondary_hotkey = if s.hotkey.eq_ignore_ascii_case("F7") {
            "F8".to_string()
        } else {
            "F7".to_string()
        };
    }
    if s.secondary_clip_duration < 5 || s.secondary_clip_duration > 600 {
        s.secondary_clip_duration = 120;
    }
    if s.max_storage_limit_gb <= 0 {
        s.max_storage_limit_gb = 25;
    }
    if s.language.is_empty() {
        s.language = "pl".to_string();
    }
    if s.capture_engine.is_empty() {
        s.capture_engine = "DirectX".to_string();
    }
    if s.gdrive_sync_mode.eq_ignore_ascii_case("Auto") {
        s.gdrive_sync_mode = "Auto".to_string();
    } else {
        s.gdrive_sync_mode = "Manual".to_string();
    }
    if s.gdrive_folder_name.trim().is_empty() {
        s.gdrive_folder_name = "Rewind Clips".to_string();
    } else {
        s.gdrive_folder_name = s.gdrive_folder_name.trim().to_string();
    }

    s.auto_start = is_autostart_enabled();

    if s.clips_folder.trim().is_empty() {
        s.clips_folder = default_clips_folder().to_string_lossy().to_string();
    }
    let _ = fs::create_dir_all(&s.clips_folder);
}

fn save_settings_unlocked(s: &mut AppSettings) {
    s.hotkey = validate_hotkey_or_default(&s.hotkey, "F8");
    s.secondary_hotkey = validate_hotkey_or_default(&s.secondary_hotkey, "F7");
    if s.secondary_hotkey.eq_ignore_ascii_case(&s.hotkey) {
        s.secondary_hotkey = if s.hotkey.eq_ignore_ascii_case("F7") {
            "F8".to_string()
        } else {
            "F7".to_string()
        };
    }

    let path = get_config_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }

    if let Ok(json) = serde_json::to_string_pretty(s) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_path = path.with_file_name(format!(
            "rewind_settings.json.tmp.{}.{}",
            std::process::id(),
            nonce
        ));
        if fs::write(&tmp_path, json.as_bytes()).is_ok() {
            if fs::rename(&tmp_path, &path).is_err() {
                let _ = fs::copy(&tmp_path, &path);
                let _ = fs::remove_file(&tmp_path);
            }
        } else {
            let _ = fs::remove_file(&tmp_path);
        }
    }
}

pub fn load_settings() -> AppSettings {
    let _guard = CONFIG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = get_config_path();

    if !path.exists() {
        let base_dir = exe_dir();
        let app_data = local_app_data_dir();
        let legacy_candidates = [
            base_dir.join("rewind_settings.json"),
            app_data.join("Rewind").join("rewind_settings.json"),
            base_dir.join("flashback_settings.json"),
            base_dir.join("clipflow_settings.json"),
            app_data.join("Flashback").join("flashback_settings.json"),
            app_data.join("ClipFlow").join("clipflow_settings.json"),
        ];
        for old in legacy_candidates {
            if old.exists() {
                if let Some(dir) = path.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                if fs::copy(&old, &path).is_ok() {
                    break;
                }
            }
        }
    }

    if path.exists() {
        if let Ok(raw) = fs::read_to_string(&path) {
            let clean = raw.trim_start_matches('\u{feff}');
            if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(clean) {
                let saved_auto_start = parsed.auto_start;
                let has_legacy_run = has_legacy_autostart_entry();
                let mut repaired = false;
                if saved_auto_start && !is_startup_approved_disabled() {
                    if !is_autostart_enabled() || run_entry_needs_autostart_arg_upgrade() {
                        repaired = set_autostart(true);
                    } else if has_legacy_run {
                        cleanup_legacy_autostart_entries();
                    }
                } else if !saved_auto_start && has_legacy_run {
                    cleanup_legacy_autostart_entries();
                }
                normalize_and_validate_settings(&mut parsed);
                if repaired || saved_auto_start != parsed.auto_start {
                    save_settings_unlocked(&mut parsed);
                }
                return parsed;
            }
        }
    }

    let mut def = AppSettings::default();
    def.clips_folder = default_clips_folder().to_string_lossy().to_string();
    def.auto_start = is_autostart_enabled();
    save_settings_unlocked(&mut def);
    def
}

pub fn save_settings(s: &mut AppSettings) {
    let _guard = CONFIG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    save_settings_unlocked(s);
}

fn reg_query_value_exists(hkey: HKEY, name: &str) -> bool {
    let name_h = HSTRING::from(name);
    unsafe { RegQueryValueExW(hkey, &name_h, None, None, None, None).is_ok() }
}

fn reg_query_string(hkey: HKEY, name: &str) -> Option<String> {
    let name_h = HSTRING::from(name);
    let mut reg_type = REG_VALUE_TYPE::default();
    let mut byte_len: u32 = 0;
    unsafe {
        if RegQueryValueExW(
            hkey,
            &name_h,
            None,
            Some(&mut reg_type),
            None,
            Some(&mut byte_len),
        )
        .is_err()
            || byte_len < 2
        {
            return None;
        }
        let u16_len = (byte_len as usize).div_ceil(2);
        let mut buf = vec![0u16; u16_len];
        let mut actual_len = (buf.len() * 2) as u32;
        if RegQueryValueExW(
            hkey,
            &name_h,
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut actual_len),
        )
        .is_err()
        {
            return None;
        }
        let chars_len = (actual_len as usize / 2).min(buf.len());
        let end = buf[..chars_len]
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(chars_len);
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

fn reg_query_binary(hkey: HKEY, name: &str) -> Option<Vec<u8>> {
    let name_h = HSTRING::from(name);
    let mut reg_type = REG_VALUE_TYPE::default();
    let mut byte_len: u32 = 0;
    unsafe {
        if RegQueryValueExW(
            hkey,
            &name_h,
            None,
            Some(&mut reg_type),
            None,
            Some(&mut byte_len),
        )
        .is_err()
            || byte_len == 0
        {
            return None;
        }
        let mut buf = vec![0u8; byte_len as usize];
        let mut actual_len = byte_len;
        if RegQueryValueExW(
            hkey,
            &name_h,
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr()),
            Some(&mut actual_len),
        )
        .is_err()
        {
            return None;
        }
        buf.truncate(actual_len as usize);
        Some(buf)
    }
}

fn extract_exe_from_run_cmd(cmd: &str) -> Option<PathBuf> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let raw_exe = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else if let Some(idx) = trimmed.to_ascii_lowercase().find(".exe") {
        &trimmed[..idx + 4]
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    let clean = raw_exe.trim();
    if clean.is_empty() {
        None
    } else {
        Some(strip_extended_path_prefix(Path::new(clean)))
    }
}

fn is_startup_approved_byte_enabled(bytes: &[u8]) -> bool {
    // Windows Task Manager StartupApproved\Run: 0x02 / 0x06 (even) = enabled, odd (0x03/0x01) = disabled
    bytes.first().map(|&b| (b & 1) == 0).unwrap_or(true)
}

fn is_startup_approved_disabled() -> bool {
    unsafe {
        let subkey = HSTRING::from(STARTUP_APPROVED_RUN_KEY);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let disabled = reg_query_binary(hkey, APP_NAME)
            .map(|b| !is_startup_approved_byte_enabled(&b))
            .unwrap_or(false);
        let _ = RegCloseKey(hkey);
        disabled
    }
}

fn has_legacy_autostart_entry() -> bool {
    unsafe {
        let subkey = HSTRING::from(RUN_KEY);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut found = false;
        for old in OLD_APP_NAMES {
            if reg_query_value_exists(hkey, old) {
                found = true;
                break;
            }
        }
        let _ = RegCloseKey(hkey);
        found
    }
}

fn cleanup_legacy_autostart_entries() {
    unsafe {
        let run_subkey = HSTRING::from(RUN_KEY);
        let mut hkey_run = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &run_subkey, 0, KEY_SET_VALUE, &mut hkey_run).is_ok() {
            for old in OLD_APP_NAMES {
                let old_h = HSTRING::from(*old);
                let _ = RegDeleteValueW(hkey_run, &old_h);
            }
            let _ = RegCloseKey(hkey_run);
        }

        let sa_subkey = HSTRING::from(STARTUP_APPROVED_RUN_KEY);
        let mut hkey_sa = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &sa_subkey, 0, KEY_SET_VALUE, &mut hkey_sa).is_ok() {
            for old in OLD_APP_NAMES {
                let old_h = HSTRING::from(*old);
                let _ = RegDeleteValueW(hkey_sa, &old_h);
            }
            let _ = RegCloseKey(hkey_sa);
        }
    }
}

fn normalize_path_cmp(p: &Path) -> String {
    strip_extended_path_prefix(p)
        .to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase()
}

fn run_entry_needs_autostart_arg_upgrade() -> bool {
    unsafe {
        let subkey = HSTRING::from(RUN_KEY);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let needs_upgrade = reg_query_string(hkey, APP_NAME)
            .map(|cmd| cmd.to_ascii_lowercase().contains("--minimized"))
            .unwrap_or(false);
        let _ = RegCloseKey(hkey);
        needs_upgrade
    }
}

pub fn is_autostart_enabled() -> bool {
    if is_startup_approved_disabled() {
        return false;
    }
    let current_exe = normalize_path_cmp(&exe_path());
    unsafe {
        let subkey = HSTRING::from(RUN_KEY);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let enabled = reg_query_string(hkey, APP_NAME)
            .and_then(|cmd| extract_exe_from_run_cmd(&cmd))
            .map(|p| p.exists() && normalize_path_cmp(&p) == current_exe)
            .unwrap_or(false);
        let _ = RegCloseKey(hkey);
        enabled
    }
}

pub fn set_autostart(enable: bool) -> bool {
    cleanup_legacy_autostart_entries();

    let ok = unsafe {
        let subkey = HSTRING::from(RUN_KEY);
        let mut hkey = HKEY::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &subkey,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        )
        .is_err()
        {
            return false;
        }

        let app_h = HSTRING::from(APP_NAME);
        let res = if enable {
            let cmd = format!("\"{}\" --autostart", exe_path().display());
            let mut wide: Vec<u16> = cmd.encode_utf16().collect();
            wide.push(0);
            let bytes =
                std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, &app_h, 0, REG_SZ, Some(bytes)).is_ok()
        } else {
            let _ = RegDeleteValueW(hkey, &app_h);
            true
        };
        let _ = RegCloseKey(hkey);

        // Keep Windows Task Manager / Startup Apps approval state in sync
        let sa_subkey = HSTRING::from(STARTUP_APPROVED_RUN_KEY);
        let mut hkey_sa = HKEY::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &sa_subkey,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut hkey_sa,
            None,
        )
        .is_ok()
        {
            if enable {
                let approved: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                let _ = RegSetValueExW(hkey_sa, &app_h, 0, REG_BINARY, Some(&approved));
            } else {
                let _ = RegDeleteValueW(hkey_sa, &app_h);
            }
            let _ = RegCloseKey(hkey_sa);
        }

        res
    };

    if !enable {
        if let Some(startup_dir) = known_folder_path(&FOLDERID_Startup) {
            let lnk = startup_dir.join("Rewind.lnk");
            if lnk.exists() {
                let _ = fs::remove_file(lnk);
            }
        }
    }

    ok
}

fn desktop_link_path() -> Option<PathBuf> {
    known_folder_path(&FOLDERID_Desktop)
        .or_else(|| {
            std::env::var("USERPROFILE")
                .ok()
                .map(|p| PathBuf::from(p).join("Desktop"))
        })
        .map(|d| d.join("Rewind.lnk"))
}

fn programs_dir() -> Option<PathBuf> {
    known_folder_path(&FOLDERID_Programs).or_else(|| {
        std::env::var("APPDATA")
            .ok()
            .map(|p| PathBuf::from(p).join("Microsoft\\Windows\\Start Menu\\Programs"))
    })
}

fn start_menu_root_link_path() -> Option<PathBuf> {
    programs_dir().map(|d| d.join("Rewind.lnk"))
}

fn start_menu_sub_link_path() -> Option<PathBuf> {
    programs_dir().map(|d| d.join("Rewind").join("Rewind.lnk"))
}

pub fn is_desktop_shortcut_created() -> bool {
    desktop_link_path().map(|p| p.exists()).unwrap_or(false)
}

pub fn is_start_menu_shortcut_created() -> bool {
    let root = start_menu_root_link_path()
        .map(|p| p.exists())
        .unwrap_or(false);
    let sub = start_menu_sub_link_path()
        .map(|p| p.exists())
        .unwrap_or(false);
    root || sub
}

struct ComInitGuard {
    should_uninit: bool,
}

impl ComInitGuard {
    fn new() -> Self {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let should_uninit = hr == S_OK || hr == S_FALSE;
            if hr.is_err() && hr != RPC_E_CHANGED_MODE {
                return Self {
                    should_uninit: false,
                };
            }
            Self { should_uninit }
        }
    }
}

impl Drop for ComInitGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn create_shortcut_inner(
    shortcut_path: &Path,
    target_exe: &Path,
    description: &str,
    app_id: Option<&str>,
) -> bool {
    let _com = ComInitGuard::new();
    let clean_lnk = strip_extended_path_prefix(shortcut_path);
    let clean_target = strip_extended_path_prefix(target_exe);
    unsafe {
        let link: IShellLinkW = match CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) {
            Ok(l) => l,
            Err(_) => return false,
        };

        let target_str = clean_target.to_string_lossy().to_string();
        let target_h = HSTRING::from(&target_str);
        if link.SetPath(&target_h).is_err() {
            return false;
        }

        if let Some(work_dir) = clean_target.parent() {
            let work_h = HSTRING::from(work_dir.to_string_lossy().as_ref());
            let _ = link.SetWorkingDirectory(&work_h);
        }

        let desc_h = HSTRING::from(description);
        let _ = link.SetDescription(&desc_h);
        let _ = link.SetIconLocation(&target_h, 0);

        if let Some(aid) = app_id {
            if let Ok(store) = link.cast::<IPropertyStore>() {
                let pv = PROPVARIANT::from(aid);
                if store.SetValue(&PKEY_APP_USER_MODEL_ID, &pv).is_ok() {
                    let _ = store.Commit();
                }
            }
        }

        let persist: IPersistFile = match link.cast() {
            Ok(p) => p,
            Err(_) => return false,
        };

        let lnk_h = HSTRING::from(clean_lnk.to_string_lossy().as_ref());
        persist.Save(&lnk_h, BOOL(1)).is_ok() && clean_lnk.exists()
    }
}

fn create_shortcut_with_aumid(
    shortcut_path: &Path,
    target_exe: &Path,
    description: &str,
    app_id: &str,
) -> bool {
    let lnk = shortcut_path.to_path_buf();
    let target = target_exe.to_path_buf();
    let desc = description.to_string();
    let aid = app_id.to_string();

    // Run on a dedicated STA thread so WebView2/tao UI COM reentrancy never blocks IShellLinkW
    std::thread::spawn(move || {
        if create_shortcut_inner(&lnk, &target, &desc, Some(&aid)) {
            return true;
        }
        create_shortcut_inner(&lnk, &target, &desc, None)
    })
    .join()
    .unwrap_or(false)
}

fn notify_shell(folder_path: Option<&Path>) {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
        if let Some(dir) = folder_path {
            let wide: Vec<u16> = dir
                .to_string_lossy()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            SHChangeNotify(
                SHCNE_UPDATEDIR,
                SHCNF_PATHW,
                Some(wide.as_ptr() as *const _),
                None,
            );
        }
    }
}

fn reg_set_sz(hkey: HKEY, name: Option<&str>, value: &str) {
    unsafe {
        let mut wide: Vec<u16> = value.encode_utf16().collect();
        wide.push(0);
        let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
        let name_h = name.map(HSTRING::from);
        let pcwstr = match &name_h {
            Some(h) => PCWSTR(h.as_ptr()),
            None => PCWSTR::null(),
        };
        let _ = RegSetValueExW(hkey, pcwstr, 0, REG_SZ, Some(bytes));
    }
}

fn register_app_paths(main_exe: &Path) {
    let exe_str = main_exe.to_string_lossy().to_string();
    let dir_str = main_exe
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    unsafe {
        let mut hkey = HKEY::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\Rewind.exe"),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
        .is_ok()
        {
            reg_set_sz(hkey, None, &exe_str);
            reg_set_sz(hkey, Some("Path"), &dir_str);
            let _ = RegCloseKey(hkey);
        }

        let mut app_key = HKEY::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Classes\\Applications\\Rewind.exe"),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut app_key,
            None,
        )
        .is_ok()
        {
            reg_set_sz(app_key, Some("FriendlyAppName"), "Rewind");
            let mut cmd_key = HKEY::default();
            if RegCreateKeyExW(
                app_key,
                w!("shell\\open\\command"),
                0,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut cmd_key,
                None,
            )
            .is_ok()
            {
                let cmd_val = format!("\"{}\" \"%1\"", exe_str);
                reg_set_sz(cmd_key, None, &cmd_val);
                let _ = RegCloseKey(cmd_key);
            }
            let _ = RegCloseKey(app_key);
        }
    }
}

fn unregister_app_paths() {
    unsafe {
        let _ = RegDeleteTreeW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\Rewind.exe"),
        );
        let _ = RegDeleteTreeW(
            HKEY_CURRENT_USER,
            w!("Software\\Classes\\Applications\\Rewind.exe"),
        );
    }
}

pub fn set_desktop_shortcut(enable: bool) -> bool {
    let Some(lnk) = desktop_link_path() else {
        return false;
    };
    if enable {
        let exe = exe_path();
        if let Some(parent) = lnk.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let ok = create_shortcut_with_aumid(
            &lnk,
            &exe,
            "Rewind - Replay Buffer & Clipping",
            "Rewind.App",
        );
        if ok {
            notify_shell(None);
        }
        ok
    } else {
        if lnk.exists() {
            if fs::remove_file(&lnk).is_err() {
                return false;
            }
            notify_shell(None);
        }
        true
    }
}

pub fn set_start_menu_shortcut(enable: bool) -> bool {
    let Some(programs_path) = programs_dir() else {
        return false;
    };
    let root_lnk = programs_path.join("Rewind.lnk");
    let sub_folder = programs_path.join("Rewind");
    let sub_lnk = sub_folder.join("Rewind.lnk");

    if enable {
        let exe = exe_path();
        let _ = fs::create_dir_all(&programs_path);
        let ok1 = create_shortcut_with_aumid(
            &root_lnk,
            &exe,
            "Rewind - Replay Buffer & Clipping",
            "Rewind.App",
        );
        let _ = fs::create_dir_all(&sub_folder);
        let ok2 = create_shortcut_with_aumid(
            &sub_lnk,
            &exe,
            "Rewind - Replay Buffer & Clipping",
            "Rewind.App",
        );
        register_app_paths(&exe);
        notify_shell(Some(&programs_path));
        ok1 || ok2
    } else {
        if root_lnk.exists() {
            let _ = fs::remove_file(&root_lnk);
        }
        if sub_folder.exists() {
            let _ = fs::remove_dir_all(&sub_folder);
        }
        unregister_app_paths();
        notify_shell(Some(&programs_path));
        true
    }
}

pub fn ensure_app_paths_registered() {
    register_app_paths(&exe_path());
}

// Note: STGM_READWRITE is unused unless opening existing shortcut; keep import clean if needed
#[allow(dead_code)]
const _KEEP_STGM: u32 = STGM_READWRITE.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_helpers_parse_paths_and_approval_bytes() {
        assert_eq!(
            extract_exe_from_run_cmd(r#""E:\clipowanie\builds\v0.4\rust\Rewind.exe" --minimized"#),
            Some(PathBuf::from(r"E:\clipowanie\builds\v0.4\rust\Rewind.exe"))
        );
        assert_eq!(
            extract_exe_from_run_cmd(r"C:\Program Files\Rewind\Rewind.exe --minimized"),
            Some(PathBuf::from(r"C:\Program Files\Rewind\Rewind.exe"))
        );
        assert_eq!(
            strip_extended_path_prefix(Path::new(r"\\?\E:\clipowanie\Rewind.exe")),
            PathBuf::from(r"E:\clipowanie\Rewind.exe")
        );
        assert!(is_startup_approved_byte_enabled(&[0x02, 0, 0, 0]));
        assert!(is_startup_approved_byte_enabled(&[0x06, 0, 0, 0]));
        assert!(!is_startup_approved_byte_enabled(&[0x03, 0, 0, 0]));
        assert!(!is_startup_approved_byte_enabled(&[0x01, 0, 0, 0]));
    }

    #[test]
    fn shortcut_creation_succeeds_in_temp_dir() {
        let dir = std::env::temp_dir().join(format!("rewind_lnk_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let lnk = dir.join("RewindTest.lnk");
        let target = PathBuf::from(r"E:\clipowanie\builds\v0.3\rust\Rewind.exe");
        let ok = create_shortcut_with_aumid(
            &lnk,
            &target,
            "Rewind - Replay Buffer & Clipping",
            "Rewind.App",
        );
        let desk = desktop_link_path();
        let prog = programs_dir();
        eprintln!("shortcut_ok={ok} exists={} desk={:?} prog={:?}", lnk.exists(), desk, prog);
        let _ = fs::remove_dir_all(&dir);
        assert!(ok, "create_shortcut_with_aumid failed");
    }
}
