use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{mpsc, Arc, OnceLock};
use std::time::{Duration, Instant};

use egui::ColorImage;
use egui_glow::glow;
use glutin::context::NotCurrentGlContext as _;
use glutin::display::{GetGlDisplay as _, GlDisplay as _};
use glutin::prelude::GlSurface as _;
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton as TrayMouseButton, MouseButtonState as TrayMouseButtonState, TrayIconEvent};
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, ReleaseCapture, UnregisterHotKey, HOT_KEY_MODIFIERS,
};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    GWLP_WNDPROC, HTCAPTION, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_DISPLAYCHANGE, WM_HOTKEY,
    WM_NCLBUTTONDOWN, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WNDPROC,
};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use winit::window::{CursorIcon, Icon as WinitIcon, ResizeDirection, Window, WindowAttributes, WindowId};

use crate::engine::BufferEngine;
use crate::gdrive::{clip_sync_key, parse_client_secret_json, GdriveManager, GdriveSnapshot};
use crate::theme::{apply_egui_visuals, palette};
use crate::tray::{TrayAction, TrayController};
use crate::types::{AppSettings, BackendEvent, ClipItem, EngineStatus, SystemStatus};
use crate::ui_views::{render_app, ToastMode, UiAction, UiState, ViewSnapshot};
use crate::{hud, i18n, native, settings as cfg, sound};

const HOTKEY_ID: i32 = 9001;
const HOTKEY_SECONDARY_ID: i32 = 9002;
const WTS_SESSION_LOCK: usize = 0x7;
const WTS_SESSION_UNLOCK: usize = 0x8;
const PBT_APMSUSPEND: u32 = 0x0004;
const PBT_APMRESUMESUSPEND: u32 = 0x0007;
const PBT_APMRESUMEAUTOMATIC: u32 = 0x0012;

static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static SHOWME_MSG_ID: AtomicIsize = AtomicIsize::new(0);
static IS_EXITING: AtomicBool = AtomicBool::new(false);
static HOOK_PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

#[derive(Debug)]
enum UserEvent {
    Redraw(Duration),
    Backend(BackendEvent),
    Tray(TrayIconEvent),
    Menu(MenuEvent),
    Hotkey(i32),
    SessionLocked(bool),
    PowerSuspend,
    PowerResume,
    DisplayChanged,
    DisplayRestartDebounced(u64),
    HideToTray,
    RetryTray(u8),
    TrimDone(Result<String, String>),
    PickedFolder(Option<PathBuf>),
    PickedCustomSound(Option<PathBuf>),
    PickedClientSecretJson(Option<PathBuf>),
    GdriveUpdated,
    ThumbDecoded { hash: String, image: ColorImage },
}

struct GlutinWindowContext {
    window: Window,
    gl_context: glutin::context::PossiblyCurrentContext,
    #[allow(dead_code)]
    gl_display: glutin::display::Display,
    gl_surface: glutin::surface::Surface<glutin::surface::WindowSurface>,
}

impl GlutinWindowContext {
    unsafe fn new(event_loop: &ActiveEventLoop) -> Self {
        let win_attrs = WindowAttributes::default()
            .with_title("Rewind")
            .with_decorations(false)
            .with_resizable(true)
            .with_inner_size(LogicalSize::new(1040.0, 660.0))
            .with_min_inner_size(LogicalSize::new(900.0, 580.0))
            .with_visible(false)
            .with_window_icon(load_winit_window_icon());

        let config_template = glutin::config::ConfigTemplateBuilder::new()
            .prefer_hardware_accelerated(None)
            .with_depth_size(0)
            .with_stencil_size(0)
            .with_transparency(false);

        let (mut window_opt, gl_config) = glutin_winit::DisplayBuilder::new()
            .with_preference(glutin_winit::ApiPreference::FallbackEgl)
            .with_window_attributes(Some(win_attrs.clone()))
            .build(event_loop, config_template, |mut configs| {
                configs
                    .next()
                    .expect("Failed to find matching OpenGL configuration")
            })
            .expect("Failed to create OpenGL display config");

        let gl_display = gl_config.display();
        let raw_handle = window_opt
            .as_ref()
            .and_then(|w| w.window_handle().ok().map(|h| h.as_raw()));

        let ctx_attrs = glutin::context::ContextAttributesBuilder::new().build(raw_handle);
        let fallback_attrs = glutin::context::ContextAttributesBuilder::new()
            .with_context_api(glutin::context::ContextApi::Gles(None))
            .build(raw_handle);
        let not_current = gl_display
            .create_context(&gl_config, &ctx_attrs)
            .unwrap_or_else(|_| {
                gl_display
                    .create_context(&gl_config, &fallback_attrs)
                    .expect("Failed to create OpenGL context")
            });

        let window = window_opt.take().unwrap_or_else(|| {
            glutin_winit::finalize_window(event_loop, win_attrs, &gl_config)
                .expect("Failed to finalize Rewind window")
        });

        let (w, h): (u32, u32) = window.inner_size().into();
        let width = NonZeroU32::new(w).unwrap_or(NonZeroU32::MIN);
        let height = NonZeroU32::new(h).unwrap_or(NonZeroU32::MIN);
        let raw_win = window
            .window_handle()
            .expect("Failed to get window handle")
            .as_raw();
        let surface_attrs =
            glutin::surface::SurfaceAttributesBuilder::<glutin::surface::WindowSurface>::new()
                .build(raw_win, width, height);

        let gl_surface = gl_display
            .create_window_surface(&gl_config, &surface_attrs)
            .expect("Failed to create OpenGL window surface");
        let gl_context = not_current
            .make_current(&gl_surface)
            .expect("Failed to make OpenGL context current");
        let _ = gl_surface.set_swap_interval(
            &gl_context,
            glutin::surface::SwapInterval::Wait(NonZeroU32::MIN),
        );

        Self {
            window,
            gl_context,
            gl_display,
            gl_surface,
        }
    }

