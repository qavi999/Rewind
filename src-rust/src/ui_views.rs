use std::collections::{HashMap, HashSet};
use std::time::Instant;

use egui::{
    Align, CentralPanel, Color32, ColorImage, ComboBox, CornerRadius, Frame, Id, Image, Key,
    Layout, Margin, Modal, Panel, Pos2, Rect, RichText, ScrollArea, Sense, Slider, Stroke,
    TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};

use crate::gdrive::{clip_sync_key, GdriveSnapshot};
use crate::i18n::{self, UiStrings};
use crate::icons::{draw_icon, IconKind};
use crate::theme::Palette;
use crate::types::{AppSettings, ClipItem, EngineStatus, SystemStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastMode {
    None,
    Saving,
    Saved,
    Trimmed,
}

#[derive(Debug, Clone)]
pub enum UiAction {
    DragWindow,
    MinimizeToTray,
    CloseToTray,
    ToggleTheme,
    SetTheme(String),
    SetLanguage(String),
    ToggleBuffer,
    SaveClip(Option<i32>),
    SearchChanged,
    PlayClip(String),
    RevealClip(String),
    OpenClipsFolder,
    PickClipsFolder,
    PickCustomSound,
    PlaySoundPreview,
    DeleteClip(String),
    TrimClip {
        path: String,
        start_sec: f64,
        end_sec: f64,
    },
    UpdateVolumes {
        sys: i32,
        mic: i32,
        save: bool,
    },
    SetAutostart(bool),
    SetDesktopShortcut(bool),
    SetStartMenuShortcut(bool),
    ApplySettings {
        #[allow(dead_code)]
        need_restart: bool,
        need_hotkey_reg: bool,
        enforce_storage: bool,
    },
    GdriveConnect,
    GdriveCancelConnect,
    GdriveDisconnect,
    GdriveLoadJson,
    GdriveOpenConsole,
    GdriveOpenFolder,
    GdriveUploadClip(String),
    GdriveOpenUrl(String),
    GdriveSyncMissing,
}

pub struct ViewSnapshot<'a> {
    pub settings: &'a mut AppSettings,
    pub engine: &'a EngineStatus,
    pub system: &'a SystemStatus,
    pub gdrive: &'a GdriveSnapshot,
    pub gdrive_missing_count: usize,
    pub clips: &'a [ClipItem],
    pub total_clips: usize,
    pub total_mb: f64,
}

pub struct UiState {
    pub active_tab: usize,
    pub selected_clip_path: Option<String>,
    pub search_query: String,
    pub toast_mode: ToastMode,
    pub toast_file_name: String,
    pub toast_duration: i32,
    pub toast_clip_path: String,

    pub trim_target_path: Option<String>,
    pub trim_target_name: String,
    pub trim_start_input: String,
    pub trim_end_input: String,
    pub trim_busy: bool,
    pub trim_error: Option<String>,

    pub delete_target_path: Option<String>,
    pub delete_target_name: String,

    // Buffered text inputs for Advanced Mode
    pub adv_dur_buf: String,
    pub adv_fps_buf: String,
    pub adv_bit_buf: String,
    pub adv_sys_vol_buf: String,
    pub adv_mic_vol_buf: String,
    pub adv_hk_buf: String,
    pub adv_sec_hk_buf: String,
    pub adv_sec_dur_buf: String,
    pub synced_adv_key: String,

    pub gdrive_client_id_buf: String,
    pub gdrive_client_secret_buf: String,
    pub gdrive_folder_buf: String,
    pub synced_gdrive_key: String,
    pub gdrive_notice: Option<String>,
    pub status_banner: Option<(String, bool)>,

    pub logo_texture: Option<TextureHandle>,
    pub thumb_textures: HashMap<String, TextureHandle>,
    pub thumb_requested: HashSet<String>,

    pub intro_start: Option<Instant>,
}

impl UiState {
    pub fn new(settings: &AppSettings) -> Self {
        let mut s = Self {
            active_tab: 0,
            selected_clip_path: None,
            search_query: String::new(),
            toast_mode: ToastMode::None,
            toast_file_name: String::new(),
            toast_duration: 0,
            toast_clip_path: String::new(),
            trim_target_path: None,
            trim_target_name: String::new(),
            trim_start_input: "0".to_string(),
            trim_end_input: "15".to_string(),
            trim_busy: false,
            trim_error: None,
            delete_target_path: None,
            delete_target_name: String::new(),
            adv_dur_buf: settings.clip_duration.to_string(),
            adv_fps_buf: settings.fps.to_string(),
            adv_bit_buf: strip_bitrate_suffix(&settings.bitrate),
            adv_sys_vol_buf: settings.system_volume_percent.to_string(),
            adv_mic_vol_buf: settings.mic_volume_percent.to_string(),
            adv_hk_buf: settings.hotkey.clone(),
            adv_sec_hk_buf: settings.secondary_hotkey.clone(),
            adv_sec_dur_buf: settings.secondary_clip_duration.to_string(),
            synced_adv_key: String::new(),
            gdrive_client_id_buf: settings.gdrive_client_id.clone(),
            gdrive_client_secret_buf: settings.gdrive_client_secret.clone(),
            gdrive_folder_buf: settings.gdrive_folder_name.clone(),
            synced_gdrive_key: String::new(),
            gdrive_notice: None,
            status_banner: None,
            logo_texture: None,
            thumb_textures: HashMap::new(),
            thumb_requested: HashSet::new(),
            intro_start: None,
        };
        s.sync_advanced_buffers(settings);
        s
    }

    pub fn sync_advanced_buffers(&mut self, settings: &AppSettings) {
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            settings.clip_duration,
            settings.fps,
            settings.bitrate,
            settings.system_volume_percent,
            settings.mic_volume_percent,
            settings.hotkey,
            settings.secondary_hotkey,
            settings.secondary_clip_duration
        );
        if key != self.synced_adv_key {
            self.synced_adv_key = key;
            self.adv_dur_buf = settings.clip_duration.to_string();
            self.adv_fps_buf = settings.fps.to_string();
            self.adv_bit_buf = strip_bitrate_suffix(&settings.bitrate);
            self.adv_sys_vol_buf = settings.system_volume_percent.to_string();
            self.adv_mic_vol_buf = settings.mic_volume_percent.to_string();
            self.adv_hk_buf = settings.hotkey.clone();
            self.adv_sec_hk_buf = settings.secondary_hotkey.clone();
            self.adv_sec_dur_buf = settings.secondary_clip_duration.to_string();
        }
        let gd_key = format!(
            "{}|{}|{}",
            settings.gdrive_client_id, settings.gdrive_client_secret, settings.gdrive_folder_name
        );
        if gd_key != self.synced_gdrive_key {
            self.synced_gdrive_key = gd_key;
            self.gdrive_client_id_buf = settings.gdrive_client_id.clone();
            self.gdrive_client_secret_buf = settings.gdrive_client_secret.clone();
            self.gdrive_folder_buf = settings.gdrive_folder_name.clone();
        }
    }

    pub fn set_logo_image(&mut self, ctx: &egui::Context, img: ColorImage) {
        self.logo_texture = Some(ctx.load_texture("rewind_logo", img, TextureOptions::LINEAR));
    }

    pub fn set_thumb_image(&mut self, ctx: &egui::Context, hash: String, img: ColorImage) {
        let tex = ctx.load_texture(format!("thumb_{}", hash), img, TextureOptions::LINEAR);
        self.thumb_textures.insert(hash, tex);
    }

    pub fn open_trim_modal(&mut self, clip: &ClipItem) {
        self.trim_target_path = Some(clip.full_path.clone());
        self.trim_target_name = clip.file_name.clone();
        self.trim_start_input = "0".to_string();
        self.trim_end_input = "15".to_string();
        self.trim_busy = false;
        self.trim_error = None;
    }

    pub fn open_delete_modal(&mut self, clip: &ClipItem) {
        self.delete_target_path = Some(clip.full_path.clone());
        self.delete_target_name = clip.file_name.clone();
    }
}

fn strip_bitrate_suffix(raw: &str) -> String {
    raw.trim()
        .trim_end_matches(|c: char| matches!(c, 'M' | 'm'))
        .trim()
        .to_string()
}

fn ltext<'a>(lang: &str, pl: &'a str, en: &'a str, de: &'a str, es: &'a str, fr: &'a str, ua: &'a str) -> &'a str {
    match lang.trim().to_ascii_lowercase().as_str() {
        "en" => en,
        "de" => de,
        "es" => es,
        "fr" => fr,
        "ua" => ua,
        _ => pl,
    }
}

fn fmt1(template: &str, arg0: impl ToString) -> String {
    template.replace("{0}", &arg0.to_string())
}

fn clean_status_text(s: &str) -> String {
    s.replace("(NVENC)", "").trim().to_string()
}

