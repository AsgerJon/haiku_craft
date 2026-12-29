//! The outline of the block that the player looks at (Spec 12.10.2): the
//! edges of its own shape, the one that the aim meets (R631).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockRegistry, BlockStateId, PropertyKey};
use haiku_core::{
  Aabb, Axis, BlockPos, Direction, Rgb, Vec3, GATE_SIDE, TALLY_HIGH,
  TALLY_WIDE,
};
use haiku_world::World;

use crate::flat_batch::FlatBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Each axis with the two others, in turn.
const AXES: [(usize, usize, usize); 3] = [(0, 1, 2), (1, 2, 0), (2, 0, 1)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the outline of the block at `pos` into `batch`: a carpet has a
/// flat one and a cube a whole one. It is the shape that `World::raycast`
/// asks for, so what is drawn is what is hit (the owner: "This outline box
/// should coincide with the hitbox"; R631). Nothing is drawn where the block
/// has no shape, or where it is not loaded any more.
///
/// A wing gate is one piece of nine cells, and a gate before a challenge
/// room one of twelve, so the outline goes round all of them, whichever is
/// aimed at (R632, R696).
pub(crate) fn draw_block_outline(
  batch: &mut FlatBatch,
  world: &World,
  pos: BlockPos,
  colour: Rgb,
) {
  let Some(state) = world.block(pos) else {
    return;
  };
  let blocks = &world.content().blocks;
  let shape = blocks.shape(blocks.info(state).outline);
  let corner =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let edges = match gate_shape(blocks, state) {
    Some(shape) => outline_edges(&shape),
    None => outline_edges(shape),
  };
  for (a, b) in edges {
    batch.push_line(corner + a, corner + b, colour);
  }
}

/// The shape of the whole gate of which `state` is a cell, a wing gate or
/// one before a challenge room, from the corner of that cell, or None for
/// any other block (R632, R696).
fn gate_shape(
  blocks: &BlockRegistry,
  state: BlockStateId,
) -> Option<Vec<Aabb>> {
  let value = |key: PropertyKey| blocks.value(state, key);
  // The number of the cell, the size of the gate, and whether it runs along
  // x. Both kinds are counted from the lowest row up, and in a row towards
  // the larger coordinate.
  let (cell, wide, high, along_x) = match value(PropertyKey::GateCell) {
    Some(cell) => {
      let axis = value(PropertyKey::HorizontalAxis)?;
      (cell, GATE_SIDE, GATE_SIDE, axis == 0)
    }
    None => {
      let cell = value(PropertyKey::TallyCell)?;
      let facing = value(PropertyKey::HorizontalFacing)?;
      let arena = Direction::HORIZONTAL[usize::from(facing)];
      (cell, TALLY_WIDE, TALLY_HIGH, arena.axis() == Axis::Z)
    }
  };
  let shape = blocks.shape(blocks.info(state).outline);
  // The pane of the cell is as wide and as high as the cell, so the pane of
  // the gate goes on from it by whole cells.
  let cell = i32::from(cell);
  let (before, below) = (cell % wide, cell / wide);
  let step = |across: i32, up: i32| {
    let (across, up) = (f64::from(across), f64::from(up));
    if along_x {
      Vec3::new(across, up, 0.0)
    } else {
      Vec3::new(0.0, up, across)
    }
  };
  let low = step(-before, -below);
  let last = step(wide - 1 - before, high - 1 - below);
  let grown = shape.iter().map(|b| Aabb::new(b.min + low, b.max + last));
  Some(grown.collect())
}

/// The edges of the body that `boxes` make together, each whole one once.
/// Where two boxes touch or lie in each other no line goes through the body.
fn outline_edges(boxes: &[Aabb]) -> Vec<(Vec3, Vec3)> {
  let cuts = [0, 1, 2].map(|axis| cuts_of(boxes, axis));
  // The cell `i` of an axis lies before its cut `i`, so cell 0 and the one
  // behind the last cut are outside.
  let filled = |cell: [usize; 3]| {
    let middle = |axis: usize| {
      let (at, i) = (&cuts[axis], cell[axis]);
      let inside = i > 0 && i < at.len();
      inside.then(|| (at[i - 1] + at[i]) / 2.0)
    };
    let (Some(x), Some(y), Some(z)) = (middle(0), middle(1), middle(2))
    else {
      return false;
    };
    boxes.iter().any(|b| b.contains(Vec3::new(x, y, z)))
  };
  let mut out = Vec::new();
  for (axis, u, v) in AXES {
    for i in 0..cuts[u].len() {
      for j in 0..cuts[v].len() {
        let point = |along: f64| {
          let mut p = [0.0; 3];
          p[axis] = along;
          p[u] = cuts[u][i];
          p[v] = cuts[v][j];
          Vec3::new(p[0], p[1], p[2])
        };
        // The line through the cuts `i` and `j`, piece by piece. The last
        // piece lies outside, so what has begun ends there at the latest.
        let mut begun: Option<f64> = None;
        for (k, &end) in cuts[axis].iter().enumerate() {
          let round = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
            let mut cell = [0; 3];
            cell[axis] = k + 1;
            cell[u] = i + a;
            cell[v] = j + b;
            filled(cell)
          });
          match (is_edge(round), begun) {
            (true, None) => begun = Some(end),
            (false, Some(start)) => {
              out.push((point(start), point(end)));
              begun = None;
            }
            _ => {}
          }
        }
      }
    }
  }
  out
}

