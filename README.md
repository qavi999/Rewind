<div align="center">

<img src="assets/logo.png" width="96" height="96" alt="Rewind Logo" style="border-radius: 20px; margin-bottom: 10px;" />

# Rewind

**Lightweight, portable instant replay buffer for Windows 10/11 — 100% Rust.**

[![Platform: Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](https://github.com/qavi999/Rewind)
[![Release: v0.4](https://img.shields.io/badge/Release-v0.4-000435)](https://github.com/qavi999/Rewind/releases)
[![Language: Rust](https://img.shields.io/badge/Built%20with-100%25%20Rust-B7410E)](src-rust/)
[![Hardware: NVENC / AMF / QSV](https://img.shields.io/badge/Hardware-NVENC%20%7C%20AMF%20%7C%20QSV-76B900)](https://github.com/qavi999/Rewind)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

</div>

---

## Overview

Rewind runs silently in the Windows system tray and lets you capture recent gameplay or desktop moments instantaneously with a single hotkey. **v0.4** is a **100% standalone pure-Rust Windows application** (`egui` + `winit` + native Win32/WASAPI/WinHTTP) packaged as a single portable executable (`Rewind.exe`) — no installer, no WebView2, no `.NET` dependency, and no sidecar DLLs required.

### Core Capabilities

- **GPU-Accelerated Screen Capture:**
  - **DirectX DDA (`ddagrab`):** Zero-copy Desktop Duplication on GPU, preserving native monitor refresh rates (`144Hz`, `165Hz`, `240Hz+`).
  - **GDI Grab fallback:** Built-in compatibility capture mode.
  - **Hardware Encoders:** Auto-detects **NVIDIA NVENC**, **AMD AMF**, or **Intel QuickSync**, with **CPU x264** fallback.
- **WASAPI Audio Mixer:** Real-time system loopback + microphone capture (`f32` and `16/24/32-bit` PCM via `WAVEFORMATEXTENSIBLE`) with resampling, independent 0%–1000% gain controls, and optional **multi-track MP4** output (separate game & mic streams).
- **Google Drive Sync (New in v0.4):** Optional cloud backup into a dedicated Google Drive folder (`Rewind Clips` by default) using direct OAuth 2.0 + PKCE and chunked resumable uploads over native Windows WinHTTP. Supports both **auto-sync** for new clips and **manual per-clip upload buttons** shown only when enabled.
- **Instant Clip Saving & Trimming:** Saves rolling 2-second buffer segments via lossless stream-copy muxing (`-c copy`) and includes an in-app clip trimmer with clip thumbnails.
- **Secondary Long-Clip Hotkey:** Dedicated second shortcut (default `F7`, `120s`) alongside your primary replay key (`F8`, `30s`).
- **Non-Activating Gaming HUD Toast:** Win32 `WS_EX_NOACTIVATE` overlay notification that never steals focus or minimizes fullscreen games.
- **Audio Feedback & Storage Limits:** Procedural sound presets (*Rewind, Shutter, Ding, Retro 8-bit*) or custom `.wav`/`.mp3` files, plus automatic folder size and clip age limits.
- **Portable Single-File Setup:** Shortcuts (Desktop / Start Menu), Windows autostart, Dark/Light themes (including native dark Win32 tray menus), and 6 languages (*Polski, English, Deutsch, Español, Français, Українська*) built right into the app. Settings persist in `Documents\Rewind\rewind_settings.json`.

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
| **Google Drive Sync** | Off (`Manual`) | `Manual` (per-clip button) / `Auto` | Custom folder name + OAuth JSON import |
| **Storage Cleanup** | Off | `10` / `25` / `50` / `100 GB`, `7`–`60` days | Auto-prunes oldest clips |

---

## Google Drive Setup Guide (100% Free, Direct OAuth)

Rewind uploads directly from your PC to your own Google Drive — there is **no intermediate server**, **no third-party account**, and **no paid subscription** (Google Cloud OAuth for personal Testing use is completely free and does not require a credit card). Your OAuth tokens stay locally on your PC in `Documents\Rewind\gdrive_state.json`.

### Step 1: Create a Free Google Cloud Project & Enable Drive API
1. Open **[Google Cloud Console](https://console.cloud.google.com/)** (or click **Google Cloud Console** inside Rewind's **Google Drive** tab) and sign in with your Google account.
2. Click the project selector in the top bar -> **New Project**, name it e.g. `Rewind Clips`, and click **Create**. Wait a few seconds and make sure the new project is selected.
3. Open the menu (`☰`) -> **APIs & Services** -> **Library**.
4. Search for **`Google Drive API`**, click it, and press **Enable**.

### Step 2: Configure OAuth Consent Screen & Add Yourself as a Test User
1. Open the menu (`☰`) -> **Google Auth platform** -> **Overview** (or **APIs & Services** -> **OAuth consent screen**) and click **Get started**.
2. Set:
   - **App name:** `Rewind`
   - **User support email:** your Gmail address
   - **Audience:** **External**
   - **Developer contact information:** your Gmail address
3. Finish and **Create** the configuration.
4. Go to **Audience** (in the left sidebar of Google Auth platform) -> under **Test users**, click **+ Add users**, type **your Gmail address**, and click **Save**.
   > **Important:** Skipping **Test users** causes `Error 403: access_denied` when trying to sign in.

### Step 3: Create Desktop App OAuth Credentials
1. In the left sidebar, go to **Clients** (or **APIs & Services** -> **Credentials**) -> click **+ Create Client** (or **+ Create Credentials -> OAuth client ID**).
2. Set **Application type** to **Desktop app** (do **not** choose *Web application*).
3. Enter any name (e.g. `Rewind Desktop`) and click **Create**.
4. Download the JSON file (`client_secret_....json`) **or** copy the generated **Client ID** and **Client Secret**.

### Step 4: Connect Google Drive in Rewind
1. Open Rewind and go to the **Google Drive** tab.
2. Under **OAuth 2.0 Credentials (Desktop App)**, either:
   - click **Load JSON** and pick your downloaded `client_secret_....json`, or
   - paste **Client ID** and **Client Secret** directly.
3. Turn **Enable Google Drive integration** **ON**.
4. Set your **Target Folder in Google Drive** (defaults to `Rewind Clips`; Rewind creates/reuses this folder automatically on your Drive).
5. Click **Connect Google Drive** and sign in with your Google account in the browser:
   - Because this is your own private unverified Testing project, Google will show a *"Google hasn't verified this app"* screen -> click **Advanced** -> **Go to Rewind (unsafe)** -> **Continue**.
6. Choose your preferred upload mode:
   - **Manual (button per clip):** Displays a cloud upload icon next to every clip card and an **Upload to Drive** button in the inspector whenever Google Drive integration is enabled.
   - **Auto-sync all clips:** Automatically uploads every newly saved clip to your Drive folder (you can also click **Sync missing clips** to upload existing local clips).

### Disconnecting & Revoking Access
- To unlink inside Rewind: click **Disconnect** in the **Google Drive** tab (clears local OAuth tokens).
- To revoke permissions on your Google account: open **[Google Account Permissions](https://myaccount.google.com/permissions)** and remove **Rewind**, or delete your project in Google Cloud Console (`IAM & Admin -> Settings -> Shut down`).

<details>
<summary>Polska instrukcja krok po kroku (Google Drive)</summary>

Integracja z Google Drive w Rewind jest **w 100% darmowa** — aplikacja łączy się bezpośrednio z Twojego komputera z Twoim dyskiem Google (bez płatnych serwerów ani zakładania dodatkowych kont). Nie wymaga karty płatniczej w Google Cloud.

1. **Utwórz projekt i włącz Drive API:**
   - Wejdź na [console.cloud.google.com](https://console.cloud.google.com/) (lub kliknij przycisk **Google Cloud Console** w zakładce **Google Drive** w Rewind) i zaloguj się na swoje konto Google.
   - W górnym pasku kliknij wybór projektu -> **New Project** (Nowy projekt), wpisz np. `Rewind Clips` i kliknij **Create**. Upewnij się, że nowy projekt jest wybrany.
   - W menu po lewej (`☰`) wybierz **APIs & Services -> Library**, wyszukaj **Google Drive API** i kliknij **Enable** (Włącz).
2. **Skonfiguruj ekran zgody i dodaj siebie do Test users:**
   - W menu po lewej wybierz **Google Auth platform -> Overview** (lub **APIs & Services -> OAuth consent screen**) i kliknij **Get started**.
   - Wpisz nazwę aplikacji (`Rewind`), swój adres Gmail jako support/contact email oraz wybierz **Audience: External**, po czym zapisz.
   - Wejdź w **Audience** -> w sekcji **Test users** kliknij **+ Add users**, wpisz **swój własny adres Gmail** i zapisz (**bez tego pojawi się błąd 403 access_denied**).
3. **Wygeneruj dane logowania typu Desktop app:**
   - Wejdź w **Clients** (lub **Credentials**) -> **+ Create Client** (OAuth client ID).
   - Wybierz typ aplikacji **Desktop app / Aplikacja na komputer** *(nie wybieraj Web application)*.
   - Pobierz wygenerowany plik `.json` (`client_secret_....json`) albo skopiuj **Client ID** i **Client Secret**.
4. **Podłącz dysk w Rewind:**
   - W Rewind otwórz zakładkę **Google Drive**.
   - Kliknij **Wczytaj JSON** i wskaż pobrany plik `.json` (lub wklej Client ID / Client Secret ręcznie).
   - Włącz przełącznik **Włącz integrację z Google Drive** i ustaw nazwę folderu w chmurze (domyślnie `Rewind Clips`).
   - Kliknij **Połącz z Google Drive**. Gdy Google wyświetli ekran ostrzeżenia dla Twojego prywatnego projektu testowego (*"Google hasn't verified this app"*), kliknij **Zaawansowane (Advanced) -> Przejdź do Rewind (Go to Rewind)** i zatwierdź uprawnienia.
   - Wybierz tryb: **Ręcznie (przycisk przy klipie)** lub **Automatycznie wszystkie klipy**.
5. **Odłączanie / usuwanie:** kliknij **Odłącz konto** w Rewind, a opcjonalnie cofnij dostęp na [myaccount.google.com/permissions](https://myaccount.google.com/permissions) lub usuń projekt w Google Cloud Console.

</details>

---

## Download & Usage

1. Download **`Rewind.exe`** from [Releases](https://github.com/qavi999/Rewind/releases).
2. Run `Rewind.exe` from anywhere on your PC (optional: enable **Desktop Shortcut**, **Start Menu Shortcut**, **Autostart with Windows**, and **Start Minimized** inside Settings).
3. Press **`F8`** to save a clip or **`F7`** for a longer replay.

---

## Building from Source (Windows)

Requires Rust (`x86_64-pc-windows-gnullvm`) and LLVM-MinGW (`windres` + `dlltool`):

```powershell
cd src-rust
cargo run --release --bin dist
```

This runs the full release test suite, compiles the pure-Rust binary, and outputs `builds\v0.4\rust\Rewind.exe`.

---

## License

Rewind is open-source software licensed under the [MIT License](LICENSE).
