mod acpi;
mod nvidia;
mod presentmon;
mod system;
pub use acpi::AcpiThermalProvider;
pub use nvidia::NvidiaProvider;
pub use presentmon::PresentMonCsvProvider;
pub use system::SystemProvider;