/// Whether a line is an edge of a body, by the four cells round it in turn:
/// one or three of them belong to it, or two that only touch at the line.
/// Two side by side are a flat face, which has no edge.
fn is_edge(round: [bool; 4]) -> bool {
  match round.iter().filter(|&&filled| filled).count() {
    1 | 3 => true,
    2 => round[0] == round[2],
    _ => false,
  }
}

/// The places on `axis` at which one of `boxes` begins or ends, in order and
/// each once.
fn cuts_of(boxes: &[Aabb], axis: usize) -> Vec<f64> {
  let along = |p: Vec3| [p.x, p.y, p.z][axis];
  let mut out: Vec<f64> =
    boxes.iter().flat_map(|b| [along(b.min), along(b.max)]).collect();
  out.sort_by(f64::total_cmp);
  out.dedup();
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, DyeColor, RockKind};
  use haiku_core::{
    gate_cells, tally_cells, ChunkPos, DimensionHeights, Rng,
  };
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  /// The box from `lo` to `hi`, in sixteenths.
  fn pixels(lo: [i32; 3], hi: [i32; 3]) -> Aabb {
    let at = |p: [i32; 3]| {
      let [x, y, z] = p.map(|c| f64::from(c) / 16.0);
      Vec3::new(x, y, z)
    };
    Aabb::new(at(lo), at(hi))
  }

  /// The length of all edges, in sixteenths.
  fn length(edges: &[(Vec3, Vec3)]) -> f64 {
    edges.iter().map(|&(a, b)| (b - a).length() * 16.0).sum()
  }

  #[test]
  fn r631_a_cube_and_a_carpet_have_twelve_edges_of_their_own_size() {
    let cube = outline_edges(&[pixels([0, 0, 0], [16, 16, 16])]);
    assert_eq!((cube.len(), length(&cube)), (12, 192.0));
    let carpet = outline_edges(&[pixels([0, 0, 0], [16, 1, 16])]);
    assert_eq!((carpet.len(), length(&carpet)), (12, 132.0));
    assert!(carpet.iter().all(|(a, b)| a.y.max(b.y) <= 1.0 / 16.0));
  }

  #[test]
  fn r631_boxes_that_make_one_body_have_no_line_between_them() {
    let half = pixels([0, 0, 0], [16, 8, 16]);
    let upper = pixels([0, 8, 0], [16, 16, 16]);
    let cube = outline_edges(&[half, upper]);
    assert_eq!((cube.len(), length(&cube)), (12, 192.0), "two slabs");
    let twice = outline_edges(&[half, half]);
    assert_eq!(twice.len(), 12, "a box that is there twice");
    // A stair is a prism over an L, which has six corners.
    let step = pixels([0, 8, 0], [16, 16, 8]);
    let stair = outline_edges(&[half, step]);
    assert_eq!(stair.len(), 18);
    // A bar through a post: neither shows inside the other.
    let post = pixels([6, 0, 6], [10, 16, 10]);
    let bar = pixels([0, 6, 7], [16, 9, 9]);
    let crossed = outline_edges(&[post, bar]);
    let inside = |p: Vec3| {
      let sunk = |c: f64| c > 6.0 / 16.0 && c < 10.0 / 16.0;
      sunk(p.x) && sunk(p.z)
    };
    let middle = |a: Vec3, b: Vec3| (a + b) * 0.5;
    assert!(crossed.iter().all(|&(a, b)| !inside(middle(a, b))));
  }

  #[test]
  fn r631_two_boxes_that_touch_at_a_line_keep_it() {
    let low = pixels([0, 0, 0], [8, 8, 16]);
    let high = pixels([8, 8, 0], [16, 16, 16]);
    let edges = outline_edges(&[low, high]);
    let shared = |p: Vec3| p.x == 0.5 && p.y == 0.5;
    let held = edges.iter().filter(|(a, b)| shared(*a) && shared(*b));
    assert_eq!(held.count(), 1);
    assert!(outline_edges(&[]).is_empty(), "no shape, no line");
  }

  #[test]
  fn r631_the_outline_of_a_block_is_the_shape_that_is_aimed_at() {
    let c = Content::get();
    let heights = DimensionHeights::OVERWORLD;
    let mut world = World::new(5, Rng::new(5), c);
    let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
    chunk.status = ChunkStatus::Full;
    world.insert_chunk(chunk);
    let pos = BlockPos::new(3, 70, 4);
    let red = Rgb::from_hex(0xFF_00_00);
    let drawn = |world: &World| {
      let mut batch = FlatBatch::new();
      draw_block_outline(&mut batch, world, pos, red);
      let tops = batch.lines().iter().map(|l| l.a.y.max(l.b.y));
      (batch.lines().len(), tops.fold(f64::NEG_INFINITY, f64::max))
    };
    assert_eq!(drawn(&world).0, 0, "air has no outline");
    let stone = BlockKind::Rock(RockKind::Stone);
    let carpet = BlockKind::Carpet(DyeColor::Magenta);
    for (kind, top) in [(stone, 71.0), (carpet, 70.0 + 1.0 / 16.0)] {
      let state = c.blocks.default_state(kind);
      world
        .set_block(pos, state, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
      assert_eq!(drawn(&world), (12, top), "{kind:?}");
    }
  }

  #[test]
  fn r632_a_gate_has_one_outline_whichever_cell_is_aimed_at() {
    let c = Content::get();
    let heights = DimensionHeights::OVERWORLD;
    let mut world = World::new(5, Rng::new(5), c);
    let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
    chunk.status = ChunkStatus::Full;
    world.insert_chunk(chunk);
    let heart = BlockPos::new(6, 71, 6);
    let gate = c.blocks.default_state(BlockKind::WingGate);
    let red = Rgb::from_hex(0xFF_00_00);
    // The box that the lines at `pos` go round, and how many there are.
    let around = |world: &World, pos: BlockPos| {
      let mut batch = FlatBatch::new();
      draw_block_outline(&mut batch, world, pos, red);
      let ends: Vec<Vec3> =
        batch.lines().iter().flat_map(|l| [l.a, l.b]).collect();
      let span = |of: fn(&Vec3) -> f64| {
        let values = ends.iter().map(of);
        let low = values.clone().fold(f64::INFINITY, f64::min);
        (low, values.fold(f64::NEG_INFINITY, f64::max))
      };
      (batch.lines().len(), [span(|p| p.x), span(|p| p.y), span(|p| p.z)])
    };
    let (wide, thin) = ((5.0, 8.0), (6.375, 6.625));
    let tall = (70.0, 73.0);
    for (along, axis, whole) in [
      (Axis::X, 0, [wide, tall, thin]),
      (Axis::Z, 1, [thin, tall, wide]),
    ] {
      let key = PropertyKey::HorizontalAxis;
      let shut = c.blocks.with_value(gate, key, axis);
      let cells = gate_cells(heart, along);
      for (cell, at) in (0..9).zip(cells) {
        let state = c.blocks.with_value(shut, PropertyKey::GateCell, cell);
        world
          .set_block(at, state, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
        assert_eq!(around(&world, at), (12, whole), "{along:?}, {cell}");
        let open = c.blocks.with_value(state, PropertyKey::Open, 1);
        world
          .set_block(at, open, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
        assert_eq!(around(&world, at).0, 0, "open it has none");
      }
    }
  }

  #[test]
  fn r696_a_gate_before_a_challenge_room_has_one_outline() {
    let c = Content::get();
    let heights = DimensionHeights::OVERWORLD;
    let foot = BlockPos::new(6, 70, 6);
    let gate = c.blocks.default_state(BlockKind::TallyGate);
    let red = Rgb::from_hex(0xFF_00_00);
    for (facing, arena) in (0_u8..).zip(Direction::HORIZONTAL) {
      let mut world = World::new(5, Rng::new(5), c);
      let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
      chunk.status = ChunkStatus::Full;
      world.insert_chunk(chunk);
      let key = PropertyKey::HorizontalFacing;
      let shut = c.blocks.with_value(gate, key, facing);
      let (wide, thin) = ((5.0, 8.0), (6.25, 6.75));
      let (x, z) = if arena.axis() == Axis::Z {
        (wide, thin)
      } else {
        (thin, wide)
      };
      let mut met = 0;
      for (cell, at) in (0_u8..).zip(tally_cells(foot, arena)) {
        let state = c.blocks.with_value(shut, PropertyKey::TallyCell, cell);
        world
          .set_block(at, state, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
        let mut batch = FlatBatch::new();
        draw_block_outline(&mut batch, &world, at, red);
        assert_eq!(batch.lines().len(), 12, "{arena:?}, {cell}");
        for end in batch.lines().iter().flat_map(|line| [line.a, line.b]) {
          let on = |of: f64, ends: (f64, f64)| of == ends.0 || of == ends.1;
          let corner =
            on(end.x, x) && on(end.y, (70.0, 74.0)) && on(end.z, z);
          assert!(corner, "{arena:?}, {cell}: {end:?}");
          met += 1;
        }
        let open = c.blocks.with_value(state, PropertyKey::Open, 1);
        world
          .set_block(at, open, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
        let mut batch = FlatBatch::new();
        draw_block_outline(&mut batch, &world, at, red);
        assert!(batch.lines().is_empty(), "open it has none");
      }
      assert_eq!(met, 12 * 24, "{arena:?}");
    }
  }
}
