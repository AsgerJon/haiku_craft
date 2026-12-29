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
/// tile's top-left texel, a tinted flag, and what the shader does with the
/// tile beside showing its picture: `PORTAL_TILE`, `WATER_TILE`, or 0.
const TILE_WORDS: usize = 4;

/// The last word of the surface of an End Portal, on which the shader draws
/// a starfield (R662).
pub(crate) const PORTAL_TILE: u32 = 1;

/// The last word of the upper face of water, in which the shader shows the
/// sky (R713).
pub(crate) const WATER_TILE: u32 = 2;

/// The sizes the sheet is held in: whole, and four times half as wide and
/// high as the one before (L5789, R582). The shader reads the first one in
/// which a pixel covers no more than one texel, so that far tiles do not
/// sparkle while the view moves. A tile of 32 texels is 2 wide in the last.
const SHEET_LEVELS: u32 = 5;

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
      words.extend_from_slice(&[ox, oy, tinted, tile_kind(atlas, id)]);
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

/// The last word of the record of tile `id`.
fn tile_kind(atlas: &TextureAtlas, id: TextureId) -> u32 {
  if atlas.is_end_portal(id) {
    PORTAL_TILE
  } else if atlas.is_water_face(id) {
    WATER_TILE
  } else {
    0
  }
}

/// Writes the part of the sheet of `atlas` at `at`, `size` texels wide and
/// high, into every level of `texture`. All four are multiples of the side
/// of a tile, so each level holds whole texels of the part alone.
fn write_part(
  queue: &wgpu::Queue,
  texture: &wgpu::Texture,
  atlas: &TextureAtlas,
  at: (u32, u32),
  size: (u32, u32),
) {
  let (sheet, pixels) = (atlas.width() as usize, atlas.pixels());
  let (mut w, mut h) = size;
  let mut part: Vec<u32> = Vec::with_capacity((w * h) as usize);
  for y in at.1..at.1 + h {
    let row = y as usize * sheet + at.0 as usize;
    part.extend_from_slice(&pixels[row..row + w as usize]);
  }
  for level in 0..SHEET_LEVELS {
    if level > 0 {
      part = halved(&part, w as usize);
      (w, h) = (w / 2, h / 2);
    }
    let (x0, y0) = (at.0 >> level, at.1 >> level);
    let mut bytes = Vec::with_capacity(part.len() * 4);
    for argb in &part {
      let [a, r, g, b] = argb.to_be_bytes();
      bytes.extend_from_slice(&[r, g, b, a]);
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

/// The picture `texels`, `width` texels wide, at half its width and height:
/// each texel is the average of a square of four (R582).
///
/// # Panics
///
/// When a side of the picture is not an even number.
fn halved(texels: &[u32], width: usize) -> Vec<u32> {
  let height = texels.len() / width;
  assert!(
    width.is_multiple_of(2) && height.is_multiple_of(2),
    "a picture of {width} by {height} texels has no half"
  );
  let mut out = Vec::with_capacity(texels.len() / 4);
  for y in (0..height).step_by(2) {
    for x in (0..width).step_by(2) {
      let at = y * width + x;
      let square = [
        texels[at],
        texels[at + 1],
        texels[at + width],
        texels[at + width + 1],
      ];
      out.push(average(square.into_iter()));
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content};
  use haiku_core::Direction;

  #[test]
  fn r713_the_last_word_of_a_tile_marks_the_portal_and_the_water() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let of = |kind: BlockKind, face: Direction| {
      let id = TextureId::for_face(content.blocks.id(kind), face, None);
      tile_kind(&atlas, id)
    };
    assert_eq!(of(BlockKind::EndPortal, Direction::Up), PORTAL_TILE);
    assert_eq!(of(BlockKind::Water, Direction::Up), WATER_TILE);
    for face in [Direction::Down, Direction::North, Direction::East] {
      assert_eq!(of(BlockKind::Water, face), 0, "{face:?}");
    }
    let marked = (0..atlas.tile_count())
      .filter(|&index| tile_kind(&atlas, TextureId::from_index(index)) != 0);
    assert_eq!(marked.count(), 2);
    let shader = include_str!("shaders/terrain.wgsl");
    for line in [
      format!("const PORTAL_TILE: u32 = {PORTAL_TILE}u;"),
      format!("const WATER_TILE: u32 = {WATER_TILE}u;"),
    ] {
      assert!(shader.contains(&line), "the shader holds: {line}");
    }
  }

  #[test]
  fn r582_a_tile_is_two_texels_wide_in_the_last_level() {
    assert_eq!(TILE_SIDE >> (SHEET_LEVELS - 1), 2);
  }

  #[test]
  fn r582_the_half_of_a_picture_averages_squares_of_four() {
    let (black, white) = (0xFF_00_00_00, 0xFF_FF_FF_FF);
    // Two rows of four texels: a square of black and white, one of white.
    let picture =
      [black, white, white, white, white, black, white, white];
    assert_eq!(halved(&picture, 4), vec![0xFF_80_80_80, white]);
  }
}
