use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::core::HSTRING;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_PIPE_CONNECTED, GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE,
    RPC_E_CHANGED_MODE, S_FALSE, S_OK,
};
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eMultimedia, eRender, IAudioCaptureClient, IAudioClient,
    IAudioRenderClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
    DEVICE_STATE_ACTIVE,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, WriteFile, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, OPEN_EXISTING,
    PIPE_ACCESS_OUTBOUND,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Pipes::{CreateNamedPipeW, ConnectNamedPipe, PIPE_TYPE_BYTE, PIPE_WAIT};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

const AUDCLNT_E_DEVICE_INVALIDATED: i32 = 0x8889_0004u32 as i32;
const AUDCLNT_E_RESOURCES_INVALIDATED: i32 = 0x8889_0026u32 as i32;
const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;

const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: windows::core::GUID::from_u128(0xA45C254E_DF1C_4EFD_8020_67D146A850E0),
    pid: 14,
};

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(uPeriod: u32) -> u32;
    fn timeEndPeriod(uPeriod: u32) -> u32;
}

static PIPE_COUNTER: AtomicU64 = AtomicU64::new(1);

struct ComMtaGuard {
    should_uninit: bool,
}

impl ComMtaGuard {
    fn new() -> Self {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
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

impl Drop for ComMtaGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

struct SharedState {
    is_running: AtomicBool,
    pipe_connected: AtomicBool,
    sys_vol_bits: AtomicU32,
    mic_vol_bits: AtomicU32,
    sample_rate: AtomicU32,
    sample_rate_detected: AtomicBool,
    separate_tracks: bool,
    mic_device_id: String,
    mic_enabled: bool,
    pipe_path: String,
}

pub struct WasapiLoopbackServer {
    shared: Arc<SharedState>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl WasapiLoopbackServer {
    pub fn new(sys_vol: f32, mic_vol: f32, mic_id: String, separate_tracks: bool) -> Self {
        let id = PIPE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pipe_path = format!(
            "\\\\.\\pipe\\RewindAudio_{}_{}",
            std::process::id(),
            id
        );
        let clean_mic_id = if mic_id.trim().is_empty() {
            "default".to_string()
        } else {
            mic_id.trim().to_string()
        };
        let mic_enabled = !clean_mic_id.eq_ignore_ascii_case("none");

        let shared = Arc::new(SharedState {
            is_running: AtomicBool::new(false),
            pipe_connected: AtomicBool::new(false),
            sys_vol_bits: AtomicU32::new(sys_vol.clamp(0.0, 10.0).to_bits()),
            mic_vol_bits: AtomicU32::new(mic_vol.clamp(0.0, 10.0).to_bits()),
            sample_rate: AtomicU32::new(48000),
            sample_rate_detected: AtomicBool::new(false),
            separate_tracks,
            mic_device_id: clean_mic_id,
            mic_enabled,
            pipe_path,
        });

        let server = Self {
            shared,
            worker: Mutex::new(None),
        };
        server.init_audio_params();
        server
    }

    pub fn pipe_path(&self) -> &str {
        &self.shared.pipe_path
    }

    pub fn sample_rate(&self) -> u32 {
        self.shared.sample_rate.load(Ordering::Relaxed)
    }

    pub fn output_channels(&self) -> u32 {
        if self.shared.separate_tracks {
            4
        } else {
            2
        }
    }

    pub fn set_volumes(&self, sys_vol: f32, mic_vol: f32) {
        self.shared
            .sys_vol_bits
            .store(sys_vol.clamp(0.0, 10.0).to_bits(), Ordering::Relaxed);
        self.shared
            .mic_vol_bits
            .store(mic_vol.clamp(0.0, 10.0).to_bits(), Ordering::Relaxed);
    }

    fn init_audio_params(&self) {
        let _com = ComMtaGuard::new();
        unsafe {
            let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return;
            };
            let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
                return;
            };
            let Ok(client): windows::core::Result<IAudioClient> = dev.Activate(CLSCTX_ALL, None)
            else {
                return;
            };
            if let Ok(p_fmt) = client.GetMixFormat() {
                if !p_fmt.is_null() {
                    let wf = std::ptr::read_unaligned(p_fmt);
                    if wf.nSamplesPerSec > 0 {
                        self.shared
                            .sample_rate
                            .store(wf.nSamplesPerSec, Ordering::Relaxed);
                        self.shared
                            .sample_rate_detected
                            .store(true, Ordering::Relaxed);
                    }
                    CoTaskMemFree(Some(p_fmt as *const c_void));
                }
            }
        }
    }

    pub fn start(&self) {
        if self
            .shared
            .is_running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        let pipe_h = unsafe {
            let name_h = HSTRING::from(&self.shared.pipe_path);
            CreateNamedPipeW(
                &name_h,
                PIPE_ACCESS_OUTBOUND,
                PIPE_TYPE_BYTE | PIPE_WAIT,
                1,
                131072,
                131072,
                0,
                None,
            )
        };
        if pipe_h == INVALID_HANDLE_VALUE || pipe_h.0.is_null() {
            self.shared.is_running.store(false, Ordering::SeqCst);
            return;
        }
        let pipe_raw = pipe_h.0 as isize;
        let shared = Arc::clone(&self.shared);
        let handle = thread::Builder::new()
            .name("Rewind_AudioMixer".to_string())
            .spawn(move || {
                loopback_worker(shared, pipe_raw);
            });
        match handle {
            Ok(jh) => {
                let mut guard = self.worker.lock().unwrap_or_else(|e| e.into_inner());
                *guard = Some(jh);
            }
            Err(_) => {
                self.shared.is_running.store(false, Ordering::SeqCst);
                unsafe {
                    let _ = CloseHandle(HANDLE(pipe_raw as *mut c_void));
                }
            }
        }
    }

    pub fn stop(&self) {
        let was_running = self.shared.is_running.swap(false, Ordering::SeqCst);
        if was_running && !self.shared.pipe_connected.load(Ordering::SeqCst) {
            // Unblock ConnectNamedPipe by briefly connecting a dummy client
            unsafe {
                let path_h = HSTRING::from(&self.shared.pipe_path);
                if let Ok(h) = CreateFileW(
                    &path_h,
                    GENERIC_READ.0,
                    FILE_SHARE_NONE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAGS_AND_ATTRIBUTES(0),
                    None,
                ) {
                    if !h.is_invalid() && !h.0.is_null() {
                        let _ = CloseHandle(h);
                    }
                }
            }
        }

        let handle = {
            let mut guard = self.worker.lock().unwrap_or_else(|e| e.into_inner());
            guard.take()
        };
        if let Some(h) = handle {
            if h.thread().id() != thread::current().id() {
                let _ = h.join();
            }
        }
    }
}

impl Drop for WasapiLoopbackServer {
    fn drop(&mut self) {
        self.stop();
    }
}

struct AudioFormatInfo {
    channels: usize,
    bits_per_sample: usize,
    is_float: bool,
    sample_rate: u32,
}

struct RenderAndLoop {
    render_client: IAudioClient,
    audio_render: IAudioRenderClient,
    render_buffer_size: u32,
    loop_client: IAudioClient,
    loop_capture: IAudioCaptureClient,
    sys_fmt: AudioFormatInfo,
}

struct MicCapture {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    fmt: AudioFormatInfo,
}

struct MicResampler {
    resample_pos: f64,
    prev_l: f32,
    prev_r: f32,
    has_prev: bool,
    scratch: Vec<f32>,
}

impl MicResampler {
    fn new() -> Self {
        Self {
            resample_pos: 0.0,
            prev_l: 0.0,
            prev_r: 0.0,
            has_prev: false,
            scratch: vec![0.0; 8192],
        }
    }

