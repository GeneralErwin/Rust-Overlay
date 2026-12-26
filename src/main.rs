#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nvml_wrapper::{enum_wrappers::device::TemperatureSensor, Nvml};
use serde::Deserialize;
use std::{fs, path::PathBuf, sync::{Mutex, OnceLock}, time::Instant};
use sysinfo::System;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, GetStockObject,
        SelectObject, SetBkMode, SetTextColor, TextOutW, DEFAULT_GUI_FONT, PAINTSTRUCT,
        TRANSPARENT,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, InvalidateRect,
        RegisterClassW, SetLayeredWindowAttributes, SetTimer, ShowWindow, TranslateMessage,
        CS_HREDRAW, CS_VREDRAW, LWA_ALPHA, MSG, SW_SHOWNOACTIVATE, WM_DESTROY, WM_PAINT,
        WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
        WS_POPUP,
    },
};

#[derive(Clone, Deserialize)]
#[serde(default)]
struct Config {
    overlay: OverlayConfig,
    metrics: MetricConfig,
    telemetry: TelemetryConfig,
}
#[derive(Clone, Deserialize)]
#[serde(default)]
struct OverlayConfig {
    x: i32,
    y: i32,
    width: i32,
    opacity: u8,
    refresh_ms: u32,
}
#[derive(Clone, Deserialize)]
#[serde(default)]
struct MetricConfig {
    fps: bool,
    frametime: bool,
    cpu_usage: bool,
    cpu_temperature: bool,
    gpu_usage: bool,
    gpu_temperature: bool,
    ram_usage: bool,
    input_latency: bool,
}
#[derive(Clone, Deserialize, Default)]
struct TelemetryConfig {
    presentmon_csv: Option<String>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            overlay: OverlayConfig { x: 24, y: 24, width: 250, opacity: 235, refresh_ms: 1000 },
            metrics: MetricConfig {
                fps: true, frametime: true, cpu_usage: true, cpu_temperature: false,
                gpu_usage: true, gpu_temperature: true, ram_usage: true, input_latency: false,
            },
            telemetry: TelemetryConfig::default(),
        }
    }
}
impl Default for OverlayConfig {
    fn default() -> Self { Config::default().overlay }
}
impl Default for MetricConfig {
    fn default() -> Self { Config::default().metrics }
}

#[derive(Default, Clone)]
struct Stats {
    fps: Option<f64>,
    frametime: Option<f64>,
    cpu: Option<f32>,
    gpu: Option<u32>,
    gpu_temp: Option<u32>,
    ram_used_gb: f64,
    ram_total_gb: f64,
    cpu_temp: Option<f32>,
    input_latency: Option<f64>,
}
struct App {
    config: Config,
    stats: Stats,
    system: System,
    nvml: Option<Nvml>,
    last_frame: Instant,
}
static APP: OnceLock<Mutex<App>> = OnceLock::new();

