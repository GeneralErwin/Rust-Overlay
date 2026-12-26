# Roadmap

## Next
- [ ] Verify and harden the first Windows build on real hardware.
- [ ] Add a low-overhead PresentMon process/session backend for FPS and frame-time metrics.
- [ ] Add a real input-latency provider (NVIDIA Reflex telemetry where supported); never substitute frame time.
- [ ] Add AMD/Intel GPU telemetry providers.
- [ ] Add CPU temperature support through a documented sensor backend.
- [ ] Add tray menu and a small settings UI without introducing a heavyweight runtime.
- [ ] Add per-game profiles and configurable hotkeys.

## Design constraints
- Native Windows APIs; no Chromium/Electron.
- No network calls or telemetry uploads.
- Poll only enabled metrics.
- Prefer event-driven updates and conservative polling intervals.
- Missing telemetry must display N/A rather than fabricated values.
