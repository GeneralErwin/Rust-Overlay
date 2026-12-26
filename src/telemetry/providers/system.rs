use crate::telemetry::{MetricId, MetricSample, Provider, ProviderError, SampleUnit};
use sysinfo::System;
pub struct SystemProvider { system: System }
impl SystemProvider { pub fn new() -> Self { let mut system = System::new(); system.refresh_cpu_usage(); system.refresh_memory(); Self { system } } }
impl Default for SystemProvider { fn default() -> Self { Self::new() } }
impl Provider for SystemProvider {
 fn name(&self) -> &'static str { "windows-system" }
 fn poll(&mut self) -> Result<Vec<MetricSample>, ProviderError> {
  self.system.refresh_cpu_usage(); self.system.refresh_memory();
  let cpu = f64::from(self.system.global_cpu_usage());
  let total = self.system.total_memory() as f64 / 1_073_741_824.0;
  let used = self.system.used_memory() as f64 / 1_073_741_824.0;
  Ok(vec![MetricSample::direct(MetricId::CpuUsage,cpu,SampleUnit::Percent,self.name()),MetricSample::direct(MetricId::MemoryUsed,used,SampleUnit::Gigabytes,self.name()),MetricSample::direct(MetricId::MemoryTotal,total,SampleUnit::Gigabytes,self.name())])
 }
}
