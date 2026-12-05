use serde_json::Value;
use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::i18n;

static APP_ICO_BYTES: &[u8] = include_bytes!("../assets/app.ico");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    SaveClip,
    ToggleBuffer,
    OpenWindow,
    OpenFolder,
    Exit,
}

pub struct TrayController {
    tray: TrayIcon,
    item_header: MenuItem,
    item_status: MenuItem,
    item_save: MenuItem,
    item_toggle: MenuItem,
    item_open: MenuItem,
    item_folder: MenuItem,
    item_exit: MenuItem,
}

impl TrayController {
    pub fn new(lang: &str, hotkey: &str, is_recording: bool) -> Result<Self, String> {
        let strings = i18n::get_strings(lang);
        let menu = Menu::new();

        let item_header = MenuItem::new(
            get_str(&strings, "TrayHeader", "Rewind v0.4"),
            false,
            None,
        );
        let status_label = status_text(&strings, is_recording);
        let item_status = MenuItem::new(status_label, false, None);

        let save_label = format!(
            "{}  [{}]",
            get_str(&strings, "TraySaveClip", "Zapisz klip teraz"),
            hotkey
        );
        let item_save = MenuItem::new(save_label, true, None);

        let toggle_label = if is_recording {
            get_str(&strings, "TrayPauseBuffer", "Wstrzymaj bufor")
        } else {
            get_str(&strings, "TrayResumeBuffer", "Wznów bufor")
        };
        let item_toggle = MenuItem::new(toggle_label, true, None);

        let item_open = MenuItem::new(
            get_str(&strings, "TraySettings", "Ustawienia Rewind"),
            true,
            None,
        );
        let item_folder = MenuItem::new(
            get_str(&strings, "TrayOpenFolder", "Otwórz folder z klipami"),
            true,
            None,
        );
        let item_exit = MenuItem::new(
            get_str(&strings, "TrayExit", "Zakończ"),
            true,
            None,
        );

        menu.append(&item_header).map_err(|e| e.to_string())?;
        menu.append(&item_status).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_save).map_err(|e| e.to_string())?;
        menu.append(&item_toggle).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_open).map_err(|e| e.to_string())?;
        menu.append(&item_folder).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&item_exit).map_err(|e| e.to_string())?;

        let icon = load_tray_icon()?;
        let tooltip = format!("Rewind [{}]", hotkey);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(tooltip)
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self {
            tray,
            item_header,
            item_status,
            item_save,
            item_toggle,
            item_open,
            item_folder,
            item_exit,
        })
    }

    pub fn update(&self, lang: &str, hotkey: &str, is_recording: bool) {
        let strings = i18n::get_strings(lang);
        let _ = self
            .tray
            .set_tooltip(Some(format!("Rewind [{}]", hotkey)));

        self.item_header
            .set_text(get_str(&strings, "TrayHeader", "Rewind v0.4"));
        self.item_status
            .set_text(status_text(&strings, is_recording));
        self.item_save.set_text(format!(
            "{}  [{}]",
            get_str(&strings, "TraySaveClip", "Zapisz klip teraz"),
            hotkey
        ));
        self.item_toggle.set_text(if is_recording {
            get_str(&strings, "TrayPauseBuffer", "Wstrzymaj bufor")
        } else {
            get_str(&strings, "TrayResumeBuffer", "Wznów bufor")
        });
        self.item_open
            .set_text(get_str(&strings, "TraySettings", "Ustawienia Rewind"));
        self.item_folder.set_text(get_str(
            &strings,
            "TrayOpenFolder",
            "Otwórz folder z klipami",
        ));
        self.item_exit
            .set_text(get_str(&strings, "TrayExit", "Zakończ"));
    }

    pub fn match_menu_id(&self, id: &MenuId) -> Option<TrayAction> {
        if id == self.item_save.id() {
            Some(TrayAction::SaveClip)
        } else if id == self.item_toggle.id() {
            Some(TrayAction::ToggleBuffer)
        } else if id == self.item_open.id() {
            Some(TrayAction::OpenWindow)
        } else if id == self.item_folder.id() {
            Some(TrayAction::OpenFolder)
        } else if id == self.item_exit.id() {
            Some(TrayAction::Exit)
        } else {
            None
        }
    }
}

fn status_text(strings: &Value, is_recording: bool) -> String {
    let raw = if is_recording {
        get_str(strings, "TrayBufferActive", "Bufor aktywny")
    } else {
        get_str(strings, "TrayBufferPaused", "Bufor wstrzymany")
    };
    clean_text(&raw).replace("(NVENC)", "").trim().to_string()
}

