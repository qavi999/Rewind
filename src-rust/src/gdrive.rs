use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WinHttpSetTimeouts, WinHttpWriteData, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_ADDREQ_FLAG_REPLACE, WINHTTP_DISABLE_REDIRECTS,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::System::Com::CoCreateGuid;

use crate::native;
use crate::settings;

const RESUMABLE_CHUNK_BYTES: usize = 4 * 1024 * 1024; // 4 MiB (multiple of 256 KiB for Drive API)
const USER_AGENT: &str = "Rewind/0.4";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadedClipInfo {
    pub drive_file_id: String,
    pub web_view_link: String,
    pub folder_name: String,
    pub uploaded_at_epoch: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GdrivePersistedState {
    pub refresh_token: String,
    pub access_token: String,
    pub expires_at_epoch: u64,
    pub account_email: String,
    pub folder_id: String,
    pub folder_name_cached: String,
    pub uploaded_clips: HashMap<String, UploadedClipInfo>,
}

#[derive(Debug, Clone, Default)]
pub struct GdriveSnapshot {
    pub connected: bool,
    pub auth_in_progress: bool,
    pub account_email: String,
    pub folder_id: String,
    pub folder_name_cached: String,
    pub uploading_clip_path: Option<String>,
    pub uploading_clip_name: String,
    pub upload_progress: f32,
    pub queued_paths: HashSet<String>,
    pub uploaded_clips: HashMap<String, UploadedClipInfo>,
    pub last_error: Option<String>,
    pub last_success: Option<String>,
}

impl GdriveSnapshot {
    pub fn is_uploaded(&self, key: &str) -> Option<&UploadedClipInfo> {
        self.uploaded_clips.get(key)
    }
}

pub fn clip_sync_key(file_name: &str, size_bytes: u64) -> String {
    format!("{file_name}|{size_bytes}")
}

pub enum GdriveCommand {
    Connect {
        client_id: String,
        client_secret: String,
        folder_name: String,
        lang: String,
        cancel: Arc<AtomicBool>,
    },
    Disconnect,
    UploadClips {
        paths: Vec<String>,
        client_id: String,
        client_secret: String,
        folder_name: String,
    },
    EnsureFolder {
        client_id: String,
        client_secret: String,
        folder_name: String,
        open_in_browser: bool,
    },
}

pub struct GdriveManager {
    tx: mpsc::Sender<GdriveCommand>,
    state: Arc<Mutex<GdriveSnapshot>>,
    active_auth_cancel: Mutex<Option<Arc<AtomicBool>>>,
    disconnect_gen: Arc<AtomicU64>,
    notify_ui: Arc<dyn Fn() + Send + Sync>,
}

impl GdriveManager {
    pub fn new(notify_ui: Arc<dyn Fn() + Send + Sync>) -> Self {
        let persisted = load_persisted_state();
        let initial = GdriveSnapshot {
            connected: !persisted.refresh_token.is_empty(),
            auth_in_progress: false,
            account_email: persisted.account_email.clone(),
            folder_id: persisted.folder_id.clone(),
            folder_name_cached: persisted.folder_name_cached.clone(),
            uploading_clip_path: None,
            uploading_clip_name: String::new(),
            upload_progress: 0.0,
            queued_paths: HashSet::new(),
            uploaded_clips: persisted.uploaded_clips.clone(),
            last_error: None,
            last_success: None,
        };

        let state = Arc::new(Mutex::new(initial));
        let disconnect_gen = Arc::new(AtomicU64::new(0));
        let (tx, rx) = mpsc::channel::<GdriveCommand>();

        let state_bg = Arc::clone(&state);
        let gen_bg = Arc::clone(&disconnect_gen);
        let notify_bg = Arc::clone(&notify_ui);
        std::thread::spawn(move || worker_loop(rx, state_bg, gen_bg, notify_bg));

        Self {
            tx,
            state,
            active_auth_cancel: Mutex::new(None),
            disconnect_gen,
            notify_ui,
        }
    }

    pub fn snapshot(&self) -> GdriveSnapshot {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn start_connect(
        &self,
        client_id: String,
        client_secret: String,
        folder_name: String,
        lang: String,
    ) {
        let cancel = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.active_auth_cancel.lock() {
            if let Some(prev) = guard.replace(Arc::clone(&cancel)) {
                prev.store(true, Ordering::SeqCst);
            }
        }
        let _ = self.tx.send(GdriveCommand::Connect {
            client_id,
            client_secret,
            folder_name,
            lang,
            cancel,
        });
    }

    pub fn cancel_connect(&self) {
        if let Ok(mut guard) = self.active_auth_cancel.lock() {
            if let Some(prev) = guard.take() {
                prev.store(true, Ordering::SeqCst);
            }
        }
        if let Ok(mut g) = self.state.lock() {
            g.auth_in_progress = false;
        }
        (self.notify_ui)();
    }

    pub fn disconnect(&self) {
        self.disconnect_gen.fetch_add(1, Ordering::SeqCst);
        self.cancel_connect();
        let _ = self.tx.send(GdriveCommand::Disconnect);
    }

    pub fn enqueue_upload(
        &self,
        paths: Vec<String>,
        client_id: String,
        client_secret: String,
        folder_name: String,
    ) {
        if paths.is_empty() {
            return;
        }
        if let Ok(mut g) = self.state.lock() {
            for p in &paths {
                g.queued_paths.insert(p.clone());
            }
            g.last_error = None;
        }
        (self.notify_ui)();
        let _ = self.tx.send(GdriveCommand::UploadClips {
            paths,
            client_id,
            client_secret,
            folder_name,
        });
    }

    pub fn open_or_create_folder(
        &self,
        client_id: String,
        client_secret: String,
        folder_name: String,
    ) {
        let _ = self.tx.send(GdriveCommand::EnsureFolder {
            client_id,
            client_secret,
            folder_name,
            open_in_browser: true,
        });
    }

    pub fn clear_messages(&self) {
        if let Ok(mut g) = self.state.lock() {
            g.last_error = None;
            g.last_success = None;
        }
    }
}

fn should_preserve_uploaded_ledger(prev_email: &str, new_email: &str) -> bool {
    let prev = prev_email.trim();
    let next = new_email.trim();
    prev.is_empty() || (!next.is_empty() && prev.eq_ignore_ascii_case(next))
}

fn handle_command(
    cmd: GdriveCommand,
    persisted: &mut GdrivePersistedState,
    pending_queue: &mut VecDeque<(String, String, String, String)>,
    state: &Arc<Mutex<GdriveSnapshot>>,
    notify_ui: &Arc<dyn Fn() + Send + Sync>,
) {
    match cmd {
        GdriveCommand::Connect {
            client_id,
            client_secret,
            folder_name,
            lang,
            cancel,
        } => {
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            if let Ok(mut g) = state.lock() {
                g.auth_in_progress = true;
                g.last_error = None;
                g.last_success = None;
            }
            (notify_ui)();

            match run_oauth_login(&client_id, &client_secret, &lang, &cancel) {
                Ok(mut logged) => {
                    if should_preserve_uploaded_ledger(
                        &persisted.account_email,
                        &logged.account_email,
                    ) {
                        logged.uploaded_clips = std::mem::take(&mut persisted.uploaded_clips);
                    } else {
                        persisted.uploaded_clips.clear();
                    }
                    if let Ok((fid, fname)) =
                        ensure_drive_folder(&mut logged, &client_id, &client_secret, &folder_name)
                    {
                        logged.folder_id = fid;
                        logged.folder_name_cached = fname;
                    }
                    *persisted = logged;
                    save_persisted_state(persisted);
                    sync_snapshot_from_persisted(state, persisted, false);
                    if let Ok(mut g) = state.lock() {
                        g.last_success = Some(persisted.account_email.clone());
                    }
                }
                Err(err) => {
                    if let Ok(mut g) = state.lock() {
                        g.auth_in_progress = false;
                        if !cancel.load(Ordering::SeqCst) {
                            g.last_error = Some(err);
                        }
                    }
                }
            }
            (notify_ui)();
        }
        GdriveCommand::Disconnect => {
            pending_queue.clear();
            persisted.refresh_token.clear();
            persisted.access_token.clear();
            persisted.expires_at_epoch = 0;
            persisted.account_email.clear();
            persisted.folder_id.clear();
            persisted.folder_name_cached.clear();
            save_persisted_state(persisted);
            if let Ok(mut g) = state.lock() {
                g.connected = false;
                g.auth_in_progress = false;
                g.account_email.clear();
                g.folder_id.clear();
                g.folder_name_cached.clear();
                g.queued_paths.clear();
                g.uploading_clip_path = None;
                g.uploading_clip_name.clear();
                g.upload_progress = 0.0;
                g.last_error = None;
                g.last_success = None;
            }
            (notify_ui)();
        }
        GdriveCommand::UploadClips {
            paths,
            client_id,
            client_secret,
            folder_name,
        } => {
            for p in paths {
                if !pending_queue.iter().any(|(existing, ..)| existing == &p) {
                    pending_queue.push_back((
                        p,
                        client_id.clone(),
                        client_secret.clone(),
                        folder_name.clone(),
                    ));
                }
            }
        }
        GdriveCommand::EnsureFolder {
            client_id,
            client_secret,
            folder_name,
            open_in_browser,
        } => {
            if persisted.refresh_token.is_empty() {
                return;
            }
            match ensure_drive_folder(persisted, &client_id, &client_secret, &folder_name) {
                Ok((fid, fname)) => {
                    persisted.folder_id = fid.clone();
                    persisted.folder_name_cached = fname;
                    save_persisted_state(persisted);
                    sync_snapshot_from_persisted(state, persisted, false);
                    if open_in_browser && !fid.is_empty() {
                        native::open_file_default(&format!(
                            "https://drive.google.com/drive/folders/{fid}"
                        ));
                    }
                }
                Err(err) => {
                    sync_snapshot_from_persisted(state, persisted, false);
                    if let Ok(mut g) = state.lock() {
                        g.last_error = Some(err);
                    }
                }
            }
            (notify_ui)();
        }
    }
}

fn worker_loop(
    rx: mpsc::Receiver<GdriveCommand>,
    state: Arc<Mutex<GdriveSnapshot>>,
    disconnect_gen: Arc<AtomicU64>,
    notify_ui: Arc<dyn Fn() + Send + Sync>,
) {
    let mut persisted = load_persisted_state();
    let mut pending_queue: VecDeque<(String, String, String, String)> = VecDeque::new();

    loop {
        while let Ok(cmd) = rx.try_recv() {
            handle_command(cmd, &mut persisted, &mut pending_queue, &state, &notify_ui);
        }

        if let Some((path, client_id, client_secret, folder_name)) = pending_queue.pop_front() {
            process_single_upload(
                &path,
                &client_id,
                &client_secret,
                &folder_name,
                &mut persisted,
                &state,
                &disconnect_gen,
                &notify_ui,
            );
            continue;
        }

        let Ok(cmd) = rx.recv() else {
            break;
        };
        handle_command(cmd, &mut persisted, &mut pending_queue, &state, &notify_ui);
    }
}

fn sync_snapshot_from_persisted(
    state: &Arc<Mutex<GdriveSnapshot>>,
    persisted: &GdrivePersistedState,
    auth_in_progress: bool,
) {
    if let Ok(mut g) = state.lock() {
        g.connected = !persisted.refresh_token.is_empty();
        g.auth_in_progress = auth_in_progress;
        g.account_email = persisted.account_email.clone();
        g.folder_id = persisted.folder_id.clone();
        g.folder_name_cached = persisted.folder_name_cached.clone();
        g.uploaded_clips = persisted.uploaded_clips.clone();
    }
}

fn process_single_upload(
    path: &str,
    client_id: &str,
    client_secret: &str,
    folder_name: &str,
    persisted: &mut GdrivePersistedState,
    state: &Arc<Mutex<GdriveSnapshot>>,
    disconnect_gen: &AtomicU64,
    notify_ui: &Arc<dyn Fn() + Send + Sync>,
) {
    let start_gen = disconnect_gen.load(Ordering::SeqCst);
    let p = Path::new(path);
    let file_name = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("clip.mp4")
        .to_string();

    if persisted.refresh_token.is_empty() {
        if let Ok(mut g) = state.lock() {
            g.queued_paths.remove(path);
            g.last_error = Some("Google Drive is not connected".to_string());
        }
        (notify_ui)();
        return;
    }

    let Ok(meta) = fs::metadata(p) else {
        if let Ok(mut g) = state.lock() {
            g.queued_paths.remove(path);
        }
        (notify_ui)();
        return;
    };
    let size_bytes = meta.len();
    let sync_key = clip_sync_key(&file_name, size_bytes);

    if let Ok(mut g) = state.lock() {
        g.uploading_clip_path = Some(path.to_string());
        g.uploading_clip_name = file_name.clone();
        g.upload_progress = 0.0;
        g.last_error = None;
    }
    (notify_ui)();

    let upload_res = upload_clip_resumable(
        p,
        &file_name,
        size_bytes,
        client_id,
        client_secret,
        folder_name,
        persisted,
        disconnect_gen,
        start_gen,
        |frac| {
            if let Ok(mut g) = state.lock() {
                g.upload_progress = frac;
            }
            (notify_ui)();
        },
    );

    let disconnected = disconnect_gen.load(Ordering::SeqCst) != start_gen;
    if let Ok(mut g) = state.lock() {
        g.queued_paths.remove(path);
        g.uploading_clip_path = None;
        g.uploading_clip_name.clear();
        g.upload_progress = 0.0;
        if !disconnected {
            match upload_res {
                Ok(info) => {
                    persisted.uploaded_clips.insert(sync_key, info);
                    save_persisted_state(persisted);
                    g.uploaded_clips = persisted.uploaded_clips.clone();
                    g.folder_id = persisted.folder_id.clone();
                    g.folder_name_cached = persisted.folder_name_cached.clone();
                    g.last_success = Some(file_name);
                }
                Err(err) => {
                    g.connected = !persisted.refresh_token.is_empty();
                    g.last_error = Some(err);
                }
            }
        }
    }
    (notify_ui)();
}

pub fn load_persisted_state() -> GdrivePersistedState {
    let path = settings::gdrive_state_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return GdrivePersistedState::default();
    };
    serde_json::from_str::<GdrivePersistedState>(&raw).unwrap_or_default()
}

pub fn save_persisted_state(st: &GdrivePersistedState) {
    let path = settings::gdrive_state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(st) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json.as_bytes()).is_ok() {
            let _ = fs::rename(&tmp, &path).or_else(|_| {
                let _ = fs::write(&path, json.as_bytes());
                let _ = fs::remove_file(&tmp);
                Ok::<(), std::io::Error>(())
            });
        }
    }
}

