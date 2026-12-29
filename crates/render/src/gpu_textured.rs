//! GpuTextured: the bytes of the textured batch for the GPU (R156).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::gpu_frame::from_eye;
use crate::textured_batch::TexturedBatch;
use crate::textured_triangle::TexturedTriangle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one quad: its four corners, their texture coordinates, and
/// one tile, two light, one shade, and three tint words, each four bytes
/// (R648).
pub(crate) const TEXTURED_QUAD_BYTES: u64 = 108;

/// The bytes of one quad, as a length.
const QUAD_BYTES: usize = TEXTURED_QUAD_BYTES as usize;

/// The bytes of a quad that hold its four corners.
const PLACE_BYTES: usize = 48;

/// The bit of a tile that says that the shimmer of an enchanted item lies
/// over the quad (R590). A tile fits in 16 bits (`TextureId::for_oriented`),
/// so the bit is free, and a quad is no longer for it.
const SHIMMER_BIT: u32 = 1 << 31;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Appends the triangles of `batch` in the textured layout, relative to
/// `eye`, to `out`: one instance for each quad.
///
/// Each corner is moved to the eye in double precision before it is
/// narrowed, as the flat batch does, so far geometry keeps its accuracy.
/// The layout is the four corners, their texture coordinates, tile, light,
/// shade, and tint, as the textured pipeline of `GpuTerrain` reads it
/// (R156). The tile of a quad that shimmers has `SHIMMER_BIT` set (R590).
///
/// All that is pushed into a batch today comes as quads, two triangles that
/// follow each other. They share two corners and their look, and take one
/// instance in place of six vertices, drawn as the same two triangles
/// (`CORNER_ORDER`, R648). A triangle with no such partner is a quad whose
/// last two corners are one, so that its second triangle covers no pixel.
pub(crate) fn push_textured(
  out: &mut Vec<u8>,
  batch: &TexturedBatch,
  eye: Vec3,
) {
  let mut left = batch.triangles();
  out.reserve(left.len().div_ceil(2) * QUAD_BYTES);
  while let [first, after @ ..] = left {
    let partner = after.first().filter(|next| make_quad(first, next));
    left = if partner.is_some() { &after[1..] } else { after };
    out.extend_from_slice(&quad_bytes(first, partner.unwrap_or(first), eye));
  }
}

/// The whole quads in `bytes` bytes of them.
///
/// # Panics
///
/// When their number does not fit in a `u32`.
pub(crate) fn quad_count(bytes: usize) -> u32 {
  u32::try_from(bytes / QUAD_BYTES).expect("the quad count fits in a u32")
}

/// Whether `second` is the other half of the quad that `first` begins: the
/// corners 0, 2, 3 of the quad of which `first` has 0, 1, 2, with the same
/// look.
fn make_quad(first: &TexturedTriangle, second: &TexturedTriangle) -> bool {
  let look = |tri: &TexturedTriangle| {
    let light = (tri.block_light, tri.sky_light);
    (tri.tile, tri.shimmers, light, tri.shade, tri.tint)
  };
  second.corners[0] == first.corners[0]
    && second.corners[1] == first.corners[2]
    && second.uv[0] == first.uv[0]
    && second.uv[1] == first.uv[2]
    && look(second) == look(first)
}