fn get_str(strings: &Value, key: &str, fallback: &str) -> String {
    if let Some(v) = strings.get(key).and_then(|x| x.as_str()) {
        return clean_text(v);
    }
    let mut chars = key.chars();
    if let Some(first) = chars.next() {
        let camel = format!("{}{}", first.to_lowercase(), chars.as_str());
        if let Some(v) = strings.get(&camel).and_then(|x| x.as_str()) {
            return clean_text(v);
        }
    }
    fallback.to_string()
}

fn clean_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let cp = ch as u32;
        if cp == 0xFE0F || cp == 0x200D || cp == 0x20E3 {
            continue;
        }
        if (0x2100..=0x27BF).contains(&cp) || (0x25A0..=0x25FF).contains(&cp) || cp >= 0x1F000 {
            continue;
        }
        out.push(ch);
    }
    let trimmed = out.trim();
    let mut res = String::with_capacity(trimmed.len());
    let mut prev_space = false;
    for ch in trimmed.chars() {
        if ch == ' ' {
            if !prev_space {
                res.push(ch);
            }
            prev_space = true;
        } else {
            res.push(ch);
            prev_space = false;
        }
    }
    res
}

fn load_tray_icon() -> Result<Icon, String> {
    if let Ok(icon) = Icon::from_resource(1, Some((32, 32))) {
        return Ok(icon);
    }

    if let Some((rgba, w, h)) = decode_ico_bmp_rgba(APP_ICO_BYTES) {
        if let Ok(icon) = Icon::from_rgba(rgba, w, h) {
            return Ok(icon);
        }
    }

    // Fallback 16x16 deep navy icon
    let mut rgba = Vec::with_capacity(16 * 16 * 4);
    for _ in 0..(16 * 16) {
        rgba.extend_from_slice(&[0, 4, 53, 255]);
    }
    Icon::from_rgba(rgba, 16, 16).map_err(|e| e.to_string())
}

fn decode_ico_bmp_rgba(data: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    if data.len() < 6 {
        return None;
    }
    let ico_type = u16::from_le_bytes([data[2], data[3]]);
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    if ico_type != 1 || count == 0 || data.len() < 6 + count * 16 {
        return None;
    }

    let mut best: Option<(u32, u32, usize, u32)> = None;
    for i in 0..count {
        let off = 6 + i * 16;
        let w = if data[off] == 0 { 256 } else { data[off] as u32 };
        let h = if data[off + 1] == 0 { 256 } else { data[off + 1] as u32 };
        let size = u32::from_le_bytes([data[off + 8], data[off + 9], data[off + 10], data[off + 11]]) as usize;
        let img_off = u32::from_le_bytes([data[off + 12], data[off + 13], data[off + 14], data[off + 15]]) as usize;
        if img_off + size > data.len() || size < 40 {
            continue;
        }
        // Skip PNG-compressed entries; prefer 32x32 BMP DIB
        if &data[img_off..img_off + 4] == b"\x89PNG" {
            continue;
        }
        let bpp = u16::from_le_bytes([data[img_off + 14], data[img_off + 15]]);
        if bpp == 32 {
            let score = if w == 32 { 1000 } else { w };
            if best.map_or(true, |(bw, _, _, _)| score > bw) {
                best = Some((score, h, img_off, w));
            }
        }
    }

    let (_, h, img_off, w) = best?;
    let dib_size = u32::from_le_bytes([
        data[img_off],
        data[img_off + 1],
        data[img_off + 2],
        data[img_off + 3],
    ]) as usize;
    let pixels_off = img_off + dib_size;
    let row_bytes = (w as usize) * 4;
    let total_bytes = row_bytes * (h as usize);
    if pixels_off + total_bytes > data.len() {
        return None;
    }

    let mut rgba = vec![0u8; total_bytes];
    for y in 0..(h as usize) {
        let src_row = pixels_off + ((h as usize - 1 - y) * row_bytes);
        let dst_row = y * row_bytes;
        for x in 0..(w as usize) {
            let b = data[src_row + x * 4];
            let g = data[src_row + x * 4 + 1];
            let r = data[src_row + x * 4 + 2];
            let a = data[src_row + x * 4 + 3];
            rgba[dst_row + x * 4] = r;
            rgba[dst_row + x * 4 + 1] = g;
            rgba[dst_row + x * 4 + 2] = b;
            rgba[dst_row + x * 4 + 3] = a;
        }
    }
    Some((rgba, w, h))
}