pub fn parse_client_secret_json(raw: &str) -> Result<(String, String), String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid JSON file: {e}"))?;
    if let Some(inst) = val.get("installed") {
        let cid = inst
            .get("client_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let sec = inst
            .get("client_secret")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if cid.is_empty() {
            return Err("Missing installed.client_id in JSON".to_string());
        }
        return Ok((cid, sec));
    }
    if val.get("web").is_some() {
        return Err(
            "Web OAuth client JSON detected — create a 'Desktop app' OAuth Client ID in Google Cloud Console."
                .to_string(),
        );
    }
    let cid = val
        .get("client_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let sec = val
        .get("client_secret")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if cid.is_empty() {
        return Err("Missing client_id in JSON".to_string());
    }
    Ok((cid, sec))
}

fn now_epoch_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn generate_pkce_verifier() -> String {
    let mut bytes = [0u8; 32];
    unsafe {
        if let Ok(g1) = CoCreateGuid() {
            let b1 = g1.to_u128().to_le_bytes();
            bytes[..16].copy_from_slice(&b1);
        }
        if let Ok(g2) = CoCreateGuid() {
            let b2 = g2.to_u128().to_le_bytes();
            bytes[16..].copy_from_slice(&b2);
        }
    }
    if bytes.iter().all(|&b| b == 0) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        bytes[..16].copy_from_slice(&nanos.to_le_bytes());
        bytes[16..].copy_from_slice(&(!nanos).to_be_bytes());
    }
    base64_url_encode(&bytes)
}

