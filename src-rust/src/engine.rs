use std::collections::{HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use flate2::read::GzDecoder;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, SYSTEMTIME, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};

use crate::native;
use crate::settings;
use crate::sound;
use crate::types::{AppSettings, BackendEvent, ClipItem, EngineStatus};
use crate::wasapi::WasapiLoopbackServer;

static FFMPEG_GZ: &[u8] = include_bytes!("../../tools/ffmpeg.gz");

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const HARDWARE_ENCODERS: &[&str] = &["h264_nvenc", "h264_amf", "h264_qsv"];
const ENCODER_FALLBACK_CHAIN: &[&str] = &["h264_nvenc", "h264_amf", "h264_qsv", "libx264"];
const DOTNET_TICKS_AT_FILETIME_EPOCH: u64 = 504_911_232_000_000_000;

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    fn FileTimeToLocalFileTime(lpFileTime: *const FILETIME, lpLocalFileTime: *mut FILETIME)
        -> i32;
    fn FileTimeToSystemTime(lpFileTime: *const FILETIME, lpSystemTime: *mut SYSTEMTIME) -> i32;
    fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> HANDLE;
    fn Process32FirstW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(hSnapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> i32;
}

const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

fn get_local_systemtime() -> SYSTEMTIME {
    let mut st = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut st);
    }
    st
}

fn filetime_to_local_systemtime(ft_u64: u64) -> SYSTEMTIME {
    let ft = FILETIME {
        dwLowDateTime: ft_u64 as u32,
        dwHighDateTime: (ft_u64 >> 32) as u32,
    };
    let mut local_ft = FILETIME::default();
    let mut st = SYSTEMTIME::default();
    unsafe {
        if FileTimeToLocalFileTime(&ft, &mut local_ft) != 0 {
            let _ = FileTimeToSystemTime(&local_ft, &mut st);
        }
    }
    st
}

fn init_buffer_dir() -> PathBuf {
    let primary = settings::local_app_data_dir()
        .join("Rewind")
        .join("Buffer");
    if fs::create_dir_all(&primary).is_ok() {
        return primary;
    }
    let fallback = std::env::temp_dir().join("Rewind_Buffer");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

fn init_thumb_cache_dir() -> PathBuf {
    let primary = settings::local_app_data_dir()
        .join("Rewind")
        .join("Thumbnails");
    if fs::create_dir_all(&primary).is_ok() {
        return primary;
    }
    let fallback = std::env::temp_dir().join("Rewind_Thumbnails");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

fn parse_segment_index(file_name: &str) -> i32 {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if let Some(rest) = stem.strip_prefix("seg_") {
        if let Ok(v) = rest.parse::<i32>() {
            return v;
        }
    }
    -1
}

fn compute_fnv1a_thumb_hash(full_path: &str, size_bytes: u64, filetime_100ns: u64) -> String {
    let ticks = filetime_100ns.saturating_add(DOTNET_TICKS_AT_FILETIME_EPOCH);
    let raw = format!("{}|{}|{}", full_path.to_lowercase(), size_bytes, ticks);
    let mut hash: u64 = 14_695_981_039_346_656_037;
    for unit in raw.encode_utf16() {
        hash ^= (unit & 0xFF) as u64;
        hash = hash.wrapping_mul(1_099_511_628_211);
        hash ^= ((unit >> 8) & 0xFF) as u64;
        hash = hash.wrapping_mul(1_099_511_628_211);
    }
    format!("{:016x}", hash)
}

fn encoder_display_name(enc: &str) -> String {
    match enc {
        "h264_nvenc" => "NVIDIA NVENC".to_string(),
        "h264_amf" => "AMD AMF".to_string(),
        "h264_qsv" => "Intel QSV".to_string(),
        _ => "CPU x264".to_string(),
    }
}

fn encoder_short_name(enc: &str) -> String {
    match enc {
        "h264_nvenc" => "NVENC".to_string(),
        "h264_amf" => "AMF".to_string(),
        "h264_qsv" => "QSV".to_string(),
        _ => "x264".to_string(),
    }
}

fn wait_child_with_timeout(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    if let Ok(Some(st)) = child.try_wait() {
        return Some(st);
    }
    let raw = child.as_raw_handle() as isize;
    if raw != 0 {
        let ms = timeout.as_millis().min(u32::MAX as u128) as u32;
        unsafe {
            let res = WaitForSingleObject(HANDLE(raw as *mut _), ms);
            if res == WAIT_OBJECT_0 {
                return child.try_wait().ok().flatten();
            }
        }
    }
    child.try_wait().ok().flatten()
}

fn probe_encoder(ffmpeg_path: &Path, encoder_name: &str) -> bool {
    // 256x256 satisfies minimum hardware frame dimensions (e.g. NVENC >= 145x49)
    let Ok(mut child) = Command::new(ffmpeg_path)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=black:s=256x256:d=0.1",
            "-frames:v",
            "1",
            "-c:v",
            encoder_name,
            "-f",
            "null",
            "-",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };

    match wait_child_with_timeout(&mut child, Duration::from_millis(4000)) {
        Some(status) => status.success(),
        None => {
            let _ = child.kill();
            let _ = child.wait();
            false
        }
    }
}

fn detect_encoder(ffmpeg_path: &Path) -> String {
    for &candidate in HARDWARE_ENCODERS {
        if probe_encoder(ffmpeg_path, candidate) {
            return candidate.to_string();
        }
    }
    "libx264".to_string()
}

fn next_fallback_encoder(ffmpeg_path: Option<&Path>, current: &str) -> String {
    let idx = ENCODER_FALLBACK_CHAIN
        .iter()
        .position(|&e| e == current);
    let Some(start) = idx else {
        return "libx264".to_string();
    };
    for &cand in &ENCODER_FALLBACK_CHAIN[(start + 1)..] {
        if cand == "libx264" {
            return "libx264".to_string();
        }
        if let Some(ff) = ffmpeg_path {
            if ff.exists() && probe_encoder(ff, cand) {
                return cand.to_string();
            }
        }
    }
    "libx264".to_string()
}

fn kill_stale_ffmpeg_processes(current_pid: Option<u32>) {
    let my_pid = std::process::id();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_invalid() || snap.0.is_null() {
            return;
        }

        let mut pe = PROCESSENTRY32W {
            dw_size: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; 260],
        };

        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.sz_exe_file.len());
                let exe_name = String::from_utf16_lossy(&pe.sz_exe_file[..len]);
                let pid = pe.th32_process_id;

                if exe_name.eq_ignore_ascii_case("ffmpeg.exe")
                    && Some(pid) != current_pid
                    && pe.th32_parent_process_id != my_pid
                {
                    if let Ok(proc_h) = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                        false,
                        pid,
                    ) {
                        if !proc_h.is_invalid() && !proc_h.0.is_null() {
                            let mut buf = [0u16; 1024];
                            let mut size = buf.len() as u32;
                            if QueryFullProcessImageNameW(
                                proc_h,
                                PROCESS_NAME_WIN32,
                                windows::core::PWSTR(buf.as_mut_ptr()),
                                &mut size,
                            )
                            .is_ok()
                            {
                                let path_str =
                                    String::from_utf16_lossy(&buf[..size as usize]).to_lowercase();
                                if path_str.contains("rewind")
                                    || path_str.contains("clipowanie")
                                    || path_str.contains("flashback")
                                    || path_str.contains("clipflow")
                                {
                                    let _ = TerminateProcess(proc_h, 1);
                                }
                            }
                            let _ = CloseHandle(proc_h);
                        }
                    }
                }

                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
}

