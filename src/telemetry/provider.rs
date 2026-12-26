use super::MetricSample;
use std::{error::Error, fmt};
#[derive(Debug)]
pub struct ProviderError { pub provider: &'static str, pub message: String }
impl ProviderError { pub fn new(provider: &'static str, message: impl Into<String>) -> Self { Self { provider, message: message.into() } } }
impl fmt::Display for ProviderError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {}", self.provider, self.message) } }
impl Error for ProviderError {}
pub trait Provider { fn name(&self) -> &'static str; fn poll(&mut self) -> Result<Vec<MetricSample>, ProviderError>; }
