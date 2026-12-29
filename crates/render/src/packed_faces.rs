//! PackedFaces: the faces of one section mesh in the form the GPU reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RenderLayer;
use haiku_core::Direction;

use crate::clear_faces::ClearFaces;
use crate::lod::Lod;
use crate::section_mesh::{layer_index, LAYERS};
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one packed vertex: the position and the shade in 16 bits
/// each, the texture coordinates in 16 bits each, the tile with the two
/// light levels and the side of the face in one word, and the tint in one
/// byte a channel.
pub(crate) const PACKED_VERTEX_BYTES: u64 = 20;

/// The corners of a face, each one vertex (structural, R583).
pub(crate) const FACE_CORNERS: u32 = 4;

/// The bytes of one packed face.
pub(crate) const FACE_BYTES: u64 =
  PACKED_VERTEX_BYTES * FACE_CORNERS as u64;

/// The vertices of a face in a `SectionMesh`: two triangles.
pub(crate) const FACE_VERTICES: usize = 6;

/// The steps of a packed position in one block, `POSITION_STEP` in the
/// terrain shader. APPROX: our own choice, a power of two, so that the
/// sixteenths of the block shapes are kept as they are. The height of a
/// fluid, `n / 9` of a block, moves by a 4,096th of a block at the most.
const POSITION_STEPS: f32 = 2048.0;

/// How far below the corner of its section a packed position may lie, in
/// blocks, `POSITION_LOW` in the terrain shader. With 16 bits a position
/// may lie as far past the other side: a section is 16 blocks wide, and
/// no block shape reaches 8 blocks out of its cell.
const POSITION_LOW: f32 = 8.0;

/// The steps of a packed texture coordinate in the width of a tile,
/// `UV_STEP` in the terrain shader. APPROX: our own choice, a power of
/// two. It is a 256th of a texel, and 16 bits reach from -4 to 4 tiles.
const UV_STEPS: f32 = 8192.0;

/// The largest packed shade, which stands for 1.
const SHADE_MAX: f32 = 65535.0;

/// The steps of a packed light level in one level: smooth light is the
/// mean of four whole levels, so nothing is lost.
const LIGHT_STEPS: f32 = 4.0;

/// The largest light level (Spec 13.1.3 (L5997)).
const LIGHT_MAX: f32 = 15.0;

/// The bits of the tile in its word. An atlas has fewer than 2^16 tiles
/// (`TextureId`).
const TILE_BITS: u32 = 16;

/// The bits of one light level in the word of the tile.
const LIGHT_BITS: u32 = 6;

/// The first bit of the way that a one-sided face looks, in the word of the
/// tile, over the two light levels. It takes three bits (`side_code`), and
/// the last bit of the word is spare (R683).
pub(crate) const SIDE_SHIFT: u32 = TILE_BITS + 2 * LIGHT_BITS;

/// The largest tint byte, which stands for 1.
const TINT_MAX: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The faces of one section mesh, packed for the GPU on the mesh thread
/// that built it (R583).
///
/// A face is four vertices of 20 bytes, 80 bytes in place of the 312 of
/// two triangles of plain vertices. The triangles come from the index
/// list that all sections share (`GpuSections`): corners 0, 1, 2 and 0,
/// 2, 3 of each face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PackedFaces {
  /// The vertices, face after face and layer after layer, in the order of
  /// `layer_index`.
  bytes: Vec<u8>,
  /// The faces of each layer.
  counts: [u32; LAYERS],
  /// Where the translucent faces lie, when they must be drawn in an order
  /// (R684).
  clear: Option<ClearFaces>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PackedFaces {
  /// Packs the triangles of `layers`, by `layer_index`, of a mesh of the
  /// level `lod`.
  ///
  /// # Panics
  ///
  /// When a layer does not hold whole faces of two triangles each, or a
  /// vertex has a value that its packed form does not hold.
  pub(crate) fn of(layers: [&[Vertex]; LAYERS], lod: Lod) -> PackedFaces {
    let vertices: usize = layers.iter().map(|layer| layer.len()).sum();
    let faces = vertices / FACE_VERTICES;
    let mut bytes = Vec::with_capacity(faces * FACE_BYTES as usize);
    let counts = layers.map(|layer| {
      let (faces, rest) = layer.as_chunks::<FACE_VERTICES>();
      assert!(rest.is_empty(), "a mesh layer holds whole faces");
      for face in faces {
        for corner in corners_of(face) {
          push_vertex(&mut bytes, corner);
        }
      }
      u32::try_from(faces.len()).expect("a layer has fewer than 2^32 faces")
    });
    let translucent = layers[layer_index(RenderLayer::Translucent)];
    PackedFaces {
      bytes,
      counts,
      clear: ClearFaces::of(translucent, lod),
    }
  }

  /// The packed vertices, for the vertex buffer.
  pub(crate) fn bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// The faces of each layer, by `layer_index`.
  pub(crate) fn counts(&self) -> [u32; LAYERS] {
    self.counts
  }

  /// Where the translucent faces lie, or None when any order will do (R684).
  pub(crate) fn clear(&self) -> Option<&ClearFaces> {
    self.clear.as_ref()
  }
}

