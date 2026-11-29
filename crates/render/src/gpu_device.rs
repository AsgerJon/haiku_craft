//! GpuDevice: the adapter, device, and queue the GPU world draws with.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::adapter_report::AdapterReport;
use crate::gpu_error::GpuError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The label of the device, shown in GPU debuggers.
const DEVICE_LABEL: &str = "haiku_craft";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The GPU the world is drawn on, with its queue (architecture section 8).
///
/// Built once when the window opens. It needs no surface: the frame is
/// drawn to a texture and read back, so the window keeps its software
/// presentation.
#[derive(Debug)]
pub(crate) struct GpuDevice {
  /// The logical device that creates resources and pipelines.
  pub(crate) device: wgpu::Device,
  /// The queue that runs the submitted command buffers in order.
  pub(crate) queue: wgpu::Queue,
  /// The adapter that was chosen, for the debug overlay and errors.
  pub(crate) adapter: AdapterReport,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuDevice {
  /// Opens the high-performance adapter and a device on it.
  ///
  /// # Errors
  ///
  /// When no adapter is available, or the adapter cannot create a
  /// device.
  pub(crate) fn new() -> Result<GpuDevice, GpuError> {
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
    let report = AdapterReport {
      name: info.name,
      backend: format!("{:?}", info.backend),
      device_type: format!("{:?}", info.device_type),
      driver: info.driver,
    };
    let descriptor = wgpu::DeviceDescriptor {
      label: Some(DEVICE_LABEL),
      ..Default::default()
    };
    let (device, queue) =
      pollster::block_on(adapter.request_device(&descriptor))
        .map_err(GpuError::Device)?;
    Ok(GpuDevice {
      device,
      queue,
      adapter: report,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
