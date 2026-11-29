use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{mpsc, Arc, OnceLock};

use serde_json::Value;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon as TaoIcon, WindowBuilder};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, RegisterHotKey, ReleaseCapture, UnregisterHotKey,
};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, HTCAPTION, SW_RESTORE, SW_SHOW, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, WM_CLOSE, WM_DISPLAYCHANGE, WM_HOTKEY,
    WM_NCLBUTTONDOWN, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WNDPROC,
};
use wry::http::{Response, StatusCode};
use wry::{WebContext, WebViewBuilder};

use crate::engine::BufferEngine;
use crate::tray::{TrayAction, TrayController};
use crate::types::{AppSettings, AppStateSnapshot, BackendEvent, SystemStatus};
use crate::{hud, i18n, native, settings as cfg, sound};

const HOTKEY_ID: i32 = 9001;
const HOTKEY_SECONDARY_ID: i32 = 9002;
const WTS_SESSION_LOCK: usize = 0x7;
const WTS_SESSION_UNLOCK: usize = 0x8;
const PBT_APMSUSPEND: u32 = 0x0004;
const PBT_APMRESUMESUSPEND: u32 = 0x0007;
const PBT_APMRESUMEAUTOMATIC: u32 = 0x0012;

static INDEX_HTML: &[u8] = include_bytes!("../ui/index.html");
static STYLES_CSS: &[u8] = include_bytes!("../ui/styles.css");
static APP_JS: &[u8] = include_bytes!("../ui/app.js");
static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
static APP_ICO: &[u8] = include_bytes!("../assets/app.ico");

static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static SHOWME_MSG_ID: AtomicIsize = AtomicIsize::new(0);
static IS_EXITING: AtomicBool = AtomicBool::new(false);
static HOOK_PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

#[derive(Debug)]
enum UserEvent {
    Backend(BackendEvent),
    Ipc(String),
    Tray(TrayIconEvent),
    Menu(MenuEvent),
    Hotkey(i32),
    SessionLocked(bool),
    PowerSuspend,
    PowerResume,
    DisplayChanged,
    HideToTray,
    RetryTray(u8),
    TrimDone(Result<String, String>),
    PickedFolder(Option<PathBuf>),
    PickedCustomSound(Option<PathBuf>),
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

    let mut settings = cfg::load_settings();
    sound::configure(&settings);

    let start_minimized = resolve_start_minimized(&settings);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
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

    let window = WindowBuilder::new()
        .with_title("Rewind")
        .with_decorations(false)
        .with_resizable(true)
        .with_inner_size(LogicalSize::new(1040.0, 660.0))
        .with_min_inner_size(LogicalSize::new(900.0, 580.0))
        .with_visible(!start_minimized)
        .with_window_icon(load_tao_window_icon())
        .build(&event_loop)
        .expect("Failed to create Rewind main window");

    let hwnd_isize = window.hwnd() as isize;
    native::apply_dwm_attributes(hwnd_isize, settings.theme != "Light");
    install_win32_hook(hwnd_isize);
    register_global_hotkeys(hwnd_isize, &settings);

    let web_data_dir = cfg::local_app_data_dir().join("Rewind").join("WebView2");
    let _ = std::fs::create_dir_all(&web_data_dir);
    let mut web_context = WebContext::new(Some(web_data_dir));