fn run_oauth_login(
    client_id: &str,
    client_secret: &str,
    lang: &str,
    cancel: &AtomicBool,
) -> Result<GdrivePersistedState, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Enter your Google OAuth Desktop Client ID first.".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to start local OAuth callback listener: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local port: {e}"))?
        .port();
    let _ = listener.set_nonblocking(true);

    let redirect_uri = format!("http://127.0.0.1:{port}");
    let verifier = generate_pkce_verifier();
    let challenge = base64_url_encode(&sha256(verifier.as_bytes()));
    let state_nonce = generate_pkce_verifier()[..24].to_string();

    let scope = "https://www.googleapis.com/auth/drive.file https://www.googleapis.com/auth/userinfo.email";
    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&access_type=offline&prompt=consent&state={}",
        url_encode(cid),
        url_encode(&redirect_uri),
        url_encode(scope),
        url_encode(&challenge),
        url_encode(&state_nonce),
    );
    native::open_file_default(&auth_url);

    let deadline = Instant::now() + Duration::from_secs(180);
    let mut auth_code: Option<String> = None;

    while Instant::now() < deadline {
        if cancel.load(Ordering::SeqCst) {
            return Err("Login cancelled.".to_string());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                if let Some(code_res) = handle_oauth_callback(&mut stream, &state_nonce, lang) {
                    auth_code = Some(code_res?);
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(e) => return Err(format!("OAuth callback socket error: {e}")),
        }
    }

    let code = auth_code.ok_or_else(|| "Google login timed out after 3 minutes.".to_string())?;
    exchange_code_for_tokens(cid, client_secret.trim(), &code, &redirect_uri, &verifier)
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn handle_oauth_callback(
    stream: &mut TcpStream,
    expected_state: &str,
    lang: &str,
) -> Option<Result<String, String>> {
    // Use short timeout so speculative browser pre-connect sockets don't block the loop.
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(0) | Err(_) => return None,
        Ok(n) => n,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next()?;
    let target = first_line.split_whitespace().nth(1)?;
    if target.starts_with("/favicon") {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return None;
    }
    let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
    let params = parse_query_params(query);

    let (title, msg, result) = if let Some(err) = params.get("error") {
        let m = format!("Google sign-in denied: {err}");
        ("Rewind — Google Drive", m.clone(), Err(m))
    } else if let Some(code) = params.get("code") {
        let state_ok = params
            .get("state")
            .map(|s| s == expected_state)
            .unwrap_or(false);
        if !state_ok {
            let m = "Invalid OAuth state parameter.".to_string();
            ("Rewind — Google Drive", m.clone(), Err(m))
        } else {
            let ok_msg = match lang {
                "pl" => "Google Drive połączony z Rewind! Możesz zamknąć tę kartę i wrócić do aplikacji.",
                "de" => "Google Drive wurde mit Rewind verbunden! Du kannst diesen Tab jetzt schließen.",
                "es" => "¡Google Drive conectado con Rewind! Ya puedes cerrar esta pestaña.",
                "fr" => "Google Drive connecté à Rewind ! Vous pouvez fermer cet onglet.",
                "ua" | "uk" => "Google Drive підключено до Rewind! Можете закрити цю вкладку.",
                _ => "Google Drive connected to Rewind! You can close this tab and return to the app.",
            };
            ("Rewind — Google Drive", ok_msg.to_string(), Ok(code.clone()))
        }
    } else {
        return None;
    };

    let safe_title = html_escape(title);
    let safe_msg = html_escape(&msg);
    let html = format!(
        "<!doctype html><html><head><meta charset='utf-8'><title>{safe_title}</title>\
        <style>body{{margin:0;height:100vh;display:flex;align-items:center;justify-content:center;\
        background:#08080A;color:#F2F4F8;font-family:'Segoe UI',sans-serif;}}\
        .card{{background:#101115;border:1px solid #25369C;border-radius:12px;padding:28px 34px;\
        max-width:440px;text-align:center;box-shadow:0 16px 40px rgba(0,0,0,.6);}}\
        .badge{{display:inline-block;padding:4px 10px;border-radius:6px;background:#000435;\
        border:1px solid #25369C;font-size:12px;margin-bottom:14px;}}\
        h2{{margin:0 0 8px;font-size:18px;}}p{{margin:0;color:#A1A7B5;font-size:14px;line-height:1.5;}}</style></head>\
        <body><div class='card'><div class='badge'>Rewind v0.4</div><h2>{safe_title}</h2><p>{safe_msg}</p></div></body></html>"
    );
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
    Some(result)
}

fn exchange_code_for_tokens(
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
    verifier: &str,
) -> Result<GdrivePersistedState, String> {
    let mut form = format!(
        "client_id={}&code={}&code_verifier={}&grant_type=authorization_code&redirect_uri={}",
        url_encode(client_id),
        url_encode(code),
        url_encode(verifier),
        url_encode(redirect_uri),
    );
    if !client_secret.is_empty() {
        form.push_str(&format!("&client_secret={}", url_encode(client_secret)));
    }

    let (status, body) = https_request(
        "POST",
        "oauth2.googleapis.com",
        "/token",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        Some(form.as_bytes()),
    )?;
    let text = String::from_utf8_lossy(&body);
    if !(200..300).contains(&status) {
        return Err(format!("OAuth token error ({status}): {text}"));
    }

    let val: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("Invalid token JSON: {e}"))?;
    let access_token = val
        .get("access_token")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let refresh_token = val
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let expires_in = val
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(3600);

    if access_token.is_empty() || refresh_token.is_empty() {
        return Err("Google did not return a refresh_token. Ensure Desktop OAuth app is used and consent was granted.".to_string());
    }

    let email = fetch_user_email(&access_token).unwrap_or_else(|| "Google Drive".to_string());

    Ok(GdrivePersistedState {
        refresh_token,
        access_token,
        expires_at_epoch: now_epoch_sec() + expires_in,
        account_email: email,
        folder_id: String::new(),
        folder_name_cached: String::new(),
        uploaded_clips: HashMap::new(),
    })
}

