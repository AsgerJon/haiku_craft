//! Errors from the GPU backend.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A failure to start the GPU backend.
#[derive(Debug)]
pub enum GpuError {
  /// No GPU adapter satisfied the request, for example no Vulkan driver.
  Adapter(wgpu::RequestAdapterError),
  /// The adapter refused to create a device with the required limits.
  Device(wgpu::RequestDeviceError),
  /// The device could not be polled, which the readback needs.
  Poll(wgpu::PollError),
  /// The colour readback buffer could not be mapped.
  Map(wgpu::BufferAsyncError),
  /// The mapping callback never reported back.
  MapChannel,
  /// The mapped range of the readback buffer is not available.
  Range(wgpu::MapRangeError),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for GpuError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      GpuError::Adapter(err) => write!(f, "no GPU adapter: {err}"),
      GpuError::Device(err) => write!(f, "no GPU device: {err}"),
      GpuError::Poll(err) => write!(f, "the GPU could not be polled: {err}"),
      GpuError::Map(err) => write!(f, "the frame could not be read: {err}"),
      GpuError::Range(err) => {
        write!(f, "the frame readback range is unavailable: {err}")
      }
      GpuError::MapChannel => {
        write!(f, "the frame readback lost its mapping callback")
      }
    }
  }
}

impl std::error::Error for GpuError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