    let init_bg = if settings.theme == "Light" {
        (244, 245, 247, 255)
    } else {
        (8, 8, 10, 255)
    };
    let proto_engine = Arc::clone(&engine);
    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_background_color(init_bg)
        .with_custom_protocol("rewind".into(), move |_id, request| {
            handle_custom_protocol(request.uri().path(), &proto_engine)
        })
        .with_url("http://rewind.localhost/index.html")
        .with_ipc_handler(move |request| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(request.body().clone()));
        })
        .build(&window)
        .expect("Failed to create Rewind WebView2");

    let tray_proxy = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |ev| {
        let _ = tray_proxy.send_event(UserEvent::Tray(ev));
    }));

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |ev| {
        let _ = menu_proxy.send_event(UserEvent::Menu(ev));
    }));

    let initial_rec = engine.status().is_recording;
    let mut tray = TrayController::new(&settings.language, &settings.hotkey, initial_rec).ok();
    if tray.is_none() {
        let retry_proxy = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            let _ = retry_proxy.send_event(UserEvent::RetryTray(1));
        });
    }

    if settings.buffer_active {
        let eng_boot = Arc::clone(&engine);
        std::thread::spawn(move || {
            eng_boot.start();
        });
    }

    let mut search_query = String::new();
    let mut ui_ready = false;
    let mut has_played_intro = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !IS_EXITING.load(Ordering::SeqCst) {
                    window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(user_ev) => match user_ev {
                UserEvent::Ipc(raw) => {
                    handle_ipc_command(
                        &raw,
                        &window,
                        hwnd_isize,
                        &webview,
                        &engine,
                        &mut settings,
                        &mut search_query,
                        &mut ui_ready,
                        &mut has_played_intro,
                        tray.as_ref(),
                        &proxy,
                        control_flow,
                    );
                }
                UserEvent::Tray(tray_ev) => {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = tray_ev
                    {
                        toggle_window_visibility(
                            &window,
                            hwnd_isize,
                            &webview,
                            ui_ready,
                            &mut has_played_intro,
                        );
                    }
                }
                UserEvent::Menu(menu_ev) => {
                    if let Some(t) = tray.as_ref() {
                        if let Some(action) = t.match_menu_id(&menu_ev.id) {
                            match action {
                                TrayAction::SaveClip => {
                                    engine.save_clip(Some(settings.clip_duration));
                                }
                                TrayAction::ToggleBuffer => {
                                    toggle_buffer(&engine, &mut settings);
                                    push_state(&webview, &engine, &settings, &search_query);
                                    if let Some(t2) = tray.as_ref() {
                                        t2.update(
                                            &settings.language,
                                            &settings.hotkey,
                                            engine.status().is_recording,
                                        );
                                    }
                                }
                                TrayAction::OpenWindow => {
                                    show_and_activate(
                                        &window,
                                        hwnd_isize,
                                        &webview,
                                        ui_ready,
                                        &mut has_played_intro,
                                    );
                                }
                                TrayAction::OpenFolder => {
                                    ensure_and_open_clips_folder(&settings.clips_folder);
                                }
                                TrayAction::Exit => {
                                    shutdown_app(
                                        hwnd_isize,
                                        &engine,
                                        instance_mutex,
                                        control_flow,
                                    );
                                }
                            }
                        }
                    }
                }
                UserEvent::Hotkey(id) => {
                    if id == HOTKEY_ID {
                        engine.save_clip(Some(settings.clip_duration));
                    } else if id == HOTKEY_SECONDARY_ID && settings.secondary_hotkey_enabled {
                        engine.save_clip(Some(settings.secondary_clip_duration));
                    }
                }
                UserEvent::SessionLocked(locked) => {
                    engine.on_session_locked(locked);
                }
                UserEvent::PowerSuspend => {
                    engine.on_power_suspend();
                }
                UserEvent::PowerResume => {
                    engine.on_power_resume();
                }
                UserEvent::DisplayChanged => {
                    if engine.status().is_recording {
                        let eng_bg = Arc::clone(&engine);
                        std::thread::spawn(move || {
                            eng_bg.restart();
                        });
                    }
                    push_state(&webview, &engine, &settings, &search_query);
                }
                UserEvent::HideToTray => {
                    window.set_visible(false);
                }
                UserEvent::RetryTray(attempt) => {
                    if tray.is_none() {
                        let rec_now = engine.status().is_recording;
                        tray = TrayController::new(&settings.language, &settings.hotkey, rec_now).ok();
                        if tray.is_none() && attempt < 10 {
                            let retry_proxy = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(std::time::Duration::from_millis(1500));
                                let _ = retry_proxy.send_event(UserEvent::RetryTray(attempt + 1));
                            });
                        }
                    }
                }
                UserEvent::TrimDone(res) => {
                    match res {
                        Ok(out_path) => {
                            let msg = serde_json::json!({
                                "type": "trim_result",
                                "ok": true,
                                "outPath": out_path
                            });
                            push_js_event(&webview, &msg);
                            push_state(&webview, &engine, &settings, &search_query);
                        }
                        Err(err) => {
                            let msg = serde_json::json!({
                                "type": "trim_result",
                                "ok": false,
                                "error": err
                            });
                            push_js_event(&webview, &msg);
                        }
                    }
                }
                UserEvent::PickedFolder(Some(folder)) => {
                    settings.clips_folder = folder.to_string_lossy().to_string();
                    cfg::save_settings(&mut settings);
                    engine.update_settings(settings.clone());
                    push_state(&webview, &engine, &settings, &search_query);
                }
                UserEvent::PickedFolder(None) => {}
                UserEvent::PickedCustomSound(Some(file)) => {
                    settings.custom_sound_path = file.to_string_lossy().to_string();
                    settings.sound_preset = "Custom".to_string();
                    cfg::save_settings(&mut settings);
                    sound::configure(&settings);
                    sound::play_preview(&settings.sound_preset, &settings.custom_sound_path);
                    push_state(&webview, &engine, &settings, &search_query);
                }
                UserEvent::PickedCustomSound(None) => {}
                UserEvent::Backend(bev) => match bev {
                    BackendEvent::StatusChanged { recording, text } => {
                        if let Some(t) = tray.as_ref() {
                            t.update(&settings.language, &settings.hotkey, recording);
                        }
                        let msg = serde_json::json!({
                            "type": "status",
                            "recording": recording,
                            "text": text,
                            "engine": engine.status()
                        });
                        push_js_event(&webview, &msg);
                    }
                    BackendEvent::ClipSaving { duration } => {
                        let msg = serde_json::json!({
                            "type": "clip_saving",
                            "duration": duration
                        });
                        push_js_event(&webview, &msg);
                    }
                    BackendEvent::ClipSaved { path, duration } => {
                        let file_name = std::path::Path::new(&path)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("clip.mp4")
                            .to_string();
                        if settings.show_notification {
                            let strings = i18n::get_strings(&settings.language);
                            let saved_label = strings
                                .get("HudTitleFormat")
                                .or_else(|| strings.get("hudTitleFormat"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("Replay saved ({0}s)")
                                .to_string();
                            hud::show_toast(
                                &file_name,
                                duration,
                                &path,
                                settings.theme != "Light",
                                &saved_label,
                            );
                        }
                        let msg = serde_json::json!({
                            "type": "clip_saved",
                            "path": path,
                            "fileName": file_name,
                            "duration": duration
                        });
                        push_js_event(&webview, &msg);
                        push_state(&webview, &engine, &settings, &search_query);
                    }
                    BackendEvent::ErrorOccurred(err) => {
                        let msg = serde_json::json!({
                            "type": "error",
                            "message": err
                        });
                        push_js_event(&webview, &msg);
                    }
                    BackendEvent::ThumbReady {
                        clip_path,
                        thumb_url,
                    } => {
                        let msg = serde_json::json!({
                            "type": "thumb_ready",
                            "clipPath": clip_path,
                            "thumbUrl": thumb_url
                        });
                        push_js_event(&webview, &msg);
                    }
                    BackendEvent::ClipsChanged | BackendEvent::StateSync => {
                        push_state(&webview, &engine, &settings, &search_query);
                    }
                    BackendEvent::ShowWindow => {
                        show_and_activate(
                            &window,
                            hwnd_isize,
                            &webview,
                            ui_ready,
                            &mut has_played_intro,
                        );
                    }
                    BackendEvent::ExitApp => {
                        shutdown_app(hwnd_isize, &engine, instance_mutex, control_flow);
                    }
                },
            },
            _ => {}
        }
    });
}

