//! GpuDrops: the drops, the flakes and the splashes about the eye on the GPU
//! (R710; docs/sky_design.md, 3.5 and 8.7).
//!
//! There is no vertex buffer: `shaders/drops.wgsl` works out the place of
//! each drop. Nothing draws with it yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::camera::Camera;
use crate::gpu_device::GpuDevice;
use crate::gpu_layouts::GpuLayouts;
use crate::rain_drops::RainDrops;
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the shader itself (`shader_source`).
const SHADER: &str = include_str!("shaders/drops.wgsl");

/// The panic message of a pass that is not there (own text, R710).
const NOT_BUILT: &str = "no drop can be drawn yet";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The drops of the GPU frame (R710).
///
/// `write` comes before `draw` in every frame in which it rains.
#[derive(Debug)]
pub(crate) struct GpuDrops {}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuDrops {
  /// The drops on `_device`, built on the shared `_layouts`: group 0 is
  /// `GpuLayouts::frame` and group 1 is `GpuLayouts::drops`.
  pub(crate) fn new(
    _device: &wgpu::Device,
    _layouts: &GpuLayouts,
  ) -> GpuDrops {
    GpuDrops {}
  }

  /// Sends what falls, `_drops`, as `_cam` sees it in a frame of `_size`
  /// (width, height) pixels, to `_gpu`. The table of the columns goes with
  /// it when it is another one (`RainColumns::revision`).
  pub(crate) fn write(
    &mut self,
    _gpu: &GpuDevice,
    _layouts: &GpuLayouts,
    _drops: &RainDrops<'_>,
    _cam: &Camera,
    _size: (u32, u32),
  ) {
    panic!("{NOT_BUILT}");
  }

  /// Records what falls into `_pass`, hidden by what stands before it and
  /// writing no depth. `_frame` is the bind group of the frame. Returns the
  /// draw calls issued.
  pub(crate) fn draw(
    &self,
    _pass: &mut wgpu::RenderPass<'_>,
    _frame: &wgpu::BindGroup,
  ) -> u32 {
    panic!("{NOT_BUILT}");
  }
}

/// The shader source: the figures of the look, the texts that this shader
/// shares, and then its own (R710).
fn shader_source() -> String {
  let texts = [SkyText::Twilight, SkyText::Shower, SkyText::Overhead];
  sky_shader(&texts, SHADER)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_drop_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("drops.wgsl", &source);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["vs_drops", "fs_drops"]);
  }
}