struct EngineState {
    settings: AppSettings,
    ffmpeg_child: Option<Child>,
    audio_server: Option<WasapiLoopbackServer>,
    is_recording: bool,
    is_starting: bool,
    is_saving: bool,
    status_text: String,
    resolved_ffmpeg_path: Option<PathBuf>,
    active_encoder: String,
    active_audio_sample_rate: u32,
    encoder_detected: bool,
    use_ddagrab: bool,
    record_start_time: Option<Instant>,
    is_session_locked: bool,
    is_stopping: bool,
    consecutive_crashes: u32,
    dda_fallback_at: Option<Instant>,
    disposed: bool,
}

struct ThumbJob {
    clip_path: String,
    cache_path: PathBuf,
    thumb_url: String,
}

struct ThumbQueue {
    jobs: VecDeque<ThumbJob>,
    in_flight: HashSet<String>,
    active_workers: usize,
}

struct EngineInner {
    state: Mutex<EngineState>,
    start_stop_lock: Mutex<()>,
    ffmpeg_extract_lock: Mutex<()>,
    buffer_dir: PathBuf,
    thumb_cache_dir: PathBuf,
    tx: Sender<BackendEvent>,
    thumb_queue: Mutex<ThumbQueue>,
    stop_signal: AtomicBool,
    watchdog_cv: Condvar,
    watchdog_mu: Mutex<()>,
}

pub struct BufferEngine {
    inner: Arc<EngineInner>,
    watchdog_handle: Mutex<Option<thread::JoinHandle<()>>>,
}

impl BufferEngine {
    pub fn new(settings: AppSettings, tx: Sender<BackendEvent>) -> Self {
        let buffer_dir = init_buffer_dir();
        let thumb_cache_dir = init_thumb_cache_dir();
        sound::configure(&settings);

        let inner = Arc::new(EngineInner {
            state: Mutex::new(EngineState {
                settings,
                ffmpeg_child: None,
                audio_server: None,
                is_recording: false,
                is_starting: false,
                is_saving: false,
                status_text: "Bufor zatrzymany".to_string(),
                resolved_ffmpeg_path: None,
                active_encoder: "libx264".to_string(),
                active_audio_sample_rate: 48000,
                encoder_detected: false,
                use_ddagrab: true,
                record_start_time: None,
                is_session_locked: false,
                is_stopping: false,
                consecutive_crashes: 0,
                dda_fallback_at: None,
                disposed: false,
            }),
            start_stop_lock: Mutex::new(()),
            ffmpeg_extract_lock: Mutex::new(()),
            buffer_dir,
            thumb_cache_dir,
            tx,
            thumb_queue: Mutex::new(ThumbQueue {
                jobs: VecDeque::new(),
                in_flight: HashSet::new(),
                active_workers: 0,
            }),
            stop_signal: AtomicBool::new(false),
            watchdog_cv: Condvar::new(),
            watchdog_mu: Mutex::new(()),
        });

        let watchdog_inner = Arc::clone(&inner);
        let handle = thread::Builder::new()
            .name("Rewind_Watchdog".to_string())
            .spawn(move || {
                watchdog_loop(watchdog_inner);
            })
            .ok();

        Self {
            inner,
            watchdog_handle: Mutex::new(handle),
        }
    }

    pub fn start(&self) {
        {
            let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.settings.buffer_active = true;
        }
        start_internal(&self.inner);
    }