fn resolve_start_minimized(settings: &AppSettings) -> bool {
    let mut start_min = settings.start_minimized;
    for arg in std::env::args().skip(1) {
        let lower = arg.to_ascii_lowercase();
        if lower == "--minimized"
            || lower == "-minimized"
            || lower == "-silent"
        {
            start_min = true;
        } else if lower == "--show"
            || lower == "-show"
            || lower == "--settings"
            || lower == "-open"
        {
            start_min = false;
        }
        // --autostart respects settings.start_minimized instead of forcing tray mode
    }
    start_min
}

fn handle_custom_protocol(
    path: &str,
    engine: &BufferEngine,
) -> Response<Cow<'static, [u8]>> {
    let clean_path = path.split('?').next().unwrap_or(path);
    match clean_path {
        "/" | "/index.html" => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "text/html; charset=utf-8")
            .body(Cow::Borrowed(INDEX_HTML))
            .unwrap(),
        "/styles.css" => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "text/css; charset=utf-8")
            .body(Cow::Borrowed(STYLES_CSS))
            .unwrap(),
        "/app.js" => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "application/javascript; charset=utf-8")
            .body(Cow::Borrowed(APP_JS))
            .unwrap(),
        "/assets/logo.png" => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "image/png")
            .body(Cow::Borrowed(LOGO_PNG))
            .unwrap(),
        p if p.starts_with("/thumb/") => {
            let hash_part = p.trim_start_matches("/thumb/");
            let hash = hash_part.strip_suffix(".jpg").unwrap_or(hash_part);
            if let Some(thumb_path) = engine.thumb_cache_path_for_hash(hash) {
                if let Ok(bytes) = std::fs::read(&thumb_path) {
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header("Content-Type", "image/jpeg")
                        .header("Cache-Control", "public, max-age=86400")
                        .body(Cow::Owned(bytes))
                        .unwrap();
                }
            }
            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Cow::Borrowed(&[] as &[u8]))
                .unwrap()
        }
        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Cow::Borrowed(&[] as &[u8]))
            .unwrap(),
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_ipc_command(
    raw: &str,
    window: &tao::window::Window,
    hwnd: isize,
    webview: &wry::WebView,
    engine: &Arc<BufferEngine>,
    settings: &mut AppSettings,
    search_query: &mut String,
    ui_ready: &mut bool,
    has_played_intro: &mut bool,
    tray: Option<&TrayController>,
    proxy: &EventLoopProxy<UserEvent>,
    _control_flow: &mut ControlFlow,
) {
    let Ok(val) = serde_json::from_str::<Value>(raw) else {
        return;
    };
    let Some(cmd) = val.get("cmd").and_then(|v| v.as_str()) else {
        return;
    };

    match cmd {
        "init" => {
            *ui_ready = true;
            push_state(webview, engine, settings, search_query);
            maybe_play_intro(window, webview, *ui_ready, has_played_intro);
        }
        "drag_window" => unsafe {
            let _ = ReleaseCapture();
            let _ = SendMessageW(
                HWND(hwnd as *mut _),
                WM_NCLBUTTONDOWN,
                WPARAM(HTCAPTION as usize),
                LPARAM(0),
            );
        },
        "minimize" | "close" | "hide_window" => {
            window.set_visible(false);
        }
        "switch_tab" => {
            if val.get("index").and_then(|v| v.as_i64()) == Some(0) {
                push_state(webview, engine, settings, search_query);
            }
        }
        "search_clips" => {
            *search_query = val
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            push_state(webview, engine, settings, search_query);
        }
        "play_clip" => {
            if let Some(p) = val.get("path").and_then(|v| v.as_str()) {
                native::open_file_default(p);
            }
        }
        "reveal_clip" => {
            if let Some(p) = val.get("path").and_then(|v| v.as_str()) {
                native::reveal_in_explorer(p);
            }
        }
        "delete_clip" => {
            if let Some(p) = val.get("path").and_then(|v| v.as_str()) {
                let _ = engine.delete_clip(p);
                push_state(webview, engine, settings, search_query);
            }
        }
        "trim_clip" => {
            let path = val
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let start_sec = val.get("startSec").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let end_sec = val.get("endSec").and_then(|v| v.as_f64()).unwrap_or(0.0);
            if !path.is_empty() && end_sec > start_sec {
                let eng = Arc::clone(engine);
                let p_clone = proxy.clone();
                std::thread::spawn(move || {
                    let res = eng.trim_clip(path, start_sec, end_sec);
                    let _ = p_clone.send_event(UserEvent::TrimDone(res));
                });
            }
        }
        "open_clips_folder" => {
            ensure_and_open_clips_folder(&settings.clips_folder);
        }
        "pick_clips_folder" => {
            let initial = settings.clips_folder.clone();
            let p_clone = proxy.clone();
            std::thread::spawn(move || {
                let mut dlg = rfd::FileDialog::new();
                if !initial.is_empty() {
                    dlg = dlg.set_directory(&initial);
                }
                let picked = dlg.pick_folder();
                let _ = p_clone.send_event(UserEvent::PickedFolder(picked));
            });
        }
        "pick_custom_sound" => {
            let p_clone = proxy.clone();
            std::thread::spawn(move || {
                let picked = rfd::FileDialog::new()
                    .add_filter("Audio Files", &["wav", "mp3"])
                    .pick_file();
                let _ = p_clone.send_event(UserEvent::PickedCustomSound(picked));
            });
        }
        "save_clip" => {
            let dur_override = val
                .get("durationOverride")
                .and_then(|v| v.as_i64())
                .map(|n| n as i32);
            engine.save_clip(dur_override);
        }
        "toggle_buffer" => {
            toggle_buffer(engine, settings);
            if let Some(t) = tray {
                t.update(&settings.language, &settings.hotkey, engine.status().is_recording);
            }
            push_state(webview, engine, settings, search_query);
        }
        "set_theme" => {
            let theme = val.get("theme").and_then(|v| v.as_str()).unwrap_or("Dark");
            settings.theme = if theme == "Light" {
                "Light".to_string()
            } else {
                "Dark".to_string()
            };
            cfg::save_settings(settings);
            native::apply_dwm_attributes(hwnd, settings.theme != "Light");
            let bg = if settings.theme == "Light" {
                (244, 245, 247, 255)
            } else {
                (8, 8, 10, 255)
            };
            let _ = webview.set_background_color(bg);
            push_state(webview, engine, settings, search_query);
        }
        "set_language" => {
            if let Some(lang) = val.get("language").and_then(|v| v.as_str()) {
                settings.language = lang.to_string();
                cfg::save_settings(settings);
                if let Some(t) = tray {
                    t.update(&settings.language, &settings.hotkey, engine.status().is_recording);
                }
                push_state(webview, engine, settings, search_query);
            }
        }
        "update_volumes" => {
            if let Some(sys_v) = val.get("systemVolumePercent").and_then(|v| v.as_i64()) {
                settings.system_volume_percent = (sys_v as i32).clamp(0, 1000);
            }
            if let Some(mic_v) = val.get("micVolumePercent").and_then(|v| v.as_i64()) {
                settings.mic_volume_percent = (mic_v as i32).clamp(0, 1000);
            }
            engine.update_audio_volumes(settings.system_volume_percent, settings.mic_volume_percent);
            if val.get("save").and_then(|v| v.as_bool()).unwrap_or(false) {
                cfg::save_settings(settings);
            }
        }
        "set_autostart" => {
            if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                let _ = cfg::set_autostart(en);
                settings.auto_start = cfg::is_autostart_enabled();
                cfg::save_settings(settings);
                push_state(webview, engine, settings, search_query);
            }
        }
        "set_desktop_shortcut" => {
            if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                let _ = cfg::set_desktop_shortcut(en);
                push_state(webview, engine, settings, search_query);
            }
        }
        "set_start_menu_shortcut" => {
            if let Some(en) = val.get("enabled").and_then(|v| v.as_bool()) {
                let _ = cfg::set_start_menu_shortcut(en);
                push_state(webview, engine, settings, search_query);
            }
        }
        "update_setting" => {
            handle_update_setting(
                &val,
                hwnd,
                webview,
                engine,
                settings,
                search_query,
                tray,
            );
        }
        _ => {}
    }
}