fn fetch_user_email(access_token: &str) -> Option<String> {
    let auth = format!("Bearer {access_token}");
    let (status, body) = https_request(
        "GET",
        "www.googleapis.com",
        "/oauth2/v2/userinfo",
        &[("Authorization", &auth)],
        None,
    )
    .ok()?;
    if !(200..300).contains(&status) {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&body).ok()?;
    val.get("email")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn ensure_valid_access_token(
    st: &mut GdrivePersistedState,
    client_id: &str,
    client_secret: &str,
) -> Result<String, String> {
    if !st.access_token.is_empty() && st.expires_at_epoch > now_epoch_sec() + 90 {
        return Ok(st.access_token.clone());
    }
    let cid = client_id.trim();
    if cid.is_empty() || st.refresh_token.is_empty() {
        return Err("Missing Google Drive OAuth Client ID or refresh token.".to_string());
    }

    let mut form = format!(
        "client_id={}&refresh_token={}&grant_type=refresh_token",
        url_encode(cid),
        url_encode(&st.refresh_token),
    );
    if !client_secret.trim().is_empty() {
        form.push_str(&format!("&client_secret={}", url_encode(client_secret.trim())));
    }

    let (status, body) = https_request(
        "POST",
        "oauth2.googleapis.com",
        "/token",
        &[("Content-Type", "application/x-www-form-urlencoded")],
        Some(form.as_bytes()),
    )?;
    let text = String::from_utf8_lossy(&body);
    if !(200..300).contains(&status) {
        if status == 400 || status == 401 || text.contains("invalid_grant") {
            st.refresh_token.clear();
            st.access_token.clear();
            st.expires_at_epoch = 0;
            save_persisted_state(st);
            return Err(
                "Google Drive authorization expired or was revoked. Please reconnect Google Drive."
                    .to_string(),
            );
        }
        return Err(format!("Token refresh failed ({status}): {text}"));
    }

    let val: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("Invalid refresh JSON: {e}"))?;
    let access = val
        .get("access_token")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let expires_in = val
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(3600);
    if access.is_empty() {
        return Err("Google token refresh returned empty access_token".to_string());
    }
    st.access_token = access.clone();
    st.expires_at_epoch = now_epoch_sec() + expires_in;
    save_persisted_state(st);
    Ok(access)
}