    pub fn stop(&self) {
        let _op = self.inner.start_stop_lock.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.is_stopping = true;
        }
        stop_internal(&self.inner, true);
        {
            let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.status_text = "Bufor zatrzymany".to_string();
            st.is_stopping = false;
        }
        notify_status(&self.inner, false, "Bufor zatrzymany");
    }

    pub fn restart(&self) {
        self.stop();
        let should_start = {
            let st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.settings.buffer_active && !st.is_session_locked && !st.disposed
        };
        if should_start {
            self.start();
        }
    }

    pub fn update_settings(&self, new_settings: AppSettings) {
        sound::configure(&new_settings);
        let needs_restart;
        {
            let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            let old = &st.settings;
            needs_restart = old.fps != new_settings.fps
                || old.bitrate != new_settings.bitrate
                || old.capture_cursor != new_settings.capture_cursor
                || old.selected_display_index != new_settings.selected_display_index
                || old.selected_display_device != new_settings.selected_display_device
                || old.selected_mic_id != new_settings.selected_mic_id
                || old.separate_audio_tracks != new_settings.separate_audio_tracks
                || old.capture_engine != new_settings.capture_engine
                || old.buffer_active != new_settings.buffer_active;
            if let Some(ref srv) = st.audio_server {
                srv.set_volumes(
                    new_settings.system_volume_percent as f32 / 100.0,
                    new_settings.mic_volume_percent as f32 / 100.0,
                );
            }
            if !new_settings.capture_engine.eq_ignore_ascii_case("GDI")
                && (old.capture_engine != new_settings.capture_engine
                    || old.selected_display_index != new_settings.selected_display_index
                    || old.selected_display_device != new_settings.selected_display_device
                    || (!old.buffer_active && new_settings.buffer_active))
            {
                st.use_ddagrab = true;
                st.consecutive_crashes = 0;
                st.dda_fallback_at = None;
            }
            st.settings = new_settings;
        }

        if needs_restart {
            let inner_bg = Arc::clone(&self.inner);
            thread::spawn(move || {
                {
                    let _op = inner_bg
                        .start_stop_lock
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    {
                        let mut st = inner_bg.state.lock().unwrap_or_else(|e| e.into_inner());
                        st.is_stopping = true;
                    }
                    stop_internal(&inner_bg, true);
                    let active_after = {
                        let mut st = inner_bg.state.lock().unwrap_or_else(|e| e.into_inner());
                        st.status_text = "Bufor zatrzymany".to_string();
                        st.is_stopping = false;
                        st.settings.buffer_active && !st.is_session_locked && !st.disposed
                    };
                    if !active_after {
                        notify_status(&inner_bg, false, "Bufor zatrzymany");
                        return;
                    }
                }
                start_internal(&inner_bg);
            });
        }
    }

    pub fn update_audio_volumes(&self, sys_vol: i32, mic_vol: i32) {
        let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
        st.settings.system_volume_percent = sys_vol;
        st.settings.mic_volume_percent = mic_vol;
        if let Some(ref srv) = st.audio_server {
            srv.set_volumes(sys_vol as f32 / 100.0, mic_vol as f32 / 100.0);
        }
    }

    pub fn save_clip(&self, duration_override: Option<i32>) {
        let (dur, settings_snap, buffer_active, is_locked) = {
            let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.is_saving {
                return;
            }
            if !st.is_recording {
                let b_active = st.settings.buffer_active;
                let locked = st.is_session_locked;
                drop(st);
                notify_error(
                    &self.inner,
                    "Bufor nie jest aktywny (trwa wznawianie). Spróbuj za chwilę.",
                );
                if b_active && !locked {
                    let inner_clone = Arc::clone(&self.inner);
                    thread::spawn(move || start_internal(&inner_clone));
                }
                return;
            }
            st.is_saving = true;
            let dur = duration_override
                .filter(|&d| d > 0)
                .unwrap_or(st.settings.clip_duration);
            (
                dur,
                st.settings.clone(),
                st.settings.buffer_active,
                st.is_session_locked,
            )
        };
        let _ = (buffer_active, is_locked);

        if settings_snap.play_sound {
            sound::play(&settings_snap);
        }

        let _ = self
            .inner
            .tx
            .send(BackendEvent::ClipSaving { duration: dur });

        let inner_clone = Arc::clone(&self.inner);
        thread::spawn(move || {
            execute_save_clip(&inner_clone, dur);
            let mut st = inner_clone.state.lock().unwrap_or_else(|e| e.into_inner());
            st.is_saving = false;
        });
    }

    pub fn trim_clip(
        &self,
        input_path: String,
        start_sec: f64,
        end_sec: f64,
    ) -> Result<String, String> {
        let in_path = PathBuf::from(&input_path);
        if !in_path.exists() {
            return Err("Plik źródłowy nie istnieje.".to_string());
        }
        if !start_sec.is_finite() || !end_sec.is_finite() || start_sec < 0.0 || end_sec <= start_sec
        {
            return Err("Nieprawidłowy zakres czasu przycinania.".to_string());
        }

        let dir = in_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let stem = in_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("clip");
        let ext = in_path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| format!(".{}", e))
            .unwrap_or_else(|| ".mp4".to_string());

        let st = get_local_systemtime();
        let ts = format!("{:02}{:02}{:02}", st.wHour, st.wMinute, st.wSecond);
        let mut output_path = dir.join(format!("{}_cut_{}{}", stem, ts, ext));
        let mut collision = 1u32;
        while output_path.exists() {
            output_path = dir.join(format!("{}_cut_{}_{}{}", stem, ts, collision, ext));
            collision += 1;
        }

        let ffmpeg_path = find_or_extract_ffmpeg(&self.inner)
            .ok_or_else(|| "Brak silnika FFmpeg.".to_string())?;

        let start_arg = format!("{:.2}", start_sec);
        let end_arg = format!("{:.2}", end_sec);
        let out_str = output_path.to_string_lossy().to_string();

        let mut child = Command::new(&ffmpeg_path)
            .args([
                "-y",
                "-nostats",
                "-loglevel",
                "error",
                "-ss",
                &start_arg,
                "-to",
                &end_arg,
                "-i",
                &input_path,
                "-map",
                "0",
                "-c",
                "copy",
                "-avoid_negative_ts",
                "make_zero",
                &out_str,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Nie udało się uruchomić FFmpeg: {}", e))?;

        let ok = match wait_child_with_timeout(&mut child, Duration::from_millis(15000)) {
            Some(status) => status.success(),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                false
            }
        };

        let non_empty = fs::metadata(&output_path)
            .map(|m| m.len() > 0)
            .unwrap_or(false);
        if ok && non_empty {
            let _ = self.inner.tx.send(BackendEvent::ClipsChanged);
            Ok(out_str)
        } else {
            let _ = fs::remove_file(&output_path);
            Err("Błąd podczas przycinania pliku.".to_string())
        }
    }

    pub fn enforce_storage_limits(&self) {
        enforce_storage_limits_internal(&self.inner);
    }

    pub fn status(&self) -> EngineStatus {
        let st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
        let use_dda = st.use_ddagrab && !st.settings.capture_engine.eq_ignore_ascii_case("GDI");
        let rate = st
            .audio_server
            .as_ref()
            .map(|s| s.sample_rate())
            .unwrap_or(st.active_audio_sample_rate);
        EngineStatus {
            is_recording: st.is_recording,
            is_saving: st.is_saving,
            status_text: st.status_text.clone(),
            active_encoder: st.active_encoder.clone(),
            active_encoder_display: encoder_display_name(&st.active_encoder),
            active_encoder_short: encoder_short_name(&st.active_encoder),
            active_capture_mode: if use_dda {
                "DirectX DDA".to_string()
            } else {
                "GDI".to_string()
            },
            active_audio_sample_rate: rate,
        }
    }

    pub fn list_clips(&self, query: &str) -> (Vec<ClipItem>, usize, f64) {
        let clips_dir = {
            let st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.settings.clips_folder.trim().is_empty() {
                settings::exe_dir().join("clips")
            } else {
                PathBuf::from(&st.settings.clips_folder)
            }
        };

        if !clips_dir.exists() {
            return (Vec::new(), 0, 0.0);
        }

        let mut all_entries: Vec<(PathBuf, String, u64, u64, u64)> = Vec::new();
        let Ok(rd) = fs::read_dir(&clips_dir) else {
            return (Vec::new(), 0, 0.0);
        };

        for entry in rd.flatten() {
            let path = entry.path();
            let is_mp4 = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("mp4"))
                .unwrap_or(false);
            if !is_mp4 {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().to_string();
            let size_bytes = meta.len();
            let filetime = meta.last_write_time();
            let epoch_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            all_entries.push((path, file_name, size_bytes, filetime, epoch_ms));
        }

        all_entries.sort_by(|a, b| b.4.cmp(&a.4).then_with(|| a.1.cmp(&b.1)));

        let total_clips = all_entries.len();
        let total_bytes: u64 = all_entries.iter().map(|e| e.2).sum();
        let total_mb = total_bytes as f64 / (1024.0 * 1024.0);

        let q = query.trim().to_lowercase();
        let mut items = Vec::new();

        for (path, file_name, size_bytes, filetime, epoch_ms) in all_entries {
            if !q.is_empty() && !file_name.to_lowercase().contains(&q) {
                continue;
            }

            let full_path = path.to_string_lossy().to_string();
            let hash = compute_fnv1a_thumb_hash(&full_path, size_bytes, filetime);
            let cache_path = self.inner.thumb_cache_dir.join(format!("{}.jpg", hash));
            let thumb_url_str = format!("http://rewind.localhost/thumb/{}.jpg", hash);

            let has_thumb = fs::metadata(&cache_path)
                .map(|m| m.len() > 0)
                .unwrap_or(false);
            let thumb_url = if has_thumb {
                Some(thumb_url_str)
            } else {
                enqueue_thumbnail_job(
                    &self.inner,
                    ThumbJob {
                        clip_path: full_path.clone(),
                        cache_path,
                        thumb_url: thumb_url_str,
                    },
                );
                None
            };

            let st = filetime_to_local_systemtime(filetime);
            let modified_display = format!(
                "{:02}.{:02}.{:04}  {:02}:{:02}:{:02}",
                st.wDay, st.wMonth, st.wYear, st.wHour, st.wMinute, st.wSecond
            );

            items.push(ClipItem {
                full_path,
                file_name,
                size_bytes,
                size_mb: size_bytes as f64 / (1024.0 * 1024.0),
                modified_display,
                modified_epoch_ms: epoch_ms,
                thumb_url,
                thumb_hash: hash,
            });
        }

        (items, total_clips, total_mb)
    }

    pub fn delete_clip(&self, full_path: &str) -> Result<(), String> {
        let p = Path::new(full_path);
        if let Ok(meta) = fs::metadata(p) {
            let hash = compute_fnv1a_thumb_hash(full_path, meta.len(), meta.last_write_time());
            let cache_path = self.inner.thumb_cache_dir.join(format!("{}.jpg", hash));
            let _ = fs::remove_file(cache_path);
        }
        fs::remove_file(p).map_err(|e| format!("Nie udało się usunąć klipu: {}", e))?;
        let _ = self.inner.tx.send(BackendEvent::ClipsChanged);
        Ok(())
    }

    pub fn thumb_cache_path_for_hash(&self, hash: &str) -> Option<PathBuf> {
        let clean = hash.trim().trim_end_matches(".jpg");
        if clean.is_empty()
            || clean.len() > 32
            || !clean.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        let path = self.inner.thumb_cache_dir.join(format!("{}.jpg", clean));
        if path.exists() {
            Some(path)
        } else {
            None
        }
    }

    pub fn on_session_locked(&self, locked: bool) {
        if locked {
            let _op = self.inner.start_stop_lock.lock().unwrap_or_else(|e| e.into_inner());
            {
                let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.is_session_locked = true;
                st.status_text = "Zablokowany ekran Windows (bufor wstrzymany)".to_string();
            }
            stop_internal(&self.inner, true);
            notify_status(
                &self.inner,
                false,
                "Zablokowany ekran Windows (bufor wstrzymany)",
            );
        } else {
            let inner = Arc::clone(&self.inner);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(1200));
                let should_start = {
                    let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.is_session_locked = false;
                    st.use_ddagrab = true;
                    st.consecutive_crashes = 0;
                    st.settings.buffer_active && !st.is_recording && !st.disposed
                };
                if should_start {
                    start_internal(&inner);
                }
            });
        }
    }

    pub fn on_power_suspend(&self) {
        self.on_session_locked(true);
    }

    pub fn on_power_resume(&self) {
        let inner = Arc::clone(&self.inner);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(1500));
            let should_start = {
                let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.is_session_locked = false;
                st.use_ddagrab = true;
                st.consecutive_crashes = 0;
                st.settings.buffer_active && !st.is_recording && !st.disposed
            };
            if should_start {
                start_internal(&inner);
            }
        });
    }

    pub fn dispose(&self) {
        self.inner.stop_signal.store(true, Ordering::SeqCst);
        {
            let _g = self.inner.watchdog_mu.lock().unwrap_or_else(|e| e.into_inner());
            self.inner.watchdog_cv.notify_all();
        }
        {
            let _op = self.inner.start_stop_lock.lock().unwrap_or_else(|e| e.into_inner());
            {
                let mut st = self.inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.disposed = true;
                st.is_stopping = true;
            }
            stop_internal(&self.inner, true);
        }

        let handle = {
            let mut h = self.watchdog_handle.lock().unwrap_or_else(|e| e.into_inner());
            h.take()
        };
        if let Some(jh) = handle {
            if jh.thread().id() != thread::current().id() {
                let _ = jh.join();
            }
        }
    }
}

