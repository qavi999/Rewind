use std::f64::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{
    PlaySoundW, SND_ALIAS, SND_FILENAME, SND_MEMORY, SND_NODEFAULT, SND_PURGE, SND_SYNC,
};
use windows::Win32::Media::Multimedia::mciSendStringW;
use windows::Win32::Storage::FileSystem::GetShortPathNameW;

use crate::settings;
use crate::types::AppSettings;

static CLIP_WAV_DEFAULT: &[u8] = include_bytes!("../assets/clip.wav");

struct SoundBank {
    default_wav: Vec<u8>,
    shutter_wav: Vec<u8>,
    ding_wav: Vec<u8>,
    retro_wav: Vec<u8>,
}

struct SoundState {
    preset: String,
    custom_path: String,
}

static SOUND_BANK: OnceLock<SoundBank> = OnceLock::new();
static SOUND_STATE: Mutex<SoundState> = Mutex::new(SoundState {
    preset: String::new(),
    custom_path: String::new(),
});
static PLAYBACK_LOCK: Mutex<()> = Mutex::new(());
static ACTIVE_MCI_ALIAS: Mutex<Option<String>> = Mutex::new(None);
static PLAY_GEN: AtomicU64 = AtomicU64::new(0);
static ALIAS_COUNTER: AtomicU64 = AtomicU64::new(1);

fn sounds_dir() -> PathBuf {
    settings::local_app_data_dir().join("Rewind").join("sounds")
}

fn ensure_wav_on_disk(dir: &Path, name: &str, bytes: &[u8]) {
    let path = dir.join(name);
    let needs_write = match fs::metadata(&path) {
        Ok(meta) => meta.len() != bytes.len() as u64,
        Err(_) => true,
    };
    if needs_write {
        let _ = fs::write(path, bytes);
    }
}

fn init_bank() -> &'static SoundBank {
    SOUND_BANK.get_or_init(|| {
        let default_wav = if !CLIP_WAV_DEFAULT.is_empty() {
            CLIP_WAV_DEFAULT.to_vec()
        } else {
            generate_default_sound()
        };
        let shutter_wav = generate_shutter_sound();
        let ding_wav = generate_ding_sound();
        let retro_wav = generate_retro_sound();

        let dir = sounds_dir();
        if fs::create_dir_all(&dir).is_ok() {
            ensure_wav_on_disk(&dir, "default.wav", &default_wav);
            ensure_wav_on_disk(&dir, "shutter.wav", &shutter_wav);
            ensure_wav_on_disk(&dir, "ding.wav", &ding_wav);
            ensure_wav_on_disk(&dir, "retro.wav", &retro_wav);
        }

        SoundBank {
            default_wav,
            shutter_wav,
            ding_wav,
            retro_wav,
        }
    })
}

pub fn configure(settings: &AppSettings) {
    let _ = init_bank();
    let mut state = SOUND_STATE.lock().unwrap_or_else(|e| e.into_inner());
    state.preset = if settings.sound_preset.is_empty() {
        "Default".to_string()
    } else {
        settings.sound_preset.clone()
    };
    state.custom_path = settings.custom_sound_path.clone();
}

pub fn play(settings: &AppSettings) {
    if !settings.play_sound {
        return;
    }
    let (preset, custom_path) = {
        let state = SOUND_STATE.lock().unwrap_or_else(|e| e.into_inner());
        let p = if !settings.sound_preset.is_empty() {
            settings.sound_preset.clone()
        } else if !state.preset.is_empty() {
            state.preset.clone()
        } else {
            "Default".to_string()
        };
        let c = if !settings.custom_sound_path.is_empty() {
            settings.custom_sound_path.clone()
        } else {
            state.custom_path.clone()
        };
        (p, c)
    };
    play_async(preset, custom_path);
}

pub fn play_preview(preset: &str, custom_path: &str) {
    let p = if preset.is_empty() {
        "Default".to_string()
    } else {
        preset.to_string()
    };
    play_async(p, custom_path.to_string());
}

