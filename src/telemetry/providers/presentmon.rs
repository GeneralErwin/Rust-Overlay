use crate::telemetry::{MetricId, MetricSample, Provider, ProviderError, SampleUnit};
use std::{fs,path::PathBuf};
pub struct PresentMonCsvProvider { path: PathBuf }
impl PresentMonCsvProvider { pub fn new(path:impl Into<PathBuf>)->Self{Self{path:path.into()}} }
impl Provider for PresentMonCsvProvider {
 fn name(&self)->&'static str{"presentmon-csv"}
 fn poll(&mut self)->Result<Vec<MetricSample>,ProviderError>{
  let content=fs::read_to_string(&self.path).map_err(|e|ProviderError::new(self.name(),e.to_string()))?;
  let mut rows=content.lines().filter(|l|!l.trim().is_empty());
  let header=rows.next().ok_or_else(||ProviderError::new(self.name(),"CSV has no header"))?;
  let last=rows.last().ok_or_else(||ProviderError::new(self.name(),"CSV has no data rows"))?;
  let headers:Vec<&str>=header.split(',').map(str::trim).collect();
  let values:Vec<&str>=last.split(',').map(str::trim).collect();
  let lookup=|names:&[&str]|->Option<f64>{let i=headers.iter().position(|h|names.iter().any(|n|h.eq_ignore_ascii_case(n)))?;values.get(i)?.trim_matches('"').parse().ok()};
  let mut out=Vec::with_capacity(4);
  if let Some(ms)=lookup(&["MsBetweenPresents","msBetweenPresents","FrameTime"]).filter(|v|*v>0.0&&*v<10000.0){
   out.push(MetricSample::direct(MetricId::FrameTime,ms,SampleUnit::Milliseconds,self.name()));
   out.push(MetricSample::derived(MetricId::FpsPresented,1000.0/ms,SampleUnit::FramesPerSecond,self.name()));
  }
  if let Some(ms)=lookup(&["MsPCLatency","PC Latency"]).filter(|v|*v>=0.0){out.push(MetricSample::direct(MetricId::PcLatency,ms,SampleUnit::Milliseconds,self.name()));}
  if let Some(ms)=lookup(&["MsBetweenDisplayChange","MsBetweenDisplay"]).filter(|v|*v>0.0&&*v<10000.0){out.push(MetricSample::derived(MetricId::FpsDisplayed,1000.0/ms,SampleUnit::FramesPerSecond,self.name()));}
  Ok(out)
 }
}
