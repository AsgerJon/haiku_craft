//! GpuAtlas: the texture sheet and its tile table on the GPU.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::texture_atlas::{TextureAtlas, TILE_SIDE};
use crate::texture_id::TextureId;
use crate::texture_pack_image::average;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of `u32` words per tile record: the atlas x and y of the
/// tile's top-left texel, a tinted flag, and one spare word.
const TILE_WORDS: usize = 4;

/// The sizes the sheet is held in: whole, and half as wide and high. The
/// shader reads the half one where a pixel covers more than one texel, so
/// that far tiles do not sparkle (R556).
const SHEET_LEVELS: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The atlas as an RGBA texture, and one record per tile that says where
/// the tile sits and whether its biome tint applies.
#[derive(Debug)]
pub(crate) struct GpuAtlas {
  /// The sheet itself, kept so that animated tiles can be written (R254).
  texture: wgpu::Texture,
  /// The view the terrain shader binds.
  view: wgpu::TextureView,
  /// The tile records, `TILE_WORDS` words each, read as `array<vec4<u32>>`.
  tiles: wgpu::Buffer,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuAtlas {
  /// Uploads the sheet and the tile table of `atlas`.
  ///
  /// # Panics
  ///
  /// When the sheet is empty, or a tile index does not fit in `u32`.
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    atlas: &TextureAtlas,
  ) -> GpuAtlas {
    let (w, h) = (atlas.width(), atlas.height());
    assert!(w > 0 && h > 0, "the texture sheet must not be empty");
    let size = wgpu::Extent3d {
      width: w,
      height: h,
      depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("texture sheet"),
      size,
      mip_level_count: SHEET_LEVELS,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    write_part(queue, &texture, atlas, (0, 0), (w, h));
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut words = Vec::with_capacity(atlas.tile_count() * TILE_WORDS);
    for index in 0..atlas.tile_count() {
      let id = TextureId::from_index(index);
      let (ox, oy) = atlas.tile_origin(id);
      let tinted = u32::from(atlas.is_tinted(id));
      words.extend_from_slice(&[ox, oy, tinted, 0]);
    }
    let tiles = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("tile records"),
      size: (words.len() * 4).max(TILE_WORDS * 4) as u64,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let mut record_bytes = Vec::with_capacity(words.len() * 4);
    for word in &words {
      record_bytes.extend_from_slice(&word.to_le_bytes());
    }
    if !record_bytes.is_empty() {
      queue.write_buffer(&tiles, 0, &record_bytes);
    }
    GpuAtlas {
      texture,
      view,
      tiles,
    }
  }

  /// Rewrites the slots of the sheet whose top-left texels are `slots`
  /// from `atlas`, for the tiles that change over time (R254, R556).
  pub(crate) fn write_slots(
    &self,
    queue: &wgpu::Queue,
    atlas: &TextureAtlas,
    slots: &[(u32, u32)],
  ) {
    for &at in slots {
      let size = (TILE_SIDE, TILE_SIDE);
      write_part(queue, &self.texture, atlas, at, size);
    }
  }

  /// The texture view the terrain shader reads.
  pub(crate) fn view(&self) -> &wgpu::TextureView {
    &self.view
  }

  /// The tile record buffer the terrain shader reads.
  pub(crate) fn tiles(&self) -> &wgpu::Buffer {
    &self.tiles
  }
}

/// Writes the part of the sheet of `atlas` at `at`, `size` texels wide and
/// high, into every level of `texture`. All four are even numbers.
fn write_part(
  queue: &wgpu::Queue,
  texture: &wgpu::Texture,
  atlas: &TextureAtlas,
  at: (u32, u32),
  size: (u32, u32),
) {
  let (sheet, pixels) = (atlas.width() as usize, atlas.pixels());
  let texel = |x: u32, y: u32| pixels[y as usize * sheet + x as usize];
  for level in 0..SHEET_LEVELS {
    let (x0, y0) = (at.0 >> level, at.1 >> level);
    let (w, h) = (size.0 >> level, size.1 >> level);
    let mut bytes = Vec::with_capacity((w * h * 4) as usize);
    for y in y0..y0 + h {
      for x in x0..x0 + w {
        let argb = if level == 0 {
          texel(x, y)
        } else {
          let (x, y) = (2 * x, 2 * y);
          let square = [
            texel(x, y),
            texel(x + 1, y),
            texel(x, y + 1),
            texel(x + 1, y + 1),
          ];
          average(square.into_iter())
        };
        let [a, r, g, b] = argb.to_be_bytes();
        bytes.extend_from_slice(&[r, g, b, a]);
      }
    }
    queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture,
        mip_level: level,
        origin: wgpu::Origin3d { x: x0, y: y0, z: 0 },
        aspect: wgpu::TextureAspect::All,
      },
      &bytes,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(w * 4),
        rows_per_image: Some(h),
      },
      wgpu::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
      },
    );
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