    fn reset(&mut self) {
        self.resample_pos = 0.0;
        self.has_prev = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn extract_to_fifo(
        &mut self,
        p_data: *const u8,
        frames: u32,
        fmt: &AudioFormatInfo,
        target_rate: u32,
        volume: f32,
        fifo: &mut VecDeque<f32>,
    ) {
        let n = frames as usize;
        if n == 0 || p_data.is_null() || fmt.channels == 0 {
            return;
        }
        let channels = fmt.channels;
        let total_raw = n * channels;
        let stereo_count = n * 2;
        if self.scratch.len() < stereo_count {
            self.scratch.resize(stereo_count * 2, 0.0);
        }

        unsafe {
            if fmt.is_float && fmt.bits_per_sample == 32 {
                let samples = std::slice::from_raw_parts(p_data as *const f32, total_raw);
                for i in 0..n {
                    let s_l = samples[i * channels] * volume;
                    let s_r = if channels > 1 {
                        samples[i * channels + 1] * volume
                    } else {
                        s_l
                    };
                    self.scratch[i * 2] = s_l;
                    self.scratch[i * 2 + 1] = s_r;
                }
            } else if fmt.bits_per_sample == 16 {
                let samples = std::slice::from_raw_parts(p_data as *const i16, total_raw);
                const INV16: f32 = 1.0 / 32768.0;
                for i in 0..n {
                    let s_l = (samples[i * channels] as f32 * INV16) * volume;
                    let s_r = if channels > 1 {
                        (samples[i * channels + 1] as f32 * INV16) * volume
                    } else {
                        s_l
                    };
                    self.scratch[i * 2] = s_l;
                    self.scratch[i * 2 + 1] = s_r;
                }
            } else if fmt.bits_per_sample == 24 {
                let bytes = std::slice::from_raw_parts(p_data, total_raw * 3);
                const INV24: f32 = 1.0 / 8388608.0;
                for i in 0..n {
                    let base = i * channels * 3;
                    let b0 = bytes[base] as i32;
                    let b1 = bytes[base + 1] as i32;
                    let b2 = (bytes[base + 2] as i8) as i32;
                    let raw_l = (b2 << 16) | (b1 << 8) | b0;
                    let s_l = (raw_l as f32 * INV24) * volume;
                    let s_r = if channels > 1 {
                        let rbase = base + 3;
                        let rb0 = bytes[rbase] as i32;
                        let rb1 = bytes[rbase + 1] as i32;
                        let rb2 = (bytes[rbase + 2] as i8) as i32;
                        let raw_r = (rb2 << 16) | (rb1 << 8) | rb0;
                        (raw_r as f32 * INV24) * volume
                    } else {
                        s_l
                    };
                    self.scratch[i * 2] = s_l;
                    self.scratch[i * 2 + 1] = s_r;
                }
            } else {
                self.scratch[..stereo_count].fill(0.0);
            }
        }

        if fmt.sample_rate == 0 || fmt.sample_rate == target_rate {
            for &v in &self.scratch[..stereo_count] {
                fifo.push_back(v);
            }
            self.prev_l = self.scratch[stereo_count - 2];
            self.prev_r = self.scratch[stereo_count - 1];
            self.has_prev = true;
            self.resample_pos = 0.0;
            return;
        }

        let step = fmt.sample_rate as f64 / target_rate as f64;
        while self.resample_pos < 0.0 {
            let frac = self.resample_pos + 1.0;
            let l0 = if self.has_prev {
                self.prev_l
            } else {
                self.scratch[0]
            };
            let r0 = if self.has_prev {
                self.prev_r
            } else {
                self.scratch[1]
            };
            let l1 = self.scratch[0];
            let r1 = self.scratch[1];
            fifo.push_back(l0 + (l1 - l0) * frac as f32);
            fifo.push_back(r0 + (r1 - r0) * frac as f32);
            self.resample_pos += step;
        }

        while self.resample_pos < (n as f64 - 1.0) {
            let i0 = self.resample_pos as usize;
            let frac = (self.resample_pos - i0 as f64) as f32;
            let l0 = self.scratch[i0 * 2];
            let r0 = self.scratch[i0 * 2 + 1];
            let l1 = self.scratch[(i0 + 1) * 2];
            let r1 = self.scratch[(i0 + 1) * 2 + 1];
            fifo.push_back(l0 + (l1 - l0) * frac);
            fifo.push_back(r0 + (r1 - r0) * frac);
            self.resample_pos += step;
        }

        self.prev_l = self.scratch[(n - 1) * 2];
        self.prev_r = self.scratch[(n - 1) * 2 + 1];
        self.has_prev = true;
        self.resample_pos -= n as f64;
    }
}

fn extract_system_samples(
    p_data: *const u8,
    frames: u32,
    fmt: &AudioFormatInfo,
    volume: f32,
    output: &mut [f32],
) {
    let n = frames as usize;
    let channels = fmt.channels;
    if n == 0 || p_data.is_null() || channels == 0 {
        output[..n * 2].fill(0.0);
        return;
    }
    let total_raw = n * channels;

    unsafe {
        if fmt.is_float && fmt.bits_per_sample == 32 {
            let samples = std::slice::from_raw_parts(p_data as *const f32, total_raw);
            if channels == 2 {
                for i in 0..n * 2 {
                    output[i] = samples[i] * volume;
                }
            } else if channels == 1 {
                for i in 0..n {
                    let v = samples[i] * volume;
                    output[i * 2] = v;
                    output[i * 2 + 1] = v;
                }
            } else {
                for i in 0..n {
                    let base = i * channels;
                    let fl = samples[base];
                    let fr = samples[base + 1];
                    let fc = if channels > 2 {
                        samples[base + 2] * 0.707
                    } else {
                        0.0
                    };
                    let sl = if channels > 4 {
                        samples[base + 4] * 0.707
                    } else {
                        0.0
                    };
                    let sr = if channels > 5 {
                        samples[base + 5] * 0.707
                    } else {
                        0.0
                    };
                    output[i * 2] = (fl + fc + sl) * volume;
                    output[i * 2 + 1] = (fr + fc + sr) * volume;
                }
            }
        } else if fmt.bits_per_sample == 16 {
            let samples = std::slice::from_raw_parts(p_data as *const i16, total_raw);
            const INV16: f32 = 1.0 / 32768.0;
            if channels == 2 {
                for i in 0..n * 2 {
                    output[i] = (samples[i] as f32 * INV16) * volume;
                }
            } else {
                for i in 0..n {
                    let v = (samples[i * channels] as f32 * INV16) * volume;
                    output[i * 2] = v;
                    output[i * 2 + 1] = v;
                }
            }
        } else {
            output[..n * 2].fill(0.0);
        }
    }
}

unsafe fn try_init_render_and_loop(
    enumerator: &IMMDeviceEnumerator,
    shared: &SharedState,
) -> Option<RenderAndLoop> {
    let dev = enumerator
        .GetDefaultAudioEndpoint(eRender, eMultimedia)
        .ok()?;
    let render_client: IAudioClient = dev.Activate(CLSCTX_ALL, None).ok()?;
    let p_sys_fmt = render_client.GetMixFormat().ok()?;
    if p_sys_fmt.is_null() {
        return None;
    }

    let wf = std::ptr::read_unaligned(p_sys_fmt);
    if wf.nSamplesPerSec > 0 && !shared.sample_rate_detected.load(Ordering::Relaxed) {
        shared
            .sample_rate
            .store(wf.nSamplesPerSec, Ordering::Relaxed);
        shared.sample_rate_detected.store(true, Ordering::Relaxed);
    }

    let sys_fmt = AudioFormatInfo {
        channels: wf.nChannels as usize,
        bits_per_sample: wf.wBitsPerSample as usize,
        is_float: wf.wFormatTag == WAVE_FORMAT_IEEE_FLOAT || wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE,
        sample_rate: wf.nSamplesPerSec,
    };

    let init_render_res = render_client.Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        0,
        10_000_000,
        0,
        p_sys_fmt,
        None,
    );
    let mut audio_render_opt = None;
    let mut render_buffer_size = 0u32;
    if init_render_res.is_ok() {
        if let Ok(ar) = render_client.GetService::<IAudioRenderClient>() {
            render_buffer_size = render_client.GetBufferSize().unwrap_or(0);
            if render_buffer_size > 0 {
                if ar.GetBuffer(render_buffer_size).is_ok() {
                    let _ = ar.ReleaseBuffer(render_buffer_size, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32);
                }
            }
            let _ = render_client.Start();
            audio_render_opt = Some(ar);
        }
    }