impl Drop for BufferEngine {
    fn drop(&mut self) {
        self.dispose();
    }
}

fn notify_status(inner: &EngineInner, recording: bool, text: &str) {
    let _ = inner.tx.send(BackendEvent::StatusChanged {
        recording,
        text: text.to_string(),
    });
}

fn notify_error(inner: &EngineInner, err: &str) {
    let _ = inner
        .tx
        .send(BackendEvent::ErrorOccurred(err.to_string()));
}

fn find_or_extract_ffmpeg(inner: &EngineInner) -> Option<PathBuf> {
    {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref p) = st.resolved_ffmpeg_path {
            if p.exists() {
                return Some(p.clone());
            }
        }
    }

    let _extract_guard = inner
        .ffmpeg_extract_lock
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref p) = st.resolved_ffmpeg_path {
            if p.exists() {
                return Some(p.clone());
            }
        }
    }

    let base_dir = settings::exe_dir();
    let local_app_data = settings::local_app_data_dir();
    let local_app_dir = local_app_data.join("Rewind").join("bin");
    let local_ffmpeg = local_app_dir.join("ffmpeg.exe");
    let fb_ffmpeg = local_app_data.join("Flashback").join("bin").join("ffmpeg.exe");
    let legacy_ffmpeg = local_app_data.join("ClipFlow").join("bin").join("ffmpeg.exe");

    let candidates = [
        base_dir.join("ffmpeg.exe"),
        local_ffmpeg.clone(),
        fb_ffmpeg,
        legacy_ffmpeg,
        base_dir.join("..").join("..").join("tools").join("ffmpeg.exe"),
        base_dir.join("tools").join("ffmpeg.exe"),
    ];

    let mut found: Option<PathBuf> = None;
    for cand in candidates {
        if let Ok(meta) = fs::metadata(&cand) {
            if meta.is_file() && meta.len() > 10_000_000 {
                found = Some(fs::canonicalize(&cand).unwrap_or(cand));
                break;
            }
        }
    }

    if found.is_none() {
        if let Err(e) = fs::create_dir_all(&local_app_dir) {
            notify_error(
                inner,
                &format!("Błąd rozpakowywania silnika wideo: {}", e),
            );
        } else {
            let tmp_path = local_app_dir.join(format!("ffmpeg.tmp.{}.exe", std::process::id()));
            let extract_res = (|| -> std::io::Result<()> {
                let mut gz = GzDecoder::new(FFMPEG_GZ);
                let mut out = File::create(&tmp_path)?;
                let mut buf = [0u8; 65536];
                loop {
                    let n = gz.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    out.write_all(&buf[..n])?;
                }
                out.flush()?;
                Ok(())
            })();

            match extract_res {
                Ok(()) => {
                    if fs::rename(&tmp_path, &local_ffmpeg).is_err() {
                        let _ = fs::copy(&tmp_path, &local_ffmpeg);
                        let _ = fs::remove_file(&tmp_path);
                    }
                    if let Ok(meta) = fs::metadata(&local_ffmpeg) {
                        if meta.len() > 10_000_000 {
                            found = Some(local_ffmpeg);
                        }
                    }
                }
                Err(e) => {
                    let _ = fs::remove_file(&tmp_path);
                    notify_error(
                        inner,
                        &format!("Błąd rozpakowywania silnika wideo: {}", e),
                    );
                }
            }
        }
    }

    if let Some(ref ff_path) = found {
        let needs_detect = {
            let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            !st.encoder_detected
        };
        let detected = if needs_detect {
            Some(detect_encoder(ff_path))
        } else {
            None
        };
        let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        st.resolved_ffmpeg_path = Some(ff_path.clone());
        if let Some(enc) = detected {
            st.active_encoder = enc;
            st.encoder_detected = true;
        }
    }

    found
}

fn clean_buffer_dir(buffer_dir: &Path) {
    if let Ok(rd) = fs::read_dir(buffer_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_file() {
                let _ = fs::remove_file(p);
            }
        }
    }
}

struct StartingGuard<'a>(&'a EngineInner);
impl Drop for StartingGuard<'_> {
    fn drop(&mut self) {
        let mut st = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        st.is_starting = false;
    }
}

fn clean_buffer_dir_when_idle(inner: &EngineInner) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let saving = {
            let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.is_saving
        };
        if !saving {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    clean_buffer_dir(&inner.buffer_dir);
}