fn handle_update_setting(
    val: &Value,
    hwnd: isize,
    webview: &wry::WebView,
    engine: &Arc<BufferEngine>,
    settings: &mut AppSettings,
    search_query: &str,
    tray: Option<&TrayController>,
) {
    let Some(key) = val.get("key").and_then(|v| v.as_str()) else {
        return;
    };

    let mut need_restart = false;
    let mut need_hotkey_reg = false;

    match key {
        "SelectedDisplay" => {
            if let Some(idx) = val.get("index").and_then(|v| v.as_i64()) {
                settings.selected_display_index = idx as i32;
            }
            if let Some(dev) = val.get("deviceName").and_then(|v| v.as_str()) {
                settings.selected_display_device = dev.to_string();
            }
            need_restart = true;
        }
        "CaptureEngine" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                settings.capture_engine = if v == "GDI" { "GDI" } else { "DirectX" }.to_string();
                need_restart = true;
            }
        }
        "CaptureCursor" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.capture_cursor = v;
                need_restart = true;
            }
        }
        "ClipDuration" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_i64()) {
                settings.clip_duration = (v as i32).clamp(5, 600);
                need_restart = true;
            }
        }
        "Fps" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_i64()) {
                settings.fps = (v as i32).clamp(15, 360);
                need_restart = true;
            }
        }
        "Bitrate" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                settings.bitrate = v.to_string();
                need_restart = true;
            }
        }
        "SelectedMicId" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                settings.selected_mic_id = v.to_string();
                need_restart = true;
            }
        }
        "SeparateAudioTracks" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.separate_audio_tracks = v;
                need_restart = true;
            }
        }
        "PlaySound" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.play_sound = v;
            }
        }
        "SoundPreset" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                settings.sound_preset = v.to_string();
                cfg::save_settings(settings);
                sound::configure(settings);
                sound::play_preview(&settings.sound_preset, &settings.custom_sound_path);
                push_state(webview, engine, settings, search_query);
                return;
            }
        }
        "Hotkey" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                let clean = v.trim().to_ascii_uppercase();
                if native::parse_hotkey(&clean).is_some() {
                    settings.hotkey = clean;
                    need_hotkey_reg = true;
                }
            }
        }
        "SecondaryHotkeyEnabled" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.secondary_hotkey_enabled = v;
                need_hotkey_reg = true;
            }
        }
        "SecondaryHotkey" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_str()) {
                let clean = v.trim().to_ascii_uppercase();
                if native::parse_hotkey(&clean).is_some() {
                    settings.secondary_hotkey = clean;
                    need_hotkey_reg = true;
                }
            }
        }
        "SecondaryClipDuration" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_i64()) {
                settings.secondary_clip_duration = (v as i32).clamp(5, 600);
                need_restart = true;
            }
        }
        "ShowNotification" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.show_notification = v;
            }
        }
        "AdvancedMode" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.advanced_mode = v;
            }
        }
        "StartMinimized" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.start_minimized = v;
            }
        }
        "StorageLimitEnabled" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_bool()) {
                settings.storage_limit_enabled = v;
                cfg::save_settings(settings);
                engine.update_settings(settings.clone());
                if v {
                    engine.enforce_storage_limits();
                }
                push_state(webview, engine, settings, search_query);
                return;
            }
        }
        "MaxStorageLimitGB" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_i64()) {
                settings.max_storage_limit_gb = v as i32;
                cfg::save_settings(settings);
                engine.update_settings(settings.clone());
                if settings.storage_limit_enabled {
                    engine.enforce_storage_limits();
                }
                push_state(webview, engine, settings, search_query);
                return;
            }
        }
        "MaxClipAgeDays" => {
            if let Some(v) = val.get("value").and_then(|x| x.as_i64()) {
                settings.max_clip_age_days = v as i32;
                cfg::save_settings(settings);
                engine.update_settings(settings.clone());
                if settings.max_clip_age_days > 0 {
                    engine.enforce_storage_limits();
                }
                push_state(webview, engine, settings, search_query);
                return;
            }
        }
        _ => return,
    }

    cfg::save_settings(settings);
    engine.update_settings(settings.clone());

    if need_hotkey_reg {
        register_global_hotkeys(hwnd, settings);
        if let Some(t) = tray {
            t.update(&settings.language, &settings.hotkey, engine.status().is_recording);
        }
    }

    if need_restart && engine.status().is_recording {
        let eng_bg = Arc::clone(engine);
        std::thread::spawn(move || {
            eng_bg.restart();
        });
    }

    push_state(webview, engine, settings, search_query);
}

