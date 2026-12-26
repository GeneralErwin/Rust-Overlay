# Kernel boundary

Rust Overlay does not install a custom kernel driver for ordinary performance telemetry.

Windows already has kernel drivers for CPU, GPU, ACPI, storage and input devices. Documented user-mode interfaces expose the data needed here: ETW for presentation events, NVML/ADLX/Intel APIs for vendor GPU readings, WMI/ACPI for firmware thermal zones, and Windows APIs for CPU/memory counters.

A private kernel driver would not make FPS or input-to-photon latency more accurate. It adds signing, installation, compatibility, security and crash risks while duplicating interfaces already exposed by Windows and vendor drivers.

## If kernel code ever becomes necessary

Use Microsoft's windows-drivers-rs / WDK toolchain for a narrowly scoped optional KMDF driver written in Rust. It must have a versioned IOCTL contract, validate every buffer and caller, avoid arbitrary physical-memory/MSR/PCI access, and be test-signed during development. It must not be required for normal operation.

No unsigned driver, vulnerable-driver blocklist bypass, arbitrary hardware register access or kernel patching belongs in this project.
