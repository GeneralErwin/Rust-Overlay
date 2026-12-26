use crate::telemetry::{MetricId, MetricSample, Provider, ProviderError, SampleUnit};
use nvml_wrapper::{enum_wrappers::device::TemperatureSensor, Nvml};
pub struct NvidiaProvider { nvml: Nvml }
impl NvidiaProvider { pub fn connect() -> Result<Self, ProviderError> { Nvml::init().map(|nvml| Self { nvml }).map_err(|e| ProviderError::new("nvidia-nvml",e.to_string())) } }
impl Provider for NvidiaProvider {
 fn name(&self) -> &'static str { "nvidia-nvml" }
 fn poll(&mut self) -> Result<Vec<MetricSample>, ProviderError> {
  let device = self.nvml.device_by_index(0).map_err(|e| ProviderError::new(self.name(),e.to_string()))?;
  let mut out = Vec::with_capacity(4);
  if let Ok(v) = device.utilization_rates() { out.push(MetricSample::direct(MetricId::GpuUsage,f64::from(v.gpu),SampleUnit::Percent,self.name())); }
  if let Ok(v) = device.temperature(TemperatureSensor::Gpu) { out.push(MetricSample::direct(MetricId::GpuTemperature,f64::from(v),SampleUnit::Celsius,self.name())); }
  if let Ok(v) = device.power_usage() { out.push(MetricSample::direct(MetricId::GpuPower,f64::from(v)/1000.0,SampleUnit::Watts,self.name())); }
  if let Ok(v) = device.memory_info() { out.push(MetricSample::direct(MetricId::GpuMemoryUsed,v.used as f64/1_073_741_824.0,SampleUnit::Gigabytes,self.name())); }
  Ok(out)
 }
}