fn toggle_buffer(engine: &Arc<BufferEngine>, settings: &mut AppSettings) {
    if engine.status().is_recording {
        engine.stop();
        settings.buffer_active = false;
    } else {
        settings.buffer_active = true;
        let eng_bg = Arc::clone(engine);
        std::thread::spawn(move || {
            eng_bg.start();
        });
    }
    cfg::save_settings(settings);
}

fn ensure_and_open_clips_folder(folder: &str) {
    if folder.is_empty() {
        return;
    }
    let _ = std::fs::create_dir_all(folder);
    native::open_folder(folder);
}

fn build_snapshot(
    engine: &BufferEngine,
    settings: &AppSettings,
    search_query: &str,
) -> AppStateSnapshot {
    let (clips, total_clips, total_mb) = engine.list_clips(search_query);
    let system = SystemStatus {
        desktop_shortcut: cfg::is_desktop_shortcut_created(),
        start_menu_shortcut: cfg::is_start_menu_shortcut_created(),
        auto_start: cfg::is_autostart_enabled(),
        monitors: native::enumerate_monitors(),
        microphones: native::enumerate_microphones(),
    };
    AppStateSnapshot {
        settings: settings.clone(),
        strings: i18n::get_strings(&settings.language),
        engine: engine.status(),
        system,
        clips,
        total_clips,
        total_mb,
        search_query: search_query.to_string(),
    }
}

