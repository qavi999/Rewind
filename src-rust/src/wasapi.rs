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
    DEVICE_STATE_ACTIVE, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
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
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: windows::core::GUID =
    windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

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
    rate_frozen: AtomicBool,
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
            rate_frozen: AtomicBool::new(false),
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
        self.shared.rate_frozen.store(true, Ordering::SeqCst);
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

unsafe fn parse_wave_format(p_fmt: *const WAVEFORMATEX, fallback_rate: u32) -> AudioFormatInfo {
    let wf = std::ptr::read_unaligned(p_fmt);
    let is_float = if wf.wFormatTag == WAVE_FORMAT_IEEE_FLOAT {
        true
    } else if wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE && wf.cbSize >= 22 {
        let ext = std::ptr::read_unaligned(p_fmt as *const WAVEFORMATEXTENSIBLE);
        let sub_format = ext.SubFormat;
        sub_format == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
    } else {
        false
    };
    AudioFormatInfo {
        channels: wf.nChannels as usize,
        bits_per_sample: wf.wBitsPerSample as usize,
        is_float,
        sample_rate: if wf.nSamplesPerSec > 0 {
            wf.nSamplesPerSec
        } else {
            fallback_rate
        },
    }
}

struct StereoResampler {
    resample_pos: f64,
    prev_l: f32,
    prev_r: f32,
    has_prev: bool,
    scratch: Vec<f32>,
}

impl StereoResampler {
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