pub fn render_app(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    pal: &Palette,
    request_thumb: &mut dyn FnMut(&str),
) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let t = i18n::strings_for_lang(&snap.settings.language);
    let lang = snap.settings.language.clone();

    state.sync_advanced_buffers(snap.settings);

    // Ensure selected clip remains valid
    if !snap.clips.is_empty() {
        let valid = state.selected_clip_path.as_ref().map_or(false, |sel| {
            snap.clips
                .iter()
                .any(|c| c.full_path.eq_ignore_ascii_case(sel))
        });
        if !valid {
            state.selected_clip_path = Some(snap.clips[0].full_path.clone());
        }
    } else {
        state.selected_clip_path = None;
    }

    // Handle Escape & Delete keyboard shortcuts
    let any_modal = state.trim_target_path.is_some() || state.delete_target_path.is_some();
    let esc_pressed = ui.input(|i| i.key_pressed(Key::Escape));
    if esc_pressed {
        if state.trim_target_path.is_some() {
            if !state.trim_busy {
                state.trim_target_path = None;
            }
        } else if state.delete_target_path.is_some() {
            state.delete_target_path = None;
        } else if let Some(focused_id) = ui.ctx().memory(|m| m.focused()) {
            ui.ctx().memory_mut(|m| m.surrender_focus(focused_id));
        } else {
            actions.push(UiAction::CloseToTray);
        }
    } else if !any_modal
        && state.active_tab == 0
        && !ui.ctx().egui_wants_keyboard_input()
        && ui.input(|i| i.key_pressed(Key::Delete))
    {
        if let Some(ref sel) = state.selected_clip_path.clone() {
            if let Some(clip) = snap.clips.iter().find(|c| c.full_path.eq_ignore_ascii_case(sel)) {
                state.open_delete_modal(clip);
            }
        }
    }

    // Top Bar (42px)
    Panel::top("top_bar")
        .exact_size(42.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(pal.window_bg)
                .stroke(Stroke::new(1.0, pal.sidebar_border))
                .inner_margin(Margin::symmetric(14, 0)),
        )
        .show(ui, |ui| {
            render_top_bar(ui, state, snap.settings, t, pal, &mut actions);
        });

    // Footer Bar (28px)
    Panel::bottom("footer_bar")
        .exact_size(28.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(pal.footer_bg)
                .stroke(Stroke::new(1.0, pal.sidebar_border))
                .inner_margin(Margin::symmetric(16, 0)),
        )
        .show(ui, |ui| {
            render_footer_bar(ui, snap.engine, t, pal);
        });

    // Left Sidebar (228px)
    Panel::left("left_sidebar")
        .exact_size(228.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(pal.sidebar_bg)
                .stroke(Stroke::new(1.0, pal.sidebar_border))
                .inner_margin(Margin {
                    left: 12,
                    right: 12,
                    top: 14,
                    bottom: 12,
                }),
        )
        .show(ui, |ui| {
            render_sidebar(ui, state, snap, t, pal, &mut actions);
        });

    // Main Content Area
    CentralPanel::default()
        .frame(
            Frame::new()
                .fill(pal.content_bg)
                .inner_margin(Margin::same(18)),
        )
        .show(ui, |ui| {
            if let Some((banner_msg, is_err)) = state.status_banner.clone() {
                let (bg, border, fg) = if is_err {
                    (
                        Color32::from_rgba_unmultiplied(pal.danger_fg.r(), pal.danger_fg.g(), pal.danger_fg.b(), 26),
                        pal.danger_fg,
                        pal.danger_fg,
                    )
                } else {
                    (pal.status_badge_bg, pal.status_badge_border, pal.status_badge_fg)
                };
                Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0, border))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(banner_msg).size(12.0).color(fg));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if small_icon_btn(ui, IconKind::Close, is_err, pal).clicked() {
                                    state.status_banner = None;
                                }
                            });
                        });
                    });
                ui.add_space(10.0);
            }

            if state.active_tab == 0 {
                render_clips_workspace(ui, state, snap, t, &lang, pal, request_thumb, &mut actions);
            } else {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match state.active_tab {
                            1 => render_video_workspace(ui, state, snap, t, &lang, pal, &mut actions),
                            2 => render_audio_workspace(ui, state, snap, t, pal, &mut actions),
                            3 => render_hotkeys_workspace(ui, state, snap, t, &lang, pal, &mut actions),
                            4 => render_system_workspace(ui, state, snap, t, &lang, pal, &mut actions),
                            _ => render_gdrive_workspace(ui, state, snap, t, pal, &mut actions),
                        }
                        ui.add_space(12.0);
                    });
            }
        });

    // Modals
    render_trim_modal(ui, state, t, pal, &mut actions);
    render_delete_modal(ui, state, t, pal, &mut actions);

    // One-time first-reveal opening animation overlay (360ms cubic-out)
    if let Some(started) = state.intro_start {
        let elapsed = started.elapsed().as_secs_f32();
        let dur = 0.36;
        if elapsed < dur {
            let p = (elapsed / dur).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - p).powi(3);
            let fade_alpha = ((1.0 - ease) * 190.0) as u8;
            let screen_rect = ui.ctx().content_rect();
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::unique("intro_fade_overlay"),
            ));
            let base = pal.window_bg;
            painter.rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), fade_alpha),
            );
            // Crisp #000435 top hairline shimmer during first reveal
            let line_alpha = ((1.0 - p) * 230.0) as u8;
            let bar_w = screen_rect.width() * ease;
            let line_rect = Rect::from_min_size(
                Pos2::new(screen_rect.center().x - bar_w * 0.5, screen_rect.top()),
                Vec2::new(bar_w, 2.0),
            );
            painter.rect_filled(
                line_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(37, 54, 156, line_alpha),
            );
            ui.ctx().request_repaint();
        } else {
            state.intro_start = None;
        }
    }

    actions
}

fn render_top_bar(
    ui: &mut Ui,
    state: &UiState,
    settings: &AppSettings,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let full_rect = ui.max_rect();
    ui.horizontal_centered(|ui| {
        if let Some(ref tex) = state.logo_texture {
            ui.add(
                Image::new((tex.id(), Vec2::splat(22.0)))
                    .corner_radius(CornerRadius::same(5)),
            );
            ui.add_space(4.0);
        }
        ui.label(
            RichText::new("Rewind")
                .size(13.5)
                .strong()
                .color(pal.text_primary),
        );
        let ver_galley = ui.painter().layout_no_wrap(
            "v0.4".to_string(),
            egui::FontId::proportional(10.0),
            pal.text_muted,
        );
        let pill_size = Vec2::new(ver_galley.size().x + 12.0, ver_galley.size().y + 4.0);
        let (pill_rect, _) = ui.allocate_exact_size(pill_size, Sense::hover());
        ui.painter().rect(
            pill_rect,
            CornerRadius::same(4),
            pal.pill_bg,
            Stroke::new(1.0, pal.pill_border),
            egui::StrokeKind::Inside,
        );
        let text_pos = Pos2::new(
            pill_rect.center().x - ver_galley.size().x * 0.5,
            pill_rect.center().y - ver_galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, ver_galley, pal.text_muted);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Close to tray
            if top_icon_btn(ui, IconKind::Close, true, pal)
                .on_hover_text(t.tooltip_close)
                .clicked()
            {
                actions.push(UiAction::CloseToTray);
            }
            // Minimize to tray
            if top_icon_btn(ui, IconKind::Minimize, false, pal)
                .on_hover_text(t.tooltip_minimize)
                .clicked()
            {
                actions.push(UiAction::MinimizeToTray);
            }
            // Theme toggle
            let is_dark = settings.theme != "Light";
            let theme_tip = if is_dark {
                t.tooltip_light_mode
            } else {
                t.tooltip_dark_mode
            };
            if top_icon_btn(
                ui,
                if is_dark { IconKind::Sun } else { IconKind::Moon },
                false,
                pal,
            )
            .on_hover_text(theme_tip)
            .clicked()
            {
                actions.push(UiAction::ToggleTheme);
            }
        });
    });

    // Drag window from empty top-bar region (excluding right-side 115px window buttons)
    let drag_rect = Rect::from_min_max(
        full_rect.min,
        Pos2::new((full_rect.max.x - 120.0).max(full_rect.min.x), full_rect.max.y),
    );
    let drag_resp = ui.interact(drag_rect, Id::unique("top_bar_drag"), Sense::drag());
    if drag_resp.drag_started() {
        actions.push(UiAction::DragWindow);
    }
}

fn top_icon_btn(ui: &mut Ui, icon: IconKind, is_close: bool, pal: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(34.0, 26.0), Sense::click());
    let bg = if resp.hovered() {
        if is_close {
            pal.close_hover_bg
        } else {
            pal.btn_hover
        }
    } else {
        Color32::TRANSPARENT
    };
    let fg = if resp.hovered() && is_close {
        Color32::WHITE
    } else if resp.hovered() {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    draw_icon(ui.painter(), rect.center(), 13.0, icon, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn render_footer_bar(ui: &mut Ui, engine: &EngineStatus, t: &UiStrings, pal: &Palette) {
    ui.horizontal_centered(|ui| {
        let dot_col = if engine.is_recording {
            pal.status_live_dot
        } else {
            pal.status_paused_dot
        };
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 3.2, dot_col);

        let khz = (engine.active_audio_sample_rate.max(8000)) / 1000;
        let tele = format!(
            "{}  •  {}  •  WASAPI {}kHz",
            engine.active_encoder_short, engine.active_capture_mode, khz
        );
        ui.label(RichText::new(tele).size(11.0).color(pal.text_muted));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(t.footer_esc_hint).size(11.0).color(pal.text_muted));
        });
    });
}

fn render_sidebar(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &ViewSnapshot<'_>,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let tabs = [
        (0usize, IconKind::Film, t.nav_clips),
        (1, IconKind::Video, t.nav_video),
        (2, IconKind::Volume, t.nav_audio),
        (3, IconKind::Keyboard, t.nav_hotkeys),
        (4, IconKind::Sliders, t.nav_system),
        (5, IconKind::Cloud, t.nav_gdrive),
    ];

    for (idx, icon, label) in tabs {
        let active = state.active_tab == idx;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
        let bg = if active {
            pal.accent_navy
        } else if resp.hovered() {
            pal.row_hover
        } else {
            Color32::TRANSPARENT
        };
        let border = if active {
            Stroke::new(1.0, pal.accent_navy_border)
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, CornerRadius::same(7), bg, border, egui::StrokeKind::Inside);

        let fg = if active {
            pal.accent_fg
        } else if resp.hovered() {
            pal.text_primary
        } else {
            pal.text_secondary
        };
        let ic_pos = Pos2::new(rect.left() + 20.0, rect.center().y);
        draw_icon(ui.painter(), ic_pos, 15.0, icon, fg);
        ui.painter().text(
            Pos2::new(rect.left() + 38.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            fg,
        );
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            state.active_tab = idx;
        }
        ui.add_space(2.0);
    }

    // Bottom Action Dock
    let dock_h = if snap.settings.secondary_hotkey_enabled {
        164.0
    } else {
        128.0
    };
    let avail = ui.available_height();
    if avail > dock_h {
        ui.add_space(avail - dock_h);
    }

    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0, pal.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                status_pill(ui, snap.engine.is_recording, pal);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    Frame::new()
                        .fill(pal.pill_bg)
                        .stroke(Stroke::new(1.0, pal.pill_border))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&snap.engine.active_encoder_short)
                                    .size(10.5)
                                    .color(pal.text_secondary),
                            );
                        });
                });
            });

            ui.add_space(8.0);

            // Primary Save Clip CTA (#000435)
            let save_lbl = if snap.engine.is_saving {
                t.clips_saving_btn.to_string()
            } else {
                format!("{} ({})", t.sidebar_save_tip, snap.settings.hotkey)
            };
            if primary_button(ui, &save_lbl, Some(IconKind::RecordDot), !snap.engine.is_saving, pal) {
                actions.push(UiAction::SaveClip(None));
            }

            if snap.settings.secondary_hotkey_enabled {
                ui.add_space(4.0);
                let sec_lbl = format!(
                    "{}  •  {}s",
                    snap.settings.secondary_hotkey, snap.settings.secondary_clip_duration
                );
                if secondary_button(ui, &sec_lbl, None, !snap.engine.is_saving, pal) {
                    actions.push(UiAction::SaveClip(Some(snap.settings.secondary_clip_duration)));
                }
            }

            ui.add_space(4.0);
            let buf_lbl = if snap.engine.is_recording {
                t.tray_pause_buffer
            } else {
                t.tray_resume_buffer
            };
            let buf_icon = if snap.engine.is_recording {
                IconKind::Pause
            } else {
                IconKind::Play
            };
            if secondary_button(ui, buf_lbl, Some(buf_icon), true, pal) {
                actions.push(UiAction::ToggleBuffer);
            }
        });
}