fn push_state(
    webview: &wry::WebView,
    engine: &BufferEngine,
    settings: &AppSettings,
    search_query: &str,
) {
    let snapshot = build_snapshot(engine, settings, search_query);
    let msg = serde_json::json!({
        "type": "state",
        "snapshot": snapshot
    });
    push_js_event(webview, &msg);
}

fn push_js_event(webview: &wry::WebView, msg: &Value) {
    if let Ok(json_str) = serde_json::to_string(msg) {
        let script = format!("window.__rewindReceive && window.__rewindReceive({});", json_str);
        let _ = webview.evaluate_script(&script);
    }
}

fn maybe_play_intro(
    window: &tao::window::Window,
    webview: &wry::WebView,
    ui_ready: bool,
    has_played_intro: &mut bool,
) {
    if ui_ready && !*has_played_intro && window.is_visible() {
        *has_played_intro = true;
        let msg = serde_json::json!({ "type": "play_intro" });
        push_js_event(webview, &msg);
    }
}

fn show_and_activate(
    window: &tao::window::Window,
    hwnd: isize,
    webview: &wry::WebView,
    ui_ready: bool,
    has_played_intro: &mut bool,
) {
    window.set_visible(true);
    window.set_minimized(false);
    window.set_focus();
    unsafe {
        let h = HWND(hwnd as *mut _);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = ShowWindow(h, SW_RESTORE);
        let _ = SetForegroundWindow(h);
    }
    maybe_play_intro(window, webview, ui_ready, has_played_intro);
}

