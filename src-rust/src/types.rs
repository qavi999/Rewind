use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub clip_duration: i32,
    pub fps: i32,
    pub bitrate: String,
    pub hotkey: String,
    pub clips_folder: String,
    pub buffer_active: bool,
    pub play_sound: bool,
    pub start_minimized: bool,
    pub auto_start: bool,
    pub system_volume_percent: i32,
    pub mic_volume_percent: i32,
    pub selected_mic_id: String,
    pub capture_cursor: bool,
    pub theme: String,
    pub sound_preset: String,
    pub custom_sound_path: String,
    pub show_notification: bool,
    pub performance_profile: String,
    pub language: String,
    pub selected_display_index: i32,
    pub selected_display_device: String,
    pub advanced_mode: bool,
    pub separate_audio_tracks: bool,
    pub secondary_hotkey_enabled: bool,
    pub secondary_hotkey: String,
    pub secondary_clip_duration: i32,
    pub storage_limit_enabled: bool,
    pub max_storage_limit_gb: i32,
    pub max_clip_age_days: i32,
    pub capture_engine: String,
    pub gdrive_enabled: bool,
    pub gdrive_sync_mode: String,
    pub gdrive_folder_name: String,
    pub gdrive_client_id: String,
    pub gdrive_client_secret: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            capture_engine: "DirectX".to_string(),
            gdrive_enabled: false,
            gdrive_sync_mode: "Manual".to_string(),
            gdrive_folder_name: "Rewind Clips".to_string(),
            gdrive_client_id: String::new(),
            gdrive_client_secret: String::new(),
            language: "pl".to_string(),
            advanced_mode: false,
            separate_audio_tracks: false,
            secondary_hotkey_enabled: true,
            secondary_hotkey: "F7".to_string(),
            secondary_clip_duration: 120,
            storage_limit_enabled: false,
            max_storage_limit_gb: 25,
            max_clip_age_days: 0,
            selected_display_index: 0,
            selected_display_device: String::new(),
            clip_duration: 30,
            fps: 60,
            bitrate: "12M".to_string(),
            hotkey: "F8".to_string(),
            clips_folder: String::new(),
            buffer_active: true,
            play_sound: true,
            start_minimized: false,
            auto_start: false,
            capture_cursor: false,
            theme: "Dark".to_string(),
            sound_preset: "Default".to_string(),
            custom_sound_path: String::new(),
            show_notification: true,
            performance_profile: "Balanced".to_string(),
            system_volume_percent: 100,
            mic_volume_percent: 100,
            selected_mic_id: "default".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    pub full_path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub size_mb: f64,
    pub modified_display: String,
    pub modified_epoch_ms: u64,
    pub thumb_url: Option<String>,
    pub thumb_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub index: i32,
    pub device_name: String,
    pub label: String,
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub is_recording: bool,
    pub is_saving: bool,
    pub status_text: String,
    pub active_encoder: String,
    pub active_encoder_display: String,
    pub active_encoder_short: String,
    pub active_capture_mode: String,
    pub active_audio_sample_rate: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub auto_start: bool,
    pub monitors: Vec<MonitorInfo>,
    pub microphones: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateSnapshot {
    pub settings: AppSettings,
    pub strings: serde_json::Value,
    pub engine: EngineStatus,
    pub system: SystemStatus,
    pub clips: Vec<ClipItem>,
    pub total_clips: usize,
    pub total_mb: f64,
    pub search_query: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum BackendEvent {
    StatusChanged { recording: bool, text: String },
    ClipSaving { duration: i32 },
    ClipSaved { path: String, duration: i32 },
    ErrorOccurred(String),
    ThumbReady { clip_path: String, thumb_url: String },
    ClipsChanged,
    StateSync,
    ShowWindow,
    ExitApp,
}
