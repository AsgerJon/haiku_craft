//! Asks the system for the high-performance GPU and describes it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::adapter_report::AdapterReport;
use crate::gpu_error::GpuError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------
/// Finds the high-performance GPU adapter and describes it.
///
/// # Errors
///
/// When no adapter is available, for example when the Vulkan driver is
/// missing.
pub fn probe_adapter() -> Result<AdapterReport, GpuError> {
  let instance = wgpu::Instance::new(
    wgpu::InstanceDescriptor::new_without_display_handle(),
  );
  let options = wgpu::RequestAdapterOptions {
    power_preference: wgpu::PowerPreference::HighPerformance,
    ..Default::default()
  };
  let adapter = pollster::block_on(instance.request_adapter(&options))
    .map_err(GpuError::Adapter)?;
  let info = adapter.get_info();
  Ok(AdapterReport {
    name: info.name,
    backend: format!("{:?}", info.backend),
    device_type: format!("{:?}", info.device_type),
    driver: info.driver,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