fn status_pill(ui: &mut Ui, is_rec: bool, pal: &Palette) {
    let (bg, border, dot, fg, text) = if is_rec {
        (
            pal.status_badge_bg,
            pal.status_badge_border,
            pal.status_live_dot,
            pal.status_badge_fg,
            "LIVE",
        )
    } else {
        (
            pal.pill_bg,
            pal.pill_border,
            pal.status_paused_dot,
            pal.status_paused_fg,
            "PAUSED",
        )
    };
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dr, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter().circle_filled(dr.center(), 3.0, dot);
                ui.label(RichText::new(text).size(10.0).strong().color(fg));
            });
        });
}

fn primary_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<IconKind>,
    enabled: bool,
    pal: &Palette,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), if enabled { Sense::click() } else { Sense::hover() });
    let (bg, border, fg) = if !enabled {
        let disabled_bg = if pal.is_dark { pal.accent_soft } else { pal.btn_bg };
        (disabled_bg, pal.btn_border, pal.text_muted)
    } else if resp.hovered() {
        (pal.accent_navy_hover, pal.accent_navy_border, pal.accent_fg)
    } else {
        (pal.accent_navy, pal.accent_navy_border, pal.accent_fg)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        bg,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    draw_btn_content(ui.painter(), rect, label, icon, fg, 12.0);
    enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn secondary_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<IconKind>,
    enabled: bool,
    pal: &Palette,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 29.0), if enabled { Sense::click() } else { Sense::hover() });
    let bg = if resp.hovered() && enabled {
        pal.btn_hover
    } else {
        pal.btn_bg
    };
    let fg = if enabled {
        pal.text_primary
    } else {
        pal.text_muted
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        bg,
        Stroke::new(1.0, pal.btn_border),
        egui::StrokeKind::Inside,
    );
    draw_btn_content(ui.painter(), rect, label, icon, fg, 11.5);
    enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn draw_btn_content(
    painter: &egui::Painter,
    rect: Rect,
    label: &str,
    icon: Option<IconKind>,
    color: Color32,
    font_size: f32,
) {
    let galley = painter.layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(font_size),
        color,
    );
    let icon_gap = if icon.is_some() { 18.0 } else { 0.0 };
    let total_w = galley.size().x + icon_gap;
    let start_x = rect.center().x - total_w * 0.5;
    if let Some(ic) = icon {
        draw_icon(painter, Pos2::new(start_x + 6.0, rect.center().y), 12.5, ic, color);
    }
    painter.galley(
        Pos2::new(start_x + icon_gap, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
}

fn render_search_box(
    ui: &mut Ui,
    state: &mut UiState,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
    width: f32,
) {
    Frame::new()
        .fill(pal.input_bg)
        .stroke(Stroke::new(1.0, pal.input_border))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                let (sr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                draw_icon(ui.painter(), sr.center(), 13.0, IconKind::Search, pal.text_muted);
                let resp = ui.add(
                    TextEdit::singleline(&mut state.search_query)
                        .hint_text(t.clips_search_placeholder)
                        .frame(Frame::NONE)
                        .desired_width((width - 42.0).max(60.0)),
                );
                if resp.changed() {
                    actions.push(UiAction::SearchChanged);
                }
                if !state.search_query.is_empty()
                    && small_icon_btn(ui, IconKind::Close, false, pal).clicked()
                {
                    state.search_query.clear();
                    actions.push(UiAction::SearchChanged);
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn render_clips_workspace(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &ViewSnapshot<'_>,
    t: &UiStrings,
    lang: &str,
    pal: &Palette,
    request_thumb: &mut dyn FnMut(&str),
    actions: &mut Vec<UiAction>,
) {
    // Optional Toast Banner
    if state.toast_mode != ToastMode::None {
        Frame::new()
            .fill(pal.status_badge_bg)
            .stroke(Stroke::new(1.0, pal.status_badge_border))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let msg = match state.toast_mode {
                        ToastMode::Saving => fmt1(t.clips_saving_status, state.toast_duration),
                        ToastMode::Saved => {
                            format!("{}: {} ({}s)", t.clips_title, state.toast_file_name, state.toast_duration)
                        }
                        ToastMode::Trimmed => format!("{} {}", t.trim_success, state.toast_file_name),
                        ToastMode::None => String::new(),
                    };
                    ui.label(RichText::new(msg).size(12.0).color(pal.status_badge_fg));
                    if state.toast_mode != ToastMode::Saving {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if small_icon_btn(ui, IconKind::Close, false, pal).clicked() {
                                state.toast_mode = ToastMode::None;
                            }
                            if !state.toast_clip_path.is_empty() && ui.button(t.toast_play_now).clicked() {
                                actions.push(UiAction::PlayClip(state.toast_clip_path.clone()));
                            }
                        });
                    }
                });
            });
        ui.add_space(10.0);
    }

    // Split Clips list (left/center) + Clip Inspector (right 294px)
    let inspector_w = 294.0;
    let gap = 14.0;
    let list_w = (ui.available_width() - inspector_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // LEFT: Search toolbar + Clip Cards list
        ui.allocate_ui_with_layout(
            Vec2::new(list_w, ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| {
                // Search Toolbar (stacks onto 2 tidy lines below 440px list width so nothing clips at 900px)
                let size_str = if snap.total_mb >= 1024.0 {
                    format!("{:.2} GB", snap.total_mb / 1024.0)
                } else {
                    format!("{:.1} MB", snap.total_mb)
                };
                let stats_txt = if state.search_query.trim().is_empty() {
                    format!("{}  •  {}", snap.total_clips, size_str)
                } else {
                    format!("{} / {}  •  {}", snap.clips.len(), snap.total_clips, size_str)
                };
                let avail_w = ui.available_width();
                if avail_w < 440.0 {
                    render_search_box(ui, state, t, pal, actions, (avail_w - 18.0).max(160.0));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(stats_txt).size(11.5).color(pal.text_secondary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.set_max_width(172.0);
                            if secondary_button(ui, t.clips_open_folder, Some(IconKind::Folder), true, pal) {
                                actions.push(UiAction::OpenClipsFolder);
                            }
                        });
                    });
                } else {
                    ui.horizontal(|ui| {
                        let btn_w = 178.0;
                        let stats_w = 110.0;
                        let search_w = (ui.available_width() - btn_w - stats_w - 20.0).max(120.0);
                        render_search_box(ui, state, t, pal, actions, search_w);
                        ui.label(RichText::new(stats_txt).size(11.5).color(pal.text_secondary));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.set_max_width(btn_w);
                            if secondary_button(ui, t.clips_open_folder, Some(IconKind::Folder), true, pal) {
                                actions.push(UiAction::OpenClipsFolder);
                            }
                        });
                    });
                }

                ui.add_space(10.0);

                if snap.clips.is_empty() {
                    let msg = if state.search_query.trim().is_empty() {
                        fmt1(t.clips_empty, &snap.settings.hotkey)
                    } else {
                        t.clips_empty_search.to_string()
                    };
                    Frame::new()
                        .fill(pal.card_bg)
                        .stroke(Stroke::new(1.0, pal.card_border))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.centered_and_justified(|ui| {
                                ui.label(RichText::new(msg).size(13.0).color(pal.text_secondary));
                            });
                        });
                } else {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for clip in snap.clips {
                                if !state.thumb_textures.contains_key(&clip.thumb_hash)
                                    && clip.thumb_url.is_some()
                                    && !state.thumb_requested.contains(&clip.thumb_hash)
                                {
                                    state.thumb_requested.insert(clip.thumb_hash.clone());
                                    request_thumb(&clip.thumb_hash);
                                }
                                render_clip_card(ui, state, clip, snap, t, pal, actions);
                                ui.add_space(6.0);
                            }
                        });
                }
            },
        );

        // RIGHT: Inspector & Buffer Telemetry
        ui.allocate_ui_with_layout(
            Vec2::new(inspector_w, ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| {
                render_inspector_column(ui, state, snap, t, lang, pal, actions);
            },
        );
    });
}