/// The corners of a face of two triangles, in the order in which the
/// triangles 0, 1, 2 and 0, 2, 3 of them are the two triangles again.
///
/// The mesh builder splits every face between its corners 0 and 2, in one
/// of two orders: `[0, 1, 2, 0, 2, 3]` and, for a face that looks the
/// other way, `[0, 2, 1, 0, 3, 2]`. For the second the triangles change
/// places, which shows nothing, since they do not cover each other.
///
/// # Panics
///
/// When the two triangles do not share a side in one of the two orders.
fn corners_of(face: &[Vertex; FACE_VERTICES]) -> [&Vertex; 4] {
  let [a, b, c, d, e, f] = face;
  assert!(a == d, "both triangles of a face start at one corner");
  if e == c {
    return [a, b, c, f];
  }
  assert!(f == b, "the triangles of a face share a side");
  [a, e, b, c]
}

/// Appends `v` in the layout of `SectionIn` in the terrain shader.
///
/// # Panics
///
/// When a value does not fit its packed form.
fn push_vertex(out: &mut Vec<u8>, v: &Vertex) {
  for along in v.position {
    let steps = ((along + POSITION_LOW) * POSITION_STEPS).round();
    assert!(
      (0.0..=f32::from(u16::MAX)).contains(&steps),
      "a vertex at {:?} lies too far from its section",
      v.position
    );
    out.extend_from_slice(&(steps as u16).to_le_bytes());
  }
  assert!(
    (0.0..=1.0).contains(&v.shade),
    "a shade lies between 0 and 1, not at {}",
    v.shade
  );
  let shade = (v.shade * SHADE_MAX).round() as u16;
  out.extend_from_slice(&shade.to_le_bytes());
  for along in v.uv {
    let steps = (along * UV_STEPS).round();
    assert!(
      (f32::from(i16::MIN)..=f32::from(i16::MAX)).contains(&steps),
      "the texture coordinates {:?} lie too far from their tile",
      v.uv
    );
    out.extend_from_slice(&(steps as i16).to_le_bytes());
  }
  assert!(v.tile >> TILE_BITS == 0, "tile {} is past 2^16", v.tile);
  let block = light_steps(v.block_light) << TILE_BITS;
  let sky = light_steps(v.sky_light) << (TILE_BITS + LIGHT_BITS);
  let side = side_code(v.looks) << SIDE_SHIFT;
  out.extend_from_slice(&(v.tile | block | sky | side).to_le_bytes());
  for channel in v.tint {
    assert!(
      (0.0..=1.0).contains(&channel),
      "a tint lies between 0 and 1, not at {channel}"
    );
    out.push((channel * TINT_MAX).round() as u8);
  }
  // The fourth byte fills the word of the tint.
  out.push(0);
}

/// The light level `level` in steps of a quarter.
///
/// # Panics
///
/// When it does not lie between 0 and 15.
fn light_steps(level: f32) -> u32 {
  assert!(
    (0.0..=LIGHT_MAX).contains(&level),
    "a light level lies between 0 and 15, not at {level}"
  );
  (level * LIGHT_STEPS).round() as u32
}

