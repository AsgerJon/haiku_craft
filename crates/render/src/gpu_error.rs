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

/// A failure of the GPU backend: at its start, in a readback, or while a
/// frame is shown in the window.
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
  /// The surface of the window could not be created.
  Surface(wgpu::CreateSurfaceError),
  /// The surface offers no format that shows the bytes of a frame as
  /// they are: eight bits a channel with no gamma step.
  SurfaceFormat {
    /// The formats the surface offers on the adapter, in its own order
    /// of preference. Empty when the adapter cannot draw to the surface.
    offered: Vec<wgpu::TextureFormat>,
  },
  /// The surface refused its configuration, with the reason it gave.
  SurfaceConfigure(String),
  /// The surface was lost, was made again, and was lost again before it
  /// showed a frame.
  SurfaceLost,
  /// The request for the surface's next texture, or the present of a
  /// frame, was not valid, with the reason the GPU backend gave.
  SurfaceValidation(String),
  /// The device was lost while the game ran, with the reason the GPU
  /// backend gave.
  DeviceLost(String),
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
      GpuError::Surface(err) => {
        write!(f, "the window surface could not be created: {err}")
      }
      GpuError::SurfaceFormat { offered } if offered.is_empty() => {
        write!(
          f,
          "the window surface offers no format on this GPU adapter, so \
           the adapter cannot draw to the window"
        )
      }
      GpuError::SurfaceFormat { offered } => {
        write!(
          f,
          "the window surface offers no 8-bit format without a gamma \
           step (Bgra8Unorm or Rgba8Unorm); it offers {offered:?}"
        )
      }
      GpuError::SurfaceConfigure(reason) => {
        write!(f, "the window surface refused its configuration: {reason}")
      }
      GpuError::SurfaceLost => {
        write!(
          f,
          "the window surface was lost again right after it was made \
           again"
        )
      }
      GpuError::SurfaceValidation(reason) => {
        write!(f, "the window surface refused a frame: {reason}")
      }
      GpuError::DeviceLost(reason) => {
        write!(f, "the GPU device was lost: {reason}")
      }
    }
  }
}

impl std::error::Error for GpuError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_missing_format_lists_what_the_surface_offered() {
    let offered = vec![
      wgpu::TextureFormat::Bgra8UnormSrgb,
      wgpu::TextureFormat::Rgba16Float,
    ];
    let text = GpuError::SurfaceFormat { offered }.to_string();
    assert!(text.contains("Bgra8UnormSrgb"), "{text}");
    assert!(text.contains("Rgba16Float"), "{text}");
    assert!(text.contains("Bgra8Unorm or Rgba8Unorm"), "{text}");
  }

  #[test]
  fn a_surface_with_no_format_at_all_says_so() {
    let offered = Vec::new();
    let text = GpuError::SurfaceFormat { offered }.to_string();
    assert!(text.contains("offers no format"), "{text}");
    assert!(text.contains("cannot draw to the window"), "{text}");
  }

  #[test]
  fn the_surface_errors_carry_the_reason_they_were_given() {
    let refused = GpuError::SurfaceConfigure("too large".to_string());
    assert!(refused.to_string().ends_with("configuration: too large"));
    let invalid = GpuError::SurfaceValidation("not configured".to_string());
    assert!(invalid.to_string().ends_with("a frame: not configured"));
    let lost = GpuError::DeviceLost("Unknown: driver reset".to_string());
    assert!(lost.to_string().ends_with("lost: Unknown: driver reset"));
    assert!(GpuError::SurfaceLost.to_string().contains("lost again"));
  }
}