fn start_internal(inner: &Arc<EngineInner>) {
    let _op = inner.start_stop_lock.lock().unwrap_or_else(|e| e.into_inner());

    {
        let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        if !st.settings.buffer_active
            || st.is_recording
            || st.is_starting
            || st.is_session_locked
            || st.is_stopping
            || st.disposed
        {
            return;
        }
        st.is_starting = true;
    }
    let _starting_guard = StartingGuard(inner);

    let current_pid = {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        st.ffmpeg_child.as_ref().map(|c| c.id())
    };
    kill_stale_ffmpeg_processes(current_pid);
    clean_buffer_dir_when_idle(inner);

    let Some(ffmpeg_path) = find_or_extract_ffmpeg(inner) else {
        {
            let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.status_text = "Brak silnika FFmpeg".to_string();
        }
        notify_status(inner, false, "Brak silnika FFmpeg");
        return;
    };

    let (settings_snap, active_encoder, use_ddagrab_flag) = {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        if !st.settings.buffer_active
            || st.is_recording
            || st.is_session_locked
            || st.is_stopping
            || st.disposed
        {
            return;
        }
        (
            st.settings.clone(),
            st.active_encoder.clone(),
            st.use_ddagrab,
        )
    };

    // Start WASAPI audio server
    let audio_server = WasapiLoopbackServer::new(
        settings_snap.system_volume_percent as f32 / 100.0,
        settings_snap.mic_volume_percent as f32 / 100.0,
        settings_snap.selected_mic_id.clone(),
        settings_snap.separate_audio_tracks,
    );
    let audio_rate = audio_server.sample_rate();
    let audio_channels = audio_server.output_channels();
    let audio_pipe_path = audio_server.pipe_path().to_string();
    audio_server.start();

    let seg_time = 2;
    let fps = if settings_snap.fps > 0 {
        settings_snap.fps
    } else {
        60
    };
    let mut bitrate = if settings_snap.bitrate.trim().is_empty() {
        "12M".to_string()
    } else {
        settings_snap.bitrate.trim().to_string()
    };
    let bit_clean = bitrate.to_ascii_uppercase();
    let mut bit_mb: i32 = if let Some(prefix) = bit_clean.strip_suffix('M') {
        prefix.parse::<i32>().unwrap_or(12)
    } else if let Ok(v) = bit_clean.parse::<i32>() {
        bitrate = format!("{}M", v);
        v
    } else {
        bitrate = "12M".to_string();
        12
    };
    if bit_mb <= 0 {
        bit_mb = 12;
        bitrate = "12M".to_string();
    }
    let maxrate = format!("{}M", bit_mb + 4);
    let bufsize = format!("{}M", (bit_mb / 2).max(4));
    let seg_pattern = inner
        .buffer_dir
        .join("seg_%06d.ts")
        .to_string_lossy()
        .to_string();
    let draw_mouse = if settings_snap.capture_cursor { "1" } else { "0" };

    let monitors = native::enumerate_monitors();
    let (monitor_idx, target_monitor) = if !monitors.is_empty() {
        let mut chosen_idx = None;
        if !settings_snap.selected_display_device.is_empty() {
            for (i, m) in monitors.iter().enumerate() {
                if m.device_name
                    .eq_ignore_ascii_case(&settings_snap.selected_display_device)
                {
                    chosen_idx = Some(i);
                    break;
                }
            }
        }
        if chosen_idx.is_none()
            && settings_snap.selected_display_index >= 0
            && (settings_snap.selected_display_index as usize) < monitors.len()
        {
            chosen_idx = Some(settings_snap.selected_display_index as usize);
        }
        if chosen_idx.is_none() {
            chosen_idx = monitors
                .iter()
                .position(|m| m.is_primary)
                .or(Some(0));
        }
        let idx = chosen_idx.unwrap_or(0);
        (idx, Some(monitors[idx].clone()))
    } else {
        (0, None)
    };

    let use_dda =
        use_ddagrab_flag && !settings_snap.capture_engine.eq_ignore_ascii_case("GDI");

    let mut args: Vec<String> = vec![
        "-y".to_string(),
        "-nostats".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
    ];

    if use_dda {
        let dev_name = target_monitor.as_ref().map(|m| m.device_name.as_str());
        let mut native_hz = native::get_monitor_refresh_rate(dev_name);
        if native_hz < 30 {
            native_hz = 60;
        }
        let capture_rate = native_hz.max(fps);

        let mut dda_filter = format!(
            "ddagrab=framerate={}:output_idx={}:draw_mouse={}:allow_fallback=1",
            capture_rate, monitor_idx, draw_mouse
        );
        if capture_rate > fps {
            dda_filter.push_str(&format!(",fps={}", fps));
        }
        if active_encoder == "h264_qsv" || active_encoder == "libx264" {
            dda_filter.push_str(",hwdownload,format=bgra");
        }

        let filter_complex = if settings_snap.separate_audio_tracks {
            format!(
                "{}[v];[0:a]pan=stereo|c0=c0|c1=c1[a_sys];[0:a]pan=stereo|c0=c2|c1=c3[a_mic]",
                dda_filter
            )
        } else {
            format!("{}[v]", dda_filter)
        };

        args.extend([
            "-init_hw_device".to_string(),
            "d3d11va".to_string(),
            "-filter_complex".to_string(),
            filter_complex,
            "-thread_queue_size".to_string(),
            "512".to_string(),
            "-f".to_string(),
            "f32le".to_string(),
            "-ar".to_string(),
            audio_rate.to_string(),
            "-ac".to_string(),
            audio_channels.to_string(),
            "-i".to_string(),
            audio_pipe_path,
            "-map".to_string(),
            "[v]".to_string(),
        ]);

        if settings_snap.separate_audio_tracks {
            args.extend([
                "-map".to_string(),
                "[a_sys]".to_string(),
                "-map".to_string(),
                "[a_mic]".to_string(),
            ]);
        } else {
            args.extend(["-map".to_string(), "0:a".to_string()]);
        }

        append_video_encoder_args(
            &mut args,
            &active_encoder,
            &bitrate,
            &maxrate,
            &bufsize,
            true,
        );
    } else {
        args.extend([
            "-thread_queue_size".to_string(),
            "128".to_string(),
            "-f".to_string(),
            "gdigrab".to_string(),
            "-framerate".to_string(),
            fps.to_string(),
            "-rtbufsize".to_string(),
            "256M".to_string(),
            "-draw_mouse".to_string(),
            draw_mouse.to_string(),
        ]);
        if let Some(ref m) = target_monitor {
            args.extend([
                "-offset_x".to_string(),
                m.left.to_string(),
                "-offset_y".to_string(),
                m.top.to_string(),
                "-video_size".to_string(),
                format!("{}x{}", m.width, m.height),
            ]);
        }
        args.extend([
            "-i".to_string(),
            "desktop".to_string(),
            "-thread_queue_size".to_string(),
            "512".to_string(),
            "-f".to_string(),
            "f32le".to_string(),
            "-ar".to_string(),
            audio_rate.to_string(),
            "-ac".to_string(),
            audio_channels.to_string(),
            "-i".to_string(),
            audio_pipe_path,
        ]);

        if settings_snap.separate_audio_tracks {
            args.extend([
                "-filter_complex".to_string(),
                "[1:a]pan=stereo|c0=c0|c1=c1[a_sys];[1:a]pan=stereo|c0=c2|c1=c3[a_mic]".to_string(),
                "-map".to_string(),
                "0:v".to_string(),
                "-map".to_string(),
                "[a_sys]".to_string(),
                "-map".to_string(),
                "[a_mic]".to_string(),
            ]);
        } else {
            args.extend([
                "-map".to_string(),
                "0:v".to_string(),
                "-map".to_string(),
                "1:a".to_string(),
            ]);
        }

        append_video_encoder_args(
            &mut args,
            &active_encoder,
            &bitrate,
            &maxrate,
            &bufsize,
            false,
        );
    }

    args.extend([
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        "192k".to_string(),
    ]);
    if settings_snap.separate_audio_tracks {
        args.extend([
            "-metadata:s:a:0".to_string(),
            "title=Dźwięk gry".to_string(),
            "-metadata:s:a:1".to_string(),
            "title=Mikrofon".to_string(),
        ]);
    }
    args.extend([
        "-g".to_string(),
        fps.to_string(),
        "-keyint_min".to_string(),
        fps.to_string(),
        "-f".to_string(),
        "segment".to_string(),
        "-segment_time".to_string(),
        seg_time.to_string(),
        "-segment_start_number".to_string(),
        "1".to_string(),
        "-reset_timestamps".to_string(),
        "0".to_string(),
        seg_pattern,
    ]);

    match Command::new(&ffmpeg_path)
        .args(&args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => {
            let raw_handle = child.as_raw_handle() as isize;
            native::assign_process_to_job_kill_on_close(raw_handle);

            let enc_label = active_encoder
                .replace("h264_", "")
                .to_ascii_uppercase();
            let status_txt = format!("Bufor aktywny ({} + Audio)", enc_label);

            {
                let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.ffmpeg_child = Some(child);
                st.audio_server = Some(audio_server);
                st.active_audio_sample_rate = audio_rate;
                st.record_start_time = Some(Instant::now());
                st.is_recording = true;
                st.status_text = status_txt.clone();
            }
            notify_status(inner, true, &status_txt);
        }
        Err(e) => {
            audio_server.stop();
            {
                let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.is_recording = false;
                st.status_text = "Błąd bufora".to_string();
            }
            notify_error(inner, &format!("Błąd uruchamiania bufora: {}", e));
            notify_status(inner, false, "Błąd bufora");
        }
    }
}