fn escape_drive_query(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

fn ensure_drive_folder(
    st: &mut GdrivePersistedState,
    client_id: &str,
    client_secret: &str,
    folder_name: &str,
) -> Result<(String, String), String> {
    let target_name = if folder_name.trim().is_empty() {
        "Rewind Clips"
    } else {
        folder_name.trim()
    };
    let mut token = ensure_valid_access_token(st, client_id, client_secret)?;
    let mut auth = format!("Bearer {token}");

    if !st.folder_id.is_empty() && st.folder_name_cached == target_name {
        let verify_path = format!("/drive/v3/files/{}?fields=id,name,trashed", url_encode(&st.folder_id));
        if let Ok((st_code, body)) = https_request(
            "GET",
            "www.googleapis.com",
            &verify_path,
            &[("Authorization", &auth)],
            None,
        ) {
            if st_code == 200 {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
                    let trashed = v.get("trashed").and_then(|t| t.as_bool()).unwrap_or(false);
                    let name_matches = v
                        .get("name")
                        .and_then(|n| n.as_str())
                        .map(|n| n == target_name)
                        .unwrap_or(false);
                    if !trashed && name_matches {
                        return Ok((st.folder_id.clone(), target_name.to_string()));
                    }
                }
            } else if st_code == 401 {
                st.access_token.clear();
                st.expires_at_epoch = 0;
                token = ensure_valid_access_token(st, client_id, client_secret)?;
                auth = format!("Bearer {token}");
            }
        }
    }

    let q = format!(
        "name = '{}' and mimeType = 'application/vnd.google-apps.folder' and trashed = false and 'me' in owners",
        escape_drive_query(target_name)
    );
    let search_path = format!(
        "/drive/v3/files?q={}&fields=files(id,name)&pageSize=5",
        url_encode(&q)
    );
    let (mut status, mut body) = https_request(
        "GET",
        "www.googleapis.com",
        &search_path,
        &[("Authorization", &auth)],
        None,
    )?;
    if status == 401 {
        st.access_token.clear();
        st.expires_at_epoch = 0;
        token = ensure_valid_access_token(st, client_id, client_secret)?;
        auth = format!("Bearer {token}");
        let retry = https_request(
            "GET",
            "www.googleapis.com",
            &search_path,
            &[("Authorization", &auth)],
            None,
        )?;
        status = retry.0;
        body = retry.1;
    }
    if (200..300).contains(&status) {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
            if let Some(first_id) = v
                .get("files")
                .and_then(|f| f.as_array())
                .and_then(|arr| arr.first())
                .and_then(|item| item.get("id"))
                .and_then(|id| id.as_str())
            {
                return Ok((first_id.to_string(), target_name.to_string()));
            }
        }
    }

    let create_body = serde_json::json!({
        "name": target_name,
        "mimeType": "application/vnd.google-apps.folder"
    })
    .to_string();
    let (c_status, c_body) = https_request(
        "POST",
        "www.googleapis.com",
        "/drive/v3/files?fields=id,name",
        &[
            ("Authorization", &auth),
            ("Content-Type", "application/json; charset=UTF-8"),
        ],
        Some(create_body.as_bytes()),
    )?;
    let c_text = String::from_utf8_lossy(&c_body);
    if !(200..300).contains(&c_status) {
        return Err(format!("Failed to create Drive folder ({c_status}): {c_text}"));
    }
    let val: serde_json::Value =
        serde_json::from_str(&c_text).map_err(|e| format!("Invalid folder JSON: {e}"))?;
    let id = val
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Folder creation response missing id".to_string())?;
    Ok((id.to_string(), target_name.to_string()))
}