    let loop_client: IAudioClient = match dev.Activate(CLSCTX_ALL, None) {
        Ok(c) => c,
        Err(_) => {
            CoTaskMemFree(Some(p_sys_fmt as *const c_void));
            return None;
        }
    };

    let init_loop_res = loop_client.Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK,
        10_000_000,
        0,
        p_sys_fmt,
        None,
    );
    CoTaskMemFree(Some(p_sys_fmt as *const c_void));

    if init_loop_res.is_err() {
        return None;
    }

    let loop_capture: IAudioCaptureClient = loop_client.GetService().ok()?;
    if loop_client.Start().is_err() {
        return None;
    }

    let audio_render = audio_render_opt?;

    Some(RenderAndLoop {
        render_client,
        audio_render,
        render_buffer_size,
        loop_client,
        loop_capture,
        sys_fmt,
    })
}

unsafe fn get_device_friendly_name(dev: &IMMDevice) -> Option<String> {
    let props = dev.OpenPropertyStore(STGM_READ).ok()?;
    if let Ok(pv) = props.GetValue(&PKEY_DEVICE_FRIENDLY_NAME) {
        let s = pv.to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

unsafe fn find_mic_device(enumerator: &IMMDeviceEnumerator, mic_id: &str) -> Option<IMMDevice> {
    if !mic_id.is_empty()
        && !mic_id.eq_ignore_ascii_case("default")
        && !mic_id.eq_ignore_ascii_case("none")
    {
        let id_h = HSTRING::from(mic_id);
        if let Ok(dev) = enumerator.GetDevice(&id_h) {
            return Some(dev);
        }

        // Also match by friendly name (supports waveIn truncated 31-char names too)
        if let Ok(coll) = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) {
            let count = coll.GetCount().unwrap_or(0);
            let needle = mic_id.to_lowercase();
            for i in 0..count {
                if let Ok(dev) = coll.Item(i) {
                    if let Some(name) = get_device_friendly_name(&dev) {
                        let hay = name.to_lowercase();
                        if hay == needle || hay.starts_with(&needle) || needle.starts_with(&hay) {
                            return Some(dev);
                        }
                    }
                }
            }
        }
    }

    enumerator
        .GetDefaultAudioEndpoint(eCapture, eMultimedia)
        .or_else(|_| enumerator.GetDefaultAudioEndpoint(eCapture, eCommunications))
        .or_else(|_| enumerator.GetDefaultAudioEndpoint(eCapture, eConsole))
        .ok()
}

unsafe fn try_init_mic(
    enumerator: &IMMDeviceEnumerator,
    mic_id: &str,
    default_rate: u32,
) -> Option<MicCapture> {
    let mic_dev = find_mic_device(enumerator, mic_id)?;
    let client: IAudioClient = mic_dev.Activate(CLSCTX_ALL, None).ok()?;
    let p_fmt = client.GetMixFormat().ok()?;
    if p_fmt.is_null() {
        return None;
    }

    let wf = std::ptr::read_unaligned(p_fmt);
    let fmt = AudioFormatInfo {
        channels: wf.nChannels as usize,
        bits_per_sample: wf.wBitsPerSample as usize,
        is_float: wf.wFormatTag == WAVE_FORMAT_IEEE_FLOAT || wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE,
        sample_rate: if wf.nSamplesPerSec > 0 {
            wf.nSamplesPerSec
        } else {
            default_rate
        },
    };

    let init_res = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, p_fmt, None);
    CoTaskMemFree(Some(p_fmt as *const c_void));

    if init_res.is_err() {
        return None;
    }

    let capture: IAudioCaptureClient = client.GetService().ok()?;
    if client.Start().is_err() {
        return None;
    }

    Some(MicCapture {
        client,
        capture,
        fmt,
    })
}

