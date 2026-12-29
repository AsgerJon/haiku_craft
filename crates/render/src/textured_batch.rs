//! TexturedBatch: textured quads and boxes for dropped items, the held
//! item, and the destroy overlay (R156).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::{Aabb, Direction, Vec3};
use haiku_items::ItemStack;

use crate::textured_triangle::TexturedTriangle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Texture coordinates of the corners of a quad, in the order they are
/// given (R156).
const QUAD_UV: [[f32; 2]; 4] =
  [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

/// Face shades of a box, in the order Up, Down, North, South, West, East:
/// top 1.0, bottom 0.5, north and south 0.8, west and east 0.6 (L6014).
const FACE_SHADE: [f32; 6] = [1.0, 0.5, 0.8, 0.8, 0.6, 0.6];

/// The corners of each face of a box, as indices into the eight corners
/// of `push_box`, in the order Up, Down, North, South, West, East. Each
/// face lists its corners around its perimeter (R156).
const FACE_CORNERS: [[usize; 4]; 6] = [
  [2, 3, 7, 6],
  [0, 1, 5, 4],
  [3, 2, 0, 1],
  [6, 7, 5, 4],
  [2, 6, 4, 0],
  [7, 3, 1, 5],
];

/// The direction of each face of a box, in the order of `FACE_CORNERS`
/// (R183).
const FACE_DIRECTIONS: [Direction; 6] = [
  Direction::Up,
  Direction::Down,
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The textured triangles of one frame, drawn over the terrain with the
/// cutout pipeline (R156).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexturedBatch {
  triangles: Vec<TexturedTriangle>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TexturedBatch {
  /// An empty batch.
  pub fn new() -> TexturedBatch {
    TexturedBatch::default()
  }

  /// Empties the batch for the next frame.
  pub fn clear(&mut self) {
    self.triangles.clear();
  }

  /// The triangles, in the order they were pushed.
  pub(crate) fn triangles(&self) -> &[TexturedTriangle] {
    &self.triangles
  }

  /// How many triangles are recorded, which `shift_since` takes as the
  /// place to start from (R603).
  pub(crate) fn mark(&self) -> usize {
    self.triangles.len()
  }

  /// Moves the triangles recorded since `mark` by `by`: from the
  /// coordinates of an End ship to those of the eye (R603).
  ///
  /// # Panics
  ///
  /// When `mark` lies past the end of the batch.
  pub(crate) fn shift_since(&mut self, mark: usize, by: Vec3) {
    let triangles = &mut self.triangles[mark..];
    if by == Vec3::ZERO {
      return;
    }
    for tri in triangles {
      tri.corners = tri.corners.map(|corner| corner + by);
    }
  }

  /// Adds the quad `corners`, given in order around its perimeter, with
  /// the atlas tile `tile`. `light` is (block, sky).
  pub(crate) fn push_quad(
    &mut self,
    corners: [Vec3; 4],
    tile: u32,
    light: (f32, f32),
    shade: f32,
    tint: [f32; 3],
  ) {
    self.push_quad_uv(corners, QUAD_UV, tile, light, shade, tint);
  }

  /// Adds the quad `corners` with the texture coordinates `uv` of each
  /// corner, in the same order.
  pub(crate) fn push_quad_uv(
    &mut self,
    corners: [Vec3; 4],
    uv: [[f32; 2]; 4],
    tile: u32,
    light: (f32, f32),
    shade: f32,
    tint: [f32; 3],
  ) {
    let [a, b, c, d] = corners;
    let (block_light, sky_light) = light;
    let mut tri = |p: [Vec3; 3], t: [[f32; 2]; 3]| {
      self.triangles.push(TexturedTriangle {
        corners: p,
        uv: t,
        tile,
        block_light,
        sky_light,
        shade,
        tint,
        shimmers: false,
      });
    };
    tri([a, b, c], [uv[0], uv[1], uv[2]]);
    tri([a, c, d], [uv[0], uv[2], uv[3]]);
  }

  /// Adds one triangle as it is, with its own tile, light, and shade.
  pub(crate) fn push_triangle(&mut self, tri: TexturedTriangle) {
    self.triangles.push(tri);
  }

  /// Lays the shimmer over the triangles from the one at `start` on, those
  /// of the item `stack`, when the item shimmers (R590).
  ///
  /// # Panics
  ///
  /// When `start` lies past the end of the batch, or the item is not
  /// registered.
  pub(crate) fn shimmer_from(
    &mut self,
    start: usize,
    stack: &ItemStack,
    c: &Content,
  ) {
    if stack.shimmers(c) {
      for tri in &mut self.triangles[start..] {
        tri.shimmers = true;
      }
    }
  }

  /// Adds the six faces of a box given by its eight corners. Corner `i`
  /// takes its x from the low side when bit 0 is clear, its y from bit 1,
  /// and its z from bit 2. `tiles` gives the tile of each face, in the
  /// order Up, Down, North, South, West, East (R156).
  pub(crate) fn push_box(
    &mut self,
    corners: [Vec3; 8],
    tiles: [u32; 6],
    light: (f32, f32),
    tint: [f32; 3],
  ) {
    for (face, indices) in FACE_CORNERS.iter().enumerate() {
      let quad = indices.map(|i| corners[i]);
      self.push_quad(quad, tiles[face], light, FACE_SHADE[face], tint);
    }
  }

  /// Adds the axis-aligned box from `min` to `max`, as `push_box` does.
  #[cfg(test)]
  pub(crate) fn push_cube(
    &mut self,
    min: Vec3,
    max: Vec3,
    tiles: [u32; 6],
    light: (f32, f32),
    tint: [f32; 3],
  ) {
    let corners = box_corners(min, max);
    self.push_box(corners, tiles, light, tint);
  }

  /// Adds the six faces of a box whose corners are `corners`, indexed as
  /// `push_box`, and whose extent in cell units is `cell`. Each corner
  /// takes the texture coordinates of its point in cell units on the
  /// face, as the mesher gives them (R183).
  pub(crate) fn push_cell_box(
    &mut self,
    corners: [Vec3; 8],
    cell: Aabb,
    tiles: [u32; 6],
    light: (f32, f32),
    tint: [f32; 3],
  ) {
    let points = box_corners(cell.min, cell.max);
    for (face, indices) in FACE_CORNERS.iter().enumerate() {
      let quad = indices.map(|i| corners[i]);
      let uv = indices.map(|i| cell_uv(FACE_DIRECTIONS[face], points[i]));
      let shade = FACE_SHADE[face];
      self.push_quad_uv(quad, uv, tiles[face], light, shade, tint);
    }
  }

  /// Adds one face of the box `cell`, which lies in cell units, with the
  /// box moved by `by`. Each corner takes the texture coordinates that `uv`
  /// gives for its point in the cell (R681). `drawn` is the box and the way
  /// its face looks.
  pub(crate) fn push_face(
    &mut self,
    drawn: (Aabb, Direction),
    by: Vec3,
    uv: impl Fn(Vec3) -> [f32; 2],
    tile: u32,
    light: (f32, f32),
    tint: [f32; 3],
  ) {
    let (cell, face) = drawn;
    let at = FACE_DIRECTIONS
      .iter()
      .position(|&way| way == face)
      .expect("a box has a face on every side");
    let points = box_corners(cell.min, cell.max);
    let quad = FACE_CORNERS[at].map(|i| points[i]);
    let corners = quad.map(|p| p + by);
    let shade = FACE_SHADE[at];
    self.push_quad_uv(corners, quad.map(uv), tile, light, shade, tint);
  }
}

/// The eight corners of the box from `min` to `max`, indexed by the bits
/// of `push_box`: bit 0 picks x, bit 1 y, and bit 2 z, with 0 for the low
/// side.
pub(crate) fn box_corners(min: Vec3, max: Vec3) -> [Vec3; 8] {
  std::array::from_fn(|i| {
    let x = if i & 1 == 0 { min.x } else { max.x };
    let y = if i & 2 == 0 { min.y } else { max.y };
    let z = if i & 4 == 0 { min.z } else { max.z };
    Vec3::new(x, y, z)
  })
}

/// The texture coordinates of point `p`, in cell units, on a face of
/// direction `face`. Up and Down take x and z; a side takes 1 minus y, and
/// x or z from the left as seen from outside. This is the rule of the
/// mesher, so a block reads the same in the world and in the hand (R183,
/// R556).
fn cell_uv(face: Direction, p: Vec3) -> [f32; 2] {
  let (x, y, z) = (p.x as f32, p.y as f32, p.z as f32);
  let [u, v] = match face {
    Direction::Up | Direction::Down => [x, z],
    Direction::North => [1.0 - x, 1.0 - y],
    Direction::South => [x, 1.0 - y],
    Direction::West => [z, 1.0 - y],
    Direction::East => [1.0 - z, 1.0 - y],
  };
  [u, v]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_box_is_twelve_triangles_with_one_tile_per_face() {
    let mut batch = TexturedBatch::new();
    let tiles = [10, 11, 12, 13, 14, 15];
    batch.push_cube(
      Vec3::ZERO,
      Vec3::new(1.0, 1.0, 1.0),
      tiles,
      (15.0, 15.0),
      [1.0; 3],
    );
    assert_eq!(batch.triangles().len(), 12);
    for (face, pair) in batch.triangles().chunks(2).enumerate() {
      assert!(pair.iter().all(|t| t.tile == tiles[face]));
      assert_eq!(pair[0].shade, FACE_SHADE[face]);
    }
  }

  #[test]
  fn a_quad_is_two_triangles_sharing_its_first_corner() {
    let mut batch = TexturedBatch::new();
    let corners = [
      Vec3::ZERO,
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
    ];
    batch.push_quad(corners, 3, (0.0, 0.0), 1.0, [1.0; 3]);
    let tris = batch.triangles();
    assert_eq!(tris.len(), 2);
    assert_eq!(tris[0].corners[0], tris[1].corners[0]);
  }

  #[test]
  fn r590_the_shimmer_lies_over_the_triangles_of_an_enchanted_item() {
    use haiku_content::{Enchantment, ItemKind, ToolKind, ToolMaterial};
    let content = Content::get();
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let plain = ItemStack::of(kind, 1, content);
    let sharp = plain
      .clone()
      .with_enchants(vec![(Enchantment::Sharpness, 1)], content);
    let mut batch = TexturedBatch::new();
    let quad = |batch: &mut TexturedBatch| {
      batch.push_quad([Vec3::ZERO; 4], 3, (0.0, 0.0), 1.0, [1.0; 3]);
    };
    quad(&mut batch);
    batch.shimmer_from(0, &plain, content);
    let start = batch.triangles().len();
    quad(&mut batch);
    batch.shimmer_from(start, &sharp, content);
    quad(&mut batch);
    let lit: Vec<bool> =
      batch.triangles().iter().map(|tri| tri.shimmers).collect();
    assert_eq!(lit, vec![false, false, true, true, false, false]);
  }

  #[test]
  fn r681_a_face_lies_on_its_side_of_the_box_and_moves_with_it() {
    let half = Vec3::new(0.5, 0.5, 0.5);
    let cell = Aabb::new(Vec3::ZERO, half);
    let by = Vec3::new(10.0, 20.0, 30.0);
    for (at, face) in FACE_DIRECTIONS.into_iter().enumerate() {
      let mut batch = TexturedBatch::new();
      let uv = |p: Vec3| [p.x as f32, p.y as f32];
      batch.push_face((cell, face), by, uv, 7, (1.0, 2.0), [1.0; 3]);
      assert_eq!(batch.triangles().len(), 2, "{face:?}");
      let (dx, dy, dz) = face.offset();
      let way = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
      let middle = cell.center() + way * 0.25 + by;
      for tri in batch.triangles() {
        assert_eq!((tri.tile, tri.shade), (7, FACE_SHADE[at]));
        for (corner, uv) in tri.corners.iter().zip(tri.uv) {
          let off = (*corner - middle).dot(way);
          assert_eq!(off, 0.0, "{face:?}: a corner off the face");
          let p = *corner - by;
          assert_eq!(uv, [p.x as f32, p.y as f32]);
        }
      }
    }
  }

  #[test]
  fn r603_a_shift_moves_only_what_follows_the_mark() {
    let mut batch = TexturedBatch::new();
    let quad = [Vec3::new(1.0, 2.0, 3.0); 4];
    batch.push_quad(quad, 3, (0.0, 0.0), 1.0, [1.0; 3]);
    let mark = batch.mark();
    batch.push_quad(quad, 3, (0.0, 0.0), 1.0, [1.0; 3]);
    batch.shift_since(mark, Vec3::new(-4_194_304.0, 6.5, 0.0));
    let first = [Vec3::new(1.0, 2.0, 3.0); 3];
    let moved = [Vec3::new(-4_194_303.0, 8.5, 3.0); 3];
    let corners: Vec<[Vec3; 3]> =
      batch.triangles().iter().map(|tri| tri.corners).collect();
    assert_eq!(corners, vec![first, first, moved, moved]);
  }

  #[test]
  fn clear_empties_the_batch() {
    let mut batch = TexturedBatch::new();
    batch.push_cube(Vec3::ZERO, Vec3::ZERO, [0; 6], (0.0, 0.0), [1.0; 3]);
    batch.clear();
    assert!(batch.triangles().is_empty());
  }

  #[test]
  fn a_slab_side_takes_the_lower_half_of_the_texture() {
    let mut batch = TexturedBatch::new();
    let cell = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0));
    let corners = box_corners(cell.min, cell.max);
    batch.push_cell_box(corners, cell, [0; 6], (15.0, 15.0), [1.0; 3]);
    // The North face is the third pair of triangles, after Up and Down.
    let north = &batch.triangles()[4..6];
    let rows: Vec<f32> = north
      .iter()
      .flat_map(|t| t.uv.iter().map(|uv| uv[1]))
      .collect();
    assert!(rows.contains(&0.5), "no edge at half height: {rows:?}");
    assert!(
      rows.iter().all(|&v| v == 0.5 || v == 1.0),
      "the side is not the lower half: {rows:?}"
    );
  }

  #[test]
  fn a_top_face_takes_its_cell_x_and_z() {
    let mut batch = TexturedBatch::new();
    let cell = Aabb::new(Vec3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 1.0, 1.0));
    let corners = box_corners(cell.min, cell.max);
    batch.push_cell_box(corners, cell, [0; 6], (15.0, 15.0), [1.0; 3]);
    let up = &batch.triangles()[0..2];
    let uvs: Vec<[f32; 2]> = up.iter().flat_map(|t| t.uv).collect();
    assert!(uvs.iter().all(|uv| uv[0] == 0.0 || uv[0] == 1.0), "{uvs:?}");
    assert!(uvs.iter().any(|uv| uv[1] == 0.5), "no z at 0.5: {uvs:?}");
    assert!(
      uvs.iter().all(|uv| uv[1] == 0.5 || uv[1] == 1.0),
      "z is not the cell position: {uvs:?}"
    );
  }
}