/// The bytes of the quad with the corners of `first` and, as its last one,
/// the last corner of `second`, relative to `eye`. The rest is that of
/// `first`.
fn quad_bytes(
  first: &TexturedTriangle,
  second: &TexturedTriangle,
  eye: Vec3,
) -> [u8; QUAD_BYTES] {
  let ([a, b, c], d) = (first.corners, second.corners[2]);
  let corners =
    [a, b, c, d].map(|corner| from_eye(corner, eye).map(f32::to_le_bytes));
  let ([ua, ub, uc], ud) = (first.uv, second.uv[2]);
  let shimmer = if first.shimmers { SHIMMER_BIT } else { 0 };
  let look = [
    ua[0].to_bits(),
    ua[1].to_bits(),
    ub[0].to_bits(),
    ub[1].to_bits(),
    uc[0].to_bits(),
    uc[1].to_bits(),
    ud[0].to_bits(),
    ud[1].to_bits(),
    first.tile | shimmer,
    first.block_light.to_bits(),
    first.sky_light.to_bits(),
    first.shade.to_bits(),
    first.tint[0].to_bits(),
    first.tint[1].to_bits(),
    first.tint[2].to_bits(),
  ];
  let mut bytes = [0_u8; QUAD_BYTES];
  let (places, looks) = bytes.split_at_mut(PLACE_BYTES);
  places.copy_from_slice(corners.as_flattened().as_flattened());
  looks.copy_from_slice(look.map(u32::to_le_bytes).as_flattened());
  bytes
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gpu_pipeline::CORNER_ORDER;

  /// The bytes of `batch` for an eye at `eye`.
  fn textured_bytes(batch: &TexturedBatch, eye: Vec3) -> Vec<u8> {
    let mut out = Vec::new();
    push_textured(&mut out, batch, eye);
    out
  }

  /// The word at byte `at` of `bytes`.
  fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
  }

  /// The `N` floats of `bytes` from byte `at` on.
  fn floats<const N: usize>(bytes: &[u8], at: usize) -> [f32; N] {
    std::array::from_fn(|k| f32::from_bits(word(bytes, at + 4 * k)))
  }

  /// What each vertex of the quads `bytes` comes to, as `vs_main` of
  /// `terrain.wgsl` unpacks it: its place, its texture coordinates, its
  /// tile, and its light, shade, and tint.
  type Unpacked = ([f32; 3], [f32; 2], u32, [f32; 6]);

  /// The vertices that `bytes` are drawn as.
  fn unpacked(bytes: &[u8]) -> Vec<Unpacked> {
    let (quads, rest) = bytes.as_chunks::<QUAD_BYTES>();
    assert!(rest.is_empty(), "whole quads");
    let vertex = |quad: &[u8], corner: u32| -> Unpacked {
      let corner = corner as usize;
      let uv = floats(quad, PLACE_BYTES + 8 * corner);
      (floats(quad, 12 * corner), uv, word(quad, 80), floats(quad, 84))
    };
    quads
      .iter()
      .flat_map(|quad| CORNER_ORDER.map(|corner| vertex(quad, corner)))
      .collect()
  }

  /// The vertices of the triangles of `batch` as they were written before
  /// R648, three for each triangle.
  fn vertices(batch: &TexturedBatch, eye: Vec3) -> Vec<Unpacked> {
    let mut out = Vec::new();
    for tri in batch.triangles() {
      let [red, green, blue] = tri.tint;
      let (block, sky) = (tri.block_light, tri.sky_light);
      let look = [block, sky, tri.shade, red, green, blue];
      let shimmer = if tri.shimmers { SHIMMER_BIT } else { 0 };
      for (corner, uv) in tri.corners.into_iter().zip(tri.uv) {
        out.push((from_eye(corner, eye), uv, tri.tile | shimmer, look));
      }
    }
    out
  }

  /// Four corners around a square a block wide, `x` blocks east.
  fn square(x: f64) -> [Vec3; 4] {
    [
      Vec3::new(x, 65.0, -3.0),
      Vec3::new(x + 1.0, 65.0, -3.0),
      Vec3::new(x + 1.0, 64.0, -3.5),
      Vec3::new(x, 64.0, -3.5),
    ]
  }

  #[test]
  fn r648_a_quad_is_one_instance_relative_to_the_eye() {
    let mut batch = TexturedBatch::new();
    let eye = Vec3::new(10.0, 64.0, -3.0);
    batch.push_quad(square(11.0), 4, (1.0, 2.0), 0.5, [1.0; 3]);
    let bytes = textured_bytes(&batch, eye);
    assert_eq!(bytes.len(), QUAD_BYTES);
    assert_eq!(quad_count(bytes.len()), 1);
    assert_eq!(floats::<3>(&bytes, 0), [1.0, 1.0, 0.0]);
    assert_eq!(floats::<3>(&bytes, 12), [2.0, 1.0, 0.0]);
    assert_eq!(floats::<3>(&bytes, 24), [2.0, 0.0, -0.5]);
    assert_eq!(floats::<3>(&bytes, 36), [1.0, 0.0, -0.5]);
    assert_eq!(word(&bytes, 80), 4, "the tile");
    assert_eq!(floats::<6>(&bytes, 84), [1.0, 2.0, 0.5, 1.0, 1.0, 1.0]);
  }

  #[test]
  fn r648_the_quads_are_drawn_as_the_vertices_they_were() {
    let eye = Vec3::new(3.25, 70.5, -1.0);
    let mut batch = TexturedBatch::new();
    let uv = [[0.0, 0.25], [1.0, 0.25], [1.0, 0.75], [0.0, 0.75]];
    let tint = [0.25, 0.5, 0.75];
    batch.push_quad_uv(square(1.0), uv, 9, (3.0, 15.0), 0.6, tint);
    let low = Vec3::new(0.0, 64.0, 0.0);
    let high = Vec3::new(1.0, 65.0, 1.0);
    let tiles = [1, 2, 3, 4, 5, 6];
    batch.push_cube(low, high, tiles, (0.0, 7.0), [1.0; 3]);
    let bytes = textured_bytes(&batch, eye);
    assert_eq!(quad_count(bytes.len()), 7);
    assert_eq!(unpacked(&bytes), vertices(&batch, eye));
  }

  #[test]
  fn r648_a_triangle_alone_is_a_quad_with_an_empty_half() {
    let mut pair = TexturedBatch::new();
    pair.push_quad(square(0.0), 4, (1.0, 2.0), 0.5, [1.0; 3]);
    let (first, second) = (pair.triangles()[0], pair.triangles()[1]);
    // Two halves whose look is not the same are no quad, nor are two that
    // come the other way round.
    let dark = TexturedTriangle {
      sky_light: 0.0,
      ..second
    };
    for (one, other) in [(first, dark), (second, first)] {
      let mut batch = TexturedBatch::new();
      batch.push_triangle(one);
      batch.push_triangle(other);
      let bytes = textured_bytes(&batch, Vec3::ZERO);
      assert_eq!(quad_count(bytes.len()), 2);
      let (drawn, wanted) =
        (unpacked(&bytes), vertices(&batch, Vec3::ZERO));
      for (six, three) in drawn.chunks(6).zip(wanted.chunks(3)) {
        assert_eq!(six[..3], *three, "the triangle as it was");
        assert_eq!(six[4], six[5], "the other half covers nothing");
      }
    }
  }

  #[test]
  fn r648_the_quads_of_a_second_batch_follow_the_first() {
    let mut batch = TexturedBatch::new();
    batch.push_quad(square(0.0), 4, (1.0, 2.0), 0.5, [1.0; 3]);
    let mut out = Vec::new();
    push_textured(&mut out, &batch, Vec3::ZERO);
    let first = out.clone();
    push_textured(&mut out, &batch, Vec3::ZERO);
    assert_eq!(out, first.repeat(2));
    push_textured(&mut out, &TexturedBatch::new(), Vec3::ZERO);
    assert_eq!(quad_count(out.len()), 2, "an empty batch adds nothing");
  }

  #[test]
  fn r590_the_shimmer_is_a_bit_of_the_tile_and_no_byte_more() {
    use haiku_content::{Content, ItemKind};
    use haiku_items::ItemStack;
    let content = Content::get();
    let star = ItemStack::of(ItemKind::NetherStar, 1, content);
    let mut batch = TexturedBatch::new();
    batch.push_quad([Vec3::ZERO; 4], 7, (1.0, 2.0), 0.5, [1.0; 3]);
    let plain = textured_bytes(&batch, Vec3::ZERO);
    batch.shimmer_from(0, &star, content);
    let lit = textured_bytes(&batch, Vec3::ZERO);
    assert_eq!(plain.len(), QUAD_BYTES);
    assert_eq!(plain.len(), lit.len());
    // The tile follows four corners and their texture coordinates.
    assert_eq!(word(&plain, 80), 7);
    assert_eq!(word(&lit, 80), 0x8000_0007);
    assert_eq!(plain[..80], lit[..80]);
    assert_eq!(plain[84..], lit[84..]);
  }
}
