# Rust Overlay

A tiny native Windows performance overlay written in Rust. No Electron, browser runtime, account, telemetry upload, or mandatory monitoring service.

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?logo=windows)
![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)

## Telemetry

The Rust provider layer emits timestamped values with explicit units, source and quality.

| Provider | Current coverage |
|---|---|
| Windows system | CPU utilisation and system RAM |
| NVIDIA NVML | GPU utilisation, temperature, power and VRAM |
| ACPI/WMI | Firmware-published thermal zones (not guaranteed to be CPU package temperature) |
| PresentMon CSV | Presented FPS, frame time and PC latency fields when available |

See [telemetry architecture](docs/TELEMETRY_ARCHITECTURE.md) and [kernel boundary](docs/KERNEL_BOUNDARY.md).

Presented FPS and displayed FPS differ, especially with frame generation. PC latency is not end-to-end input-to-photon latency. A generic ACPI thermal-zone reading must not be mislabeled as CPU package temperature.

## Build

Install stable Rust with the MSVC target and Visual Studio Build Tools (Desktop development with C++).

    git clone https://github.com/GeneralErwin/Rust-Overlay.git
    cd Rust-Overlay
    cargo build --release

The executable is target/release/rust-overlay.exe. Copy overlay.toml beside it.

## Current limitations

This is an early MVP. Typed providers are being integrated into the Win32 overlay. The CSV adapter is an interim path; native ETW collection, AMD ADLX and Intel telemetry providers are next. A settings window, profiles and tray integration are not implemented yet.

No custom kernel driver is installed for normal operation. Windows and vendor drivers already own hardware access; Rust Overlay queries documented user-mode interfaces.

## License

MIT.
