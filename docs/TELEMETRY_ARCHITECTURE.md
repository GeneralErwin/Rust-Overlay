# Telemetry architecture

The renderer and telemetry collectors are separate. Providers emit typed samples with units, source, timestamp and quality. Missing telemetry is never guessed.

## Implemented provider modules

| Provider | Metrics | Interface |
|---|---|---|
| SystemProvider | CPU utilisation, used/total RAM | Windows system counters through sysinfo |
| NvidiaProvider | GPU utilisation, temperature, board power, VRAM used | NVIDIA NVML user-mode API |
| AcpiThermalProvider | Firmware thermal-zone temperature | ROOT\\WMI / MSAcpi_ThermalZoneTemperature |
| PresentMonCsvProvider | Presented FPS, frame time, PC latency, displayed FPS when columns exist | PresentMon CSV adapter |

ACPI thermal zones are not guaranteed to be CPU package sensors. UI labels must disclose the source.

## Planned native providers

- ETW frame provider implemented in Rust for per-process presented/displayed frame timing and PC latency.
- AMD provider using AMD's documented ADLX user-mode API through Rust bindings.
- Intel provider using Intel's documented GPU telemetry interface through Rust bindings.
- Additional CPU sensors through documented OS/firmware interfaces.

Vendor DLLs remain part of the installed hardware driver stack; Rust owns the app, provider logic, parsing, scheduling and FFI boundaries.

## Sampling policy

Poll only enabled metrics. Keep provider polling independent of rendering. Use bounded queues and latest-value snapshots. Retain source timestamps to hide stale readings. Never poll hardware inside the window procedure.