    fn window(&self) -> &Window {
        &self.window
    }

    fn resize(&self, size: PhysicalSize<u32>) {
        if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
            self.gl_surface.resize(&self.gl_context, w, h);
        }
    }

    fn swap_buffers(&self) {
        let _ = self.gl_surface.swap_buffers(&self.gl_context);
    }

    fn get_proc_address(&self, addr: &core::ffi::CStr) -> *const core::ffi::c_void {
        self.gl_display.get_proc_address(addr)
    }
}

struct RewindApp {
    proxy: EventLoopProxy<UserEvent>,
    instance_mutex: isize,
    settings: AppSettings,
    engine: Arc<BufferEngine>,
    gdrive: Arc<GdriveManager>,
    tray: Option<TrayController>,
    start_minimized: bool,
    has_played_intro: bool,

    gl_window: Option<GlutinWindowContext>,
    egui_glow: Option<egui_glow::EguiGlow>,
    hwnd_isize: isize,
    repaint_delay: Duration,
    last_cursor: Option<PhysicalPosition<f64>>,

    ui_state: UiState,
    cached_system: SystemStatus,
    cached_clips: Vec<ClipItem>,
    cached_total_clips: usize,
    cached_total_mb: f64,
    cached_engine: EngineStatus,
    gdrive_missing_count: usize,
    display_change_gen: u64,
    snapshot_dirty: bool,
}

impl RewindApp {
    fn new(
        proxy: EventLoopProxy<UserEvent>,
        instance_mutex: isize,
        settings: AppSettings,
        engine: Arc<BufferEngine>,
        start_minimized: bool,
    ) -> Self {
        let ui_state = UiState::new(&settings);
        let gd_proxy = proxy.clone();
        let gdrive = Arc::new(GdriveManager::new(Arc::new(move || {
            let _ = gd_proxy.send_event(UserEvent::GdriveUpdated);
        })));
        let cached_engine = engine.status();
        let cached_system = SystemStatus {
            desktop_shortcut: cfg::is_desktop_shortcut_created(),
            start_menu_shortcut: cfg::is_start_menu_shortcut_created(),
            auto_start: cfg::is_autostart_enabled(),
            monitors: native::enumerate_monitors(),
            microphones: native::enumerate_microphones(),
        };
        Self {
            proxy,
            instance_mutex,
            settings,
            engine,
            gdrive,
            tray: None,
            start_minimized,
            has_played_intro: false,
            gl_window: None,
            egui_glow: None,
            hwnd_isize: 0,
            repaint_delay: Duration::MAX,
            last_cursor: None,
            ui_state,
            cached_system,
            cached_clips: Vec::new(),
            cached_total_clips: 0,
            cached_total_mb: 0.0,
            cached_engine,
            gdrive_missing_count: 0,
            display_change_gen: 0,
            snapshot_dirty: true,
        }
    }

    fn count_missing_gdrive(clips: &[ClipItem], gd: &GdriveSnapshot) -> usize {
        clips
            .iter()
            .filter(|c| {
                let key = clip_sync_key(&c.file_name, c.size_bytes);
                !gd.uploaded_clips.contains_key(&key)
                    && !gd.queued_paths.contains(&c.full_path)
                    && gd.uploading_clip_path.as_deref() != Some(c.full_path.as_str())
            })
            .count()
    }

    fn recompute_gdrive_missing(&mut self) {
        let gd = self.gdrive.snapshot();
        if self.ui_state.search_query.trim().is_empty() {
            self.gdrive_missing_count = Self::count_missing_gdrive(&self.cached_clips, &gd);
        } else {
            let (all_clips, _, _) = self.engine.list_clips("");
            self.gdrive_missing_count = Self::count_missing_gdrive(&all_clips, &gd);
        }
    }

    fn refresh_snapshot_if_dirty(&mut self) {
        if !self.snapshot_dirty {
            return;
        }
        self.snapshot_dirty = false;
        let (clips, total_clips, total_mb) = self.engine.list_clips(&self.ui_state.search_query);
        self.cached_clips = clips;
        self.cached_total_clips = total_clips;
        self.cached_total_mb = total_mb;
        self.cached_engine = self.engine.status();
        self.recompute_gdrive_missing();
        self.cached_system = SystemStatus {
            desktop_shortcut: cfg::is_desktop_shortcut_created(),
            start_menu_shortcut: cfg::is_start_menu_shortcut_created(),
            auto_start: cfg::is_autostart_enabled(),
            monitors: native::enumerate_monitors(),
            microphones: native::enumerate_microphones(),
        };
    }

    fn sync_missing_clips_to_gdrive(&mut self) {
        let gd = self.gdrive.snapshot();
        if !gd.connected {
            let strings = i18n::strings_for_lang(&self.settings.language);
            self.ui_state.gdrive_notice = Some(strings.gdrive_need_connect.to_string());
            return;
        }
        let (clips, _, _) = self.engine.list_clips("");
        let mut to_upload = Vec::new();
        for c in clips {
            let key = clip_sync_key(&c.file_name, c.size_bytes);
            if !gd.uploaded_clips.contains_key(&key)
                && !gd.queued_paths.contains(&c.full_path)
                && gd.uploading_clip_path.as_deref() != Some(c.full_path.as_str())
            {
                to_upload.push(c.full_path);
            }
        }
        if !to_upload.is_empty() {
            self.gdrive.enqueue_upload(
                to_upload,
                self.settings.gdrive_client_id.clone(),
                self.settings.gdrive_client_secret.clone(),
                self.settings.gdrive_folder_name.clone(),
            );
        }
    }

