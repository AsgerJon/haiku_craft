//! ClearFaces: where the translucent faces of a section lie, and their order
//! from the back to the front (R684).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::lod::Lod;
use crate::packed_faces::FACE_VERTICES;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The steps in which the places of the corners are kept, in one block.
/// APPROX: our own choice, a power of two, so that the sixteenths of the
/// block shapes are kept as they are. The sum of two places is the middle
/// between them in half steps.
const STEPS: i32 = 128;

/// The bits of the number of cells from the eye to a face along one axis,
/// which is 16 at the most: the cells of a section and one beside it.
const CELL_BITS: u32 = 5;

/// The bits of the way from the eye to a face along the three axes together,
/// in half steps: 18 blocks along each at the most, 13,824 half steps.
const WAY_BITS: u32 = 14;

/// The panic message for a list without an entry, a broken invariant of
/// `ClearFaces`, which has a face. Own text, R684.
const FACES_MESSAGE: &str = "a list of faces is not empty";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Of one face: its cell, and twice the place of its middle, in steps.
type Spot = ([i8; 3], [i16; 3]);

/// The places of the translucent faces of one section mesh (R684).
///
/// A blended face must be drawn after all that is seen through it. Of two
/// faces in cells of one grid the farther one is easy to tell: a line from
/// the eye goes away from the eye's cell along every axis, so the cell that
/// it meets first is not farther than the other along any of them. An order
/// by the number of cells along x, then y, then z, the most first, is
/// therefore right for every line at once, whichever way the eye looks. In
/// one cell the face whose middle lies farther along the three axes together
/// comes first: the sides through which a line leaves a block before those
/// through which it comes in.
///
/// So the order depends on the cell of the eye alone, and beside the faces
/// not even on that. Both the GPU and the CPU path ask `back_to_front`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ClearFaces {
  /// The place of each face, in the order of the mesh.
  spots: Vec<Spot>,
  /// The lowest and the highest cell that the eye is taken to be in, along
  /// each axis: one before and one behind the cells with a face. The order
  /// is the same from wherever it is beyond them.
  reach: [[i8; 3]; 2],
  /// The side of a cell in blocks: that of the groups of the level (R365).
  side: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ClearFaces {
  /// The places of the faces with the triangles `vertices`, the translucent
  /// layer of a mesh of the level `lod`. None when no order is needed: when
  /// there is no face, or all lie in one plane, as those of a calm sea do.
  ///
  /// # Panics
  ///
  /// When the layer does not hold whole faces of two triangles each.
  pub(crate) fn of(vertices: &[Vertex], lod: Lod) -> Option<ClearFaces> {
    if lies_in_one_plane(vertices) {
      return None;
    }
    let (faces, rest) = vertices.as_chunks::<FACE_VERTICES>();
    assert!(rest.is_empty(), "a mesh layer holds whole faces");
    let side = lod.group_side() as i32;
    let spots: Vec<Spot> =
      faces.iter().map(|face| spot_of(face, side)).collect();
    let cells = |k: usize| spots.iter().map(move |spot| spot.0[k]);
    let low =
      [0, 1, 2].map(|k: usize| cells(k).min().expect(FACES_MESSAGE) - 1);
    let high =
      [0, 1, 2].map(|k: usize| cells(k).max().expect(FACES_MESSAGE) + 1);
    Some(ClearFaces {
      spots,
      reach: [low, high],
      side,
    })
  }

  /// The number of the faces.
  pub(crate) fn count(&self) -> u32 {
    self.spots.len() as u32
  }

  /// The cell of an eye at `eye`, for the section whose lowest corner is at
  /// `corner`, as far as the order depends on it. It stays the same while
  /// the eye is beside the faces along an axis.
  ///
  /// # Panics
  ///
  /// When a place is not a number.
  pub(crate) fn eye_cell(&self, corner: Vec3, eye: Vec3) -> [i8; 3] {
    let from = eye - corner;
    let from = [from.x, from.y, from.z];
    let [low, high] = self.reach;
    [0, 1, 2].map(|k: usize| {
      let cell = (from[k] / f64::from(self.side)).floor();
      assert!(!cell.is_nan(), "the eye is at {eye:?}");
      cell.clamp(f64::from(low[k]), f64::from(high[k])) as i8
    })
  }

  /// The faces by their number in the mesh, from the back to the front, for
  /// an eye in the cell `eye` that `eye_cell` gave. Of two faces at one
  /// place the first of the mesh comes first.
  pub(crate) fn back_to_front(&self, eye: [i8; 3]) -> Vec<u32> {
    // Twice the middle of the eye's cell, in steps.
    let half = self.side * STEPS;
    let middle = eye.map(|cell| (2 * i32::from(cell) + 1) * half);
    let mut keys: Vec<u64> = (0_u32..)
      .zip(&self.spots)
      .map(|(face, (cell, place))| {
        let [x, y, z] =
          [0, 1, 2].map(|k: usize| u32::from(cell[k].abs_diff(eye[k])));
        let way: u32 = (0..3)
          .map(|k: usize| i32::from(place[k]).abs_diff(middle[k]))
          .sum();
        let cells = (((x << CELL_BITS) | y) << CELL_BITS) | z;
        let far = (cells << WAY_BITS) | way;
        // The farthest face has the smallest key.
        (u64::from(u32::MAX - far) << u32::BITS) | u64::from(face)
      })
      .collect();
    keys.sort_unstable();
    // The lower half of a key is the number of its face.
    keys.into_iter().map(|key| key as u32).collect()
  }
}