fn upload_clip_resumable<F>(
    path: &Path,
    file_name: &str,
    size_bytes: u64,
    client_id: &str,
    client_secret: &str,
    folder_name: &str,
    persisted: &mut GdrivePersistedState,
    disconnect_gen: &AtomicU64,
    start_gen: u64,
    mut on_progress: F,
) -> Result<UploadedClipInfo, String>
where
    F: FnMut(f32),
{
    if size_bytes == 0 {
        return Err("Cannot upload empty 0-byte clip.".to_string());
    }
    let (folder_id, clean_folder_name) =
        ensure_drive_folder(persisted, client_id, client_secret, folder_name)?;
    persisted.folder_id = folder_id.clone();
    persisted.folder_name_cached = clean_folder_name.clone();
    save_persisted_state(persisted);

    let mut token = ensure_valid_access_token(persisted, client_id, client_secret)?;
    let mut auth = format!("Bearer {token}");
    let size_str = size_bytes.to_string();

    let init_body = serde_json::json!({
        "name": file_name,
        "parents": [folder_id]
    })
    .to_string();

    let (mut init_status, mut init_headers, mut init_resp_body) = https_request_with_location(
        "POST",
        "www.googleapis.com",
        "/upload/drive/v3/files?uploadType=resumable&fields=id,name,webViewLink",
        &[
            ("Authorization", &auth),
            ("Content-Type", "application/json; charset=UTF-8"),
            ("X-Upload-Content-Type", "video/mp4"),
            ("X-Upload-Content-Length", &size_str),
        ],
        Some(init_body.as_bytes()),
    )?;

    if init_status == 401 {
        persisted.access_token.clear();
        persisted.expires_at_epoch = 0;
        token = ensure_valid_access_token(persisted, client_id, client_secret)?;
        auth = format!("Bearer {token}");
        let retry = https_request_with_location(
            "POST",
            "www.googleapis.com",
            "/upload/drive/v3/files?uploadType=resumable&fields=id,name,webViewLink",
            &[
                ("Authorization", &auth),
                ("Content-Type", "application/json; charset=UTF-8"),
                ("X-Upload-Content-Type", "video/mp4"),
                ("X-Upload-Content-Length", &size_str),
            ],
            Some(init_body.as_bytes()),
        )?;
        init_status = retry.0;
        init_headers = retry.1;
        init_resp_body = retry.2;
    }

    if !(200..300).contains(&init_status) {
        return Err(format!(
            "Failed to start Drive upload ({init_status}): {}",
            String::from_utf8_lossy(&init_resp_body)
        ));
    }
    let session_url =
        init_headers.ok_or_else(|| "Drive resumable upload missing Location URL".to_string())?;
    let (up_host, up_path) = split_https_url(&session_url)?;

    let mut file = File::open(path).map_err(|e| format!("Failed to open clip: {e}"))?;

    let mut buf = vec![0u8; RESUMABLE_CHUNK_BYTES];
    let mut offset: u64 = 0;

    while offset < size_bytes {
        if disconnect_gen.load(Ordering::SeqCst) != start_gen {
            return Err("Upload cancelled on disconnect.".to_string());
        }
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to read clip chunk: {e}"))?;
        if n == 0 {
            break;
        }
        let end = offset + (n as u64) - 1;
        let content_range = format!("bytes {offset}-{end}/{size_bytes}");
        let (st, resp_body) = https_request(
            "PUT",
            &up_host,
            &up_path,
            &[
                ("Content-Type", "video/mp4"),
                ("Content-Range", &content_range),
            ],
            Some(&buf[..n]),
        )?;

        offset += n as u64;
        on_progress((offset as f32 / size_bytes as f32).clamp(0.0, 1.0));

        if st == 308 {
            continue;
        }
        if (200..300).contains(&st) {
            let txt = String::from_utf8_lossy(&resp_body);
            let v: serde_json::Value =
                serde_json::from_str(&txt).map_err(|e| format!("Invalid Drive response JSON: {e}"))?;
            let id = v
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let link = v
                .get("webViewLink")
                .and_then(|x| x.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| format!("https://drive.google.com/file/d/{id}/view"));
            return Ok(UploadedClipInfo {
                drive_file_id: id,
                web_view_link: link,
                folder_name: clean_folder_name,
                uploaded_at_epoch: now_epoch_sec(),
            });
        }
        return Err(format!(
            "Drive upload failed ({st}): {}",
            String::from_utf8_lossy(&resp_body)
        ));
    }

    Err("Drive upload ended unexpectedly before completion.".to_string())
}

