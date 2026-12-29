//! GpuRain: the pass of the falling rain and of the rainbow on the GPU
//! (R710; docs/sky_design.md, 3.4, 4 and 8.7): one triangle over the frame,
//! only while it rains or a last thin rain hangs in the air.
//!
//! The shader is there, and nothing draws with it yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::gpu_device::GpuDevice;
use crate::gpu_layouts::GpuLayouts;
use crate::rain_climate::RainClimate;
use crate::sky_constants::{sky_shader, SkyText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The WGSL source of the pass itself (`shader_source`).
const SHADER: &str = include_str!("shaders/rain_pass.wgsl");

/// The panic message of a pass that is not there (own text, R710).
const NOT_BUILT: &str = "no rain can be drawn yet";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rain pass of the GPU frame (R710).
///
/// `write` comes before `draw` in every frame that shows rain
/// (`SkyMood::has_rain`).
#[derive(Debug)]
pub(crate) struct GpuRain {}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuRain {
  /// The pass on `_device`, built on the shared `_layouts`: group 0 is
  /// `GpuLayouts::cloud_map` and group 1 is `GpuLayouts::rain_land`.
  pub(crate) fn new(
    _device: &wgpu::Device,
    _layouts: &GpuLayouts,
  ) -> GpuRain {
    GpuRain {}
  }

  /// Takes the table `_climate` to `_gpu` when it is another one than that
  /// of the last call (`RainClimate::revision`).
  pub(crate) fn write(&mut self, _gpu: &GpuDevice, _climate: &RainClimate) {
    panic!("{NOT_BUILT}");
  }

  /// Records the rain and the bow into `_pass`. `_map` is the bind group of
  /// the clouds of this frame (`GpuClouds::map_group`), and `_depth` a view
  /// of the copy of the depth of the land, which is bound here with the
  /// table of the climate. The depth of the pass is not written.
  pub(crate) fn draw(
    &self,
    _device: &wgpu::Device,
    _layouts: &GpuLayouts,
    _pass: &mut wgpu::RenderPass<'_>,
    _map: &wgpu::BindGroup,
    _depth: &wgpu::TextureView,
  ) {
    panic!("{NOT_BUILT}");
  }
}

/// The shader source: the figures of the look, the texts that this shader
/// shares, and then its own (R710).
fn shader_source() -> String {
  let texts = [
    SkyText::Twilight,
    SkyText::Shower,
    SkyText::CloudBase,
    SkyText::Rain,
  ];
  sky_shader(&texts, SHADER)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_rain_shader_parses_and_is_valid() {
    let source = shader_source();
    let module = crate::gpu_pipeline::validated_wgsl("rain.wgsl", &source);
    let names: Vec<&str> =
      module.entry_points.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, vec!["vs_rain", "fs_rain"]);
  }

  #[test]
  fn r710_the_rain_binds_what_the_layouts_hold() {
    for line in [
      "@group(0) @binding(0) var<uniform> cloud: CloudFrame;",
      "@group(0) @binding(1) var strengths: texture_2d<u32>;",
      "@group(0) @binding(2) var lumps: texture_2d<u32>;",
      "@group(0) @binding(4) var<uniform> twilight: Twilight;",
      "@group(0) @binding(5) var<uniform> shower: Shower;",
      "@group(1) @binding(0) var land_depth: texture_depth_2d;",
      "@group(1) @binding(1) var climate: texture_2d<f32>;",
    ] {
      assert!(SHADER.contains(line), "{line}");
    }
  }
}