fn stop_active_playback() {
    unsafe {
        let _ = PlaySoundW(PCWSTR::null(), None, SND_PURGE);
    }
    if let Ok(mut guard) = ACTIVE_MCI_ALIAS.lock() {
        if let Some(alias) = guard.take() {
            let _ = mci_send(&format!("stop {}", alias));
            let _ = mci_send(&format!("close {}", alias));
        }
    }
}

fn play_async(preset: String, custom_path: String) {
    let my_gen = PLAY_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    stop_active_playback();
    std::thread::spawn(move || {
        let bank = init_bank();
        let _guard = PLAYBACK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if PLAY_GEN.load(Ordering::SeqCst) != my_gen {
            return;
        }

        if preset.trim().eq_ignore_ascii_case("Custom")
            && !custom_path.is_empty()
            && Path::new(&custom_path).exists()
        {
            let is_wav = Path::new(&custom_path)
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("wav"))
                .unwrap_or(false);

            if is_wav {
                if !play_wav_file(&custom_path) {
                    play_system_asterisk();
                }
            } else {
                play_file_via_mci(&custom_path);
            }
            return;
        }

        let wav_data: &[u8] = match preset.trim().to_ascii_lowercase().as_str() {
            "shutter" => &bank.shutter_wav,
            "ding" => &bank.ding_wav,
            "retro" => &bank.retro_wav,
            _ => &bank.default_wav,
        };

        if !play_wav_memory(wav_data) {
            play_system_asterisk();
        }
    });
}

fn play_wav_memory(data: &[u8]) -> bool {
    if data.is_empty() {
        return false;
    }
    unsafe {
        PlaySoundW(
            PCWSTR(data.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_SYNC | SND_NODEFAULT,
        )
        .as_bool()
    }
}

fn play_wav_file(path: &str) -> bool {
    let h = HSTRING::from(path);
    unsafe { PlaySoundW(&h, None, SND_FILENAME | SND_SYNC | SND_NODEFAULT).as_bool() }
}

fn play_system_asterisk() {
    unsafe {
        let _ = PlaySoundW(w!("SystemAsterisk"), None, SND_ALIAS | SND_SYNC);
    }
}

fn get_mci_safe_path(file_path: &str) -> String {
    let wide: Vec<u16> = file_path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut buf = vec![0u16; 260];
    unsafe {
        let len = GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf));
        if len > buf.len() as u32 {
            buf.resize(len as usize + 1, 0);
            let len2 = GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf));
            if len2 > 0 && (len2 as usize) < buf.len() {
                return String::from_utf16_lossy(&buf[..len2 as usize]);
            }
        } else if len > 0 && (len as usize) < buf.len() {
            return String::from_utf16_lossy(&buf[..len as usize]);
        }
    }
    file_path.replace('"', "")
}

fn mci_send(cmd: &str) -> u32 {
    let h = HSTRING::from(cmd);
    unsafe { mciSendStringW(&h, None, None) }
}

fn play_file_via_mci(file_path: &str) {
    let id = ALIAS_COUNTER.fetch_add(1, Ordering::Relaxed);
    let alias = format!("rewind_sfx_{}_{}", std::process::id(), id);
    let safe_path = get_mci_safe_path(file_path);

    let open_mpeg = format!("open \"{}\" type mpegvideo alias {}", safe_path, alias);
    let mut res = mci_send(&open_mpeg);
    if res != 0 {
        let open_auto = format!("open \"{}\" alias {}", safe_path, alias);
        res = mci_send(&open_auto);
    }

    if res == 0 {
        if let Ok(mut guard) = ACTIVE_MCI_ALIAS.lock() {
            *guard = Some(alias.clone());
        }
        let play_cmd = format!("play {} from 0 wait", alias);
        let _ = mci_send(&play_cmd);
        if let Ok(mut guard) = ACTIVE_MCI_ALIAS.lock() {
            if guard.as_deref() == Some(alias.as_str()) {
                *guard = None;
            }
        }
        let close_cmd = format!("close {}", alias);
        let _ = mci_send(&close_cmd);
    } else {
        play_system_asterisk();
    }
}

