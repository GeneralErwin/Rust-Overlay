use crate::telemetry::{MetricId, MetricSample, Provider, ProviderError, SampleUnit};
use serde::Deserialize;
#[cfg(windows)]
pub struct AcpiThermalProvider { connection: wmi::WMIConnection }
#[cfg(windows)]
#[derive(Deserialize)]
struct ThermalZone { #[serde(rename="CurrentTemperature")] current_temperature: u32 }
#[cfg(windows)]
impl AcpiThermalProvider {
 pub fn connect() -> Result<Self,ProviderError> {
  let com=wmi::COMLibrary::new().map_err(|e|ProviderError::new("acpi-wmi",e.to_string()))?;
  let connection=wmi::WMIConnection::with_namespace_path("ROOT\\WMI",com).map_err(|e|ProviderError::new("acpi-wmi",e.to_string()))?;
  Ok(Self{connection})
 }
}
#[cfg(windows)]
impl Provider for AcpiThermalProvider {
 fn name(&self)->&'static str{"acpi-wmi"}
 fn poll(&mut self)->Result<Vec<MetricSample>,ProviderError>{
  let zones:Vec<ThermalZone>=self.connection.query().map_err(|e|ProviderError::new(self.name(),e.to_string()))?;
  let hottest=zones.iter().map(|z|f64::from(z.current_temperature)/10.0-273.15).filter(|v|(-20.0..=150.0).contains(v)).reduce(f64::max);
  Ok(hottest.map(|v|vec![MetricSample::direct(MetricId::CpuTemperature,v,SampleUnit::Celsius,self.name())]).unwrap_or_default())
 }
}
#[cfg(not(windows))]
pub struct AcpiThermalProvider;
#[cfg(not(windows))]
impl AcpiThermalProvider { pub fn connect()->Result<Self,ProviderError>{Err(ProviderError::new("acpi-wmi","Windows only"))} }
#[cfg(not(windows))]
impl Provider for AcpiThermalProvider {
 fn name(&self)->&'static str{"acpi-wmi"}
 fn poll(&mut self)->Result<Vec<MetricSample>,ProviderError>{Err(ProviderError::new(self.name(),"Windows only"))}
}