fn config_path() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("overlay.toml")))
        .unwrap_or_else(|| PathBuf::from("overlay.toml"))
}
fn load_config() -> Config {
    fs::read_to_string(config_path()).ok()
        .and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
}
fn presentmon_values(path: &str) -> (Option<f64>, Option<f64>) {
    let Ok(data) = fs::read_to_string(path) else { return (None, None) };
    let mut lines = data.lines().filter(|l| !l.trim().is_empty());
    let Some(header) = lines.next() else { return (None, None) };
    let columns: Vec<&str> = header.split(',').map(str::trim).collect();
    let Some(line) = lines.last() else { return (None, None) };
    let values: Vec<&str> = line.split(',').map(str::trim).collect();
    let find = |names: &[&str]| -> Option<f64> {
        let i = columns.iter().position(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n)))?;
        values.get(i)?.parse().ok()
    };
    let ms = find(&["MsBetweenPresents", "msBetweenPresents", "FrameTime"]);
    let fps = ms.filter(|v| *v > 0.0).map(|v| 1000.0 / v);
    (fps, ms)
}
impl App {
    fn new() -> Self {
        let config = load_config();
        let mut system = System::new();
        system.refresh_all();
        let nvml = Nvml::init().ok();
        Self { config, stats: Stats::default(), system, nvml, last_frame: Instant::now() }
    }
    fn update(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        let cpu = self.system.global_cpu_usage();
        let total = self.system.total_memory() as f64 / 1_073_741_824.0;
        let used = self.system.used_memory() as f64 / 1_073_741_824.0;
        let (gpu, gpu_temp) = self.nvml.as_ref().and_then(|n| n.device_by_index(0).ok())
            .map(|d| (
                d.utilization_rates().ok().map(|u| u.gpu),
                d.temperature(TemperatureSensor::Gpu).ok()
            )).unwrap_or((None, None));
        let (fps, frametime) = self.config.telemetry.presentmon_csv.as_deref()
            .map(presentmon_values).unwrap_or((None, None));
        self.stats = Stats {
            fps, frametime, cpu: Some(cpu), gpu, gpu_temp, ram_used_gb: used,
            ram_total_gb: total, cpu_temp: None, input_latency: None,
        };
    }
}
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
fn draw(hwnd: HWND) {
    let Some(lock) = APP.get() else { return };
    let Ok(app) = lock.lock() else { return };
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rect = RECT { left: 0, top: 0, right: app.config.overlay.width, bottom: 240 };
    let brush = unsafe { CreateSolidBrush(0x00171312) };
    unsafe {
        FillRect(hdc, &rect, brush);
        DeleteObject(brush);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, 0x00F2F2F2);
        let old_font = SelectObject(hdc, GetStockObject(DEFAULT_GUI_FONT));
        let mut y = 12;
        let mut row = |label: &str, value: String| {
            let text = wide(&format!("{label:<12} {value}"));
            TextOutW(hdc, 12, y, text.as_ptr(), (text.len() - 1) as i32);
            y += 22;
        };
        let m = &app.config.metrics;
        let s = &app.stats;
        row("RUST OVERLAY", "LIVE".into());
        if m.fps { row("FPS", s.fps.map(|v| format!("{v:.0}")).unwrap_or_else(|| "—".into())); }
        if m.frametime { row("FRAME TIME", s.frametime.map(|v| format!("{v:.2} ms")).unwrap_or_else(|| "—".into())); }
        if m.cpu_usage { row("CPU", s.cpu.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "—".into())); }
        if m.cpu_temperature { row("CPU TEMP", s.cpu_temp.map(|v| format!("{v:.0} °C")).unwrap_or_else(|| "N/A".into())); }
        if m.gpu_usage { row("GPU", s.gpu.map(|v| format!("{v}%")).unwrap_or_else(|| "N/A".into())); }
        if m.gpu_temperature { row("GPU TEMP", s.gpu_temp.map(|v| format!("{v} °C")).unwrap_or_else(|| "N/A".into())); }
        if m.ram_usage { row("RAM", format!("{:.1}/{:.1} GB", s.ram_used_gb, s.ram_total_gb)); }
        if m.input_latency { row("INPUT LATENCY", s.input_latency.map(|v| format!("{v:.1} ms")).unwrap_or_else(|| "N/A".into())); }
        SelectObject(hdc, old_font);
        EndPaint(hwnd, &ps);
    }
    rect.bottom = 240;
}
unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            if let Some(lock) = APP.get() {
                if let Ok(mut app) = lock.lock() { app.update(); }
            }
            InvalidateRect(hwnd, std::ptr::null(), 1);
            0
        }
        WM_PAINT => { draw(hwnd); 0 }
        WM_DESTROY => 0,
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
fn main() {
    let app = App::new();
    let config = app.config.clone();
    let _ = APP.set(Mutex::new(app));
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("RustOverlayWindow");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            lpszClassName: class_name.as_ptr(),
            hCursor: std::ptr::null_mut(),
            hIcon: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            cbClsExtra: 0,
            cbWndExtra: 0,
        };
        RegisterClassW(&wc);
        let title = wide("Rust Overlay");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name.as_ptr(), title.as_ptr(), WS_POPUP,
            config.overlay.x, config.overlay.y, config.overlay.width, 240,
            std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null(),
        );
        if hwnd.is_null() { return; }
        SetLayeredWindowAttributes(hwnd, 0, config.overlay.opacity, LWA_ALPHA);
        SetTimer(hwnd, 1, config.overlay.refresh_ms.max(250), None);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