    fn maybe_play_intro(&mut self) {
        let visible = self
            .gl_window
            .as_ref()
            .and_then(|g| g.window().is_visible())
            .unwrap_or(false);
        if visible && !self.has_played_intro {
            self.has_played_intro = true;
            self.ui_state.intro_start = Some(Instant::now());
            if let Some(ref g) = self.gl_window {
                g.window().request_redraw();
            }
        }
    }

    fn show_and_activate(&mut self) {
        if let Some(ref g) = self.gl_window {
            let win = g.window();
            win.set_visible(true);
            win.set_minimized(false);
            win.focus_window();
        }
        if self.hwnd_isize != 0 {
            unsafe {
                let h = HWND(self.hwnd_isize as *mut _);
                let _ = ShowWindow(h, SW_SHOW);
                let _ = ShowWindow(h, SW_RESTORE);
                let _ = SetForegroundWindow(h);
            }
        }
        self.snapshot_dirty = true;
        self.maybe_play_intro();
        if let Some(ref g) = self.gl_window {
            g.window().request_redraw();
        }
    }

    fn hide_to_tray(&self) {
        if let Some(ref g) = self.gl_window {
            g.window().set_visible(false);
        }
    }

    fn toggle_window_visibility(&mut self) {
        let visible = self
            .gl_window
            .as_ref()
            .and_then(|g| g.window().is_visible())
            .unwrap_or(false);
        let minimized = self
            .gl_window
            .as_ref()
            .and_then(|g| g.window().is_minimized())
            .unwrap_or(false);
        if visible && !minimized {
            self.hide_to_tray();
        } else {
            self.show_and_activate();
        }
    }