fn render_clip_card(
    ui: &mut Ui,
    state: &mut UiState,
    clip: &ClipItem,
    snap: &ViewSnapshot<'_>,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let selected = state
        .selected_clip_path
        .as_ref()
        .map_or(false, |s| s.eq_ignore_ascii_case(&clip.full_path));

    let row_h = 64.0;
    let w = ui.available_width();
    let (card_rect, card_resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());

    let fill = if selected {
        pal.row_hover
    } else if card_resp.hovered() {
        pal.row_hover
    } else {
        pal.card_bg
    };
    let border = if selected {
        Stroke::new(1.2, pal.accent_navy_border)
    } else {
        Stroke::new(1.0, pal.card_border)
    };
    ui.painter()
        .rect(card_rect, CornerRadius::same(8), fill, border, egui::StrokeKind::Inside);

    // Thumbnail box (86x48)
    let thumb_rect = Rect::from_min_size(
        Pos2::new(card_rect.left() + 8.0, card_rect.center().y - 24.0),
        Vec2::new(86.0, 48.0),
    );
    ui.painter()
        .rect_filled(thumb_rect, CornerRadius::same(5), pal.input_bg);
    if let Some(tex) = state.thumb_textures.get(&clip.thumb_hash) {
        egui::Image::new((tex.id(), thumb_rect.size()))
            .corner_radius(CornerRadius::same(5))
            .paint_at(ui, thumb_rect);
    }
    // Small play circle overlay
    ui.painter().circle_filled(
        thumb_rect.center(),
        10.0,
        Color32::from_rgba_unmultiplied(8, 8, 10, 185),
    );
    draw_icon(ui.painter(), thumb_rect.center(), 10.0, IconKind::Play, Color32::WHITE);

    // Text meta
    let text_left = thumb_rect.right() + 12.0;
    let show_gdrive_btn = snap.settings.gdrive_enabled;
    let actions_w = if show_gdrive_btn { 126.0 } else { 96.0 };
    let max_text_w = (card_rect.right() - actions_w - text_left - 8.0).max(80.0);
    let title_galley = ui.painter().layout(
        clip.file_name.clone(),
        egui::FontId::proportional(13.0),
        pal.text_primary,
        max_text_w,
    );
    ui.painter().galley(
        Pos2::new(text_left, card_rect.top() + 14.0),
        title_galley,
        pal.text_primary,
    );
    let meta = format!("{:.1} MB  •  {}", clip.size_mb, clip.modified_display);
    ui.painter().text(
        Pos2::new(text_left, card_rect.top() + 36.0),
        egui::Align2::LEFT_TOP,
        meta,
        egui::FontId::proportional(11.0),
        pal.text_secondary,
    );

    // Inline action icons (optional Google Drive upload + Folder, Trim, Delete)
    let mut act_ui = ui.new_child(
        egui::UiBuilder::new().max_rect(Rect::from_min_max(
            Pos2::new(card_rect.right() - actions_w, card_rect.top() + 16.0),
            Pos2::new(card_rect.right() - 8.0, card_rect.bottom() - 16.0),
        )),
    );
    let mut action_clicked = false;
    act_ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if show_gdrive_btn {
            let sync_key = clip_sync_key(&clip.file_name, clip.size_bytes);
            let is_uploading = snap.gdrive.uploading_clip_path.as_deref() == Some(&clip.full_path);
            let is_queued = snap.gdrive.queued_paths.contains(&clip.full_path);
            let uploaded_info = snap.gdrive.is_uploaded(&sync_key);

            if is_uploading || is_queued {
                let pct = if is_uploading {
                    (snap.gdrive.upload_progress * 100.0).round() as i32
                } else {
                    0
                };
                let tip = format!("{} {}%", fmt1(t.gdrive_uploading_status, &clip.file_name), pct);
                if accent_icon_btn(ui, IconKind::CloudUpload, pal)
                    .on_hover_text(tip)
                    .clicked()
                {
                    action_clicked = true;
                }
            } else if let Some(info) = uploaded_info {
                if accent_icon_btn(ui, IconKind::CloudCheck, pal)
                    .on_hover_text(t.gdrive_uploaded_tip)
                    .clicked()
                {
                    actions.push(UiAction::GdriveOpenUrl(info.web_view_link.clone()));
                    action_clicked = true;
                }
            } else if small_icon_btn(ui, IconKind::CloudUpload, false, pal)
                .on_hover_text(t.gdrive_upload_clip_tip)
                .clicked()
            {
                actions.push(UiAction::GdriveUploadClip(clip.full_path.clone()));
                action_clicked = true;
            }
        }
        if small_icon_btn(ui, IconKind::Folder, false, pal)
            .on_hover_text(t.clips_reveal_btn)
            .clicked()
        {
            actions.push(UiAction::RevealClip(clip.full_path.clone()));
            action_clicked = true;
        }
        if small_icon_btn(ui, IconKind::Scissors, false, pal)
            .on_hover_text(t.clips_trim_btn)
            .clicked()
        {
            state.open_trim_modal(clip);
            action_clicked = true;
        }
        if small_icon_btn(ui, IconKind::Trash, true, pal)
            .on_hover_text(t.clips_delete)
            .clicked()
        {
            state.open_delete_modal(clip);
            action_clicked = true;
        }
    });

    if !action_clicked {
        let resp = card_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.double_clicked() {
            state.selected_clip_path = Some(clip.full_path.clone());
            actions.push(UiAction::PlayClip(clip.full_path.clone()));
        } else if resp.clicked() {
            state.selected_clip_path = Some(clip.full_path.clone());
        }
    }
}

fn small_icon_btn(ui: &mut Ui, icon: IconKind, is_danger: bool, pal: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(5), pal.btn_hover);
    }
    let col = if resp.hovered() && is_danger {
        pal.danger_fg
    } else if resp.hovered() {
        pal.text_primary
    } else {
        pal.text_secondary
    };
    draw_icon(ui.painter(), rect.center(), 13.5, icon, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn accent_icon_btn(ui: &mut Ui, icon: IconKind, pal: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    let bg = if resp.hovered() {
        pal.accent_navy_hover
    } else {
        pal.accent_navy
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(5),
        bg,
        Stroke::new(1.0, pal.accent_navy_border),
        egui::StrokeKind::Inside,
    );
    draw_icon(ui.painter(), rect.center(), 13.5, icon, pal.accent_fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn render_inspector_column(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &ViewSnapshot<'_>,
    t: &UiStrings,
    lang: &str,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let selected_clip = state.selected_clip_path.as_ref().and_then(|sel| {
        snap.clips
            .iter()
            .find(|c| c.full_path.eq_ignore_ascii_case(sel))
    });

    // Clip Preview Card
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0, pal.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(t.clips_preview_header)
                    .size(10.5)
                    .strong()
                    .color(pal.text_muted),
            );
            ui.add_space(5.0);

            if let Some(clip) = selected_clip {
                let preview_w = ui.available_width();
                let preview_ratio = if snap.settings.gdrive_enabled { 0.36 } else { 0.44 };
                let (h_min, h_max) = if snap.settings.gdrive_enabled {
                    (84.0, 98.0)
                } else {
                    (100.0, 120.0)
                };
                let preview_h = (preview_w * preview_ratio).clamp(h_min, h_max).round();
                let (prect, presp) = ui.allocate_exact_size(Vec2::new(preview_w, preview_h), Sense::click());
                ui.painter()
                    .rect_filled(prect, CornerRadius::same(6), pal.input_bg);
                if let Some(tex) = state.thumb_textures.get(&clip.thumb_hash) {
                    egui::Image::new((tex.id(), prect.size()))
                        .corner_radius(CornerRadius::same(6))
                        .paint_at(ui, prect);
                }
                let badge_col = if presp.hovered() {
                    pal.accent_navy
                } else {
                    Color32::from_rgba_unmultiplied(8, 8, 10, 200)
                };
                ui.painter().circle(
                    prect.center(),
                    17.0,
                    badge_col,
                    Stroke::new(1.5, pal.accent_navy_border),
                );
                draw_icon(ui.painter(), prect.center(), 14.0, IconKind::Play, Color32::WHITE);
                if presp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    actions.push(UiAction::PlayClip(clip.full_path.clone()));
                }

                ui.add_space(5.0);
                ui.label(
                    RichText::new(&clip.file_name)
                        .size(12.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    RichText::new(format!("{:.1} MB  •  {}", clip.size_mb, clip.modified_display))
                        .size(10.5)
                        .color(pal.text_secondary),
                );
                ui.add_space(6.0);

                if primary_button(ui, t.clips_play, Some(IconKind::Play), true, pal) {
                    actions.push(UiAction::PlayClip(clip.full_path.clone()));
                }
                ui.add_space(4.0);

                ui.columns(2, |cols| {
                    if secondary_button(&mut cols[0], t.clips_trim_btn, Some(IconKind::Scissors), true, pal) {
                        state.open_trim_modal(clip);
                    }
                    if secondary_button(&mut cols[1], "Explorer", Some(IconKind::Folder), true, pal) {
                        actions.push(UiAction::RevealClip(clip.full_path.clone()));
                    }
                });
                if snap.settings.gdrive_enabled {
                    ui.add_space(4.0);
                    let sync_key = clip_sync_key(&clip.file_name, clip.size_bytes);
                    let is_uploading =
                        snap.gdrive.uploading_clip_path.as_deref() == Some(&clip.full_path);
                    let is_queued = snap.gdrive.queued_paths.contains(&clip.full_path);
                    if is_uploading || is_queued {
                        let pct = if is_uploading {
                            (snap.gdrive.upload_progress * 100.0).round() as i32
                        } else {
                            0
                        };
                        let lbl = format!("{} ({}%)", fmt1(t.gdrive_uploading_status, ""), pct)
                            .replace(":  ", " ");
                        let _ = secondary_button(ui, &lbl, Some(IconKind::CloudUpload), false, pal);
                    } else if let Some(info) = snap.gdrive.is_uploaded(&sync_key) {
                        if secondary_button(
                            ui,
                            t.gdrive_open_clip_btn,
                            Some(IconKind::CloudCheck),
                            true,
                            pal,
                        ) {
                            actions.push(UiAction::GdriveOpenUrl(info.web_view_link.clone()));
                        }
                    } else if secondary_button(
                        ui,
                        t.gdrive_upload_clip_btn,
                        Some(IconKind::CloudUpload),
                        true,
                        pal,
                    ) {
                        actions.push(UiAction::GdriveUploadClip(clip.full_path.clone()));
                    }
                }
            } else {
                ui.label(RichText::new(t.clips_empty).size(12.0).color(pal.text_secondary));
            }

            ui.add_space(5.0);
            ui.label(
                RichText::new(&snap.settings.clips_folder)
                    .size(10.0)
                    .color(pal.text_muted),
            );
            ui.add_space(4.0);
            if secondary_button(ui, t.clips_open_folder, Some(IconKind::Folder), true, pal) {
                actions.push(UiAction::OpenClipsFolder);
            }
        });

    ui.add_space(8.0);

    // Buffer Telemetry Card
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0, pal.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let sub = if snap.engine.is_recording {
                    clean_status_text(t.sidebar_status_active)
                } else {
                    clean_status_text(t.sidebar_status_paused)
                };
                ui.label(RichText::new(sub).size(11.5).strong().color(pal.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    status_pill(ui, snap.engine.is_recording, pal);
                });
            });
            ui.add_space(6.0);

            let capture_lbl = if snap.settings.capture_engine.eq_ignore_ascii_case("GDI") {
                "GDI Grab"
            } else {
                "DirectX DDA"
            };
            let tiles = [
                (t.telemetry_buffer, format!("{}s", snap.settings.clip_duration)),
                ("FPS", format!("{}", snap.settings.fps)),
                (
                    ltext(lang, "Bitrate", "Bitrate", "Bitrate", "Bitrate", "Débit", "Бітрейт"),
                    format!("{} Mbps", strip_bitrate_suffix(&snap.settings.bitrate)),
                ),
                (t.telemetry_engine, capture_lbl.to_string()),
            ];

            ui.columns(2, |cols| {
                telemetry_tile(&mut cols[0], tiles[0].0, &tiles[0].1, pal);
                cols[0].add_space(5.0);
                telemetry_tile(&mut cols[0], tiles[2].0, &tiles[2].1, pal);

                telemetry_tile(&mut cols[1], tiles[1].0, &tiles[1].1, pal);
                cols[1].add_space(5.0);
                telemetry_tile(&mut cols[1], tiles[3].0, &tiles[3].1, pal);
            });
        });
}