fn append_video_encoder_args(
    args: &mut Vec<String>,
    encoder: &str,
    bitrate: &str,
    maxrate: &str,
    bufsize: &str,
    is_dda: bool,
) {
    match encoder {
        "h264_nvenc" => {
            args.extend([
                "-c:v",
                "h264_nvenc",
                "-preset",
                "p1",
                "-tune",
                "ull",
                "-zerolatency",
                "1",
                "-forced-idr",
                "1",
                "-b:v",
                bitrate,
                "-maxrate",
                maxrate,
                "-bufsize",
                bufsize,
            ]
            .into_iter()
            .map(String::from));
            if !is_dda {
                args.extend(["-pix_fmt".to_string(), "yuv420p".to_string()]);
            }
        }
        "h264_amf" => {
            args.extend([
                "-c:v".to_string(),
                "h264_amf".to_string(),
                "-quality".to_string(),
                "speed".to_string(),
                "-b:v".to_string(),
                bitrate.to_string(),
            ]);
            if !is_dda {
                args.extend(["-pix_fmt".to_string(), "yuv420p".to_string()]);
            }
        }
        "h264_qsv" => {
            args.extend([
                "-c:v".to_string(),
                "h264_qsv".to_string(),
                "-preset".to_string(),
                "veryfast".to_string(),
                "-b:v".to_string(),
                bitrate.to_string(),
                "-pix_fmt".to_string(),
                "nv12".to_string(),
            ]);
        }
        _ => {
            args.extend([
                "-c:v".to_string(),
                "libx264".to_string(),
                "-preset".to_string(),
                "ultrafast".to_string(),
                "-tune".to_string(),
                "zerolatency".to_string(),
                "-b:v".to_string(),
                bitrate.to_string(),
                "-pix_fmt".to_string(),
                "yuv420p".to_string(),
            ]);
        }
    }
}

fn stop_internal(inner: &EngineInner, clean_buffer: bool) {
    let (child_opt, audio_opt) = {
        let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        st.is_recording = false;
        (st.ffmpeg_child.take(), st.audio_server.take())
    };

    if let Some(mut child) = child_opt {
        if let Ok(None) = child.try_wait() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"q\n");
                let _ = stdin.flush();
            }
            if wait_child_with_timeout(&mut child, Duration::from_millis(1000)).is_none() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    if let Some(srv) = audio_opt {
        srv.stop();
    }

    if clean_buffer {
        clean_buffer_dir_when_idle(inner);
    }
}

fn watchdog_loop(inner: Arc<EngineInner>) {
    {
        let guard = inner.watchdog_mu.lock().unwrap_or_else(|e| e.into_inner());
        let _ = inner
            .watchdog_cv
            .wait_timeout(guard, Duration::from_millis(2000));
    }

    while !inner.stop_signal.load(Ordering::Relaxed) {
        let mut restart_needed = false;
        let mut stall_detected = false;
        let mut step_down_encoder_from: Option<String> = None;
        let mut status_msg: Option<String> = None;

        {
            let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.disposed {
                break;
            }
            if st.settings.buffer_active
                && !st.is_session_locked
                && !st.is_stopping
                && !st.is_saving
                && !st.is_starting
            {
                let exited = match st.ffmpeg_child.as_mut() {
                    Some(child) => matches!(child.try_wait(), Ok(Some(_)) | Err(_)),
                    None => true,
                };

                if exited {
                    if st.is_recording {
                        st.is_recording = false;
                        let ran_short = st
                            .record_start_time
                            .map(|t| t.elapsed() < Duration::from_secs(3))
                            .unwrap_or(false);
                        if ran_short {
                            st.consecutive_crashes += 1;
                            if st.consecutive_crashes >= 3 {
                                st.consecutive_crashes = 0;
                                let using_dda = st.use_ddagrab
                                    && !st.settings.capture_engine.eq_ignore_ascii_case("GDI");
                                if using_dda {
                                    st.use_ddagrab = false;
                                    st.dda_fallback_at = Some(Instant::now());
                                    status_msg = Some("Przełączanie na tryb GDI...".to_string());
                                } else if st.active_encoder != "libx264" {
                                    step_down_encoder_from = Some(st.active_encoder.clone());
                                }
                            }
                        } else {
                            st.consecutive_crashes = 0;
                        }
                        if status_msg.is_none() {
                            status_msg =
                                Some("Bufor zatrzymany (auto-wznawianie...)".to_string());
                        }
                        if let Some(ref s) = status_msg {
                            st.status_text = s.clone();
                        }
                    }
                    restart_needed = true;
                } else if !st.use_ddagrab
                    && !st.settings.capture_engine.eq_ignore_ascii_case("GDI")
                    && st
                        .dda_fallback_at
                        .map(|t| t.elapsed() >= Duration::from_secs(20))
                        .unwrap_or(false)
                {
                    st.use_ddagrab = true;
                    st.dda_fallback_at = None;
                    restart_needed = true;
                } else if st.is_recording
                    && st
                        .record_start_time
                        .map(|t| t.elapsed() > Duration::from_secs(8))
                        .unwrap_or(false)
                {
                    if is_buffer_stalled(&inner.buffer_dir, st.record_start_time) {
                        stall_detected = true;
                    } else {
                        trim_ring_buffer(&inner.buffer_dir, &st.settings);
                    }
                }
            }
        }

        if let Some(ref msg) = status_msg {
            notify_status(&inner, false, msg);
        }

        if let Some(prev_enc) = step_down_encoder_from {
            let ff_opt = {
                let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                st.resolved_ffmpeg_path.clone()
            };
            let next_enc = next_fallback_encoder(ff_opt.as_deref(), &prev_enc);
            let mut st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            st.active_encoder = next_enc;
        }

        if stall_detected || restart_needed {
            let mut should_restart = false;
            {
                let _op = inner.start_stop_lock.lock().unwrap_or_else(|e| e.into_inner());
                let ok_to_stop = {
                    let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.settings.buffer_active
                        && !st.is_session_locked
                        && !st.is_stopping
                        && !st.is_saving
                        && !st.is_starting
                        && !st.disposed
                };
                if ok_to_stop {
                    stop_internal(&inner, true);
                    should_restart = true;
                }
            }
            if should_restart {
                if restart_needed {
                    let guard = inner.watchdog_mu.lock().unwrap_or_else(|e| e.into_inner());
                    let _ = inner
                        .watchdog_cv
                        .wait_timeout(guard, Duration::from_millis(1200));
                }
                if !inner.stop_signal.load(Ordering::Relaxed) {
                    start_internal(&inner);
                }
            }
        }

        let guard = inner.watchdog_mu.lock().unwrap_or_else(|e| e.into_inner());
        let _ = inner
            .watchdog_cv
            .wait_timeout(guard, Duration::from_millis(1200));
    }
}