    fn push_silent_frames(&mut self, frames: u32, src_rate: u32, target_rate: u32, fifo: &mut VecDeque<f32>) {
        let out_silent = if src_rate == target_rate || src_rate == 0 {
            frames as usize
        } else {
            ((frames as f64 * target_rate as f64) / src_rate as f64).round() as usize
        };
        for _ in 0..(out_silent * 2) {
            fifo.push_back(0.0);
        }
        self.prev_l = 0.0;
        self.prev_r = 0.0;
        self.has_prev = true;
        self.resample_pos = 0.0;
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
        let stereo_count = n * 2;
        if self.scratch.len() < stereo_count {
            self.scratch.resize(stereo_count * 2, 0.0);
        }

        extract_system_samples(p_data, frames, fmt, volume, &mut self.scratch);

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

#[inline]
fn downmix_frame_to_stereo<F>(channels: usize, volume: f32, mut read_ch: F) -> (f32, f32)
where
    F: FnMut(usize) -> f32,
{
    if channels == 1 {
        let v = read_ch(0) * volume;
        (v, v)
    } else if channels == 2 {
        (read_ch(0) * volume, read_ch(1) * volume)
    } else {
        let fl = read_ch(0);
        let fr = read_ch(1);
        let fc = if channels > 2 { read_ch(2) * 0.707 } else { 0.0 };
        let sl = if channels > 4 { read_ch(4) * 0.707 } else { 0.0 };
        let sr = if channels > 5 { read_ch(5) * 0.707 } else { 0.0 };
        ((fl + fc + sl) * volume, (fr + fc + sr) * volume)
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
            } else {
                for i in 0..n {
                    let base = i * channels;
                    let (l, r) = downmix_frame_to_stereo(channels, volume, |c| samples[base + c]);
                    output[i * 2] = l;
                    output[i * 2 + 1] = r;
                }
            }
        } else if !fmt.is_float && fmt.bits_per_sample == 32 {
            let samples = std::slice::from_raw_parts(p_data as *const i32, total_raw);
            const INV32: f32 = 1.0 / 2_147_483_648.0;
            for i in 0..n {
                let base = i * channels;
                let (l, r) =
                    downmix_frame_to_stereo(channels, volume, |c| samples[base + c] as f32 * INV32);
                output[i * 2] = l;
                output[i * 2 + 1] = r;
            }
        } else if !fmt.is_float && fmt.bits_per_sample == 24 {
            let bytes = std::slice::from_raw_parts(p_data, total_raw * 3);
            const INV24: f32 = 1.0 / 8_388_608.0;
            for i in 0..n {
                let base = i * channels * 3;
                let (l, r) = downmix_frame_to_stereo(channels, volume, |c| {
                    let idx = base + c * 3;
                    let b0 = bytes[idx] as i32;
                    let b1 = bytes[idx + 1] as i32;
                    let b2 = (bytes[idx + 2] as i8) as i32;
                    ((b2 << 16) | (b1 << 8) | b0) as f32 * INV24
                });
                output[i * 2] = l;
                output[i * 2 + 1] = r;
            }
        } else if !fmt.is_float && fmt.bits_per_sample == 16 {
            let samples = std::slice::from_raw_parts(p_data as *const i16, total_raw);
            const INV16: f32 = 1.0 / 32_768.0;
            if channels == 2 {
                for i in 0..n * 2 {
                    output[i] = (samples[i] as f32 * INV16) * volume;
                }
            } else {
                for i in 0..n {
                    let base = i * channels;
                    let (l, r) = downmix_frame_to_stereo(channels, volume, |c| {
                        samples[base + c] as f32 * INV16
                    });
                    output[i * 2] = l;
                    output[i * 2 + 1] = r;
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

    let fallback_rate = shared.sample_rate.load(Ordering::Relaxed);
    let sys_fmt = parse_wave_format(p_sys_fmt, fallback_rate);
    if sys_fmt.sample_rate > 0
        && !shared.rate_frozen.load(Ordering::Acquire)
        && !shared.sample_rate_detected.load(Ordering::Relaxed)
    {
        shared
            .sample_rate
            .store(sys_fmt.sample_rate, Ordering::Relaxed);
        shared.sample_rate_detected.store(true, Ordering::Relaxed);
    }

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

    let fmt = parse_wave_format(p_fmt, default_rate);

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
    let pipe_rate = shared.sample_rate.load(Ordering::Relaxed).max(8000);
    let mut mic_cap = if shared.mic_enabled {
        unsafe { try_init_mic(&enumerator, &shared.mic_device_id, pipe_rate) }
    } else {
        None
    };

    let mut mic_fifo: VecDeque<f32> = VecDeque::with_capacity(19200);
    let mut mic_resampler = StereoResampler::new();
    let mut sys_fifo: VecDeque<f32> = VecDeque::with_capacity(19200);
    let mut sys_resampler = StereoResampler::new();
    let mut mix_floats: Vec<f32> = vec![0.0; 7680];
    let mut sys_stereo: Vec<f32> = vec![0.0; 3840];
    let mut last_write = Instant::now();
    let mut last_dev_retry = Instant::now();
    let mut consecutive_errors = 0u32;
    let mut mic_errors = 0u32;
    let mut needs_reset = false;
    let mut needs_mic_reset = false;

    while shared.is_running.load(Ordering::Relaxed) {
        let cur_rate = pipe_rate;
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

        // B. Drain all available packets from Microphone (even when muted, to avoid stale buffer accumulation)
        if let Some(mic) = mic_cap.as_ref() {
            let mic_muted = !shared.mic_enabled || mic_vol <= 0.001;
            if mic_muted {
                mic_fifo.clear();
            }
            unsafe {
                loop {
                    match mic.capture.GetNextPacketSize() {
                        Ok(0) => {
                            mic_errors = 0;
                            break;
                        }
                        Ok(_) => {
                            mic_errors = 0;
                            let mut p_data = std::ptr::null_mut();
                            let mut frames = 0u32;
                            let mut flags = 0u32;
                            match mic
                                .capture
                                .GetBuffer(&mut p_data, &mut frames, &mut flags, None, None)
                            {
                                Ok(()) => {
                                    if frames > 0 && !mic_muted {
                                        if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 {
                                            mic_resampler.push_silent_frames(
                                                frames,
                                                mic.fmt.sample_rate,
                                                cur_rate,
                                                &mut mic_fifo,
                                            );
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
                                }
                                Err(e) => {
                                    mic_errors += 1;
                                    let code = e.code().0;
                                    if mic_errors > 15
                                        || code == AUDCLNT_E_DEVICE_INVALIDATED
                                        || code == AUDCLNT_E_RESOURCES_INVALIDATED
                                    {
                                        needs_mic_reset = true;
                                    }
                                    break;
                                }
                            }
                        }
                        Err(e) => {
                            mic_errors += 1;
                            let code = e.code().0;
                            if mic_errors > 15
                                || code == AUDCLNT_E_DEVICE_INVALIDATED
                                || code == AUDCLNT_E_RESOURCES_INVALIDATED
                            {
                                needs_mic_reset = true;
                            }
                            break;
                        }
                    }
                }
            }
            let max_mic_floats = ((cur_rate as f64 * 0.15) as usize * 2).max(4800);
            while mic_fifo.len() > max_mic_floats && mic_fifo.len() >= 2 {
                mic_fifo.pop_front();
                mic_fifo.pop_front();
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
                                        let sys_needs_resample = rl.sys_fmt.sample_rate != cur_rate
                                            && rl.sys_fmt.sample_rate > 0;

                                        let n = if sys_needs_resample {
                                            if is_sys_silent {
                                                sys_resampler.push_silent_frames(
                                                    frames,
                                                    rl.sys_fmt.sample_rate,
                                                    cur_rate,
                                                    &mut sys_fifo,
                                                );
                                            } else {
                                                sys_resampler.extract_to_fifo(
                                                    p_data,
                                                    frames,
                                                    &rl.sys_fmt,
                                                    cur_rate,
                                                    sys_vol,
                                                    &mut sys_fifo,
                                                );
                                            }
                                            let out_frames = sys_fifo.len() / 2;
                                            let stereo_samples = out_frames * 2;
                                            if sys_stereo.len() < stereo_samples {
                                                sys_stereo.resize(stereo_samples * 2, 0.0);
                                            }
                                            for i in 0..stereo_samples {
                                                sys_stereo[i] = sys_fifo.pop_front().unwrap_or(0.0);
                                            }
                                            out_frames
                                        } else {
                                            let raw_frames = frames as usize;
                                            let stereo_samples = raw_frames * 2;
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
                                            raw_frames
                                        };

                                        if n > 0 {
                                            if shared.separate_tracks {
                                                let quad_samples = n * 4;
                                                if mix_floats.len() < quad_samples {
                                                    mix_floats.resize(quad_samples * 2, 0.0);
                                                }
                                                for i in 0..n {
                                                    let (mic_l, mic_r) =
                                                        dequeue_mic_pair(&mut mic_fifo);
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
                                                for i in 0..n {
                                                    let (mic_l, mic_r) =
                                                        dequeue_mic_pair(&mut mic_fifo);
                                                    mix_floats[i * 2] = (sys_stereo[i * 2] + mic_l)
                                                        .clamp(-1.0, 1.0);
                                                    mix_floats[i * 2 + 1] =
                                                        (sys_stereo[i * 2 + 1] + mic_r)
                                                            .clamp(-1.0, 1.0);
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
                                    }
                                    let _ = rl.loop_capture.ReleaseBuffer(frames);
                                } else {
                                    break;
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
        let elapsed_since_write = last_write.elapsed();
        if elapsed_since_write >= Duration::from_millis(20) {
            let synth_frames = (cur_rate as f64 * 0.020) as usize;
            let bytes_slice = if shared.separate_tracks {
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
                f32_slice_as_bytes(&mix_floats[..quad_samples])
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
                f32_slice_as_bytes(&mix_floats[..synth_samples])
            };
            if unsafe { !write_pipe_all(pipe_h, bytes_slice) } {
                break;
            }
            if elapsed_since_write > Duration::from_millis(200) {
                last_write = Instant::now();
            } else {
                last_write += Duration::from_millis(20);
            }
        }

        // E. Device Invalidation & Hot-Plug Auto-Recovery
        if needs_mic_reset {
            if let Some(mic) = mic_cap.take() {
                unsafe {
                    let _ = mic.client.Stop();
                }
            }
            mic_resampler.reset();
            mic_fifo.clear();
            mic_errors = 0;
            needs_mic_reset = false;
        }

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
            sys_resampler.reset();
            sys_fifo.clear();
            mic_resampler.reset();
            mic_fifo.clear();
            thread::sleep(Duration::from_millis(200));
            render_loop = unsafe { try_init_render_and_loop(&enumerator, &shared) };
            if shared.mic_enabled {
                mic_cap = unsafe { try_init_mic(&enumerator, &shared.mic_device_id, pipe_rate) };
            }
            last_dev_retry = Instant::now();
            needs_reset = false;
            consecutive_errors = 0;
            mic_errors = 0;
        } else if (render_loop.is_none() || (shared.mic_enabled && mic_cap.is_none()))
            && last_dev_retry.elapsed() >= Duration::from_millis(750)
        {
            if render_loop.is_none() {
                render_loop = unsafe { try_init_render_and_loop(&enumerator, &shared) };
            }
            if shared.mic_enabled && mic_cap.is_none() {
                mic_cap = unsafe { try_init_mic(&enumerator, &shared.mic_device_id, pipe_rate) };
            }
            last_dev_retry = Instant::now();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_samples_handles_16bit_multichannel_and_24bit_and_32bit_pcm() {
        let mut out = [0.0f32; 4];

        // 4-ch 16-bit PCM (FL, FR, FC, LFE) -> preserves stereo separation instead of copying ch0 to both
        let pcm16: [i16; 4] = [16384, -16384, 0, 0];
        let fmt16 = AudioFormatInfo {
            channels: 4,
            bits_per_sample: 16,
            is_float: false,
            sample_rate: 48000,
        };
        extract_system_samples(pcm16.as_ptr() as *const u8, 1, &fmt16, 1.0, &mut out);
        assert!((out[0] - 0.5).abs() < 0.001);
        assert!((out[1] + 0.5).abs() < 0.001);

        // 2-ch packed 24-bit signed PCM: +0.5 on L, -0.5 on R
        let pos_half = 4_194_304i32.to_le_bytes();
        let neg_half = (-4_194_304i32).to_le_bytes();
        let pcm24 = [
            pos_half[0],
            pos_half[1],
            pos_half[2],
            neg_half[0],
            neg_half[1],
            neg_half[2],
        ];
        let fmt24 = AudioFormatInfo {
            channels: 2,
            bits_per_sample: 24,
            is_float: false,
            sample_rate: 48000,
        };
        extract_system_samples(pcm24.as_ptr(), 1, &fmt24, 1.0, &mut out);
        assert!((out[0] - 0.5).abs() < 0.001);
        assert!((out[1] + 0.5).abs() < 0.001);

        // 2-ch 32-bit integer PCM
        let pcm32: [i32; 2] = [1_073_741_824, -1_073_741_824];
        let fmt32 = AudioFormatInfo {
            channels: 2,
            bits_per_sample: 32,
            is_float: false,
            sample_rate: 48000,
        };
        extract_system_samples(pcm32.as_ptr() as *const u8, 1, &fmt32, 1.0, &mut out);
        assert!((out[0] - 0.5).abs() < 0.001);
        assert!((out[1] + 0.5).abs() < 0.001);
    }

    #[test]
    fn parse_wave_format_detects_extensible_pcm_vs_float() {
        let mut ext = WAVEFORMATEXTENSIBLE::default();
        ext.Format.wFormatTag = WAVE_FORMAT_EXTENSIBLE;
        ext.Format.nChannels = 2;
        ext.Format.nSamplesPerSec = 48000;
        ext.Format.wBitsPerSample = 24;
        ext.Format.cbSize = 22;
        ext.SubFormat = windows::core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
        let info_pcm = unsafe {
            parse_wave_format(&ext as *const WAVEFORMATEXTENSIBLE as *const WAVEFORMATEX, 48000)
        };
        assert!(!info_pcm.is_float);

        ext.Format.wBitsPerSample = 32;
        ext.SubFormat = KSDATAFORMAT_SUBTYPE_IEEE_FLOAT;
        let info_f32 = unsafe {
            parse_wave_format(&ext as *const WAVEFORMATEXTENSIBLE as *const WAVEFORMATEX, 48000)
        };
        assert!(info_f32.is_float);
    }
}