struct WinHttpHandle(*mut c_void);
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn to_wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn https_request(
    method: &str,
    host: &str,
    path_and_query: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(u32, Vec<u8>), String> {
    let (status, _, bytes) =
        https_request_with_location(method, host, path_and_query, headers, body)?;
    Ok((status, bytes))
}

fn https_request_with_location(
    method: &str,
    host: &str,
    path_and_query: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(u32, Option<String>, Vec<u8>), String> {
    unsafe {
        let ua_w = to_wide_z(USER_AGENT);
        let h_session = WinHttpOpen(
            PCWSTR(ua_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if h_session.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }
        let _sess = WinHttpHandle(h_session);
        let _ = WinHttpSetTimeouts(h_session, 10_000, 15_000, 120_000, 60_000);

        let host_w = to_wide_z(host);
        let h_connect = WinHttpConnect(h_session, PCWSTR(host_w.as_ptr()), 443, 0);
        if h_connect.is_null() {
            return Err(format!("WinHttpConnect failed for {host}"));
        }
        let _conn = WinHttpHandle(h_connect);

        let method_w = to_wide_z(method);
        let path_w = to_wide_z(path_and_query);
        let h_req = WinHttpOpenRequest(
            h_connect,
            PCWSTR(method_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_req.is_null() {
            return Err("WinHttpOpenRequest failed".to_string());
        }
        let _req = WinHttpHandle(h_req);
        let _ = WinHttpSetOption(
            Some(h_req as *const c_void),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes()),
        );

        for (k, v) in headers {
            let line = format!("{k}: {v}\r\n");
            let line_w = to_wide(&line);
            WinHttpAddRequestHeaders(
                h_req,
                &line_w,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            )
            .map_err(|e| format!("WinHttpAddRequestHeaders failed: {e}"))?;
        }

        let total_len: u32 = body
            .map(|b| u32::try_from(b.len()).unwrap_or(u32::MAX))
            .unwrap_or(0);

        WinHttpSendRequest(h_req, None, None, 0, total_len, 0)
            .map_err(|e| format!("WinHttpSendRequest failed: {e}"))?;

        if let Some(bytes) = body {
            let mut written_total = 0usize;
            while written_total < bytes.len() {
                let slice = &bytes[written_total..];
                let chunk_len = slice.len().min(256 * 1024) as u32;
                let mut written = 0u32;
                WinHttpWriteData(
                    h_req,
                    Some(slice.as_ptr() as *const c_void),
                    chunk_len,
                    &mut written,
                )
                .map_err(|e| format!("WinHttpWriteData failed: {e}"))?;
                written_total += written as usize;
                if written == 0 {
                    break;
                }
            }
        }

        WinHttpReceiveResponse(h_req, std::ptr::null_mut())
            .map_err(|e| format!("WinHttpReceiveResponse failed: {e}"))?;

        let mut status: u32 = 0;
        let mut status_size = std::mem::size_of::<u32>() as u32;
        let mut idx = 0u32;
        WinHttpQueryHeaders(
            h_req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast::<c_void>()),
            &mut status_size,
            &mut idx,
        )
        .map_err(|e| format!("WinHttpQueryHeaders status failed: {e}"))?;

        let mut loc_buf = vec![0u16; 4096];
        let mut loc_bytes = (loc_buf.len() * 2) as u32;
        let mut loc_idx = 0u32;
        let location = if WinHttpQueryHeaders(
            h_req,
            WINHTTP_QUERY_LOCATION,
            PCWSTR::null(),
            Some(loc_buf.as_mut_ptr().cast::<c_void>()),
            &mut loc_bytes,
            &mut loc_idx,
        )
        .is_ok()
        {
            let wchar_len = (loc_bytes as usize) / 2;
            let s = PWSTR(loc_buf.as_mut_ptr())
                .to_string()
                .ok()
                .filter(|x| !x.is_empty())
                .or_else(|| String::from_utf16(&loc_buf[..wchar_len]).ok());
            s.map(|x| x.trim_end_matches('\0').to_string())
        } else {
            None
        };

        let mut out = Vec::new();
        let mut chunk = vec![0u8; 16 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(
                h_req,
                chunk.as_mut_ptr().cast::<c_void>(),
                chunk.len() as u32,
                &mut read,
            )
            .map_err(|e| format!("WinHttpReadData failed: {e}"))?;
            if read == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..read as usize]);
        }

        Ok((status, location, out))
    }
}

fn split_https_url(url: &str) -> Result<(String, String), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| format!("Expected https:// URL, got: {url}"))?;
    if let Some((host, path)) = rest.split_once('/') {
        Ok((host.to_string(), format!("/{path}")))
    } else {
        Ok((rest.to_string(), "/".to_string()))
    }
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(s) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(s, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn parse_query_params(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(url_decode(k), url_decode(v));
        }
    }
    map
}