fn is_buffer_stalled(buffer_dir: &Path, record_start_time: Option<Instant>) -> bool {
    let Ok(rd) = fs::read_dir(buffer_dir) else {
        return false;
    };
    let mut newest_mtime: Option<SystemTime> = None;
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("seg_") && name.ends_with(".ts") {
            if let Ok(meta) = entry.metadata() {
                if let Ok(mtime) = meta.modified() {
                    if newest_mtime.map(|n| mtime > n).unwrap_or(true) {
                        newest_mtime = Some(mtime);
                    }
                }
            }
        }
    }
    match newest_mtime {
        Some(t) => t
            .elapsed()
            .map(|d| d > Duration::from_secs(10))
            .unwrap_or(false),
        None => record_start_time
            .map(|s| s.elapsed() > Duration::from_secs(10))
            .unwrap_or(false),
    }
}

fn trim_ring_buffer(buffer_dir: &Path, settings: &AppSettings) {
    let Ok(rd) = fs::read_dir(buffer_dir) else {
        return;
    };

    let mut duration = settings.clip_duration.max(5);
    if settings.secondary_hotkey_enabled {
        duration = duration.max(settings.secondary_clip_duration.max(5));
    }
    let needed_count = ((duration as f64 / 2.0).ceil() as usize) + 1;
    let keep_count = needed_count + 6;

    let mut segments: Vec<(i32, PathBuf)> = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("seg_") && name.ends_with(".ts") {
            let idx = parse_segment_index(&name);
            if idx > 0 {
                segments.push((idx, entry.path()));
            }
        }
    }

    if segments.len() <= keep_count {
        return;
    }
    segments.sort_by_key(|s| s.0);
    let max_idx = segments.last().map(|s| s.0).unwrap_or(0);
    let cutoff_idx = max_idx - keep_count as i32;
    for (idx, path) in segments {
        if idx < cutoff_idx {
            let _ = fs::remove_file(path);
        }
    }
}

fn execute_save_clip(inner: &Arc<EngineInner>, target_duration: i32) {
    if !inner.buffer_dir.exists() {
        notify_error(inner, "Katalog bufora nie istnieje.");
        return;
    }

    let Ok(rd) = fs::read_dir(&inner.buffer_dir) else {
        notify_error(inner, "Katalog bufora nie istnieje.");
        return;
    };

    let mut files: Vec<(i32, PathBuf, SystemTime)> = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("seg_") && name.ends_with(".ts") {
            let idx = parse_segment_index(&name);
            if idx > 0 {
                if let Ok(meta) = entry.metadata() {
                    if meta.len() > 2048 {
                        let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                        files.push((idx, entry.path(), mtime));
                    }
                }
            }
        }
    }

    if files.is_empty() {
        notify_error(
            inner,
            "Brak nagranych danych w buforze (odczekaj kilka sekund po włączeniu).",
        );
        return;
    }

    files.sort_by_key(|f| f.0);

    // Staleness guard
    if let Some((_, _, newest_mtime)) = files.last() {
        if newest_mtime
            .elapsed()
            .map(|d| d > Duration::from_secs(8))
            .unwrap_or(false)
        {
            notify_error(
                inner,
                "Bufor nie zawierał świeżych klatek (trwa restart bufora).",
            );
            let inner_restart = Arc::clone(inner);
            thread::spawn(move || {
                let locked_or_stopping = {
                    let st = inner_restart.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.is_session_locked || st.is_stopping || st.disposed
                };
                if !locked_or_stopping {
                    {
                        let _op = inner_restart
                            .start_stop_lock
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        stop_internal(&inner_restart, true);
                    }
                    start_internal(&inner_restart);
                }
            });
            return;
        }
    }

    // Exclude the active currently-written segment
    if files.len() >= 2 {
        files.pop();
    }

    let seg_time = 2;
    let duration = target_duration.max(5);
    let needed_count = ((duration as f64 / seg_time as f64).ceil() as usize) + 1;
    let skip_n = files.len().saturating_sub(needed_count);
    let chosen: Vec<PathBuf> = files.into_iter().skip(skip_n).map(|f| f.1).collect();
    if chosen.is_empty() {
        notify_error(inner, "Niewystarczająca ilość danych w buforze.");
        return;
    }

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let list_file = inner
        .buffer_dir
        .join(format!("concat_{}_{}.txt", std::process::id(), nonce));
    let mut list_content = String::new();
    for f in &chosen {
        let escaped = f.to_string_lossy().replace('\\', "/").replace('\'', "'\\''");
        list_content.push_str(&format!("file '{}'\n", escaped));
    }
    if fs::write(&list_file, list_content.as_bytes()).is_err() {
        notify_error(inner, "Nie udało się utworzyć listy segmentów.");
        return;
    }

    let clips_dir = {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        if st.settings.clips_folder.trim().is_empty() {
            settings::exe_dir().join("clips")
        } else {
            PathBuf::from(&st.settings.clips_folder)
        }
    };
    let _ = fs::create_dir_all(&clips_dir);

    let lt = get_local_systemtime();
    let ts = format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        lt.wYear, lt.wMonth, lt.wDay, lt.wHour, lt.wMinute, lt.wSecond
    );
    let mut output_clip = clips_dir.join(format!("Clip_{}.mp4", ts));
    let mut collision = 1u32;
    while output_clip.exists() {
        output_clip = clips_dir.join(format!("Clip_{}_{}.mp4", ts, collision));
        collision += 1;
    }

    let Some(ffmpeg_path) = find_or_extract_ffmpeg(inner) else {
        let _ = fs::remove_file(&list_file);
        notify_error(inner, "Brak silnika FFmpeg.");
        return;
    };

    let list_str = list_file.to_string_lossy().to_string();
    let out_str = output_clip.to_string_lossy().to_string();

    let concat_ok = match Command::new(&ffmpeg_path)
        .args([
            "-y",
            "-nostats",
            "-loglevel",
            "error",
            "-fflags",
            "+genpts",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            &list_str,
            "-map",
            "0",
            "-c",
            "copy",
            "-movflags",
            "+faststart",
            "-avoid_negative_ts",
            "make_zero",
            &out_str,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(mut child) => match wait_child_with_timeout(&mut child, Duration::from_millis(15000)) {
            Some(status) => status.success(),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                false
            }
        },
        Err(_) => false,
    };

    let _ = fs::remove_file(&list_file);

    let non_empty = fs::metadata(&output_clip)
        .map(|m| m.len() > 0)
        .unwrap_or(false);
    if concat_ok && non_empty {
        let actual_duration = (chosen.len() as i32) * seg_time;
        let _ = inner.tx.send(BackendEvent::ClipSaved {
            path: out_str,
            duration: actual_duration,
        });
        let _ = inner.tx.send(BackendEvent::ClipsChanged);

        let inner_limits = Arc::clone(inner);
        thread::spawn(move || enforce_storage_limits_internal(&inner_limits));
    } else {
        let _ = fs::remove_file(&output_clip);
        notify_error(inner, "Nie udało się wygenerować pliku MP4 klipu.");
    }
}