    fn spawn_thumb_decode(&self, hash: String) {
        let Some(path) = self.engine.thumb_cache_path_for_hash(&hash) else {
            return;
        };
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            if let Some(image) = decode_image_file(&path) {
                let _ = proxy.send_event(UserEvent::ThumbDecoded { hash, image });
            }
        });
    }

    fn handle_actions(&mut self, actions: Vec<UiAction>) {
        let mut theme_changed = false;
        for action in actions {
            match action {
                UiAction::DragWindow => {
                    if self.hwnd_isize != 0 {
                        unsafe {
                            let _ = ReleaseCapture();
                            let _ = SendMessageW(
                                HWND(self.hwnd_isize as *mut _),
                                WM_NCLBUTTONDOWN,
                                WPARAM(HTCAPTION as usize),
                                LPARAM(0),
                            );
                        }
                    }
                }
                UiAction::MinimizeToTray | UiAction::CloseToTray => {
                    self.hide_to_tray();
                }
                UiAction::ToggleTheme => {
                    self.settings.theme = if self.settings.theme == "Light" {
                        "Dark".to_string()
                    } else {
                        "Light".to_string()
                    };
                    cfg::save_settings(&mut self.settings);
                    theme_changed = true;
                }
                UiAction::SetTheme(th) => {
                    self.settings.theme = if th == "Light" {
                        "Light".to_string()
                    } else {
                        "Dark".to_string()
                    };
                    cfg::save_settings(&mut self.settings);
                    theme_changed = true;
                }
                UiAction::SetLanguage(lang) => {
                    self.settings.language = lang;
                    cfg::save_settings(&mut self.settings);
                    if let Some(ref t) = self.tray {
                        t.update(
                            &self.settings.language,
                            &self.settings.hotkey,
                            self.engine.status().is_recording,
                        );
                    }
                    self.snapshot_dirty = true;
                }
                UiAction::ToggleBuffer => {
                    let next_active = !self.settings.buffer_active;
                    self.settings.buffer_active = next_active;
                    cfg::save_settings(&mut self.settings);
                    self.engine.update_settings(self.settings.clone());
                    if let Some(ref t) = self.tray {
                        t.update(
                            &self.settings.language,
                            &self.settings.hotkey,
                            next_active,
                        );
                    }
                    self.snapshot_dirty = true;
                }
                UiAction::SaveClip(dur_override) => {
                    self.engine.save_clip(dur_override);
                }
                UiAction::SearchChanged => {
                    self.snapshot_dirty = true;
                }
                UiAction::PlayClip(p) => {
                    native::open_file_default(&p);
                }
                UiAction::RevealClip(p) => {
                    native::reveal_in_explorer(&p);
                }
                UiAction::OpenClipsFolder => {
                    ensure_and_open_clips_folder(&self.settings.clips_folder);
                }
                UiAction::PickClipsFolder => {
                    let initial = self.settings.clips_folder.clone();
                    let p_clone = self.proxy.clone();
                    std::thread::spawn(move || {
                        let mut dlg = rfd::FileDialog::new();
                        if !initial.is_empty() {
                            dlg = dlg.set_directory(&initial);
                        }
                        let picked = dlg.pick_folder();
                        let _ = p_clone.send_event(UserEvent::PickedFolder(picked));
                    });
                }
                UiAction::PickCustomSound => {
                    let p_clone = self.proxy.clone();
                    std::thread::spawn(move || {
                        let picked = rfd::FileDialog::new()
                            .add_filter("Audio Files", &["wav", "mp3"])
                            .pick_file();
                        let _ = p_clone.send_event(UserEvent::PickedCustomSound(picked));
                    });
                }
                UiAction::PlaySoundPreview => {
                    sound::configure(&self.settings);
                    sound::play_preview(&self.settings.sound_preset, &self.settings.custom_sound_path);
                }
                UiAction::DeleteClip(p) => {
                    let _ = self.engine.delete_clip(&p);
                    self.snapshot_dirty = true;
                }
                UiAction::TrimClip {
                    path,
                    start_sec,
                    end_sec,
                } => {
                    let eng = Arc::clone(&self.engine);
                    let p_clone = self.proxy.clone();
                    std::thread::spawn(move || {
                        let res = eng.trim_clip(path, start_sec, end_sec);
                        let _ = p_clone.send_event(UserEvent::TrimDone(res));
                    });
                }
                UiAction::UpdateVolumes { sys, mic, save } => {
                    self.settings.system_volume_percent = sys.clamp(0, 1000);
                    self.settings.mic_volume_percent = mic.clamp(0, 1000);
                    self.engine.update_audio_volumes(
                        self.settings.system_volume_percent,
                        self.settings.mic_volume_percent,
                    );
                    if save {
                        cfg::save_settings(&mut self.settings);
                    }
                }
                UiAction::SetAutostart(en) => {
                    let _ = cfg::set_autostart(en);
                    self.settings.auto_start = cfg::is_autostart_enabled();
                    cfg::save_settings(&mut self.settings);
                    self.snapshot_dirty = true;
                }
                UiAction::SetDesktopShortcut(en) => {
                    let _ = cfg::set_desktop_shortcut(en);
                    self.snapshot_dirty = true;
                }
                UiAction::SetStartMenuShortcut(en) => {
                    let _ = cfg::set_start_menu_shortcut(en);
                    self.snapshot_dirty = true;
                }
                UiAction::ApplySettings {
                    need_restart: _,
                    need_hotkey_reg,
                    enforce_storage,
                } => {
                    cfg::save_settings(&mut self.settings);
                    self.engine.update_settings(self.settings.clone());
                    if need_hotkey_reg && self.hwnd_isize != 0 {
                        if let Some(err) = register_global_hotkeys(self.hwnd_isize, &self.settings) {
                            self.ui_state.status_banner = Some((err, true));
                        } else {
                            self.ui_state.status_banner = None;
                        }
                        if let Some(ref t) = self.tray {
                            t.update(
                                &self.settings.language,
                                &self.settings.hotkey,
                                self.engine.status().is_recording,
                            );
                        }
                    }
                    if enforce_storage {
                        let eng = Arc::clone(&self.engine);
                        std::thread::spawn(move || eng.enforce_storage_limits());
                    }
                    self.snapshot_dirty = true;
                }
                UiAction::GdriveConnect => {
                    self.ui_state.gdrive_notice = None;
                    cfg::save_settings(&mut self.settings);
                    self.gdrive.start_connect(
                        self.settings.gdrive_client_id.clone(),
                        self.settings.gdrive_client_secret.clone(),
                        self.settings.gdrive_folder_name.clone(),
                        self.settings.language.clone(),
                    );
                }
                UiAction::GdriveCancelConnect => {
                    self.gdrive.cancel_connect();
                }
                UiAction::GdriveDisconnect => {
                    self.ui_state.gdrive_notice = None;
                    self.gdrive.disconnect();
                }
                UiAction::GdriveLoadJson => {
                    let p_clone = self.proxy.clone();
                    std::thread::spawn(move || {
                        let picked = rfd::FileDialog::new()
                            .add_filter("OAuth JSON", &["json"])
                            .pick_file();
                        let _ = p_clone.send_event(UserEvent::PickedClientSecretJson(picked));
                    });
                }
                UiAction::GdriveOpenConsole => {
                    native::open_file_default("https://console.cloud.google.com/apis/credentials");
                }
                UiAction::GdriveOpenFolder => {
                    self.gdrive.open_or_create_folder(
                        self.settings.gdrive_client_id.clone(),
                        self.settings.gdrive_client_secret.clone(),
                        self.settings.gdrive_folder_name.clone(),
                    );
                }
                UiAction::GdriveUploadClip(path) => {
                    if self.gdrive.snapshot().connected {
                        self.ui_state.gdrive_notice = None;
                        self.gdrive.enqueue_upload(
                            vec![path],
                            self.settings.gdrive_client_id.clone(),
                            self.settings.gdrive_client_secret.clone(),
                            self.settings.gdrive_folder_name.clone(),
                        );
                    } else {
                        let strings = i18n::strings_for_lang(&self.settings.language);
                        self.ui_state.gdrive_notice = Some(strings.gdrive_need_connect.to_string());
                        self.ui_state.active_tab = 5;
                    }
                }
                UiAction::GdriveOpenUrl(url) => {
                    native::open_file_default(&url);
                }
                UiAction::GdriveSyncMissing => {
                    self.sync_missing_clips_to_gdrive();
                }
            }
        }

        if theme_changed {
            let is_dark = self.settings.theme != "Light";
            native::apply_win32_preferred_app_mode(is_dark);
            if self.hwnd_isize != 0 {
                native::apply_dwm_attributes(self.hwnd_isize, is_dark);
            }
            if let Some(ref eg) = self.egui_glow {
                apply_egui_visuals(&eg.egui_ctx, &palette(is_dark));
            }
            self.snapshot_dirty = true;
        }
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        self.refresh_snapshot_if_dirty();
        let is_dark = self.settings.theme != "Light";
        let pal = palette(is_dark);

        let Some(gl_win) = self.gl_window.as_ref() else {
            return;
        };
        let Some(eg) = self.egui_glow.as_mut() else {
            return;
        };

        let mut pending_thumb_hashes: Vec<String> = Vec::new();
        let mut actions: Vec<UiAction> = Vec::new();

        // Reset repaint_delay before running egui so stationary frames settle back to ControlFlow::Wait
        // instead of pinning the UI thread in ControlFlow::Poll at 100% CPU.
        self.repaint_delay = Duration::MAX;

        let gd_snap: GdriveSnapshot = self.gdrive.snapshot();
        {
            let mut snap = ViewSnapshot {
                settings: &mut self.settings,
                engine: &self.cached_engine,
                system: &self.cached_system,
                gdrive: &gd_snap,
                gdrive_missing_count: self.gdrive_missing_count,
                clips: &self.cached_clips,
                total_clips: self.cached_total_clips,
                total_mb: self.cached_total_mb,
            };
            let mut req_thumb = |hash: &str| {
                pending_thumb_hashes.push(hash.to_string());
            };
            eg.run(gl_win.window(), |ui| {
                actions = render_app(ui, &mut self.ui_state, &mut snap, &pal, &mut req_thumb);
            });
        }

        let bg = pal.window_bg;
        let phys_size: [u32; 2] = gl_win.window().inner_size().into();
        eg.painter.clear(
            phys_size,
            [
                bg.r() as f32 / 255.0,
                bg.g() as f32 / 255.0,
                bg.b() as f32 / 255.0,
                1.0,
            ],
        );
        eg.paint(gl_win.window());
        gl_win.swap_buffers();

        for h in pending_thumb_hashes {
            self.spawn_thumb_decode(h);
        }
        if !actions.is_empty() {
            self.handle_actions(actions);
            if let Some(ref g) = self.gl_window {
                g.window().request_redraw();
            }
        }

        let visible = self
            .gl_window
            .as_ref()
            .and_then(|g| g.window().is_visible())
            .unwrap_or(false);
        if !visible {
            event_loop.set_control_flow(ControlFlow::Wait);
        } else if self.ui_state.intro_start.is_some() || self.repaint_delay.is_zero() {
            if let Some(ref g) = self.gl_window {
                g.window().request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::Wait);
        } else if let Some(target_t) = Instant::now().checked_add(self.repaint_delay) {
            event_loop.set_control_flow(ControlFlow::WaitUntil(target_t));
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}

impl ApplicationHandler<UserEvent> for RewindApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gl_window.is_some() {
            return;
        }

        let gl_win = unsafe { GlutinWindowContext::new(event_loop) };
        let gl = Arc::new(unsafe {
            glow::Context::from_loader_function(|s| {
                if let Ok(c) = std::ffi::CString::new(s) {
                    gl_win.get_proc_address(c.as_c_str())
                } else {
                    std::ptr::null()
                }
            })
        });

        if let Ok(RawWindowHandle::Win32(h)) = gl_win.window().window_handle().map(|wh| wh.as_raw()) {
            self.hwnd_isize = h.hwnd.get() as isize;
        }
        let is_dark = self.settings.theme != "Light";
        native::apply_win32_preferred_app_mode(is_dark);
        if self.hwnd_isize != 0 {
            native::apply_dwm_attributes(self.hwnd_isize, is_dark);
            install_win32_hook(self.hwnd_isize);
            if let Some(err) = register_global_hotkeys(self.hwnd_isize, &self.settings) {
                self.ui_state.status_banner = Some((err, true));
            }
        }

        let eg = egui_glow::EguiGlow::new(event_loop, Arc::clone(&gl), None, None, true);
        install_windows_fonts(&eg.egui_ctx);
        apply_egui_visuals(&eg.egui_ctx, &palette(is_dark));
        if let Some(logo_img) = decode_image_bytes(LOGO_PNG) {
            self.ui_state.set_logo_image(&eg.egui_ctx, logo_img);
        }

        let repaint_proxy = egui::mutex::Mutex::new(self.proxy.clone());
        eg.egui_ctx.set_request_repaint_callback(move |info| {
            let _ = repaint_proxy
                .lock()
                .send_event(UserEvent::Redraw(info.delay));
        });

        let initial_rec = self.engine.status().is_recording;
        self.tray =
            TrayController::new(&self.settings.language, &self.settings.hotkey, initial_rec).ok();
        if self.tray.is_none() {
            let retry_proxy = self.proxy.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1500));
                let _ = retry_proxy.send_event(UserEvent::RetryTray(1));
            });
        }

        if self.settings.buffer_active {
            let eng_boot = Arc::clone(&self.engine);
            std::thread::spawn(move || {
                eng_boot.start();
            });
        }

        self.gl_window = Some(gl_win);
        self.egui_glow = Some(eg);

        if !self.start_minimized {
            self.show_and_activate();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match &event {
            WindowEvent::CloseRequested => {
                if !IS_EXITING.load(Ordering::SeqCst) {
                    self.hide_to_tray();
                } else {
                    event_loop.exit();
                }
                return;
            }
            WindowEvent::Resized(phys_size) => {
                if let Some(ref g) = self.gl_window {
                    g.resize(*phys_size);
                }
            }
            WindowEvent::RedrawRequested => {
                self.redraw(event_loop);
                return;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.last_cursor = Some(*position);
                if let Some(ref g) = self.gl_window {
                    let size = g.window().inner_size();
                    if let Some(dir) = hit_test_resize_border(*position, size) {
                        g.window().set_cursor(resize_cursor(dir));
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let (Some(pos), Some(ref g)) = (self.last_cursor, &self.gl_window) {
                    if let Some(dir) = hit_test_resize_border(pos, g.window().inner_size()) {
                        let _ = g.window().drag_resize_window(dir);
                        return;
                    }
                }
            }
            _ => {}
        }

        if let (Some(ref mut eg), Some(ref g)) = (&mut self.egui_glow, &self.gl_window) {
            let resp = eg.on_window_event(g.window(), &event);
            if resp.repaint {
                g.window().request_redraw();
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        let is_redraw_ev = matches!(event, UserEvent::Redraw(_));
        match event {
            UserEvent::Redraw(delay) => {
                self.repaint_delay = delay;
                if delay.is_zero() {
                    if let Some(ref g) = self.gl_window {
                        if g.window().is_visible().unwrap_or(false) {
                            g.window().request_redraw();
                        }
                    }
                }
            }
            UserEvent::Tray(tray_ev) => {
                if let TrayIconEvent::Click {
                    button: TrayMouseButton::Left,
                    button_state: TrayMouseButtonState::Up,
                    ..
                } = tray_ev
                {
                    self.toggle_window_visibility();
                }
            }
            UserEvent::Menu(menu_ev) => {
                if let Some(ref t) = self.tray {
                    if let Some(action) = t.match_menu_id(&menu_ev.id) {
                        match action {
                            TrayAction::SaveClip => {
                                self.engine.save_clip(Some(self.settings.clip_duration));
                            }
                            TrayAction::ToggleBuffer => {
                                self.handle_actions(vec![UiAction::ToggleBuffer]);
                            }
                            TrayAction::OpenWindow => {
                                self.show_and_activate();
                            }
                            TrayAction::OpenFolder => {
                                ensure_and_open_clips_folder(&self.settings.clips_folder);
                            }
                            TrayAction::Exit => {
                                shutdown_app(
                                    self.hwnd_isize,
                                    &self.engine,
                                    self.instance_mutex,
                                    event_loop,
                                );
                            }
                        }
                    }
                }
            }
            UserEvent::Hotkey(id) => {
                if id == HOTKEY_ID {
                    self.engine.save_clip(Some(self.settings.clip_duration));
                } else if id == HOTKEY_SECONDARY_ID && self.settings.secondary_hotkey_enabled {
                    self.engine
                        .save_clip(Some(self.settings.secondary_clip_duration));
                }
            }
            UserEvent::SessionLocked(locked) => self.engine.on_session_locked(locked),
            UserEvent::PowerSuspend => self.engine.on_power_suspend(),
            UserEvent::PowerResume => self.engine.on_power_resume(),
            UserEvent::DisplayChanged => {
                self.display_change_gen = self.display_change_gen.wrapping_add(1);
                let gen = self.display_change_gen;
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(600));
                    let _ = proxy.send_event(UserEvent::DisplayRestartDebounced(gen));
                });
                self.snapshot_dirty = true;
            }
            UserEvent::DisplayRestartDebounced(gen) => {
                if gen == self.display_change_gen && self.engine.status().is_recording {
                    let eng_bg = Arc::clone(&self.engine);
                    std::thread::spawn(move || eng_bg.restart());
                }
                self.snapshot_dirty = true;
            }
            UserEvent::HideToTray => self.hide_to_tray(),
            UserEvent::RetryTray(attempt) => {
                if self.tray.is_none() {
                    let rec_now = self.engine.status().is_recording;
                    self.tray =
                        TrayController::new(&self.settings.language, &self.settings.hotkey, rec_now)
                            .ok();
                    if self.tray.is_none() && attempt < 10 {
                        let retry_proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(Duration::from_millis(1500));
                            let _ = retry_proxy.send_event(UserEvent::RetryTray(attempt + 1));
                        });
                    }
                }
            }
            UserEvent::TrimDone(res) => {
                self.ui_state.trim_busy = false;
                match res {
                    Ok(out_path) => {
                        let name = std::path::Path::new(&out_path)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_string();
                        self.ui_state.trim_target_path = None;
                        self.ui_state.selected_clip_path = Some(out_path.clone());
                        self.ui_state.toast_mode = ToastMode::Trimmed;
                        self.ui_state.toast_file_name = name;
                        self.ui_state.toast_clip_path = out_path;
                        self.snapshot_dirty = true;
                    }
                    Err(err) => {
                        self.ui_state.trim_error = Some(err);
                    }
                }
            }
            UserEvent::PickedFolder(Some(folder)) => {
                self.settings.clips_folder = folder.to_string_lossy().to_string();
                cfg::save_settings(&mut self.settings);
                self.engine.update_settings(self.settings.clone());
                self.snapshot_dirty = true;
            }
            UserEvent::PickedFolder(None) => {}
            UserEvent::PickedCustomSound(Some(file)) => {
                self.settings.custom_sound_path = file.to_string_lossy().to_string();
                self.settings.sound_preset = "Custom".to_string();
                cfg::save_settings(&mut self.settings);
                self.engine.update_settings(self.settings.clone());
                sound::configure(&self.settings);
                sound::play_preview(
                    &self.settings.sound_preset,
                    &self.settings.custom_sound_path,
                );
                self.snapshot_dirty = true;
            }
            UserEvent::PickedCustomSound(None) => {}
            UserEvent::PickedClientSecretJson(Some(file)) => {
                match std::fs::read_to_string(&file) {
                    Ok(raw) => match parse_client_secret_json(&raw) {
                        Ok((cid, sec)) => {
                            self.settings.gdrive_client_id = cid;
                            self.settings.gdrive_client_secret = sec;
                            cfg::save_settings(&mut self.settings);
                            self.ui_state.gdrive_notice = None;
                            self.gdrive.clear_messages();
                            self.snapshot_dirty = true;
                        }
                        Err(e) => {
                            self.ui_state.gdrive_notice = Some(e);
                        }
                    },
                    Err(e) => {
                        self.ui_state.gdrive_notice = Some(format!("Failed to read file: {e}"));
                    }
                }
            }
            UserEvent::PickedClientSecretJson(None) => {}
            UserEvent::GdriveUpdated => {
                if self.gdrive.snapshot().connected {
                    self.ui_state.gdrive_notice = None;
                }
                self.recompute_gdrive_missing();
                self.snapshot_dirty = true;
            }
            UserEvent::ThumbDecoded { hash, image } => {
                if let Some(ref eg) = self.egui_glow {
                    self.ui_state.set_thumb_image(&eg.egui_ctx, hash, image);
                }
            }
            UserEvent::Backend(bev) => match bev {
                BackendEvent::StatusChanged { recording, .. } => {
                    if let Some(ref t) = self.tray {
                        t.update(&self.settings.language, &self.settings.hotkey, recording);
                    }
                    self.snapshot_dirty = true;
                }
                BackendEvent::ClipSaving { duration } => {
                    self.ui_state.toast_mode = ToastMode::Saving;
                    self.ui_state.toast_duration = duration;
                    self.snapshot_dirty = true;
                }
                BackendEvent::ClipSaved { path, duration } => {
                    let file_name = std::path::Path::new(&path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("clip.mp4")
                        .to_string();
                    if self.settings.show_notification {
                        let strings = i18n::strings_for_lang(&self.settings.language);
                        hud::show_toast(
                            &file_name,
                            duration,
                            &path,
                            self.settings.theme != "Light",
                            strings.hud_title_format,
                        );
                    }
                    if self.settings.gdrive_enabled
                        && self.settings.gdrive_sync_mode.eq_ignore_ascii_case("Auto")
                        && self.gdrive.snapshot().connected
                    {
                        self.gdrive.enqueue_upload(
                            vec![path.clone()],
                            self.settings.gdrive_client_id.clone(),
                            self.settings.gdrive_client_secret.clone(),
                            self.settings.gdrive_folder_name.clone(),
                        );
                    }
                    self.ui_state.selected_clip_path = Some(path.clone());
                    self.ui_state.toast_mode = ToastMode::Saved;
                    self.ui_state.toast_file_name = file_name;
                    self.ui_state.toast_duration = duration;
                    self.ui_state.toast_clip_path = path;
                    self.snapshot_dirty = true;
                }
                BackendEvent::ErrorOccurred(err) => {
                    if self.ui_state.toast_mode == ToastMode::Saving {
                        self.ui_state.toast_mode = ToastMode::None;
                    }
                    self.ui_state.status_banner = Some((err, true));
                    self.snapshot_dirty = true;
                }
                BackendEvent::ThumbReady { thumb_url, .. } => {
                    if let Some(hash) = thumb_url
                        .rsplit('/')
                        .next()
                        .and_then(|s| s.strip_suffix(".jpg"))
                    {
                        self.ui_state.thumb_requested.remove(hash);
                    } else {
                        self.ui_state.thumb_requested.clear();
                    }
                    self.snapshot_dirty = true;
                }
                BackendEvent::ClipsChanged | BackendEvent::StateSync => {
                    self.snapshot_dirty = true;
                }
                BackendEvent::ShowWindow => {
                    self.show_and_activate();
                }
                BackendEvent::ExitApp => {
                    shutdown_app(
                        self.hwnd_isize,
                        &self.engine,
                        self.instance_mutex,
                        event_loop,
                    );
                }
            },
        }

        if !is_redraw_ev {
            if let Some(ref g) = self.gl_window {
                if g.window().is_visible().unwrap_or(false) {
                    g.window().request_redraw();
                }
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            if let Some(ref g) = self.gl_window {
                if g.window().is_visible().unwrap_or(false) {
                    g.window().request_redraw();
                }
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(ref mut eg) = self.egui_glow {
            eg.destroy();
        }
    }
}

pub fn run() {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(w!("Rewind.App"));
    }

    let instance_mutex = match native::ensure_single_instance_or_activate() {
        Some(handle) => handle,
        None => return,
    };

    cfg::ensure_app_paths_registered();

    let settings = cfg::load_settings();
    sound::configure(&settings);

    let start_minimized = resolve_start_minimized(&settings);

    let event_loop = EventLoop::<UserEvent>::with_user_event()
        .build()
        .expect("Failed to create Rewind event loop");
    let proxy = event_loop.create_proxy();
    let _ = HOOK_PROXY.set(proxy.clone());

    let (backend_tx, backend_rx) = mpsc::channel::<BackendEvent>();
    let bridge_proxy = proxy.clone();
    std::thread::spawn(move || {
        while let Ok(ev) = backend_rx.recv() {
            if bridge_proxy.send_event(UserEvent::Backend(ev)).is_err() {
                break;
            }
        }
    });

    let engine = Arc::new(BufferEngine::new(settings.clone(), backend_tx));

    let tray_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |ev| {
        let _ = tray_proxy.send_event(UserEvent::Tray(ev));
    }));

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |ev| {
        let _ = menu_proxy.send_event(UserEvent::Menu(ev));
    }));

    let mut app = RewindApp::new(proxy, instance_mutex, settings, engine, start_minimized);
    event_loop.run_app(&mut app).expect("Rewind event loop failed");
}