fn toggle_window_visibility(
    window: &tao::window::Window,
    hwnd: isize,
    webview: &wry::WebView,
    ui_ready: bool,
    has_played_intro: &mut bool,
) {
    if window.is_visible() && !window.is_minimized() {
        window.set_visible(false);
    } else {
        show_and_activate(window, hwnd, webview, ui_ready, has_played_intro);
    }
}

fn register_global_hotkeys(hwnd_isize: isize, settings: &AppSettings) {
    let hwnd = HWND(hwnd_isize as *mut _);
    unsafe {
        let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
        let _ = UnregisterHotKey(hwnd, HOTKEY_SECONDARY_ID);

        if let Some((mods, vk)) = native::parse_hotkey(&settings.hotkey) {
            let _ = RegisterHotKey(hwnd, HOTKEY_ID, HOT_KEY_MODIFIERS(mods), vk);
        }
        if settings.secondary_hotkey_enabled && !settings.secondary_hotkey.is_empty() {
            if let Some((mods2, vk2)) = native::parse_hotkey(&settings.secondary_hotkey) {
                let _ = RegisterHotKey(hwnd, HOTKEY_SECONDARY_ID, HOT_KEY_MODIFIERS(mods2), vk2);
            }
        }
    }
}

fn install_win32_hook(hwnd_isize: isize) {
    let showme = native::showme_message_id() as isize;
    SHOWME_MSG_ID.store(showme, Ordering::SeqCst);

    unsafe {
        let hwnd = HWND(hwnd_isize as *mut _);
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, hook_wnd_proc as *const () as isize);
        OLD_WNDPROC.store(prev, Ordering::SeqCst);
    }
}