/// The place `along` an axis in steps.
fn steps(along: f32) -> i32 {
  (along * STEPS as f32).round() as i32
}

/// Whether all `vertices` lie in one plane across an axis, so that no face
/// lies before another one. It is so for no vertices at all.
fn lies_in_one_plane(vertices: &[Vertex]) -> bool {
  let Some(first) = vertices.first() else {
    return true;
  };
  (0..3).any(|k: usize| {
    let plane = steps(first.position[k]);
    vertices.iter().all(|v| steps(v.position[k]) == plane)
  })
}

/// The cell of side `side` that `face` belongs to, and twice its middle.
///
/// A side of a block lies in the plane between two cells, and its normal,
/// which looks out of the block, tells which of them has it.
fn spot_of(face: &[Vertex; FACE_VERTICES], side: i32) -> Spot {
  let [a, b, c, ..] = face;
  let along = |v: &Vertex, k: usize| v.position[k] - a.position[k];
  let mut cell = [0_i8; 3];
  let mut middle = [0_i16; 3];
  for k in 0..3 {
    let (u, v) = ((k + 1) % 3, (k + 2) % 3);
    let normal = along(b, u) * along(c, v) - along(b, v) * along(c, u);
    let places = face.iter().map(|vertex| steps(vertex.position[k]));
    let low = places.clone().min().expect(FACES_MESSAGE);
    let high = places.max().expect(FACES_MESSAGE);
    let inside = if normal > 0.0 { high - 1 } else { low };
    cell[k] = inside.div_euclid(side * STEPS) as i8;
    middle[k] = (low + high) as i16;
  }
  (cell, middle)
}

