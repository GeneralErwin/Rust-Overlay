# Rust Overlay

A tiny, native Windows performance overlay written in Rust. No Electron, browser runtime, account, telemetry upload, or background service.

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?logo=windows)
![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)

## What it does

- Native Win32 popup window: always-on-top, transparent, click-through and non-activating.
- CPU usage and system RAM usage via `sysinfo`.
- NVIDIA GPU utilisation and temperature through NVML when a compatible NVIDIA driver is installed.
- Optional FPS and frame-time ingestion from a PresentMon CSV file.
- Per-metric switches, position, width, opacity and refresh interval in `overlay.toml`.
- Optimized release profile (size optimization, LTO, one codegen unit and stripped symbols).

## Current status

**Early MVP / Windows-only.** CPU, RAM and NVIDIA telemetry are implemented. FPS and frame time require a PresentMon CSV source to be configured. CPU temperature is currently a reserved metric and reports N/A. Input latency is deliberately not estimated: generic Windows polling cannot measure end-to-end input-to-photon latency. A future backend can add supported Reflex/PresentMon telemetry where available.

The overlay is intentionally minimal. Configuration is file-based for now; edit `overlay.toml` beside the executable and restart the app.

## Build

Install the stable Rust toolchain with the MSVC target and Visual Studio Build Tools (Desktop development with C++).

```powershell
git clone https://github.com/GeneralErwin/Rust-Overlay.git
cd Rust-Overlay
cargo build --release
```

The executable is `target/release/rust-overlay.exe`. Copy `overlay.toml` beside it before launching.

## Configure

Every metric can be enabled or disabled under `[metrics]`. Set `refresh_ms` to control the polling/redraw interval (minimum 250 ms). `opacity` ranges from 0 to 255.

For FPS and frame time, configure PresentMon to write a CSV file and set its path under `[telemetry]`. The parser looks for `MsBetweenPresents` or `msBetweenPresents`. Keep the CSV path local; no data is transmitted.

## Limitations

- NVIDIA GPU readings require the NVIDIA driver/NVML. Other GPU vendors currently show N/A.
- GPU index 0 is used.
- CPU temperature is not yet implemented because sensor access varies by motherboard and vendor.
- Input latency is not the same as frame time or display latency and is not currently measured.
- This first version has no settings window, tray icon, per-game profiles, startup registration, or automatic PresentMon management.

## Contributing

Issues and pull requests are welcome. Keep the runtime small and avoid heavyweight UI frameworks or always-running helper services.

## License

MIT. See [LICENSE](LICENSE).