unsafe fn write_pipe_all(pipe: HANDLE, data: &[u8]) -> bool {
    let mut offset = 0;
    while offset < data.len() {
        let mut written = 0u32;
        if WriteFile(pipe, Some(&data[offset..]), Some(&mut written), None).is_err() {
            return false;
        }
        if written == 0 {
            return false;
        }
        offset += written as usize;
    }
    true
}

fn f32_slice_as_bytes(slice: &[f32]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, slice.len() * 4) }
}

fn dequeue_mic_pair(fifo: &mut VecDeque<f32>) -> (f32, f32) {
    match (fifo.pop_front(), fifo.pop_front()) {
        (Some(l), Some(r)) => (l, r),
        (Some(l), None) => (l, l),
        _ => (0.0, 0.0),
    }
}

fn loopback_worker(shared: Arc<SharedState>, pipe_raw: isize) {
    let pipe_h = HANDLE(pipe_raw as *mut c_void);
    if pipe_h == INVALID_HANDLE_VALUE || pipe_h.0.is_null() {
        shared.is_running.store(false, Ordering::SeqCst);
        return;
    }

    struct PipeGuard(HANDLE);
    impl Drop for PipeGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
    let _pipe_guard = PipeGuard(pipe_h);

    let _com = ComMtaGuard::new();
    unsafe {
        timeBeginPeriod(1);
    }

    struct PeriodGuard;
    impl Drop for PeriodGuard {
        fn drop(&mut self) {
            unsafe {
                timeEndPeriod(1);
            }
        }
    }
    let _period = PeriodGuard;

    let connected = unsafe {
        match ConnectNamedPipe(pipe_h, None) {
            Ok(()) => true,
            Err(_) => GetLastError() == ERROR_PIPE_CONNECTED,
        }
    };

    if !connected || !shared.is_running.load(Ordering::SeqCst) {
        return;
    }
    shared.pipe_connected.store(true, Ordering::SeqCst);

    let enumerator: IMMDeviceEnumerator =
        match unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } {
            Ok(e) => e,
            Err(_) => return,
        };

    let mut render_loop = unsafe { try_init_render_and_loop(&enumerator, &shared) };
    let sample_rate = shared.sample_rate.load(Ordering::Relaxed);
    let mut mic_cap = if shared.mic_enabled {
        unsafe { try_init_mic(&enumerator, &shared.mic_device_id, sample_rate) }
    } else {
        None
    };

    let mut mic_fifo: VecDeque<f32> = VecDeque::with_capacity(19200);
    let mut mic_resampler = MicResampler::new();
    let mut mix_floats: Vec<f32> = vec![0.0; 7680];
    let mut sys_stereo: Vec<f32> = vec![0.0; 3840];
    let mut last_write = Instant::now();
    let mut consecutive_errors = 0u32;
    let mut needs_reset = false;

    while shared.is_running.load(Ordering::Relaxed) {
        let cur_rate = shared.sample_rate.load(Ordering::Relaxed).max(8000);
        let sys_vol = f32::from_bits(shared.sys_vol_bits.load(Ordering::Relaxed));
        let mic_vol = f32::from_bits(shared.mic_vol_bits.load(Ordering::Relaxed));

        // A. Keep Silent Render Stream Alive
        if let Some(rl) = render_loop.as_ref() {
            unsafe {
                match rl.render_client.GetCurrentPadding() {
                    Ok(padding) => {
                        let to_fill = rl.render_buffer_size.saturating_sub(padding);
                        if to_fill > 0 {
                            if rl.audio_render.GetBuffer(to_fill).is_ok() {
                                let _ = rl
                                    .audio_render
                                    .ReleaseBuffer(to_fill, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32);
                            }
                        }
                    }
                    Err(e) => {
                        let code = e.code().0;
                        if code == AUDCLNT_E_DEVICE_INVALIDATED || code == AUDCLNT_E_RESOURCES_INVALIDATED {
                            needs_reset = true;
                        }
                    }
                }
            }
        }

        // B. Drain all available packets from Microphone
        if let Some(mic) = mic_cap.as_ref() {
            if shared.mic_enabled && mic_vol > 0.001 {
                unsafe {
                    while let Ok(pkt) = mic.capture.GetNextPacketSize() {
                        if pkt == 0 {
                            break;
                        }
                        let mut p_data = std::ptr::null_mut();
                        let mut frames = 0u32;
                        let mut flags = 0u32;
                        if mic
                            .capture
                            .GetBuffer(&mut p_data, &mut frames, &mut flags, None, None)
                            .is_ok()
                        {
                            if frames > 0 {
                                if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 {
                                    let out_silent = if mic.fmt.sample_rate == cur_rate || mic.fmt.sample_rate == 0 {
                                        frames as usize
                                    } else {
                                        ((frames as f64 * cur_rate as f64) / mic.fmt.sample_rate as f64).round() as usize
                                    };
                                    for _ in 0..(out_silent * 2) {
                                        mic_fifo.push_back(0.0);
                                    }
                                    mic_resampler.prev_l = 0.0;
                                    mic_resampler.prev_r = 0.0;
                                    mic_resampler.has_prev = true;
                                    mic_resampler.resample_pos = 0.0;
                                } else {
                                    mic_resampler.extract_to_fifo(
                                        p_data,
                                        frames,
                                        &mic.fmt,
                                        cur_rate,
                                        mic_vol,
                                        &mut mic_fifo,
                                    );
                                }
                            }
                            let _ = mic.capture.ReleaseBuffer(frames);
                        } else {
                            break;
                        }
                    }
                }
                let max_mic_floats = (cur_rate as f64 * 0.15) as usize * 2;
                let max_mic_floats = max_mic_floats.max(4800);
                while mic_fifo.len() > max_mic_floats && mic_fifo.len() >= 2 {
                    mic_fifo.pop_front();
                    mic_fifo.pop_front();
                }
            }
        }

        // C. Drain Loopback Capture & Mix
        let mut had_packets = false;
        let mut pipe_broken = false;
        if let Some(rl) = render_loop.as_ref() {
            if !needs_reset {
                unsafe {
                    match rl.loop_capture.GetNextPacketSize() {
                        Ok(mut loop_pkt) => {
                            consecutive_errors = 0;
                            while loop_pkt > 0 {
                                had_packets = true;
                                let mut p_data = std::ptr::null_mut();
                                let mut frames = 0u32;
                                let mut flags = 0u32;
                                if rl
                                    .loop_capture
                                    .GetBuffer(&mut p_data, &mut frames, &mut flags, None, None)
                                    .is_ok()
                                {
                                    if frames > 0 {
                                        let is_sys_silent =
                                            (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0
                                                || sys_vol < 0.001;
                                        let n = frames as usize;

                                        if shared.separate_tracks {
                                            let quad_samples = n * 4;
                                            let stereo_samples = n * 2;
                                            if mix_floats.len() < quad_samples {
                                                mix_floats.resize(quad_samples * 2, 0.0);
                                            }
                                            if sys_stereo.len() < stereo_samples {
                                                sys_stereo.resize(stereo_samples * 2, 0.0);
                                            }
                                            if is_sys_silent {
                                                sys_stereo[..stereo_samples].fill(0.0);
                                            } else {
                                                extract_system_samples(
                                                    p_data,
                                                    frames,
                                                    &rl.sys_fmt,
                                                    sys_vol,
                                                    &mut sys_stereo,
                                                );
                                            }
                                            for i in 0..n {
                                                let (mic_l, mic_r) = dequeue_mic_pair(&mut mic_fifo);
                                                mix_floats[i * 4] = sys_stereo[i * 2];
                                                mix_floats[i * 4 + 1] = sys_stereo[i * 2 + 1];
                                                mix_floats[i * 4 + 2] = mic_l;
                                                mix_floats[i * 4 + 3] = mic_r;
                                            }
                                            if !write_pipe_all(
                                                pipe_h,
                                                f32_slice_as_bytes(&mix_floats[..quad_samples]),
                                            ) {
                                                pipe_broken = true;
                                            } else {
                                                last_write = Instant::now();
                                            }
                                        } else {
                                            let samples = n * 2;
                                            if mix_floats.len() < samples {
                                                mix_floats.resize(samples * 2, 0.0);
                                            }
                                            if is_sys_silent {
                                                mix_floats[..samples].fill(0.0);
                                            } else {
                                                extract_system_samples(
                                                    p_data,
                                                    frames,
                                                    &rl.sys_fmt,
                                                    sys_vol,
                                                    &mut mix_floats,
                                                );
                                            }
                                            for i in (0..samples).step_by(2) {
                                                let (mic_l, mic_r) = dequeue_mic_pair(&mut mic_fifo);
                                                mix_floats[i] =
                                                    (mix_floats[i] + mic_l).clamp(-1.0, 1.0);
                                                mix_floats[i + 1] =
                                                    (mix_floats[i + 1] + mic_r).clamp(-1.0, 1.0);
                                            }
                                            if !write_pipe_all(
                                                pipe_h,
                                                f32_slice_as_bytes(&mix_floats[..samples]),
                                            ) {
                                                pipe_broken = true;
                                            } else {
                                                last_write = Instant::now();
                                            }
                                        }
                                    }
                                    let _ = rl.loop_capture.ReleaseBuffer(frames);
                                }
                                if pipe_broken {
                                    break;
                                }
                                match rl.loop_capture.GetNextPacketSize() {
                                    Ok(next) => loop_pkt = next,
                                    Err(_) => break,
                                }
                            }
                        }
                        Err(e) => {
                            consecutive_errors += 1;
                            let code = e.code().0;
                            if consecutive_errors > 15
                                || code == AUDCLNT_E_DEVICE_INVALIDATED
                                || code == AUDCLNT_E_RESOURCES_INVALIDATED
                            {
                                needs_reset = true;
                            }
                        }
                    }
                }
            }
        }

        if pipe_broken {
            break;
        }

        // D. Fallback Continuous Clocking (20ms silence + mic if no packet written)
        if last_write.elapsed() >= Duration::from_millis(20) {
            let synth_frames = (cur_rate as f64 * 0.020) as usize;
            if shared.separate_tracks {
                let quad_samples = synth_frames * 4;
                if mix_floats.len() < quad_samples {
                    mix_floats.resize(quad_samples * 2, 0.0);
                }
                for i in 0..synth_frames {
                    let (mic_l, mic_r) = dequeue_mic_pair(&mut mic_fifo);
                    mix_floats[i * 4] = 0.0;
                    mix_floats[i * 4 + 1] = 0.0;
                    mix_floats[i * 4 + 2] = mic_l;
                    mix_floats[i * 4 + 3] = mic_r;
                }
                if unsafe {
                    !write_pipe_all(pipe_h, f32_slice_as_bytes(&mix_floats[..quad_samples]))
                } {
                    break;
                }
                last_write = Instant::now();
            } else {
                let synth_samples = synth_frames * 2;
                if mix_floats.len() < synth_samples {
                    mix_floats.resize(synth_samples * 2, 0.0);
                }
                for i in (0..synth_samples).step_by(2) {
                    let (mic_l, mic_r) = dequeue_mic_pair(&mut mic_fifo);
                    mix_floats[i] = mic_l;
                    mix_floats[i + 1] = mic_r;
                }
                if unsafe {
                    !write_pipe_all(pipe_h, f32_slice_as_bytes(&mix_floats[..synth_samples]))
                } {
                    break;
                }
                last_write = Instant::now();
            }
        }

        // E. Device Invalidation Auto-Recovery
        if needs_reset {
            if let Some(rl) = render_loop.take() {
                unsafe {
                    let _ = rl.render_client.Stop();
                    let _ = rl.loop_client.Stop();
                }
            }
            if let Some(mic) = mic_cap.take() {
                unsafe {
                    let _ = mic.client.Stop();
                }
            }
            mic_resampler.reset();
            thread::sleep(Duration::from_millis(200));
            render_loop = unsafe { try_init_render_and_loop(&enumerator, &shared) };
            if shared.mic_enabled {
                mic_cap = unsafe {
                    try_init_mic(
                        &enumerator,
                        &shared.mic_device_id,
                        shared.sample_rate.load(Ordering::Relaxed),
                    )
                };
            }
            needs_reset = false;
            consecutive_errors = 0;
        }

        if !had_packets {
            thread::sleep(Duration::from_millis(2));
        }
    }

    if let Some(rl) = render_loop.take() {
        unsafe {
            let _ = rl.render_client.Stop();
            let _ = rl.loop_client.Stop();
        }
    }
    if let Some(mic) = mic_cap.take() {
        unsafe {
            let _ = mic.client.Stop();
        }
    }
}