/// The vertices of `each` faces that look up in the plane y 4, and then of
/// as many in the plane y 9 over them, for the tests of the order.
#[cfg(test)]
pub(crate) fn two_planes(each: usize) -> Vec<Vertex> {
  let corner = |x: f32, y: f32, z: f32| Vertex {
    position: [x, y, z],
    uv: [0.0; 2],
    tile: 0,
    block_light: 0.0,
    sky_light: 15.0,
    shade: 1.0,
    tint: [1.0; 3],
    looks: None,
  };
  let mut out = Vec::new();
  for y in [4.0, 9.0] {
    for _ in 0..each {
      let around = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)]
        .map(|(x, z)| corner(x, y, z));
      out.extend([0, 1, 2, 0, 2, 3].map(|k: usize| around[k]));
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
  use crate::mesh_builder::MeshBuilder;
  use crate::section_snapshot::{SectionSnapshot, SIDE};
  use crate::texture_atlas::TextureAtlas;
  use haiku_content::{
    Biome, BlockKind, BlockStateId, Content, DyeColor, RenderLayer,
  };
  use haiku_core::{Rng, SectionPos};

  /// The snapshot of a section with nothing in it but the blocks `cells`,
  /// each at its cell of the section.
  fn snapshot_of(cells: &[([usize; 3], BlockKind)]) -> SectionSnapshot {
    let blocks = &Content::get().blocks;
    let count = SIDE * SIDE * SIDE;
    let mut states = vec![BlockStateId::AIR; count];
    for &([x, y, z], kind) in cells {
      let place = ((y + 1) * SIDE + z + 1) * SIDE + x + 1;
      states[place] = blocks.default_state(kind);
    }
    SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      1,
      states,
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    )
  }

  /// The translucent layer of the mesh of `cells` at the level `lod`.
  fn faces_of(
    atlas: &TextureAtlas,
    cells: &[([usize; 3], BlockKind)],
    lod: Lod,
  ) -> Vec<Vertex> {
    let snapshot = snapshot_of(cells);
    let mesh = MeshBuilder::new(Content::get(), atlas, &snapshot, false)
      .build_lod(lod);
    mesh.layer(RenderLayer::Translucent).to_vec()
  }

  /// Stained glass of the colour `colour`.
  fn glass(colour: DyeColor) -> BlockKind {
    BlockKind::StainedGlass(colour)
  }

  /// How far along the line from `eye` toward `way` the flat face `face` is
  /// met, or None when it is not.
  fn meets(face: &[Vertex], eye: Vec3, way: Vec3) -> Option<f64> {
    let (eye, way) = ([eye.x, eye.y, eye.z], [way.x, way.y, way.z]);
    let along =
      |k: usize| face.iter().map(move |v| f64::from(v.position[k]));
    let low = [0, 1, 2].map(|k| along(k).fold(f64::INFINITY, f64::min));
    let high =
      [0, 1, 2].map(|k| along(k).fold(f64::NEG_INFINITY, f64::max));
    let flat = (0..3)
      .find(|&k: &usize| low[k] == high[k])
      .expect("a side of a block is flat");
    let gone = (low[flat] - eye[flat]) / way[flat];
    let inside = (0..3).all(|k: usize| {
      let at = eye[k] + way[k] * gone;
      k == flat || (low[k] <= at && at <= high[k])
    });
    (gone > 0.0 && inside).then_some(gone)
  }

  #[test]
  fn r684_no_face_is_drawn_before_one_that_lies_behind_it() {
    let atlas = TextureAtlas::build(Content::get());
    let mut rng = Rng::new(684);
    let mut cells = Vec::new();
    for x in 0..16 {
      for y in 0..16 {
        for z in 0..16 {
          match rng.next_f64() {
            dice if dice < 0.1 => cells.push(([x, y, z], DyeColor::Red)),
            dice if dice < 0.2 => cells.push(([x, y, z], DyeColor::Blue)),
            _ => {}
          }
        }
      }
    }
    let cells: Vec<([usize; 3], BlockKind)> =
      cells.into_iter().map(|(at, colour)| (at, glass(colour))).collect();
    for lod in [Lod::Near, Lod::Mid, Lod::Far] {
      let vertices = faces_of(&atlas, &cells, lod);
      let faces: Vec<&[Vertex]> = vertices.chunks(FACE_VERTICES).collect();
      let clear = ClearFaces::of(&vertices, lod).expect("many planes");
      assert_eq!(clear.count() as usize, faces.len());
      let mut pairs = 0;
      // Eyes in the section, in the glass too, and round it.
      for _ in 0..24 {
        let mut place = || rng.next_f64() * 28.0 - 6.0;
        let eye = Vec3::new(place(), place(), place());
        let list = clear.back_to_front(clear.eye_cell(Vec3::ZERO, eye));
        let mut turn = vec![usize::MAX; faces.len()];
        for (at, &face) in list.iter().enumerate() {
          turn[face as usize] = at;
        }
        assert!(!turn.contains(&usize::MAX), "each face is drawn once");
        for _ in 0..24 {
          // Toward a place in the section, which most lines cross then.
          let mut place = || rng.next_f64() * 16.0;
          let way = Vec3::new(place(), place(), place()) - eye;
          let met: Vec<(f64, usize)> = faces
            .iter()
            .zip(&turn)
            .filter_map(|(face, &at)| Some((meets(face, eye, way)?, at)))
            .collect();
          for &(near, late) in &met {
            for &(far, early) in &met {
              // Two blocks that touch have both faces at one place.
              if far - near > 1e-6 {
                assert!(late > early, "{lod:?} from {eye:?} toward {way:?}");
                pairs += 1;
              }
            }
          }
        }
      }
      assert!(pairs > 500, "{pairs} pairs at {lod:?}");
    }
  }

  #[test]
  fn r684_a_calm_sea_and_an_empty_layer_need_no_order() {
    let atlas = TextureAtlas::build(Content::get());
    assert_eq!(ClearFaces::of(&[], Lod::Near), None);
    // A sea that fills the lower half shows its top, but also its sides and
    // its bottom where this section stands alone in the air.
    let mut sea = Vec::new();
    for x in 0..16 {
      for z in 0..16 {
        sea.push(([x, 7, z], BlockKind::Water));
      }
    }
    let whole = faces_of(&atlas, &sea, Lod::Near);
    assert!(ClearFaces::of(&whole, Lod::Near).is_some());
    let top: Vec<Vertex> = whole
      .chunks(FACE_VERTICES)
      .filter(|face| {
        let height = face[0].position[1];
        let level = |v: &Vertex| (v.position[1] - height).abs() < 1e-4;
        height > 7.5 && face.iter().all(level)
      })
      .flatten()
      .copied()
      .collect();
    assert_eq!(top.len(), 256 * FACE_VERTICES);
    assert_eq!(ClearFaces::of(&top, Lod::Near), None);
  }

  #[test]
  fn r684_the_order_hangs_on_the_cell_of_the_eye_alone() {
    let atlas = TextureAtlas::build(Content::get());
    let red = glass(DyeColor::Red);
    let cells = [([4, 6, 8], red), ([9, 6, 8], red)];
    let faces = faces_of(&atlas, &cells, Lod::Near);
    let clear = ClearFaces::of(&faces, Lod::Near).expect("two blocks");
    let corner = Vec3::new(160.0, -32.0, 48.0);
    let cell = |x: f64, y: f64, z: f64| {
      clear.eye_cell(corner, corner + Vec3::new(x, y, z))
    };
    assert_eq!(cell(5.25, 6.5, 8.5), [5, 6, 8]);
    assert_eq!(cell(5.75, 6.0, 8.99), [5, 6, 8], "the same cell");
    assert_eq!(cell(6.0, 6.5, 8.5), [6, 6, 8], "the next one");
    // Beyond the blocks along an axis all places are one.
    assert_eq!(cell(-300.0, 90.0, 9.5), [3, 7, 9]);
    assert_eq!(cell(3.5, 7.0, 4000.0), [3, 7, 9]);
    // The faces of the first block come after those of the second for an eye
    // to the west of both, and before them for one to the east.
    let west = clear.back_to_front(cell(0.0, 8.0, 0.0));
    let east = clear.back_to_front(cell(16.0, 8.0, 0.0));
    let of_first = |list: &[u32]| -> Vec<bool> {
      let at = |face: u32| face as usize * FACE_VERTICES;
      list.iter().map(|&face| faces[at(face)].position[0] < 6.0).collect()
    };
    let (first, second) = ([true; 6], [false; 6]);
    assert_eq!(of_first(&west), [second, first].concat());
    assert_eq!(of_first(&east), [first, second].concat());
  }

  #[test]
  fn r684_the_farthest_face_fits_the_bits_of_its_key() {
    let bits = 3 * CELL_BITS + WAY_BITS;
    assert!(bits <= u32::BITS, "{bits} bits");
    for lod in [Lod::Near, Lod::Mid, Lod::Far] {
      let side = lod.group_side() as i32;
      let cells = 16 / side;
      // From one cell before the section to its last one.
      assert!(cells < 1 << CELL_BITS);
      let middle = -side * STEPS;
      let way = 3 * (2 * 16 * STEPS - middle);
      assert!(way < 1 << WAY_BITS, "{lod:?}: {way}");
    }
  }
}