fn telemetry_tile(ui: &mut Ui, label: &str, value: &str, pal: &Palette) {
    Frame::new()
        .fill(pal.input_bg)
        .stroke(Stroke::new(1.0, pal.card_border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(label).size(10.0).color(pal.text_muted));
            ui.label(RichText::new(value).size(11.5).strong().color(pal.text_primary));
        });
}

fn render_section_header(ui: &mut Ui, title: &str, sub: &str, pal: &Palette) {
    ui.label(RichText::new(title).size(16.0).strong().color(pal.text_primary));
    ui.label(RichText::new(sub).size(11.5).color(pal.text_secondary));
    ui.add_space(10.0);
}

fn settings_card(ui: &mut Ui, pal: &Palette, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0, pal.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
    ui.add_space(10.0);
}

fn divider(ui: &mut Ui, pal: &Palette) {
    ui.add_space(4.0);
    let rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
    ui.painter().rect_filled(rect, CornerRadius::ZERO, pal.row_divider);
    ui.add_space(4.0);
}

fn styled_combo(id: &str, selected_text: &str, width: Option<f32>, pal: &Palette) -> ComboBox<'static> {
    let pal_copy = *pal;
    let mut cb = ComboBox::from_id_salt(id.to_string())
        .selected_text(selected_text.to_string())
        .popup_style(egui::style::StyleModifier::from(move |s: &mut egui::Style| {
            crate::theme::apply_combo_popup_style(s, &pal_copy);
        }));
    if let Some(w) = width {
        cb = cb.width(w);
    }
    cb
}

fn toggle_switch(ui: &mut Ui, value: &mut bool, pal: &Palette) -> bool {
    let size = Vec2::new(38.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if *value { pal.accent_navy } else { pal.toggle_off_bg };
    let border = if *value {
        pal.accent_navy_border
    } else {
        pal.toggle_off_border
    };
    let knob = if *value {
        Color32::WHITE
    } else {
        pal.toggle_off_knob
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        bg,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let knob_x = if *value {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 7.0, knob);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

fn setting_row_toggle(ui: &mut Ui, title: &str, desc: &str, value: &mut bool, pal: &Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 52.0).max(120.0));
            ui.label(RichText::new(title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(desc).size(11.0).color(pal.text_secondary));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            changed = toggle_switch(ui, value, pal);
        });
    });
    changed
}

fn pill_choices<T: PartialEq + Clone>(
    ui: &mut Ui,
    items: &[(&str, T)],
    current: &T,
    pal: &Palette,
) -> Option<T> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
        for (label, val) in items {
            let active = val == current;
            let text_w = ui
                .painter()
                .layout_no_wrap((*label).to_string(), egui::FontId::proportional(11.5), pal.text_primary)
                .size()
                .x;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(text_w + 22.0, 28.0), Sense::click());
            let bg = if active {
                pal.accent_navy
            } else if resp.hovered() {
                pal.btn_hover
            } else {
                pal.pill_bg
            };
            let border = if active {
                pal.accent_navy_border
            } else {
                pal.pill_border
            };
            let fg = if active {
                pal.accent_fg
            } else if resp.hovered() {
                pal.text_primary
            } else {
                pal.pill_fg
            };
            ui.painter().rect(
                rect,
                CornerRadius::same(6),
                bg,
                Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *label,
                egui::FontId::proportional(11.5),
                fg,
            );
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !active {
                picked = Some(val.clone());
            }
        }
    });
    picked
}

fn compact_text_commit(
    ui: &mut Ui,
    buf: &mut String,
    suffix: &str,
    hint: &str,
    pal: &Palette,
) -> bool {
    let mut commit = false;
    Frame::new()
        .fill(pal.input_bg)
        .stroke(Stroke::new(1.0, pal.input_border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let resp = ui.add(
                    TextEdit::singleline(buf)
                        .desired_width(78.0)
                        .hint_text(hint)
                        .frame(Frame::NONE),
                );
                if resp.lost_focus() || (resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                    commit = true;
                }
                if !suffix.is_empty() {
                    ui.label(RichText::new(suffix).size(11.0).color(pal.text_muted));
                }
            });
        });
    commit
}

