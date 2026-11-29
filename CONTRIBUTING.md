# Contributing to Rewind

## Architecture Principles
1. **Single Portable Binary**: Rewind compiles to a standalone Windows executable (`Rewind.exe`) with no external runtime or sidecar DLLs required.
2. **Hardware Acceleration First**: Keep encoding offloaded to GPU hardware (`h264_nvenc`, `h264_amf`, `h264_qsv`) whenever available.
3. **Non-Intrusive HUD & Hotkeys**: Overlay notifications use `WS_EX_NOACTIVATE` and must never steal focus from full-screen games.

## Building & Testing
Requires Rust (`x86_64-pc-windows-gnullvm`) and LLVM-MinGW (`windres` + `dlltool`):
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "src-rust\build-rust.ps1"
```

## Reporting Issues
When opening an issue on GitHub, include:
- Windows version (`Windows 10` / `Windows 11`)
- GPU model and monitor refresh rate
- Capture engine (`DirectX DDA` / `GDI`) and audio setup
- Steps to reproduce