unsafe extern "system" fn hook_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let showme = SHOWME_MSG_ID.load(Ordering::SeqCst) as u32;
    if showme != 0 && msg == showme {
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
    control_flow: &mut ControlFlow,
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
    *control_flow = ControlFlow::Exit;
}

fn load_tao_window_icon() -> Option<TaoIcon> {
    if APP_ICO.len() < 6 {
        return None;
    }
    let ico_type = u16::from_le_bytes([APP_ICO[2], APP_ICO[3]]);
    let count = u16::from_le_bytes([APP_ICO[4], APP_ICO[5]]) as usize;
    if ico_type != 1 || count == 0 || APP_ICO.len() < 6 + count * 16 {
        return None;
    }

    for i in 0..count {
        let off = 6 + i * 16;
        let w = if APP_ICO[off] == 0 { 256 } else { APP_ICO[off] as u32 };
        let h = if APP_ICO[off + 1] == 0 { 256 } else { APP_ICO[off + 1] as u32 };
        let size = u32::from_le_bytes([
            APP_ICO[off + 8],
            APP_ICO[off + 9],
            APP_ICO[off + 10],
            APP_ICO[off + 11],
        ]) as usize;
        let img_off = u32::from_le_bytes([
            APP_ICO[off + 12],
            APP_ICO[off + 13],
            APP_ICO[off + 14],
            APP_ICO[off + 15],
        ]) as usize;
        if img_off + size > APP_ICO.len() || size < 40 {
            continue;
        }
        if &APP_ICO[img_off..img_off + 4] == b"\x89PNG" {
            continue;
        }
        let bpp = u16::from_le_bytes([APP_ICO[img_off + 14], APP_ICO[img_off + 15]]);
        if bpp != 32 {
            continue;
        }
        let dib_size = u32::from_le_bytes([
            APP_ICO[img_off],
            APP_ICO[img_off + 1],
            APP_ICO[img_off + 2],
            APP_ICO[img_off + 3],
        ]) as usize;
        let pixels_off = img_off + dib_size;
        let row_bytes = (w as usize) * 4;
        let total_bytes = row_bytes * (h as usize);
        if pixels_off + total_bytes > APP_ICO.len() {
            continue;
        }
        let mut rgba = vec![0u8; total_bytes];
        for y in 0..(h as usize) {
            let src_row = pixels_off + ((h as usize - 1 - y) * row_bytes);
            let dst_row = y * row_bytes;
            for x in 0..(w as usize) {
                rgba[dst_row + x * 4] = APP_ICO[src_row + x * 4 + 2];
                rgba[dst_row + x * 4 + 1] = APP_ICO[src_row + x * 4 + 1];
                rgba[dst_row + x * 4 + 2] = APP_ICO[src_row + x * 4];
                rgba[dst_row + x * 4 + 3] = APP_ICO[src_row + x * 4 + 3];
            }
        }
        if let Ok(icon) = TaoIcon::from_rgba(rgba, w, h) {
            return Some(icon);
        }
    }
    None
}
