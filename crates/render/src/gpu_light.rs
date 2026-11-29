//! GpuLight: the light map of one frame as a 16 by 16 texture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::light_map::{LightMap, LEVELS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of the light texture in texels: one texel per light level.
const SIDE: u32 = LEVELS as u32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The light map as a texture: texel `(x, y)` is the colour of block
/// level `y` and sky level `x`. Linear filtering between texel centres
/// reproduces the CPU's bilinear `LightMap::sample` (architecture
/// section 8).
#[derive(Debug)]
pub(crate) struct GpuLight {
  /// The texture rewritten every frame.
  texture: wgpu::Texture,
  /// The view the terrain shader binds.
  view: wgpu::TextureView,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuLight {
  /// An empty light texture, written by `write` before each frame.
  pub(crate) fn new(device: &wgpu::Device) -> GpuLight {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("light map"),
      size: wgpu::Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    GpuLight { texture, view }
  }

  /// Uploads the cells of `light` for the frame about to be drawn.
  ///
  /// # Panics
  ///
  /// When `light` does not hold `LEVELS` by `LEVELS` cells.
  pub(crate) fn write(&self, queue: &wgpu::Queue, light: &LightMap) {
    let cells = light.colours();
    assert!(
      cells.len() == LEVELS * LEVELS,
      "a light map holds {LEVELS} by {LEVELS} cells"
    );
    let mut bytes = Vec::with_capacity(cells.len() * 4);
    for c in cells {
      bytes.extend_from_slice(&[c.r, c.g, c.b, 255]);
    }
    queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &self.texture,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      &bytes,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(SIDE * 4),
        rows_per_image: Some(SIDE),
      },
      wgpu::Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
      },
    );
  }

  /// The texture view the terrain shader reads.
  pub(crate) fn view(&self) -> &wgpu::TextureView {
    &self.view
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn texture_side_matches_the_light_levels() {
    assert_eq!(SIDE as usize, LEVELS);
    assert_eq!(LEVELS, 16);
  }
}