fn enforce_storage_limits_internal(inner: &EngineInner) {
    let (clips_dir, max_age_days, limit_enabled, max_gb) = {
        let st = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        let dir = if st.settings.clips_folder.trim().is_empty() {
            settings::exe_dir().join("clips")
        } else {
            PathBuf::from(&st.settings.clips_folder)
        };
        (
            dir,
            st.settings.max_clip_age_days,
            st.settings.storage_limit_enabled,
            st.settings.max_storage_limit_gb,
        )
    };

    if !clips_dir.exists() {
        return;
    }

    let collect_mp4s = |dir: &Path| -> Vec<(PathBuf, u64, SystemTime)> {
        let mut v = Vec::new();
        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let path = entry.path();
                let is_mp4 = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("mp4"))
                    .unwrap_or(false);
                if !is_mp4 {
                    continue;
                }
                if let Ok(meta) = entry.metadata() {
                    if meta.is_file() {
                        v.push((
                            path,
                            meta.len(),
                            meta.modified().unwrap_or(UNIX_EPOCH),
                        ));
                    }
                }
            }
        }
        v
    };

    let mut mp4s = collect_mp4s(&clips_dir);
    if mp4s.is_empty() {
        return;
    }

    if max_age_days > 0 {
        let max_age = Duration::from_secs((max_age_days as u64) * 86400);
        if let Some(cutoff) = SystemTime::now().checked_sub(max_age) {
            for (path, _, mtime) in &mp4s {
                if *mtime < cutoff {
                    let _ = fs::remove_file(path);
                }
            }
            mp4s = collect_mp4s(&clips_dir);
        }
    }

    if limit_enabled && max_gb > 0 {
        let max_bytes = (max_gb as u64) * 1024 * 1024 * 1024;
        let target_bytes = (max_bytes as f64 * 0.9) as u64;
        let mut total_bytes: u64 = mp4s.iter().map(|m| m.1).sum();

        if total_bytes > max_bytes {
            mp4s.sort_by_key(|m| m.2);
            for (path, len, _) in mp4s {
                if fs::remove_file(&path).is_ok() {
                    total_bytes = total_bytes.saturating_sub(len);
                    if total_bytes <= target_bytes {
                        break;
                    }
                }
            }
        }
    }
}

fn enqueue_thumbnail_job(inner: &Arc<EngineInner>, job: ThumbJob) {
    let start_worker = {
        let mut q = inner.thumb_queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.in_flight.contains(&job.clip_path) {
            return;
        }
        q.in_flight.insert(job.clip_path.clone());
        q.jobs.push_back(job);
        if q.active_workers < 2 {
            q.active_workers += 1;
            true
        } else {
            false
        }
    };

    if start_worker {
        let inner_clone = Arc::clone(inner);
        thread::spawn(move || process_thumbnail_queue(inner_clone));
    }
}

fn process_thumbnail_queue(inner: Arc<EngineInner>) {
    loop {
        if inner.stop_signal.load(Ordering::Relaxed) {
            let mut q = inner.thumb_queue.lock().unwrap_or_else(|e| e.into_inner());
            q.active_workers = q.active_workers.saturating_sub(1);
            return;
        }

        let job = {
            let mut q = inner.thumb_queue.lock().unwrap_or_else(|e| e.into_inner());
            match q.jobs.pop_front() {
                Some(j) => j,
                None => {
                    q.active_workers = q.active_workers.saturating_sub(1);
                    return;
                }
            }
        };

        let clip_exists = Path::new(&job.clip_path).exists();
        if clip_exists {
            if !job.cache_path.exists() {
                extract_clip_thumbnail(&inner, &job.clip_path, &job.cache_path);
            }
            let ready = fs::metadata(&job.cache_path)
                .map(|m| m.len() > 0)
                .unwrap_or(false);
            if ready {
                let _ = inner.tx.send(BackendEvent::ThumbReady {
                    clip_path: job.clip_path.clone(),
                    thumb_url: job.thumb_url,
                });
            }
        }

        let mut q = inner.thumb_queue.lock().unwrap_or_else(|e| e.into_inner());
        q.in_flight.remove(&job.clip_path);
    }
}

fn extract_clip_thumbnail(inner: &EngineInner, clip_path: &str, cache_path: &Path) {
    let Some(ffmpeg_path) = find_or_extract_ffmpeg(inner) else {
        return;
    };
    if !ffmpeg_path.exists() {
        return;
    }
    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_out = cache_path.with_file_name(format!(
        "{}.{}.tmp.jpg",
        cache_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("thumb"),
        nonce
    ));
    let tmp_str = tmp_out.to_string_lossy().to_string();

    for seek in ["00:00:01", "00:00:00"] {
        if let Ok(mut child) = Command::new(&ffmpeg_path)
            .args([
                "-y",
                "-ss",
                seek,
                "-i",
                clip_path,
                "-frames:v",
                "1",
                "-vf",
                "scale=320:-2",
                "-q:v",
                "4",
                &tmp_str,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            let _ = wait_child_with_timeout(&mut child, Duration::from_millis(6000));
            let _ = child.kill();
            let _ = child.wait();
        }

        let ok = fs::metadata(&tmp_out).map(|m| m.len() > 0).unwrap_or(false);
        if ok {
            if cache_path.exists() {
                let _ = fs::remove_file(&tmp_out);
            } else if fs::rename(&tmp_out, cache_path).is_err() {
                let _ = fs::copy(&tmp_out, cache_path);
                let _ = fs::remove_file(&tmp_out);
            }
            return;
        }
        let _ = fs::remove_file(&tmp_out);
    }
}

// Keep OsStrExt referenced only if needed; remove unused import cleanly if compiler warns
#[allow(dead_code)]
fn _to_wide(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_index_and_hash_work() {
        assert_eq!(parse_segment_index("seg_000042.ts"), 42);
        assert_eq!(parse_segment_index("other.ts"), -1);
        let h1 = compute_fnv1a_thumb_hash("C:\\Videos\\Rewind\\Clip.mp4", 1024, 133_000_000_000_000_000);
        assert_eq!(h1.len(), 16);
        assert!(h1.bytes().all(|b| b.is_ascii_hexdigit()));
        let h2 = compute_fnv1a_thumb_hash("c:\\videos\\rewind\\clip.mp4", 1024, 133_000_000_000_000_000);
        assert_eq!(h1, h2);
    }

    #[test]
    fn buffer_stall_detection_catches_zero_segment_hangs() {
        let dir = std::env::temp_dir().join(format!("rewind_stall_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        assert!(!is_buffer_stalled(&dir, Some(Instant::now())));
        let old = Instant::now() - Duration::from_secs(12);
        assert!(is_buffer_stalled(&dir, Some(old)));
        let _ = fs::remove_dir_all(&dir);
    }
}
