//! GpuLight: the lights of one frame as a texture, one table of 16 by 16
//! texels beside the other (R713).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::light_map::{LightMap, LEVELS};
use crate::light_pair::LightPair;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a table in texels: one texel per light level.
const SIDE: u32 = LEVELS as u32;

/// How many tables lie beside each other: that where no cloud has gathered,
/// that under rain clouds, that at the eye, and the last one once more. The
/// shader never reads the fourth one. With it a place on the texture is a
/// whole number of 64ths, which a float holds exactly, so that the light of
/// a clear day is that of a texture with one table, to the last bit (R713).
const TABLES: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The light maps as a texture: texel `(x, y)` of a table is the colour of
/// block level `y` and sky level `x`. Linear filtering between texel centres
/// reproduces the CPU's bilinear `LightMap::sample` (architecture
/// section 8). No place that is read lies between two tables, since the
/// levels end at the centres of the outermost texels.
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
        width: SIDE * TABLES,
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

  /// Uploads the cells of `lights` for the frame about to be drawn, in the
  /// order of `TABLES`.
  ///
  /// # Panics
  ///
  /// When a light map does not hold `LEVELS` by `LEVELS` cells.
  pub(crate) fn write(&self, queue: &wgpu::Queue, lights: &LightPair) {
    let bytes = table_bytes(lights);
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
        bytes_per_row: Some(SIDE * TABLES * 4),
        rows_per_image: Some(SIDE),
      },
      wgpu::Extent3d {
        width: SIDE * TABLES,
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

/// The texels of the tables of `lights`, four bytes each, row by row: a row
/// has the cells of one block level of all tables.
///
/// # Panics
///
/// When a light map does not hold `LEVELS` by `LEVELS` cells.
fn table_bytes(lights: &LightPair) -> Vec<u8> {
  let LightPair { dry, wet, here } = lights;
  let tables: [&LightMap; TABLES as usize] = [dry, wet, here, here];
  let mut bytes = Vec::with_capacity(LEVELS * LEVELS * tables.len() * 4);
  for block in 0..LEVELS {
    for table in tables {
      let cells = table.colours();
      assert!(
        cells.len() == LEVELS * LEVELS,
        "a light map holds {LEVELS} by {LEVELS} cells"
      );
      let first = block * LEVELS;
      for c in &cells[first..first + LEVELS] {
        bytes.extend_from_slice(&[c.r, c.g, c.b, 255]);
      }
    }
  }
  bytes
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rgb;

  #[test]
  fn texture_side_matches_the_light_levels() {
    assert_eq!(SIDE as usize, LEVELS);
    assert_eq!(LEVELS, 16);
  }

  #[test]
  fn r713_the_tables_lie_beside_each_other_in_the_order_of_the_shader() {
    let grey = |level: u32| {
      LightMap::build(1.0, Rgb::from_hex(0x01_0101 * level), 0.0)
    };
    let lights = LightPair {
      dry: grey(0xFF),
      wet: grey(0x80),
      here: grey(0x40),
    };
    let bytes = table_bytes(&lights);
    assert_eq!(bytes.len(), 64 * 16 * 4);
    // The texel of the levels `block` and `sky` in the table `table`.
    let texel = |table: usize, block: usize, sky: usize| {
      let at = (block * 64 + table * 16 + sky) * 4;
      bytes[at..at + 4].to_vec()
    };
    let maps = [&lights.dry, &lights.wet, &lights.here];
    for (table, map) in maps.into_iter().enumerate() {
      for (block, sky) in [(0, 0), (0, 15), (7, 3), (15, 15)] {
        let c = map.sample(block as f32, sky as f32);
        assert_eq!(texel(table, block, sky), vec![c.r, c.g, c.b, 255]);
      }
    }
    // The shader counts them in the same order, in 64ths.
    let shader = include_str!("shaders/terrain.wgsl");
    for line in [
      format!("const LIGHT_WIDE: f32 = {}.0;", SIDE * TABLES),
      "const DRY_LIGHT: f32 = 0.0;".to_string(),
      "const WET_LIGHT: f32 = 1.0;".to_string(),
      "const EYE_LIGHT: f32 = 2.0;".to_string(),
    ] {
      assert!(shader.contains(&line), "the shader holds: {line}");
    }
  }
}
