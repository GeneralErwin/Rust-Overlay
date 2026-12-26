use std::time::SystemTime;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetricId { CpuUsage, CpuTemperature, MemoryUsed, MemoryTotal, GpuUsage, GpuTemperature, GpuPower, GpuMemoryUsed, FpsPresented, FpsDisplayed, FrameTime, PcLatency }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleUnit { Percent, Celsius, Gigabytes, Watts, FramesPerSecond, Milliseconds }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricValue { Scalar(f64) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleQuality { Direct, Derived }
#[derive(Debug, Clone)]
pub struct MetricSample { pub metric: MetricId, pub value: MetricValue, pub unit: SampleUnit, pub quality: SampleQuality, pub source: &'static str, pub captured_at: SystemTime }
impl MetricSample {
 pub fn direct(metric: MetricId, value: f64, unit: SampleUnit, source: &'static str) -> Self { Self { metric, value: MetricValue::Scalar(value), unit, quality: SampleQuality::Direct, source, captured_at: SystemTime::now() } }
 pub fn derived(metric: MetricId, value: f64, unit: SampleUnit, source: &'static str) -> Self { Self { metric, value: MetricValue::Scalar(value), unit, quality: SampleQuality::Derived, source, captured_at: SystemTime::now() } }
}
