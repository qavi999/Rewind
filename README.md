<div align="center">

<img src="assets/logo.png" width="96" height="96" alt="Rewind Logo" style="border-radius: 20px; margin-bottom: 10px;" />

# Rewind

**Lightweight, portable instant replay buffer for Windows 10/11 — rewritten in Rust.**

[![Platform: Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](https://github.com/qavi999/Rewind)
[![Release: v0.3](https://img.shields.io/badge/Release-v0.3-000435)](https://github.com/qavi999/Rewind/releases)
[![Language: Rust](https://img.shields.io/badge/Built%20with-Rust-B7410E)](src-rust/)
[![Hardware: NVENC / AMF / QSV](https://img.shields.io/badge/Hardware-NVENC%20%7C%20AMF%20%7C%20QSV-76B900)](https://github.com/qavi999/Rewind)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

</div>

---

## Overview

Rewind runs silently in the Windows system tray and lets you save recent gameplay or desktop moments instantaneously with a single hotkey. **v0.3** is a complete standalone **Rust** rewrite packaged as a single portable executable (`Rewind.exe`) — no installer, no `.NET` dependency, and no sidecar DLLs required.

### Core Capabilities

- **GPU-Accelerated Screen Capture:**
  - **DirectX DDA (`ddagrab`):** Zero-copy Desktop Duplication on GPU, preserving native monitor refresh rates (`144Hz`, `165Hz`, `240Hz+`).
  - **GDI Grab fallback:** Built-in compatibility capture mode.
  - **Hardware Encoders:** Auto-detects **NVIDIA NVENC**, **AMD AMF**, or **Intel QuickSync**, with **CPU x264** fallback.
- **WASAPI Audio Mixer:** Real-time 48kHz system loopback + microphone capture with independent 0%–1000% gain sliders and optional **multi-track MP4** output (separate game & mic streams).
- **Instant Clip Saving & Trimming:** Saves rolling 2-second buffer segments via lossless stream-copy muxing (`-c copy`) and includes an in-app clip trimmer with clip thumbnails.
- **Secondary Long-Clip Hotkey:** Dedicated second shortcut (default `F7`, `120s`) alongside your primary replay key (`F8`, `30s`).
- **Non-Activating Gaming HUD Toast:** Win32 `WS_EX_NOACTIVATE` overlay notification that never steals focus or minimizes fullscreen games.
- **Audio Feedback & Storage Limits:** Procedural sound presets (*Rewind, Shutter, Ding, Retro 8-bit*) or custom `.wav`/`.mp3` files, plus automatic folder size and clip age limits.
- **Portable Single-File Setup:** Shortcuts (Desktop / Start Menu), Windows autostart, Dark/Light themes, and 6 languages (*Polski, English, Deutsch, Español, Français, Українська*) built right into the app. Settings persist in `Documents\Rewind\rewind_settings.json`.

---

## Configuration Reference

| Setting | Default | Standard Options | Advanced Mode |
|---|---|---|---|
| **Primary Hotkey** | `F8` (`30s`) | `F7`, `F8`, `F9`, `F10`, `Alt+C` | Any key combination (`5s` – `600s`) |
| **Secondary Hotkey** | `F7` (`120s`) | `F7`, `F11`, `F12`, `Alt+F8` | Any key combination (`5s` – `600s`) |
| **Framerate** | `60 FPS` | `30 FPS`, `60 FPS`, `120 FPS`, `144 FPS` | `15` – `360 FPS` |
| **Video Bitrate** | `12 Mbps` | `8 Mbps`, `12 Mbps`, `16 Mbps` | `2` – `150 Mbps` |
| **Audio Volumes** | `100%` | `0%` – `150%` | `0%` – `1000%` |
| **Capture Engine** | `DirectX DDA` | `DirectX DDA`, `GDI Grab` | Per-monitor & cursor selection |
| **Multi-Track Audio** | Off | Combined or separate MP4 tracks | Toggleable |
| **Storage Cleanup** | Off | `10` / `25` / `50` / `100 GB`, `7`–`60` days | Auto-prunes oldest clips |

---

## Download & Usage

1. Download **`Rewind.exe`** from [Releases](https://github.com/qavi999/Rewind/releases).
2. Run `Rewind.exe` from anywhere on your PC (optional: enable **Desktop Shortcut**, **Start Menu Shortcut**, **Autostart with Windows**, and **Start Minimized** inside Settings).
3. Press **`F8`** to save a clip or **`F7`** for a longer replay.

---

## Building from Source (Windows)

Requires Rust (`x86_64-pc-windows-gnullvm`) and LLVM-MinGW (`windres` + `dlltool`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "src-rust\build-rust.ps1"
```

Output standalone binary: `builds\v0.3\rust\Rewind.exe`.

---

## License

Rewind is open-source software licensed under the [MIT License](LICENSE).