fn render_video_workspace(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    t: &UiStrings,
    _lang: &str,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    render_section_header(ui, t.section_header_video, t.section_header_video_sub, pal);

    ui.columns(2, |cols| {
        // LEFT COLUMN
        let left = &mut cols[0];
        settings_card(left, pal, |ui| {
            ui.label(RichText::new(t.video_screen_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_screen_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);

            let mons = &snap.system.monitors;
            let active_mon_idx = mons
                .iter()
                .position(|m| m.device_name.eq_ignore_ascii_case(&snap.settings.selected_display_device))
                .unwrap_or_else(|| {
                    if (snap.settings.selected_display_index as usize) < mons.len() {
                        snap.settings.selected_display_index as usize
                    } else {
                        0
                    }
                });
            let active_label = mons
                .get(active_mon_idx)
                .map(|m| {
                    if m.is_primary {
                        format!("{} — {}", m.label, t.screen_primary_badge)
                    } else {
                        m.label.clone()
                    }
                })
                .unwrap_or_else(|| t.screen_primary_default.to_string());

            styled_combo(
                "monitor_combo",
                &active_label,
                Some(ui.available_width().min(280.0)),
                pal,
            )
            .show_ui(ui, |ui| {
                    if mons.is_empty() {
                        let _ = ui.selectable_label(true, t.screen_primary_default);
                    } else {
                        for (idx, m) in mons.iter().enumerate() {
                            let lbl = if m.is_primary {
                                format!("{} — {}", m.label, t.screen_primary_badge)
                            } else {
                                m.label.clone()
                            };
                            if ui.selectable_label(idx == active_mon_idx, lbl).clicked() {
                                snap.settings.selected_display_index = m.index;
                                snap.settings.selected_display_device = m.device_name.clone();
                                actions.push(UiAction::ApplySettings {
                                    need_restart: true,
                                    need_hotkey_reg: false,
                                    enforce_storage: false,
                                });
                            }
                        }
                    }
                });

            divider(ui, pal);

            ui.label(RichText::new(t.video_engine_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_engine_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let cur_eng = if snap.settings.capture_engine.eq_ignore_ascii_case("GDI") {
                "GDI"
            } else {
                "DirectX"
            };
            if let Some(new_eng) = pill_choices(
                ui,
                &[(t.video_engine_dda, "DirectX"), (t.video_engine_gdi, "GDI")],
                &cur_eng,
                pal,
            ) {
                snap.settings.capture_engine = new_eng.to_string();
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.video_cursor_title,
                t.video_cursor_sub,
                &mut snap.settings.capture_cursor,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.advanced_mode_title,
                t.advanced_mode_sub,
                &mut snap.settings.advanced_mode,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }
        });

        // RIGHT COLUMN
        let right = &mut cols[1];
        settings_card(right, pal, |ui| {
            ui.label(RichText::new(t.video_duration_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_duration_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_dur_buf, "s", t.custom_duration_hint, pal) {
                    if let Ok(v) = state.adv_dur_buf.trim().parse::<i32>() {
                        snap.settings.clip_duration = v.clamp(5, 600);
                        state.adv_dur_buf = snap.settings.clip_duration.to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: true,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                }
            } else if let Some(d) = pill_choices(
                ui,
                &[("15s", 15), ("30s", 30), ("60s", 60), ("120s", 120)],
                &snap.settings.clip_duration,
                pal,
            ) {
                snap.settings.clip_duration = d;
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.video_fps_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_fps_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_fps_buf, "FPS", t.custom_fps_hint, pal) {
                    if let Ok(v) = state.adv_fps_buf.trim().parse::<i32>() {
                        snap.settings.fps = v.clamp(15, 360);
                        state.adv_fps_buf = snap.settings.fps.to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: true,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                }
            } else if let Some(f) = pill_choices(
                ui,
                &[("30 FPS", 30), ("60 FPS", 60), ("120 FPS", 120), ("144 FPS", 144)],
                &snap.settings.fps,
                pal,
            ) {
                snap.settings.fps = f;
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.video_bitrate_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_bitrate_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_bit_buf, "Mbps", t.custom_bitrate_hint, pal) {
                    if let Ok(v) = state.adv_bit_buf.trim().parse::<i32>() {
                        let clamped = v.clamp(2, 150);
                        snap.settings.bitrate = format!("{}M", clamped);
                        state.adv_bit_buf = clamped.to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: true,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                }
            } else {
                let cur_bit = snap.settings.bitrate.as_str();
                if let Some(b) = pill_choices(
                    ui,
                    &[("8 Mbps", "8M"), ("12 Mbps", "12M"), ("16 Mbps", "16M")],
                    &cur_bit,
                    pal,
                ) {
                    snap.settings.bitrate = b.to_string();
                    actions.push(UiAction::ApplySettings {
                        need_restart: true,
                        need_hotkey_reg: false,
                        enforce_storage: false,
                    });
                }
            }
        });

        settings_card(right, pal, |ui| {
            ui.label(RichText::new(t.video_folder_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.video_folder_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            Frame::new()
                .fill(pal.input_bg)
                .stroke(Stroke::new(1.0, pal.input_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(&snap.settings.clips_folder)
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                });
            ui.add_space(8.0);
            ui.columns(2, |c| {
                if secondary_button(&mut c[0], t.video_folder_btn, None, true, pal) {
                    actions.push(UiAction::PickClipsFolder);
                }
                if secondary_button(&mut c[1], t.clips_reveal_btn, Some(IconKind::Folder), true, pal) {
                    actions.push(UiAction::OpenClipsFolder);
                }
            });
        });
    });
}

fn render_audio_workspace(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    render_section_header(ui, t.section_header_audio, t.section_header_audio_sub, pal);

    ui.columns(2, |cols| {
        let left = &mut cols[0];
        settings_card(left, pal, |ui| {
            ui.label(RichText::new(t.audio_mic_device_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.audio_mic_device_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);

            let mics = &snap.system.microphones;
            let active_lbl = if snap.settings.selected_mic_id == "default" || snap.settings.selected_mic_id.is_empty() {
                t.audio_mic_default.to_string()
            } else {
                snap.settings.selected_mic_id.clone()
            };
            styled_combo(
                "mic_combo",
                &active_lbl,
                Some(ui.available_width().min(280.0)),
                pal,
            )
            .show_ui(ui, |ui| {
                    for m in mics {
                        let lbl = if m == "default" { t.audio_mic_default } else { m.as_str() };
                        if ui.selectable_label(&snap.settings.selected_mic_id == m, lbl).clicked() {
                            snap.settings.selected_mic_id = m.clone();
                            actions.push(UiAction::ApplySettings {
                                need_restart: true,
                                need_hotkey_reg: false,
                                enforce_storage: false,
                            });
                        }
                    }
                });

            divider(ui, pal);

            // System Volume
            ui.label(RichText::new(t.audio_sys_vol_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.audio_sys_vol_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(4.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_sys_vol_buf, "%", t.custom_volume_hint, pal) {
                    if let Ok(v) = state.adv_sys_vol_buf.trim().parse::<i32>() {
                        snap.settings.system_volume_percent = v.clamp(0, 1000);
                        state.adv_sys_vol_buf = snap.settings.system_volume_percent.to_string();
                        actions.push(UiAction::UpdateVolumes {
                            sys: snap.settings.system_volume_percent,
                            mic: snap.settings.mic_volume_percent,
                            save: true,
                        });
                    }
                }
            } else {
                let mut v = snap.settings.system_volume_percent.clamp(0, 150);
                let resp = ui.add(Slider::new(&mut v, 0..=150).suffix("%").trailing_fill(true));
                if resp.changed() || resp.drag_stopped() {
                    snap.settings.system_volume_percent = v;
                    actions.push(UiAction::UpdateVolumes {
                        sys: v,
                        mic: snap.settings.mic_volume_percent,
                        save: resp.drag_stopped(),
                    });
                }
            }

            divider(ui, pal);

            // Mic Volume
            ui.label(RichText::new(t.audio_mic_vol_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.audio_mic_vol_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(4.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_mic_vol_buf, "%", t.custom_volume_hint, pal) {
                    if let Ok(v) = state.adv_mic_vol_buf.trim().parse::<i32>() {
                        snap.settings.mic_volume_percent = v.clamp(0, 1000);
                        state.adv_mic_vol_buf = snap.settings.mic_volume_percent.to_string();
                        actions.push(UiAction::UpdateVolumes {
                            sys: snap.settings.system_volume_percent,
                            mic: snap.settings.mic_volume_percent,
                            save: true,
                        });
                    }
                }
            } else {
                let mut v = snap.settings.mic_volume_percent.clamp(0, 150);
                let resp = ui.add(Slider::new(&mut v, 0..=150).suffix("%").trailing_fill(true));
                if resp.changed() || resp.drag_stopped() {
                    snap.settings.mic_volume_percent = v;
                    actions.push(UiAction::UpdateVolumes {
                        sys: snap.settings.system_volume_percent,
                        mic: v,
                        save: resp.drag_stopped(),
                    });
                }
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.audio_separate_tracks_title,
                t.audio_separate_tracks_sub,
                &mut snap.settings.separate_audio_tracks,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }
        });

        let right = &mut cols[1];
        settings_card(right, pal, |ui| {
            if setting_row_toggle(
                ui,
                t.audio_play_sound_title,
                t.audio_play_sound_sub,
                &mut snap.settings.play_sound,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.audio_preset_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.audio_preset_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let cur_p = snap.settings.sound_preset.as_str();
            if let Some(np) = pill_choices(
                ui,
                &[
                    (t.sound_preset_default, "Default"),
                    (t.sound_preset_shutter, "Shutter"),
                    (t.sound_preset_ding, "Ding"),
                    (t.sound_preset_retro, "Retro"),
                    (t.sound_preset_custom, "Custom"),
                ],
                &cur_p,
                pal,
            ) {
                snap.settings.sound_preset = np.to_string();
                actions.push(UiAction::PlaySoundPreview);
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.audio_custom_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.audio_custom_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let custom_name = if snap.settings.custom_sound_path.is_empty() {
                t.sound_custom_empty.to_string()
            } else {
                std::path::Path::new(&snap.settings.custom_sound_path)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&snap.settings.custom_sound_path)
                    .to_string()
            };
            ui.label(RichText::new(custom_name).size(11.5).color(pal.text_secondary));
            ui.add_space(6.0);
            if secondary_button(ui, t.audio_custom_btn, None, true, pal) {
                actions.push(UiAction::PickCustomSound);
            }
        });
    });
}

fn render_hotkeys_workspace(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    t: &UiStrings,
    _lang: &str,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    render_section_header(ui, t.section_header_hotkeys, t.section_header_hotkeys_sub, pal);

    ui.columns(2, |cols| {
        let left = &mut cols[0];
        settings_card(left, pal, |ui| {
            ui.label(RichText::new(t.hotkey_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.hotkey_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_hk_buf, "", t.custom_hotkey_hint, pal) {
                    let clean = state.adv_hk_buf.trim().to_ascii_uppercase();
                    if crate::native::parse_hotkey(&clean).is_some() {
                        snap.settings.hotkey = clean.clone();
                        state.adv_hk_buf = clean;
                        actions.push(UiAction::ApplySettings {
                            need_restart: false,
                            need_hotkey_reg: true,
                            enforce_storage: false,
                        });
                    }
                }
            } else {
                let keys = ["F7", "F8", "F9", "F10", "Alt+C"];
                styled_combo("primary_hk_combo", &snap.settings.hotkey, None, pal)
                    .show_ui(ui, |ui| {
                        for k in keys {
                            if ui
                                .selectable_label(snap.settings.hotkey.eq_ignore_ascii_case(k), k)
                                .clicked()
                            {
                                snap.settings.hotkey = k.to_string();
                                actions.push(UiAction::ApplySettings {
                                    need_restart: false,
                                    need_hotkey_reg: true,
                                    enforce_storage: false,
                                });
                            }
                        }
                    });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.hotkey_global_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.hotkey_global_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            Frame::new()
                .fill(pal.status_badge_bg)
                .stroke(Stroke::new(1.0, pal.status_badge_border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.label(RichText::new(t.hotkey_badge_text).size(11.0).color(pal.status_badge_fg));
                });
        });

        let right = &mut cols[1];
        settings_card(right, pal, |ui| {
            if setting_row_toggle(
                ui,
                t.hotkey_secondary_title,
                t.hotkey_secondary_sub,
                &mut snap.settings.secondary_hotkey_enabled,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: true,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.hotkey_secondary_key_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.hotkey_secondary_key_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_sec_hk_buf, "", t.custom_hotkey_hint, pal) {
                    let clean = state.adv_sec_hk_buf.trim().to_ascii_uppercase();
                    if crate::native::parse_hotkey(&clean).is_some() {
                        snap.settings.secondary_hotkey = clean.clone();
                        state.adv_sec_hk_buf = clean;
                        actions.push(UiAction::ApplySettings {
                            need_restart: false,
                            need_hotkey_reg: true,
                            enforce_storage: false,
                        });
                    }
                }
            } else {
                let keys = ["F7", "F11", "F12", "Alt+F8"];
                styled_combo("sec_hk_combo", &snap.settings.secondary_hotkey, None, pal)
                    .show_ui(ui, |ui| {
                        for k in keys {
                            if ui
                                .selectable_label(
                                    snap.settings.secondary_hotkey.eq_ignore_ascii_case(k),
                                    k,
                                )
                                .clicked()
                            {
                                snap.settings.secondary_hotkey = k.to_string();
                                actions.push(UiAction::ApplySettings {
                                    need_restart: false,
                                    need_hotkey_reg: true,
                                    enforce_storage: false,
                                });
                            }
                        }
                    });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.hotkey_secondary_duration_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.hotkey_secondary_duration_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if snap.settings.advanced_mode {
                if compact_text_commit(ui, &mut state.adv_sec_dur_buf, "s", t.custom_duration_hint, pal) {
                    if let Ok(v) = state.adv_sec_dur_buf.trim().parse::<i32>() {
                        snap.settings.secondary_clip_duration = v.clamp(5, 600);
                        state.adv_sec_dur_buf = snap.settings.secondary_clip_duration.to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: true,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                }
            } else if let Some(d) = pill_choices(
                ui,
                &[("60s", 60), ("120s", 120), ("180s", 180), ("300s", 300)],
                &snap.settings.secondary_clip_duration,
                pal,
            ) {
                snap.settings.secondary_clip_duration = d;
                actions.push(UiAction::ApplySettings {
                    need_restart: true,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }
        });
    });
}

fn render_system_workspace(
    ui: &mut Ui,
    _state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    t: &UiStrings,
    _lang: &str,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    render_section_header(ui, t.section_header_system, t.section_header_system_sub, pal);

    ui.columns(2, |cols| {
        // LEFT COLUMN: Preferences + Windows Integration
        let left = &mut cols[0];
        settings_card(left, pal, |ui| {
            ui.label(RichText::new(t.system_lang_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.system_lang_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let langs = [
                ("pl", "Polski"),
                ("en", "English"),
                ("de", "Deutsch"),
                ("es", "Español"),
                ("fr", "Français"),
                ("ua", "Українська"),
            ];
            let cur_lang_name = langs
                .iter()
                .find(|(c, _)| c.eq_ignore_ascii_case(&snap.settings.language))
                .map(|(_, n)| *n)
                .unwrap_or("Polski");
            styled_combo("lang_combo", cur_lang_name, None, pal)
                .show_ui(ui, |ui| {
                    for (code, name) in langs {
                        if ui
                            .selectable_label(snap.settings.language.eq_ignore_ascii_case(code), name)
                            .clicked()
                        {
                            actions.push(UiAction::SetLanguage(code.to_string()));
                        }
                    }
                });

            divider(ui, pal);

            ui.label(RichText::new(t.system_theme_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.system_theme_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let cur_theme = if snap.settings.theme == "Light" {
                "Light"
            } else {
                "Dark"
            };
            if let Some(nt) = pill_choices(
                ui,
                &[(t.theme_dark, "Dark"), (t.theme_light, "Light")],
                &cur_theme,
                pal,
            ) {
                actions.push(UiAction::SetTheme(nt.to_string()));
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.system_hud_title,
                t.system_hud_sub,
                &mut snap.settings.show_notification,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.advanced_mode_title,
                t.advanced_mode_sub,
                &mut snap.settings.advanced_mode,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }
        });

        settings_card(left, pal, |ui| {
            let mut auto = snap.system.auto_start;
            if setting_row_toggle(
                ui,
                t.system_autostart_title,
                t.system_autostart_sub,
                &mut auto,
                pal,
            ) {
                actions.push(UiAction::SetAutostart(auto));
            }

            divider(ui, pal);

            if setting_row_toggle(
                ui,
                t.system_start_min_title,
                t.system_start_min_sub,
                &mut snap.settings.start_minimized,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
            }

            divider(ui, pal);

            let mut desk = snap.system.desktop_shortcut;
            if setting_row_toggle(
                ui,
                t.system_desktop_shortcut_title,
                t.system_desktop_shortcut_sub,
                &mut desk,
                pal,
            ) {
                actions.push(UiAction::SetDesktopShortcut(desk));
            }

            divider(ui, pal);

            let mut sm = snap.system.start_menu_shortcut;
            if setting_row_toggle(
                ui,
                t.system_start_menu_shortcut_title,
                t.system_start_menu_shortcut_sub,
                &mut sm,
                pal,
            ) {
                actions.push(UiAction::SetStartMenuShortcut(sm));
            }
        });

        // RIGHT COLUMN: Storage Manager + About
        let right = &mut cols[1];
        settings_card(right, pal, |ui| {
            if setting_row_toggle(
                ui,
                t.storage_limit_toggle,
                t.storage_sub,
                &mut snap.settings.storage_limit_enabled,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: snap.settings.storage_limit_enabled,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.storage_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.storage_max_size_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            if let Some(gb) = pill_choices(
                ui,
                &[("10 GB", 10), ("25 GB", 25), ("50 GB", 50), ("100 GB", 100)],
                &snap.settings.max_storage_limit_gb,
                pal,
            ) {
                snap.settings.max_storage_limit_gb = gb;
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: snap.settings.storage_limit_enabled,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.storage_age_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.storage_age_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let d7 = fmt1(t.storage_days_format, 7);
            let d14 = fmt1(t.storage_days_format, 14);
            let d30 = fmt1(t.storage_days_format, 30);
            let d60 = fmt1(t.storage_days_format, 60);
            if let Some(age) = pill_choices(
                ui,
                &[
                    (t.storage_disabled, 0),
                    (d7.as_str(), 7),
                    (d14.as_str(), 14),
                    (d30.as_str(), 30),
                    (d60.as_str(), 60),
                ],
                &snap.settings.max_clip_age_days,
                pal,
            ) {
                snap.settings.max_clip_age_days = age;
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: age > 0,
                });
            }

            divider(ui, pal);

            ui.label(RichText::new(t.system_buffer_activity_title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(t.system_buffer_activity_sub).size(11.0).color(pal.text_secondary));
            ui.add_space(6.0);
            let buf_btn = if snap.engine.is_recording {
                t.tray_pause_buffer
            } else {
                t.tray_resume_buffer
            };
            if secondary_button(ui, buf_btn, None, true, pal) {
                actions.push(UiAction::ToggleBuffer);
            }
        });

        settings_card(right, pal, |ui| {
            about_row(ui, t.about_version_title, t.about_version_sub, "Rewind v0.4", pal, false);
            divider(ui, pal);
            about_row(
                ui,
                t.about_gpu_title,
                t.about_gpu_sub,
                &snap.engine.active_encoder_display,
                pal,
                true,
            );
            divider(ui, pal);
            let audio_lbl = format!(
                "WASAPI Stereo {}kHz",
                snap.engine.active_audio_sample_rate.max(8000) / 1000
            );
            about_row(ui, t.about_audio_title, t.about_audio_sub, &audio_lbl, pal, false);
        });
    });
}

fn render_gdrive_workspace(
    ui: &mut Ui,
    state: &mut UiState,
    snap: &mut ViewSnapshot<'_>,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    render_section_header(ui, t.section_header_gdrive, t.section_header_gdrive_sub, pal);

    ui.columns(2, |cols| {
        let left = &mut cols[0];
        settings_card(left, pal, |ui| {
            if setting_row_toggle(
                ui,
                t.gdrive_enable_title,
                t.gdrive_enable_sub,
                &mut snap.settings.gdrive_enabled,
                pal,
            ) {
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
                if snap.settings.gdrive_enabled
                    && snap.settings.gdrive_sync_mode.eq_ignore_ascii_case("Auto")
                    && snap.gdrive.connected
                {
                    actions.push(UiAction::GdriveSyncMissing);
                }
            }

            divider(ui, pal);

            // Connection Status Row
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    let status_lbl = if snap.gdrive.auth_in_progress {
                        t.gdrive_status_connecting
                    } else if snap.gdrive.connected {
                        t.gdrive_status_connected
                    } else {
                        t.gdrive_status_disconnected
                    };
                    ui.label(
                        RichText::new(status_lbl)
                            .size(12.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                    if snap.gdrive.connected && !snap.gdrive.account_email.is_empty() {
                        ui.label(
                            RichText::new(&snap.gdrive.account_email)
                                .size(11.0)
                                .color(pal.accent_slate),
                        );
                    }
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let pill_col = if snap.gdrive.connected {
                        pal.status_live_dot
                    } else {
                        pal.status_paused_dot
                    };
                    let (drect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(drect.center(), 4.5, pill_col);
                });
            });

            ui.add_space(8.0);
            if snap.gdrive.auth_in_progress {
                if secondary_button(ui, t.gdrive_cancel_auth_btn, Some(IconKind::Close), true, pal) {
                    actions.push(UiAction::GdriveCancelConnect);
                }
            } else if snap.gdrive.connected {
                if secondary_button(ui, t.gdrive_disconnect_btn, Some(IconKind::Close), true, pal) {
                    actions.push(UiAction::GdriveDisconnect);
                }
            } else if primary_button(ui, t.gdrive_connect_btn, Some(IconKind::Cloud), true, pal) {
                snap.settings.gdrive_client_id = state.gdrive_client_id_buf.trim().to_string();
                snap.settings.gdrive_client_secret = state.gdrive_client_secret_buf.trim().to_string();
                snap.settings.gdrive_folder_name = state.gdrive_folder_buf.trim().to_string();
                actions.push(UiAction::GdriveConnect);
            }
        });

        settings_card(left, pal, |ui| {
            ui.label(
                RichText::new(t.gdrive_folder_title)
                    .size(12.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.label(
                RichText::new(t.gdrive_folder_sub)
                    .size(11.0)
                    .color(pal.text_secondary),
            );
            ui.add_space(6.0);

            Frame::new()
                .fill(pal.input_bg)
                .stroke(Stroke::new(1.0, pal.input_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    let resp = ui.add(
                        TextEdit::singleline(&mut state.gdrive_folder_buf)
                            .desired_width(ui.available_width())
                            .hint_text("Rewind Clips")
                            .frame(Frame::NONE),
                    );
                    if resp.lost_focus()
                        || (resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                    {
                        let cleaned = state.gdrive_folder_buf.trim().to_string();
                        snap.settings.gdrive_folder_name = if cleaned.is_empty() {
                            "Rewind Clips".to_string()
                        } else {
                            cleaned
                        };
                        state.gdrive_folder_buf = snap.settings.gdrive_folder_name.clone();
                        actions.push(UiAction::ApplySettings {
                            need_restart: false,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                });

            ui.add_space(8.0);
            if secondary_button(
                ui,
                t.gdrive_open_folder_btn,
                Some(IconKind::Folder),
                snap.gdrive.connected,
                pal,
            ) {
                let cleaned = state.gdrive_folder_buf.trim().to_string();
                if !cleaned.is_empty() {
                    snap.settings.gdrive_folder_name = cleaned;
                    actions.push(UiAction::ApplySettings {
                        need_restart: false,
                        need_hotkey_reg: false,
                        enforce_storage: false,
                    });
                }
                actions.push(UiAction::GdriveOpenFolder);
            }
        });

        let right = &mut cols[1];
        settings_card(right, pal, |ui| {
            ui.label(
                RichText::new(t.gdrive_sync_mode_title)
                    .size(12.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.label(
                RichText::new(t.gdrive_sync_mode_sub)
                    .size(11.0)
                    .color(pal.text_secondary),
            );
            ui.add_space(8.0);

            let cur_mode = if snap.settings.gdrive_sync_mode.eq_ignore_ascii_case("Auto") {
                "Auto"
            } else {
                "Manual"
            };
            if let Some(new_mode) = pill_choices(
                ui,
                &[(t.gdrive_mode_manual, "Manual"), (t.gdrive_mode_auto, "Auto")],
                &cur_mode,
                pal,
            ) {
                snap.settings.gdrive_sync_mode = new_mode.to_string();
                actions.push(UiAction::ApplySettings {
                    need_restart: false,
                    need_hotkey_reg: false,
                    enforce_storage: false,
                });
                if new_mode == "Auto" && snap.settings.gdrive_enabled && snap.gdrive.connected {
                    actions.push(UiAction::GdriveSyncMissing);
                }
            }

            ui.add_space(8.0);
            let missing_count = snap.gdrive_missing_count;
            let sync_btn_lbl = fmt1(t.gdrive_sync_all_btn, missing_count);
            if secondary_button(
                ui,
                &sync_btn_lbl,
                Some(IconKind::CloudUpload),
                snap.gdrive.connected && missing_count > 0,
                pal,
            ) {
                actions.push(UiAction::GdriveSyncMissing);
            }
        });

        settings_card(right, pal, |ui| {
            ui.label(
                RichText::new(t.gdrive_creds_title)
                    .size(12.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.label(
                RichText::new(t.gdrive_creds_sub)
                    .size(11.0)
                    .color(pal.text_secondary),
            );
            ui.add_space(6.0);

            ui.label(
                RichText::new(t.gdrive_client_id_label)
                    .size(10.5)
                    .color(pal.text_muted),
            );
            Frame::new()
                .fill(pal.input_bg)
                .stroke(Stroke::new(1.0, pal.input_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    let resp = ui.add(
                        TextEdit::singleline(&mut state.gdrive_client_id_buf)
                            .desired_width(ui.available_width())
                            .hint_text("123456789-xxxx.apps.googleusercontent.com")
                            .frame(Frame::NONE),
                    );
                    if resp.lost_focus()
                        || (resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                    {
                        snap.settings.gdrive_client_id =
                            state.gdrive_client_id_buf.trim().to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: false,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                });

            ui.add_space(6.0);
            ui.label(
                RichText::new(t.gdrive_client_secret_label)
                    .size(10.5)
                    .color(pal.text_muted),
            );
            Frame::new()
                .fill(pal.input_bg)
                .stroke(Stroke::new(1.0, pal.input_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    let resp = ui.add(
                        TextEdit::singleline(&mut state.gdrive_client_secret_buf)
                            .password(true)
                            .desired_width(ui.available_width())
                            .hint_text("GOCSPX-...")
                            .frame(Frame::NONE),
                    );
                    if resp.lost_focus()
                        || (resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                    {
                        snap.settings.gdrive_client_secret =
                            state.gdrive_client_secret_buf.trim().to_string();
                        actions.push(UiAction::ApplySettings {
                            need_restart: false,
                            need_hotkey_reg: false,
                            enforce_storage: false,
                        });
                    }
                });

            ui.add_space(8.0);
            ui.columns(2, |c| {
                if secondary_button(&mut c[0], t.gdrive_load_json_btn, Some(IconKind::Folder), true, pal)
                {
                    actions.push(UiAction::GdriveLoadJson);
                }
                if secondary_button(
                    &mut c[1],
                    t.gdrive_open_console_btn,
                    Some(IconKind::Cloud),
                    true,
                    pal,
                ) {
                    actions.push(UiAction::GdriveOpenConsole);
                }
            });
        });

        settings_card(right, pal, |ui| {
            ui.label(
                RichText::new(t.gdrive_queue_title)
                    .size(12.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(4.0);

            if let Some(ref _path) = snap.gdrive.uploading_clip_path {
                let pct = (snap.gdrive.upload_progress * 100.0).round() as i32;
                let msg = format!(
                    "{} ({}%)",
                    fmt1(t.gdrive_uploading_status, &snap.gdrive.uploading_clip_name),
                    pct
                );
                ui.label(RichText::new(msg).size(11.5).color(pal.text_primary));
                ui.add_space(4.0);
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 7.0), Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, CornerRadius::same(4), pal.input_bg);
                let fill_w = (bar_rect.width() * snap.gdrive.upload_progress).max(4.0);
                let fill_rect =
                    Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height()));
                ui.painter()
                    .rect_filled(fill_rect, CornerRadius::same(4), pal.accent_slate);
            } else {
                let idle = fmt1(t.gdrive_queue_idle, snap.gdrive.uploaded_clips.len());
                ui.label(RichText::new(idle).size(11.5).color(pal.text_secondary));
            }

            if let Some(err) = state
                .gdrive_notice
                .as_deref()
                .or(snap.gdrive.last_error.as_deref())
            {
                ui.add_space(6.0);
                ui.label(RichText::new(err).size(11.0).color(pal.danger_fg));
            }
        });
    });
}

fn about_row(ui: &mut Ui, title: &str, desc: &str, value: &str, pal: &Palette, accent: bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 135.0).max(110.0));
            ui.label(RichText::new(title).size(12.5).color(pal.text_primary));
            ui.label(RichText::new(desc).size(11.0).color(pal.text_secondary));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let col = if accent { pal.accent_slate } else { pal.text_primary };
            ui.label(RichText::new(value).size(11.5).strong().color(col));
        });
    });
}

fn render_trim_modal(
    ui: &mut Ui,
    state: &mut UiState,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let Some(target) = state.trim_target_path.clone() else {
        return;
    };

    Modal::new(Id::unique("trim_modal"))
        .backdrop_color(pal.modal_backdrop)
        .frame(
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0, pal.card_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(18)),
        )
        .show(ui.ctx(), |ui| {
            ui.set_width(360.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t.trim_dialog_title).size(14.0).strong().color(pal.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !state.trim_busy && small_icon_btn(ui, IconKind::Close, false, pal).clicked() {
                        state.trim_target_path = None;
                    }
                });
            });
            ui.label(RichText::new(&state.trim_target_name).size(11.5).color(pal.text_secondary));
            ui.add_space(10.0);

            ui.columns(2, |c| {
                c[0].label(RichText::new(t.trim_start_label).size(11.5).color(pal.text_secondary));
                c[0].add_enabled(!state.trim_busy, TextEdit::singleline(&mut state.trim_start_input));
                c[1].label(RichText::new(t.trim_end_label).size(11.5).color(pal.text_secondary));
                c[1].add_enabled(!state.trim_busy, TextEdit::singleline(&mut state.trim_end_input));
            });

            if let Some(ref err) = state.trim_error {
                ui.add_space(8.0);
                ui.label(RichText::new(err).size(11.5).color(pal.danger_fg));
            }

            ui.add_space(14.0);
            ui.columns(2, |c| {
                if secondary_button(&mut c[0], t.trim_cancel_btn, None, !state.trim_busy, pal) {
                    state.trim_target_path = None;
                }
                let save_lbl = if state.trim_busy {
                    t.trim_processing
                } else {
                    t.trim_save_btn
                };
                if primary_button(&mut c[1], save_lbl, None, !state.trim_busy, pal) {
                    let s_sec = state.trim_start_input.replace(',', ".").trim().parse::<f64>();
                    let e_sec = state.trim_end_input.replace(',', ".").trim().parse::<f64>();
                    match (s_sec, e_sec) {
                        (Ok(s), _) if !s.is_finite() || s < 0.0 => {
                            state.trim_error = Some(t.trim_invalid_start.to_string());
                        }
                        (Ok(s), Ok(e)) if e.is_finite() && e > s => {
                            state.trim_busy = true;
                            state.trim_error = None;
                            actions.push(UiAction::TrimClip {
                                path: target,
                                start_sec: s,
                                end_sec: e,
                            });
                        }
                        (Err(_), _) => {
                            state.trim_error = Some(t.trim_invalid_start.to_string());
                        }
                        _ => {
                            state.trim_error = Some(t.trim_invalid_end.to_string());
                        }
                    }
                }
            });
        });
}

fn render_delete_modal(
    ui: &mut Ui,
    state: &mut UiState,
    t: &UiStrings,
    pal: &Palette,
    actions: &mut Vec<UiAction>,
) {
    let Some(target) = state.delete_target_path.clone() else {
        return;
    };

    Modal::new(Id::unique("delete_modal"))
        .backdrop_color(pal.modal_backdrop)
        .frame(
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0, pal.card_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(18)),
        )
        .show(ui.ctx(), |ui| {
            ui.set_width(360.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t.clips_delete_title).size(14.0).strong().color(pal.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if small_icon_btn(ui, IconKind::Close, false, pal).clicked() {
                        state.delete_target_path = None;
                    }
                });
            });
            ui.add_space(6.0);
            let msg = t.clips_delete_confirm.replace("{0}", &state.delete_target_name);
            ui.label(RichText::new(msg).size(12.0).color(pal.text_secondary));
            ui.add_space(14.0);

            ui.columns(2, |c| {
                if secondary_button(&mut c[0], t.trim_cancel_btn, None, true, pal) {
                    state.delete_target_path = None;
                }
                let w = c[1].available_width();
                let (rect, resp) = c[1].allocate_exact_size(Vec2::new(w, 32.0), Sense::click());
                c[1].painter().rect_filled(
                    rect,
                    CornerRadius::same(7),
                    if resp.hovered() {
                        Color32::from_rgb(206, 80, 90)
                    } else {
                        pal.close_hover_bg
                    },
                );
                draw_btn_content(c[1].painter(), rect, t.clips_delete, None, Color32::WHITE, 12.0);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    state.delete_target_path = None;
                    actions.push(UiAction::DeleteClip(target));
                }
            });
        });
}