// ---------------------------------------------------------------------
// PROCEDURAL AUDIO SYNTHESIZERS (ZERO DEPENDENCY WAV GENERATORS)
// ---------------------------------------------------------------------

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }

    fn next_f64(&mut self) -> f64 {
        // SplitMix64 -> [0.0, 1.0)
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        ((z >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

fn generate_default_sound() -> Vec<u8> {
    let rate = 44100;
    let dur = 0.24;
    let total = (rate as f64 * dur) as usize;
    let mut s = vec![0i16; total];
    let mut rng = SimpleRng::new(42);

    for (i, sample) in s.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let mut v = 0.0;
        if t < 0.03 {
            let env = (-t * 220.0).exp();
            let noise = (rng.next_f64() * 2.0 - 1.0) * 0.45;
            let snap = (2.0 * PI * 2400.0 * t).sin() * 0.55;
            v += (noise + snap) * env;
        }
        if t >= 0.025 {
            let dt = t - 0.025;
            let env = (-dt * 14.0).exp();
            let t1 = (2.0 * PI * 1174.66 * dt).sin() * 0.45;
            let t2 = (2.0 * PI * 1760.0 * dt).sin() * 0.35;
            v += (t1 + t2) * env;
        }
        v = v.clamp(-1.0, 1.0);
        *sample = (v * 32767.0) as i16;
    }
    build_wav(&s, rate)
}

fn generate_shutter_sound() -> Vec<u8> {
    let rate = 44100;
    let dur = 0.16;
    let total = (rate as f64 * dur) as usize;
    let mut s = vec![0i16; total];
    let mut rng = SimpleRng::new(101);

    for (i, sample) in s.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let mut v = 0.0;
        if t < 0.025 {
            let env = (-t * 260.0).exp();
            v += ((rng.next_f64() * 2.0 - 1.0) * 0.6 + (2.0 * PI * 2200.0 * t).sin() * 0.4) * env;
        }
        if (0.045..0.08).contains(&t) {
            let dt = t - 0.045;
            let env = (-dt * 220.0).exp();
            v += ((rng.next_f64() * 2.0 - 1.0) * 0.5 + (2.0 * PI * 1800.0 * dt).sin() * 0.5) * env;
        }
        v = v.clamp(-1.0, 1.0);
        *sample = (v * 32767.0) as i16;
    }
    build_wav(&s, rate)
}

fn generate_ding_sound() -> Vec<u8> {
    let rate = 44100;
    let dur = 0.35;
    let total = (rate as f64 * dur) as usize;
    let mut s = vec![0i16; total];

    for (i, sample) in s.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let env = (-t * 8.5).exp();
        let mut v = (2.0 * PI * 1318.5 * t).sin() * 0.60
            + (2.0 * PI * 2637.0 * t).sin() * 0.28
            + (2.0 * PI * 3955.5 * t).sin() * 0.12;
        v = (v * env).clamp(-1.0, 1.0);
        *sample = (v * 32767.0) as i16;
    }
    build_wav(&s, rate)
}

fn generate_retro_sound() -> Vec<u8> {
    let rate = 44100;
    let dur = 0.22;
    let total = (rate as f64 * dur) as usize;
    let mut s = vec![0i16; total];

    for (i, sample) in s.iter_mut().enumerate() {
        let t = i as f64 / rate as f64;
        let mut v = if t < 0.05 {
            let tone = (2.0 * PI * 987.77 * t).sin();
            (if tone > 0.0 { 0.45 } else { -0.45 }) * (-t * 10.0).exp()
        } else {
            let dt = t - 0.05;
            let vib = (2.0 * PI * 30.0 * dt).sin() * 15.0;
            let tone = (2.0 * PI * (1318.5 + vib) * dt).sin();
            (if tone > 0.0 { 0.45 } else { -0.45 }) * (-dt * 9.0).exp()
        };
        v = v.clamp(-1.0, 1.0);
        *sample = (v * 32767.0) as i16;
    }
    build_wav(&s, rate)
}

fn build_wav(samples: &[i16], sample_rate: i32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&(sample_rate as u32).to_le_bytes());
    out.extend_from_slice(&((sample_rate * 2) as u32).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &samp in samples {
        out.extend_from_slice(&samp.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_generators_produce_valid_riff() {
        for wav in [
            CLIP_WAV_DEFAULT.to_vec(),
            generate_shutter_sound(),
            generate_ding_sound(),
            generate_retro_sound(),
        ] {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
        }
    }
}