/// The number of the way that a face looks, as `turned_away` in the terrain
/// shader reads it: 0 for a face that is seen from both sides, and else one
/// more than `Direction::index`. The ways down, up, north, south, west and
/// east are 1 to 6, so that the even ones look toward the positive end of
/// their axis (R683).
fn side_code(looks: Option<Direction>) -> u32 {
  looks.map_or(0, |way| way.index() as u32 + 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::camera::Camera;
  use crate::rasterizer::Rasterizer;
  use haiku_core::Vec3;

  /// A vertex at `position` with values that differ from field to field.
  fn vertex(position: [f32; 3], uv: [f32; 2]) -> Vertex {
    Vertex {
      position,
      uv,
      tile: 40_000,
      block_light: 3.25,
      sky_light: 15.0,
      shade: 0.8,
      tint: [1.0, 128.0 / 255.0, 0.0],
      looks: None,
    }
  }

  /// What the shader reads from the vertex `bytes`: the steps of
  /// `vs_section` in terrain.wgsl.
  fn unpacked(bytes: &[u8]) -> Vertex {
    let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let position =
      [0, 2, 4].map(|at| f32::from(half(at)) / 2048.0 - 8.0);
    let uv = [8, 10].map(|at| f32::from(half(at) as i16) / 8192.0);
    let word = u32::from_le_bytes([12, 13, 14, 15].map(|k| bytes[k]));
    Vertex {
      position,
      uv,
      tile: word & 0xFFFF,
      block_light: ((word >> 16) & 63) as f32 * 0.25,
      sky_light: ((word >> 22) & 63) as f32 * 0.25,
      shade: f32::from(half(6)) / 65535.0,
      tint: [16, 17, 18].map(|k| f32::from(bytes[k]) / 255.0),
      looks: match (word >> SIDE_SHIFT) as usize {
        0 => None,
        code => Some(Direction::from_index(code - 1)),
      },
    }
  }

  /// Whether the shader throws away a face with the number `side` whose
  /// plane lies at `rel` from the eye: the steps of `turned_away` in
  /// terrain.wgsl.
  fn turned_away(side: u32, rel: [f32; 3]) -> bool {
    if side == 0 {
      return false;
    }
    let along = match side {
      5.. => rel[0],
      3.. => rel[2],
      _ => rel[1],
    };
    let sign = if side & 1 == 0 { -1.0 } else { 1.0 };
    along * sign <= 0.0
  }

  #[test]
  fn r683_the_side_of_a_face_survives_the_packing() {
    let ways = Direction::ALL.map(Some);
    for looks in ways.into_iter().chain([None]) {
      let v = Vertex {
        looks,
        tile: 65_535,
        block_light: 15.0,
        ..vertex([1.0, 2.0, 3.0], [0.5, 0.25])
      };
      let mut bytes = Vec::new();
      push_vertex(&mut bytes, &v);
      let seen = unpacked(&bytes);
      assert_eq!(seen.looks, looks);
      assert_eq!(seen.tile, v.tile);
      assert_eq!((seen.block_light, seen.sky_light), (15.0, 15.0));
    }
  }

  #[test]
  fn r683_both_ways_throw_the_same_faces_away() {
    // The planes of a block at (4, 5, 6), and an eye to each side of it, in
    // its middle, and before it on two or three axes at once.
    let block = Vec3::new(4.0, 5.0, 6.0);
    for place in 0..27 {
      let step = |k: i32| f64::from(place / 3_i32.pow(k as u32) % 3 - 1);
      let from = Vec3::new(step(0), step(1), step(2)) * 3.0;
      let eye = block + Vec3::new(0.5, 0.5, 0.5) + from;
      let cam = Camera {
        eye,
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_y_degrees: 70.0,
        near: 0.05,
        far: 100.0,
      };
      let rast = Rasterizer::new(&cam, 16, 16);
      let mut shown = 0;
      for way in Direction::ALL {
        let (dx, dy, dz) = way.offset();
        let out = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
        // The middle of that side of the block.
        let p = block + Vec3::new(0.5, 0.5, 0.5) + out * 0.5;
        let rel = p - eye;
        let rel = [rel.x as f32, rel.y as f32, rel.z as f32];
        let seen = rast.sees(Some(way), p);
        assert_eq!(seen, from.dot(out) > 0.0, "{way:?} from {eye:?}");
        assert_eq!(seen, !turned_away(side_code(Some(way)), rel));
        assert!(rast.sees(None, p) && !turned_away(0, rel));
        shown += u32::from(seen);
      }
      let away = [from.x, from.y, from.z].map(|c| u32::from(c != 0.0));
      let sides: u32 = away.iter().sum();
      assert_eq!(shown, sides, "none from the inside");
    }
  }

  #[test]
  fn r583_the_grid_of_the_shapes_survives_the_packing() {
    for sixteenths in -32_i16..=288 {
      let along = f32::from(sixteenths) / 16.0;
      let part = f32::from(sixteenths % 17) / 16.0;
      let v = vertex([along, 16.0 - along, 8.0], [part, 1.0 - part]);
      let mut bytes = Vec::new();
      push_vertex(&mut bytes, &v);
      assert_eq!(bytes.len() as u64, PACKED_VERTEX_BYTES);
      let seen = unpacked(&bytes);
      assert_eq!(seen.position, v.position);
      assert_eq!(seen.uv, v.uv);
      assert_eq!(seen.tile, v.tile);
      assert_eq!(seen.tint, v.tint);
      assert_eq!(seen.looks, None);
      assert_eq!((seen.block_light, seen.sky_light), (3.25, 15.0));
      assert!((seen.shade - v.shade).abs() < 1e-5);
    }
  }

  #[test]
  fn r583_a_fluid_surface_moves_by_less_than_a_step() {
    for ninths in 0..=9_u8 {
      let height = f32::from(ninths) / 9.0;
      let v = vertex([3.0, 7.0 + height, 5.0], [0.0, 1.0 - height]);
      let mut bytes = Vec::new();
      push_vertex(&mut bytes, &v);
      let seen = unpacked(&bytes);
      let up = (seen.position[1] - v.position[1]).abs();
      assert!(up <= 0.5 / POSITION_STEPS + 1e-6, "{ninths} ninths: {up}");
      let down = (seen.uv[1] - v.uv[1]).abs();
      assert!(down <= 0.5 / UV_STEPS + 1e-6, "{ninths} ninths: {down}");
    }
  }

  #[test]
  fn r583_both_ways_to_split_a_face_keep_its_triangles() {
    let corners = [
      vertex([0.0, 1.0, 0.0], [0.0, 0.0]),
      vertex([1.0, 1.0, 0.0], [1.0, 0.0]),
      vertex([1.0, 1.0, 1.0], [1.0, 1.0]),
      vertex([0.0, 1.0, 1.0], [0.0, 1.0]),
    ];
    // The two orders of the mesh builder (`QUAD_FRONT` and `QUAD_BACK`).
    for order in [[0, 1, 2, 0, 2, 3], [0, 2, 1, 0, 3, 2]] {
      let face = order.map(|k: usize| corners[k]);
      let four = corners_of(&face);
      let first = [0, 1, 2].map(|k: usize| *four[k]);
      let second = [0, 2, 3].map(|k: usize| *four[k]);
      let (a, b) = face.split_at(3);
      let kept = first[..] == *a && second[..] == *b;
      let swapped = first[..] == *b && second[..] == *a;
      assert!(kept || swapped, "{order:?}");
    }
  }

  #[test]
  fn r583_the_layers_are_packed_one_after_the_other() {
    let face = |x: f32| {
      let far = x + 1.0;
      let corners = [
        vertex([x, 0.0, 0.0], [0.0, 0.0]),
        vertex([far, 0.0, 0.0], [1.0, 0.0]),
        vertex([far, 0.0, 1.0], [1.0, 1.0]),
        vertex([x, 0.0, 1.0], [0.0, 1.0]),
      ];
      [0, 1, 2, 0, 2, 3].map(|k: usize| corners[k])
    };
    let solid = [face(0.0), face(1.0)].concat();
    let clear = face(5.0);
    let faces = PackedFaces::of([&solid, &[], &clear], Lod::Near);
    assert_eq!(faces.counts(), [2, 0, 1]);
    assert_eq!(faces.clear(), None, "one face needs no order");
    assert_eq!(faces.bytes().len() as u64, 3 * FACE_BYTES);
    let last = unpacked(&faces.bytes()[2 * FACE_BYTES as usize..]);
    assert_eq!(last.position, [5.0, 0.0, 0.0]);
  }

  #[test]
  #[should_panic(expected = "whole faces")]
  fn r583_half_a_face_is_refused() {
    let v = vertex([0.0; 3], [0.0; 2]);
    PackedFaces::of([&[v; 9], &[], &[]], Lod::Near);
  }

  #[test]
  #[should_panic(expected = "too far from its section")]
  fn r583_a_vertex_far_outside_its_section_is_refused() {
    push_vertex(&mut Vec::new(), &vertex([0.0, 24.0, 0.0], [0.0; 2]));
  }
}