fn resolve_start_minimized(settings: &AppSettings) -> bool {
    let mut start_min = settings.start_minimized;
    for arg in std::env::args().skip(1) {
        let lower = arg.to_ascii_lowercase();
        if lower == "--minimized" || lower == "-minimized" || lower == "-silent" {
            start_min = true;
        } else if lower == "--show"
            || lower == "-show"
            || lower == "--settings"
            || lower == "-open"
        {
            start_min = false;
        }
    }
    start_min
}

fn ensure_and_open_clips_folder(folder: &str) {
    if folder.is_empty() {
        return;
    }
    let _ = std::fs::create_dir_all(folder);
    native::open_folder(folder);
}

fn install_windows_fonts(ctx: &egui::Context) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let segoe_path = PathBuf::from(&windir).join("Fonts").join("segoeui.ttf");
    if let Ok(bytes) = std::fs::read(&segoe_path) {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "segoe_ui".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            fam.insert(0, "segoe_ui".to_owned());
        }
        ctx.set_fonts(fonts);
    }
}

fn decode_image_file(path: &std::path::Path) -> Option<ColorImage> {
    let bytes = std::fs::read(path).ok()?;
    decode_image_bytes(&bytes)
}

fn decode_image_bytes(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

fn load_winit_window_icon() -> Option<WinitIcon> {
    let img = image::load_from_memory(LOGO_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    WinitIcon::from_rgba(img.into_raw(), w, h).ok()
}

fn hit_test_resize_border(
    pos: PhysicalPosition<f64>,
    size: PhysicalSize<u32>,
) -> Option<ResizeDirection> {
    let m = 6.0;
    let w = size.width as f64;
    let h = size.height as f64;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let left = pos.x < m;
    let right = pos.x >= w - m;
    let top = pos.y < m;
    let bottom = pos.y >= h - m;
    match (left, right, top, bottom) {
        (true, false, true, false) => Some(ResizeDirection::NorthWest),
        (false, true, true, false) => Some(ResizeDirection::NorthEast),
        (true, false, false, true) => Some(ResizeDirection::SouthWest),
        (false, true, false, true) => Some(ResizeDirection::SouthEast),
        (true, false, false, false) => Some(ResizeDirection::West),
        (false, true, false, false) => Some(ResizeDirection::East),
        (false, false, true, false) => Some(ResizeDirection::North),
        (false, false, false, true) => Some(ResizeDirection::South),
        _ => None,
    }
}

fn resize_cursor(dir: ResizeDirection) -> CursorIcon {
    match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::NsResize,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::EwResize,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::NwseResize,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::NeswResize,
    }
}

fn register_global_hotkeys(hwnd_isize: isize, settings: &AppSettings) -> Option<String> {
    let hwnd = HWND(hwnd_isize as *mut _);
    let mut failed_keys = Vec::new();
    unsafe {
        let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
        let _ = UnregisterHotKey(hwnd, HOTKEY_SECONDARY_ID);

        if let Some((mods, vk)) = native::parse_hotkey(&settings.hotkey) {
            if RegisterHotKey(hwnd, HOTKEY_ID, HOT_KEY_MODIFIERS(mods), vk).is_err() {
                failed_keys.push(settings.hotkey.clone());
            }
        }
        if settings.secondary_hotkey_enabled {
            if let Some((mods, vk)) = native::parse_hotkey(&settings.secondary_hotkey) {
                if RegisterHotKey(hwnd, HOTKEY_SECONDARY_ID, HOT_KEY_MODIFIERS(mods), vk).is_err() {
                    failed_keys.push(settings.secondary_hotkey.clone());
                }
            }
        }
    }
    if failed_keys.is_empty() {
        None
    } else {
        let t = i18n::strings_for_lang(&settings.language);
        Some(
            t.hotkey_register_error_format
                .replace("{0}", &failed_keys.join(", ")),
        )
    }
}

fn install_win32_hook(hwnd_isize: isize) {
    let hwnd = HWND(hwnd_isize as *mut _);
    SHOWME_MSG_ID.store(native::showme_message_id() as isize, Ordering::SeqCst);
    unsafe {
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_wndproc as *const () as isize);
        OLD_WNDPROC.store(prev, Ordering::SeqCst);
    }
}

