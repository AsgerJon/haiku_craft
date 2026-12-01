//! GpuAtlas: the procedural texture sheet and its tile table on the GPU.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::texture_atlas::{TextureAtlas, TILE_SIDE};
use crate::texture_id::TextureId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of `u32` words per tile record: the atlas x and y of the
/// tile's top-left texel, a tinted flag, and one spare word.
const TILE_WORDS: usize = 4;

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
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });
    let mut bytes = Vec::with_capacity(atlas.pixels().len() * 4);
    for &argb in atlas.pixels() {
      bytes.push((argb >> 16) as u8);
      bytes.push((argb >> 8) as u8);
      bytes.push(argb as u8);
      bytes.push((argb >> 24) as u8);
    }
    queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &texture,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      &bytes,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(w * 4),
        rows_per_image: Some(h),
      },
      size,
    );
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

  /// Rewrites the tiles `tiles` of the sheet from `atlas`, for the tiles
  /// that change over time, such as the Nether Portal (R254).
  pub(crate) fn write_tiles(
    &self,
    queue: &wgpu::Queue,
    atlas: &TextureAtlas,
    tiles: &[TextureId],
  ) {
    let width = atlas.width() as usize;
    let pixels = atlas.pixels();
    for &id in tiles {
      let (ox, oy) = atlas.tile_origin(id);
      let texels = (TILE_SIDE * TILE_SIDE) as usize;
      let mut bytes = Vec::with_capacity(texels * 4);
      for y in 0..TILE_SIDE {
        for x in 0..TILE_SIDE {
          let at = (oy + y) as usize * width + (ox + x) as usize;
          let argb = pixels[at];
          bytes.extend_from_slice(&[
            (argb >> 16) as u8,
            (argb >> 8) as u8,
            argb as u8,
            (argb >> 24) as u8,
          ]);
        }
      }
      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &self.texture,
          mip_level: 0,
          origin: wgpu::Origin3d {
            x: ox,
            y: oy,
            z: 0,
          },
          aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(TILE_SIDE * 4),
          rows_per_image: Some(TILE_SIDE),
        },
        wgpu::Extent3d {
          width: TILE_SIDE,
          height: TILE_SIDE,
          depth_or_array_layers: 1,
        },
      );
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

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
