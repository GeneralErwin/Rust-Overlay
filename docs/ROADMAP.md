# Roadmap

## Telemetry
- [x] Typed timestamped metric and provider interfaces.
- [x] Windows CPU and memory provider.
- [x] NVIDIA NVML provider: utilisation, temperature, power, VRAM.
- [x] ACPI/WMI thermal-zone provider with honest sensor labeling.
- [x] PresentMon CSV adapter for FPS, frame time and PC latency fields.
- [ ] Native ETW frame provider written in Rust.
- [ ] AMD ADLX provider written in Rust.
- [ ] Intel GPU telemetry provider written in Rust.
- [ ] Multi-GPU selection and sensor discovery.
- [ ] Poll only enabled metrics.

## Application
- [ ] Integrate provider registry into the Win32 overlay.
- [ ] Replace CSV adapter with native ETW collection.
- [ ] Settings window, tray icon, hotkeys and per-game profiles.
- [ ] Displayed FPS, 1% lows and frame-time graph.

## Kernel
- [ ] No kernel driver planned for normal operation.
- [ ] Revisit optional Rust KMDF only if a documented requirement cannot be met through OS/vendor interfaces.

## Constraints
- Native Windows APIs; no Chromium/Electron.
- No network calls or telemetry uploads.
- Missing telemetry displays N/A.
- No hardware register writes or unsafe sensor probing.