unsafe extern "system" fn hook_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let showme_id = SHOWME_MSG_ID.load(Ordering::SeqCst) as u32;
    if showme_id != 0 && msg == showme_id {
        if let Some(proxy) = HOOK_PROXY.get() {
            let _ = proxy.send_event(UserEvent::Backend(BackendEvent::ShowWindow));
        }
        return LRESULT(0);
    }

    match msg {
        WM_HOTKEY => {
            if let Some(proxy) = HOOK_PROXY.get() {
                let _ = proxy.send_event(UserEvent::Hotkey(wparam.0 as i32));
            }
            return LRESULT(0);
        }
        WM_POWERBROADCAST => {
            if let Some(proxy) = HOOK_PROXY.get() {
                let code = wparam.0 as u32;
                if code == PBT_APMSUSPEND {
                    let _ = proxy.send_event(UserEvent::PowerSuspend);
                } else if code == PBT_APMRESUMEAUTOMATIC || code == PBT_APMRESUMESUSPEND {
                    let _ = proxy.send_event(UserEvent::PowerResume);
                }
            }
        }
        WM_WTSSESSION_CHANGE => {
            if let Some(proxy) = HOOK_PROXY.get() {
                if wparam.0 == WTS_SESSION_LOCK {
                    let _ = proxy.send_event(UserEvent::SessionLocked(true));
                } else if wparam.0 == WTS_SESSION_UNLOCK {
                    let _ = proxy.send_event(UserEvent::SessionLocked(false));
                }
            }
        }
        WM_DISPLAYCHANGE => {
            if let Some(proxy) = HOOK_PROXY.get() {
                let _ = proxy.send_event(UserEvent::DisplayChanged);
            }
        }
        WM_CLOSE => {
            if !IS_EXITING.load(Ordering::SeqCst) {
                if let Some(proxy) = HOOK_PROXY.get() {
                    let _ = proxy.send_event(UserEvent::HideToTray);
                }
                return LRESULT(0);
            }
        }
        _ => {}
    }

    let prev = OLD_WNDPROC.load(Ordering::SeqCst);
    if prev != 0 {
        let orig: WNDPROC = std::mem::transmute(prev);
        CallWindowProcW(orig, hwnd, msg, wparam, lparam)
    } else {
        LRESULT(0)
    }
}

fn shutdown_app(
    hwnd_isize: isize,
    engine: &BufferEngine,
    instance_mutex: isize,
    event_loop: &ActiveEventLoop,
) {
    IS_EXITING.store(true, Ordering::SeqCst);
    unsafe {
        let hwnd = HWND(hwnd_isize as *mut _);
        let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
        let _ = UnregisterHotKey(hwnd, HOTKEY_SECONDARY_ID);
        let _ = WTSUnRegisterSessionNotification(hwnd);
        if instance_mutex != 0 {
            let _ = CloseHandle(HANDLE(instance_mutex as *mut _));
        }
    }
    engine.dispose();
    event_loop.exit();
}