fn base64_url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((data.len() * 4 + 2) / 3);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        }
    }
    out
}

fn sha256(msg: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (msg.len() as u64) * 8;
    let mut padded = msg.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut digest = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        digest[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_sha256_and_base64url_match_rfc7636() {
        // RFC 7636 Appendix B test vector
        let verifier = b"dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = base64_url_encode(&sha256(verifier));
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn client_secret_json_parser_supports_installed_and_rejects_web() {
        let desktop = r#"{"installed":{"client_id":"123.apps.googleusercontent.com","client_secret":"sec-456"}}"#;
        assert_eq!(
            parse_client_secret_json(desktop).unwrap(),
            (
                "123.apps.googleusercontent.com".to_string(),
                "sec-456".to_string()
            )
        );
        let web = r#"{"web":{"client_id":"bad.apps.googleusercontent.com"}}"#;
        assert!(parse_client_secret_json(web).is_err());
    }

    #[test]
    fn url_helpers_and_drive_query_escaping_work() {
        assert_eq!(url_encode("Rewind Clips"), "Rewind%20Clips");
        assert_eq!(escape_drive_query("My 'Clips'"), r"My \'Clips\'");
        let p = parse_query_params("code=abc%2F123&state=xyz+1");
        assert_eq!(p.get("code").map(String::as_str), Some("abc/123"));
        assert_eq!(p.get("state").map(String::as_str), Some("xyz 1"));
    }

    #[test]
    fn html_escape_and_account_switch_ledger_behave_safely() {
        assert_eq!(
            html_escape("<script>alert(\"x\" & 'y')</script>"),
            "&lt;script&gt;alert(&quot;x&quot; &amp; &#39;y&#39;)&lt;/script&gt;"
        );
        assert!(should_preserve_uploaded_ledger("", "user@example.com"));
        assert!(should_preserve_uploaded_ledger("User@Example.com", "user@example.com"));
        assert!(!should_preserve_uploaded_ledger("a@example.com", "b@example.com"));
        assert!(!should_preserve_uploaded_ledger("a@example.com", ""));
    }

    #[test]
    fn oauth_callback_loopback_handles_favicon_state_xss_and_valid_code() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let send_and_handle = |raw_req: &str, state: &str, lang: &str| {
            let mut client = TcpStream::connect(addr).unwrap();
            client.write_all(raw_req.as_bytes()).unwrap();
            let (mut server_stream, _) = listener.accept().unwrap();
            let res = handle_oauth_callback(&mut server_stream, state, lang);
            drop(server_stream);
            let mut resp = String::new();
            let _ = client.read_to_string(&mut resp);
            (res, resp)
        };

        let (fav_res, fav_resp) =
            send_and_handle("GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n", "st1", "pl");
        assert!(fav_res.is_none());
        assert!(fav_resp.starts_with("HTTP/1.1 404"));

        let (bad_state, _) = send_and_handle(
            "GET /?code=abc&state=wrong HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
            "expected-state",
            "en",
        );
        assert!(matches!(bad_state, Some(Err(_))));

        let (xss_res, xss_resp) = send_and_handle(
            "GET /?error=%3Cscript%3Ealert(1)%3C/script%3E HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
            "expected-state",
            "en",
        );
        assert!(matches!(xss_res, Some(Err(_))));
        assert!(xss_resp.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!xss_resp.contains("<script>"));

        let (ok_res, ok_resp) = send_and_handle(
            "GET /?code=4%2F0AfJohX&state=expected-state HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
            "expected-state",
            "ua",
        );
        assert_eq!(ok_res.unwrap().unwrap(), "4/0AfJohX");
        assert!(ok_resp.starts_with("HTTP/1.1 200 OK"));
        assert!(ok_resp.contains("Google Drive підключено до Rewind"));
    }
}
