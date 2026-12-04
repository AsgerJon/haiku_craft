//! Cell recipes of the bridge family of a fortress, and its stub.
//!
//! A recipe paints one piece in its local frame (Nether Fortress spec 5).
//! The x axis runs from the Left face at x = 0 to the Right face at
//! x = W - 1. The z axis runs from the entrance at z = 0 to the Ahead face
//! at z = L - 1. The y axis runs up from the box bottom at y = 0, and the
//! floor level F is the walkable y at the entrance. `bridge_fills` maps
//! every box to the normalised world offsets of the piece with
//! `Facing::map_box`.
//!
//! Shapes follow spec 7.2 where that section fixes them, and are APPROX
//! elsewhere.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};

use crate::fortress_frame::Facing;
use crate::fortress_kind::FortressKind;
use crate::layout_fill::LayoutFill;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell of an empty cell inside a box (Nether Fortress spec 7.3).
const AIR: PlannedCell = PlannedCell::block(BlockKind::Air);

/// The cell of a nether brick, for floors, walls, roofs, steps and
/// decks (spec 7.1).
const BRICKS: PlannedCell =
  PlannedCell::block(BlockKind::Rock(RockKind::NetherBricks));

/// The cell of a nether brick fence pane (spec 7.1). APPROX: the pane
/// keeps the default state of the wall block.
const FENCE: PlannedCell =
  PlannedCell::block(BlockKind::RockWall(RockKind::NetherBricks));

/// The lava source of the well room (spec 8.4).
const LAVA: PlannedCell = PlannedCell::block(BlockKind::Lava);

/// The blaze spawner of a blaze platform (spec 8.1). APPROX: the mob type
/// is not set here.
const SPAWNER: PlannedCell = PlannedCell::block(BlockKind::Spawner);

/// The shortest row of a stub, in cells. APPROX: spec 5.3 gives the
/// longest row only.
const STUB_ROW_MIN: i32 = 1;

/// The longest row of a stub, in cells (spec 5.3).
const STUB_ROW_MAX: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sink for one block fill of a piece. It receives the inclusive local
/// box that the fill covers, and the cell that every cell of the box takes.
type Put<'a> = dyn FnMut([i32; 3], [i32; 3], PlannedCell) + 'a;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block fills of a bridge family kind, or of the stub, as normalised
/// world offsets from the piece's minimum corner.
///
/// The first fill clears the whole box to air, and later fills overwrite
/// earlier ones. The box of a stub is 5 wide and 10 high, and as long as
/// its longest row (APPROX: the spec gives the rows, not the box).
///
/// # Panics
///
/// When `kind` is not a bridge family kind or the stub, or when a row of a
/// stub lies outside 1 to 8 cells.
pub(crate) fn bridge_fills(
  kind: FortressKind,
  facing: Facing,
  rows: [i32; 5],
) -> Vec<LayoutFill> {
  let size = piece_size(kind, rows);
  let mut fills = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut fills, size, facing, lo, hi, cell);
  };
  put([0, 0, 0], [size[0] - 1, size[1] - 1, size[2] - 1], AIR);
  match kind {
    FortressKind::PlainCrossing => plain_crossing(&mut put),
    FortressKind::BridgeSpan => bridge_span(&mut put),
    FortressKind::FencedCrossing => fenced_crossing(&mut put),
    FortressKind::StairTower => stair_tower(&mut put),
    FortressKind::BlazePlatform => blaze_platform(&mut put),
    FortressKind::WellRoom => well_room(&mut put),
    FortressKind::Stub => stub(&mut put, rows),
    other => panic!("{other:?} is not a bridge family kind or the stub"),
  }
  fills
}

/// The size `[W, H, L]` of a piece of `kind` drawn with `rows`. The length
/// of a stub is its longest row (APPROX).
fn piece_size(kind: FortressKind, rows: [i32; 5]) -> [i32; 3] {
  match kind {
    FortressKind::Stub => {
      let [width, height, _] = FortressKind::Stub.size();
      [width, height, stub_length(rows)]
    }
    other => other.size(),
  }
}

/// The length of a stub with `rows`, which is the length of its longest
/// row.
///
/// # Panics
///
/// When a row lies outside `STUB_ROW_MIN` to `STUB_ROW_MAX`.
fn stub_length(rows: [i32; 5]) -> i32 {
  for row in rows {
    assert!(
      (STUB_ROW_MIN..=STUB_ROW_MAX).contains(&row),
      "stub row {row} lies outside {STUB_ROW_MIN} to {STUB_ROW_MAX}"
    );
  }
  rows.into_iter().max().expect("a stub has five rows")
}

/// Appends to `fills` one block fill over the local box from `lo` to `hi`
/// of a piece of `size` that faces `facing`. The fill holds the normalised
/// world box, from `Facing::map_box`.
///
/// # Panics
///
/// When the box is inverted or leaves `size`, as `Facing::map_box` checks.
fn push_block(
  fills: &mut Vec<LayoutFill>,
  size: [i32; 3],
  facing: Facing,
  lo: [i32; 3],
  hi: [i32; 3],
  cell: PlannedCell,
) {
  let (low, high) = facing.map_box(size, lo, hi);
  fills.push(LayoutFill::Block {
    lo: low,
    hi: high,
    cell,
  });
}

/// The plain crossing: two bridges of one deck, crossing at right angles
/// and open to the sky (spec 5.1). Arm A runs along z, and arm B along x.
///
/// The arm ends are open, so the walkway reaches every face: the entrance
/// and the three exits. APPROX: no supports (spec 7.4 names spans only).
fn plain_crossing(put: &mut Put<'_>) {
  // Deck of both arms, 2 thick at y 5 to 6 (spec 7.2).
  put([7, 5, 0], [11, 6, 18], BRICKS);
  put([0, 5, 7], [18, 6, 11], BRICKS);
  // Side walls, 1 high at y 7, along the outer cells of each arm.
  put([7, 7, 0], [7, 7, 6], BRICKS);
  put([11, 7, 0], [11, 7, 6], BRICKS);
  put([7, 7, 12], [7, 7, 18], BRICKS);
  put([11, 7, 12], [11, 7, 18], BRICKS);
  put([0, 7, 7], [6, 7, 7], BRICKS);
  put([12, 7, 7], [18, 7, 7], BRICKS);
  put([0, 7, 11], [6, 7, 11], BRICKS);
  put([12, 7, 11], [18, 7, 11], BRICKS);
  // The walkways at y 7 to 9 and the foundation at y 0 to 4 stay air.
}

/// The bridge span: a straight open bridge with low side walls, 5 wide
/// (spec 5.1 and 7.2). It exits Ahead.
///
/// APPROX: the two end strips are solid down to the box bottom, so that
/// the supports under the ends join the deck (spec 7.4).
///
/// APPROX: the gate frame at the entrance (spec 7.1). Fence posts stand on
/// the two side walls at z 0, from y 7 to 9, and a fence bar lies across
/// the top at y 9. The entrance opening is then x 1 to 3 at y 7 to 8, so
/// the bar takes the top row of the cleared walkway there (spec 7.2).
fn bridge_span(put: &mut Put<'_>) {
  // Deck, 2 thick at y 5 to 6.
  put([0, 5, 0], [4, 6, 18], BRICKS);
  // Low side walls, 1 high at y 7.
  put([0, 7, 0], [0, 7, 18], BRICKS);
  put([4, 7, 0], [4, 7, 18], BRICKS);
  // Solid end strips under the deck, 3 deep at each end.
  put([0, 0, 0], [4, 4, 2], BRICKS);
  put([0, 0, 16], [4, 4, 18], BRICKS);
  // Entrance gate frame: fence posts on the side walls at z 0, and a bar
  // across the top at y 9. The walkway at x 1 to 3, y 7 to 9, stays air
  // except for the bar at the entrance.
  put([0, 7, 0], [0, 9, 0], FENCE);
  put([4, 7, 0], [4, 9, 0], FENCE);
  put([1, 9, 0], [3, 9, 0], FENCE);
}

/// The fenced crossing: a small four-way crossing under brick arches, with
/// fence panes between them (spec 5.1). Its exits are Ahead, Left and
/// Right, and the walkways at y 5 to 7 stay air.
///
/// APPROX: the deck, posts, arches and pane positions. Spec 5.1 gives the
/// features only.
fn fenced_crossing(put: &mut Put<'_>) {
  // Deck of arm A (along z) and arm B (along x), at y 3 to 4.
  put([2, 3, 0], [4, 4, 6], BRICKS);
  put([0, 3, 2], [6, 4, 4], BRICKS);
  // Corner posts at y 3 to 8, outside both arms.
  for x in [1, 5] {
    for z in [1, 5] {
      put([x, 3, z], [x, 8, z], BRICKS);
    }
  }
  // Arches at y 8 over the two ends of each arm.
  put([2, 8, 0], [4, 8, 0], BRICKS);
  put([2, 8, 6], [4, 8, 6], BRICKS);
  put([0, 8, 2], [0, 8, 4], BRICKS);
  put([6, 8, 2], [6, 8, 4], BRICKS);
  // Fence panes at y 5 to 6 beside the arch ends, outside the walkways.
  put([1, 5, 0], [1, 6, 0], FENCE);
  put([5, 5, 0], [5, 6, 0], FENCE);
  put([1, 5, 6], [1, 6, 6], FENCE);
  put([5, 5, 6], [5, 6, 6], FENCE);
  put([0, 5, 1], [0, 6, 1], FENCE);
  put([6, 5, 1], [6, 6, 1], FENCE);
  put([0, 5, 5], [0, 6, 5], FENCE);
  put([6, 5, 5], [6, 6, 5], FENCE);
}

/// The stair tower: a small brick room with one exit to the Left, and six
/// full-brick steps that climb from the entrance to a landing (spec 5.1).
///
/// The entrance floor is walkable at F = 1. The step tops run 1, 2, 3, 4,
/// 5 and 6, and the landing at x = 1, z = 3 tops at 6, so the exit at
/// x = 0 is walkable at 7 (dy 6). APPROX: the step cells, the landing and
/// the exit side (spec 5.1 says only "to the side").
fn stair_tower(put: &mut Put<'_>) {
  // Floor, walls and roof of bricks around the room.
  put([0, 0, 0], [6, 0, 6], BRICKS);
  put([0, 1, 0], [0, 10, 6], BRICKS);
  put([6, 1, 0], [6, 10, 6], BRICKS);
  put([1, 1, 0], [5, 10, 0], BRICKS);
  put([1, 1, 6], [5, 10, 6], BRICKS);
  put([0, 10, 0], [6, 10, 6], BRICKS);
  // Steps: each column is solid up to its top. The path runs from the
  // entrance cell (3, 1) to the cell (1, 4), one top higher each time.
  put([3, 0, 1], [3, 1, 1], BRICKS);
  put([3, 0, 2], [3, 2, 2], BRICKS);
  put([2, 0, 2], [2, 3, 2], BRICKS);
  put([2, 0, 3], [2, 4, 3], BRICKS);
  put([2, 0, 4], [2, 5, 4], BRICKS);
  put([1, 0, 4], [1, 6, 4], BRICKS);
  // The landing beside the Left wall, at the same top as the last step.
  put([1, 0, 3], [1, 6, 3], BRICKS);
  // Entrance opening, centred on z = 0, at y 1 to 3.
  put([2, 1, 0], [4, 3, 0], AIR);
  // Exit opening on the Left face, centred on z = 3, at y 7 to 9.
  put([0, 7, 2], [0, 9, 4], AIR);
}

/// The blaze platform: three full-brick steps up to a fenced platform with
/// one blaze spawner at its centre (spec 5.1 and 8.1). It has no exits.
///
/// The entrance floor is walkable at F = 1, so the floor bricks lie at
/// y 0. The steps top at y 1, 2 and 3, and the platform at y 3.
/// APPROX: the floor level 1, the fence positions, and the spawner at
/// (3, 4, 6), which the spec places at the centre only.
fn blaze_platform(put: &mut Put<'_>) {
  // Floor bricks under the whole footprint.
  put([0, 0, 0], [6, 0, 8], BRICKS);
  // Three full-brick steps across the width, one brick higher each.
  put([0, 0, 2], [6, 1, 2], BRICKS);
  put([0, 0, 3], [6, 2, 3], BRICKS);
  put([0, 0, 4], [6, 3, 4], BRICKS);
  // Platform at z 5 to 8, top at y 3 (walkable 4).
  put([0, 0, 5], [6, 3, 8], BRICKS);
  // Fence panes at y 4 to 5 on the edge of the platform.
  put([0, 4, 5], [0, 5, 8], FENCE);
  put([6, 4, 5], [6, 5, 8], FENCE);
  put([1, 4, 8], [5, 5, 8], FENCE);
  // One spawner on the centre cell of the platform.
  put([3, 4, 6], [3, 4, 6], SPAWNER);
}

/// The well room: a roofed hall with fenced windows and one lava source in
/// a well at its centre (spec 5.1 and 8.4). It exits Ahead, into the
/// corridor family, through an opening centred on z = 12.
///
/// The floor is walkable at F = 1. APPROX: the ring around the well and
/// the window positions. The spec gives the features only.
fn well_room(put: &mut Put<'_>) {
  // Floor bricks under the whole footprint.
  put([0, 0, 0], [12, 0, 12], BRICKS);
  // Outer walls at y 1 to 12, and the roof at y 13.
  put([0, 1, 0], [0, 12, 12], BRICKS);
  put([12, 1, 0], [12, 12, 12], BRICKS);
  put([1, 1, 0], [11, 12, 0], BRICKS);
  put([1, 1, 12], [11, 12, 12], BRICKS);
  put([0, 13, 0], [12, 13, 12], BRICKS);
  // The well: a ring of bricks at y 1 around one lava cell at the centre.
  put([5, 1, 5], [7, 1, 5], BRICKS);
  put([5, 1, 7], [7, 1, 7], BRICKS);
  put([5, 1, 6], [5, 1, 6], BRICKS);
  put([7, 1, 6], [7, 1, 6], BRICKS);
  put([6, 1, 6], [6, 1, 6], LAVA);
  // Fenced windows at y 5 to 6: one on each x wall at z = 6, and two on
  // each z wall at x = 2 and x = 10.
  put([0, 5, 6], [0, 6, 6], FENCE);
  put([12, 5, 6], [12, 6, 6], FENCE);
  put([2, 5, 0], [2, 6, 0], FENCE);
  put([10, 5, 0], [10, 6, 0], FENCE);
  put([2, 5, 12], [2, 6, 12], FENCE);
  put([10, 5, 12], [10, 6, 12], FENCE);
  // Entrance and exit openings, centred on z = 0 and z = 12, at y 1 to 3.
  put([5, 1, 0], [7, 3, 0], AIR);
  put([5, 1, 12], [7, 3, 12], AIR);
}

/// The stub: a bridge that breaks off. Each of its five rows of bricks
/// runs along z and ends at its own length, which gives a ragged edge
/// (spec 5.3). The rows are the lengths given in `rows`, one per x cell.
///
/// APPROX: the rows run along z, and the walls on the two outer rows end
/// with their rows. The stub has no supports and no exit.
fn stub(put: &mut Put<'_>, rows: [i32; 5]) {
  // Deck, 2 thick at y 5 to 6, each row to its own length.
  for (x, &len) in rows.iter().enumerate() {
    let x = x as i32;
    put([x, 5, 0], [x, 6, len - 1], BRICKS);
  }
  // Side walls, 1 high at y 7, on the outer rows to their lengths.
  put([0, 7, 0], [0, 7, rows[0] - 1], BRICKS);
  put([4, 7, 0], [4, 7, rows[4] - 1], BRICKS);
  // The walkway at y 7 to 9 and the entrance centred on z = 0 stay air.
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::bridge_fills;
  use crate::fortress_frame::{Facing, Side};
  use crate::fortress_kind::{FortressKind, BRIDGE_ORDER};
  use crate::layout_fill::LayoutFill;
  use crate::planned_cell::PlannedCell;
  use haiku_content::{BlockKind, RockKind};

  /// The brick cell of the tests.
  const BRICK: BlockKind = BlockKind::Rock(RockKind::NetherBricks);

  /// The empty cell of the tests.
  const AIR: BlockKind = BlockKind::Air;

  /// The nether brick fence cell of the tests (spec 7.1).
  const FENCE: BlockKind = BlockKind::RockWall(RockKind::NetherBricks);

  /// The boxes of the gate frame at the entrance of the bridge span, as
  /// local corners `(lo, hi)`: the two posts, then the bar.
  const SPAN_GATE: [([i32; 3], [i32; 3]); 3] = [
    ([0, 7, 0], [0, 9, 0]),
    ([4, 7, 0], [4, 9, 0]),
    ([1, 9, 0], [3, 9, 0]),
  ];

  /// The rows of the stub in the tests, one per x cell. The longest is 8.
  const ROWS: [i32; 5] = [3, 8, 1, 5, 2];

  /// Every bridge family kind and the stub.
  fn every_kind() -> Vec<FortressKind> {
    let mut kinds = BRIDGE_ORDER.to_vec();
    kinds.push(FortressKind::Stub);
    kinds
  }

  /// Every facing, in the order north, south, east, west.
  fn every_facing() -> [Facing; 4] {
    [Facing::North, Facing::South, Facing::East, Facing::West]
  }

  /// The local size of a piece of `kind` drawn with `ROWS`.
  fn size_of(kind: FortressKind) -> [i32; 3] {
    match kind {
      FortressKind::Stub => {
        let longest = ROWS.iter().copied().max().expect("five rows");
        [5, 10, longest]
      }
      other => other.size(),
    }
  }

  /// The index of the world cell `p` in a box of `dims`.
  fn index(dims: [i32; 3], p: [i32; 3]) -> usize {
    ((p[0] * dims[1] + p[1]) * dims[2] + p[2]) as usize
  }

  /// The world cells of `kind` facing `facing`, painted in order from the
  /// fills of `bridge_fills`.
  fn render(kind: FortressKind, facing: Facing) -> Vec<BlockKind> {
    let dims = facing.world_size(size_of(kind));
    let count = (dims[0] * dims[1] * dims[2]) as usize;
    let mut cells = vec![BlockKind::Air; count];
    for fill in bridge_fills(kind, facing, ROWS) {
      let (lo, hi, cell) = block_of(fill);
      for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
          for z in lo[2]..=hi[2] {
            cells[index(dims, [x, y, z])] = cell.kind;
          }
        }
      }
    }
    cells
  }

  /// The corners and the block of a block fill. A support fill panics.
  fn block_of(fill: LayoutFill) -> ([i32; 3], [i32; 3], PlannedCell) {
    match fill {
      LayoutFill::Block { lo, hi, cell } => (lo, hi, cell),
      LayoutFill::Support { .. } => panic!("expected a block fill"),
    }
  }

  /// The block at the local cell `p` of a piece of `kind` facing `facing`,
  /// read from its rendered world `cells`.
  fn at(
    cells: &[BlockKind],
    kind: FortressKind,
    facing: Facing,
    p: [i32; 3],
  ) -> BlockKind {
    let size = size_of(kind);
    let world = facing.map_cell(size, p[0], p[1], p[2]);
    cells[index(facing.world_size(size), world)]
  }

  /// The height of the highest brick at local `(x, z)` below `ceiling`, or
  /// -1 if none.
  fn top_below(
    cells: &[BlockKind],
    kind: FortressKind,
    facing: Facing,
    x: i32,
    z: i32,
    ceiling: i32,
  ) -> i32 {
    (0..ceiling)
      .rev()
      .find(|&y| at(cells, kind, facing, [x, y, z]) == BRICK)
      .unwrap_or(-1)
  }

  /// The height of the highest brick at local `(x, z)`, or -1 if none.
  fn top_of(
    cells: &[BlockKind],
    kind: FortressKind,
    facing: Facing,
    x: i32,
    z: i32,
  ) -> i32 {
    top_below(cells, kind, facing, x, z, size_of(kind)[1])
  }

  /// Asserts that every local cell of the box from `lo` to `hi` holds
  /// `want`.
  fn assert_all(
    cells: &[BlockKind],
    kind: FortressKind,
    facing: Facing,
    lo: [i32; 3],
    hi: [i32; 3],
    want: BlockKind,
  ) {
    for x in lo[0]..=hi[0] {
      for y in lo[1]..=hi[1] {
        for z in lo[2]..=hi[2] {
          let got = at(cells, kind, facing, [x, y, z]);
          assert_eq!(got, want, "{kind:?} {facing:?} at ({x}, {y}, {z})");
        }
      }
    }
  }

  /// The local face cell of an exit on `side` at `level`, and the unit
  /// step from that cell into the piece.
  fn face_cell(
    size: [i32; 3],
    side: Side,
    level: i32,
  ) -> ([i32; 3], [i32; 3]) {
    let [w, _, l] = size;
    match side {
      Side::Ahead => ([(w - 1) / 2, level, l - 1], [0, 0, -1]),
      Side::Left => ([0, level, (l - 1) / 2], [1, 0, 0]),
      Side::Right => ([w - 1, level, (l - 1) / 2], [-1, 0, 0]),
    }
  }

  #[test]
  fn s5_every_fill_lies_inside_the_world_box_of_its_piece() {
    for kind in every_kind() {
      for facing in every_facing() {
        let dims = facing.world_size(size_of(kind));
        for fill in bridge_fills(kind, facing, ROWS) {
          let (lo, hi, _) = block_of(fill);
          for a in 0..3 {
            assert!(lo[a] >= 0, "{kind:?} {facing:?} low on axis {a}");
            assert!(hi[a] < dims[a], "{kind:?} {facing:?} high on {a}");
          }
        }
      }
    }
  }

  #[test]
  fn s5_the_first_fill_clears_the_whole_box_to_air() {
    for kind in every_kind() {
      for facing in every_facing() {
        let dims = facing.world_size(size_of(kind));
        let first = bridge_fills(kind, facing, ROWS)[0];
        let (lo, hi, cell) = block_of(first);
        assert_eq!(lo, [0, 0, 0], "{kind:?} {facing:?}");
        assert_eq!(hi, [dims[0] - 1, dims[1] - 1, dims[2] - 1]);
        assert_eq!(cell.kind, BlockKind::Air, "{kind:?} {facing:?}");
      }
    }
  }

  #[test]
  fn s5_the_stub_is_as_long_as_its_longest_row() {
    let rows = [1, 2, 3, 4, 5];
    for facing in every_facing() {
      let axis = match facing {
        Facing::East | Facing::West => 0,
        Facing::North | Facing::South => 2,
      };
      let (_, hi, _) = block_of(bridge_fills(
        FortressKind::Stub,
        facing,
        rows,
      )[0]);
      assert_eq!(hi[axis], 4, "{facing:?} length axis");
      assert_eq!(hi[1], 9, "{facing:?} height");
    }
  }

  #[test]
  fn s5_the_plain_crossing_walkways_and_foundation_are_air() {
    let kind = FortressKind::PlainCrossing;
    for facing in every_facing() {
      let cells = render(kind, facing);
      assert_all(&cells, kind, facing, [8, 7, 0], [10, 9, 18], AIR);
      assert_all(&cells, kind, facing, [0, 7, 8], [18, 9, 10], AIR);
      assert_all(&cells, kind, facing, [0, 0, 0], [18, 4, 18], AIR);
    }
  }

  #[test]
  fn s5_the_bridge_span_has_a_deck_walls_and_end_strips() {
    let kind = FortressKind::BridgeSpan;
    for facing in every_facing() {
      let cells = render(kind, facing);
      assert_all(&cells, kind, facing, [0, 5, 0], [4, 6, 18], BRICK);
      assert_all(&cells, kind, facing, [0, 7, 1], [0, 7, 18], BRICK);
      assert_all(&cells, kind, facing, [4, 7, 1], [4, 7, 18], BRICK);
      assert_all(&cells, kind, facing, [1, 7, 1], [3, 9, 18], AIR);
      assert_all(&cells, kind, facing, [0, 0, 0], [4, 4, 2], BRICK);
      assert_all(&cells, kind, facing, [0, 0, 16], [4, 4, 18], BRICK);
      assert_all(&cells, kind, facing, [0, 0, 3], [4, 4, 15], AIR);
    }
  }

  #[test]
  fn s7_1_the_bridge_span_gate_frames_its_entrance() {
    let kind = FortressKind::BridgeSpan;
    let size = size_of(kind);
    for facing in every_facing() {
      let cells = render(kind, facing);
      for (lo, hi) in SPAN_GATE {
        for a in 0..3 {
          assert!(0 <= lo[a] && hi[a] < size[a], "{facing:?} axis {a}");
        }
        assert_all(&cells, kind, facing, lo, hi, FENCE);
      }
      assert_all(&cells, kind, facing, [1, 7, 0], [3, 8, 0], AIR);
    }
  }

  #[test]
  fn s5_the_fenced_crossing_walkways_are_air() {
    let kind = FortressKind::FencedCrossing;
    for facing in every_facing() {
      let cells = render(kind, facing);
      assert_all(&cells, kind, facing, [2, 5, 0], [4, 7, 6], AIR);
      assert_all(&cells, kind, facing, [0, 5, 2], [6, 7, 4], AIR);
    }
  }

  #[test]
  fn s5_the_stair_tower_climbs_six_steps_to_its_landing() {
    // The roof lies at y 10 over the whole room, so the steps are read
    // below it.
    const ROOF: i32 = 10;
    let kind = FortressKind::StairTower;
    let path = [(3, 1), (3, 2), (2, 2), (2, 3), (2, 4), (1, 4), (1, 3)];
    let tops = [1, 2, 3, 4, 5, 6, 6];
    for facing in every_facing() {
      let cells = render(kind, facing);
      for (&(x, z), &top) in path.iter().zip(tops.iter()) {
        let got = top_below(&cells, kind, facing, x, z, ROOF);
        assert_eq!(got, top, "{facing:?} at ({x}, {z})");
      }
      assert_all(&cells, kind, facing, [1, 7, 1], [5, 9, 5], AIR);
    }
  }

  #[test]
  fn s5_the_blaze_platform_steps_and_platform_tops() {
    let kind = FortressKind::BlazePlatform;
    for facing in every_facing() {
      let cells = render(kind, facing);
      assert_all(&cells, kind, facing, [0, 1, 0], [6, 3, 1], AIR);
      for x in 0..=6 {
        assert_eq!(top_of(&cells, kind, facing, x, 2), 1, "{facing:?}");
        assert_eq!(top_of(&cells, kind, facing, x, 3), 2, "{facing:?}");
        assert_eq!(top_of(&cells, kind, facing, x, 4), 3, "{facing:?}");
        assert_eq!(top_of(&cells, kind, facing, x, 8), 3, "{facing:?}");
      }
    }
  }

  #[test]
  fn s5_the_well_room_hall_is_air_inside_its_walls() {
    let kind = FortressKind::WellRoom;
    for facing in every_facing() {
      let cells = render(kind, facing);
      assert_all(&cells, kind, facing, [1, 2, 1], [11, 12, 11], AIR);
    }
  }

  #[test]
  fn s5_one_spawner_sits_at_the_centre_of_a_blaze_platform() {
    let blaze = FortressKind::BlazePlatform;
    for facing in every_facing() {
      let cells = render(blaze, facing);
      let count = cells.iter().filter(|&&k| k == BlockKind::Spawner).count();
      assert_eq!(count, 1, "{facing:?}");
      let centre = at(&cells, blaze, facing, [3, 4, 6]);
      assert_eq!(centre, BlockKind::Spawner, "{facing:?}");
    }
    // Only the blaze platform holds a spawner among the bridge pieces.
    for kind in every_kind() {
      if kind == FortressKind::BlazePlatform {
        continue;
      }
      for facing in every_facing() {
        let cells = render(kind, facing);
        let spawners = cells.iter().filter(|&&k| k == BlockKind::Spawner);
        assert_eq!(spawners.count(), 0, "{kind:?} {facing:?}");
      }
    }
  }

  #[test]
  fn s8_4_the_well_room_holds_exactly_one_lava_cell_in_its_well() {
    for facing in every_facing() {
      let cells = render(FortressKind::WellRoom, facing);
      let lava = cells.iter().filter(|&&k| k == BlockKind::Lava).count();
      assert_eq!(lava, 1, "{facing:?}");
      let centre = at(&cells, FortressKind::WellRoom, facing, [6, 1, 6]);
      assert_eq!(centre, BlockKind::Lava, "{facing:?}");
      for x in 5..=7 {
        for z in 5..=7 {
          if (x, z) == (6, 6) {
            continue;
          }
          let ring = at(&cells, FortressKind::WellRoom, facing, [x, 1, z]);
          assert_eq!(ring, BRICK, "{facing:?} ring at ({x}, {z})");
        }
      }
    }
    for kind in every_kind() {
      if kind == FortressKind::WellRoom {
        continue;
      }
      for facing in every_facing() {
        let cells = render(kind, facing);
        let lava = cells.iter().filter(|&&k| k == BlockKind::Lava).count();
        assert_eq!(lava, 0, "{kind:?} {facing:?}");
      }
    }
  }

  #[test]
  fn s5_every_exit_opens_on_the_centre_of_its_face() {
    for kind in BRIDGE_ORDER {
      let size = size_of(kind);
      let floor = kind.floor_level();
      for facing in every_facing() {
        let cells = render(kind, facing);
        let dims = facing.world_size(size);
        for exit in kind.exits() {
          let level = floor + exit.dy;
          let (face, inward) = face_cell(size, exit.side, level);
          let open = at(&cells, kind, facing, face);
          assert_eq!(open, BlockKind::Air, "{kind:?} {facing:?} face");
          let above = [face[0], face[1] + 1, face[2]];
          let clear = at(&cells, kind, facing, above);
          assert_eq!(clear, BlockKind::Air, "{kind:?} {facing:?} above");
          let floor_at = [
            face[0] + inward[0],
            level - 1,
            face[2] + inward[2],
          ];
          let solid = at(&cells, kind, facing, floor_at);
          assert_eq!(solid, BRICK, "{kind:?} {facing:?} floor");
          let world = facing.map_cell(size, face[0], face[1], face[2]);
          let step = facing.side_dir(exit.side).step();
          for a in 0..3 {
            if step[a] > 0 {
              assert_eq!(world[a], dims[a] - 1, "{kind:?} {facing:?}");
            }
            if step[a] < 0 {
              assert_eq!(world[a], 0, "{kind:?} {facing:?}");
            }
          }
        }
      }
    }
  }

  #[test]
  fn s5_stub_rows_set_the_deck_and_the_outer_wall_lengths() {
    let kind = FortressKind::Stub;
    for facing in every_facing() {
      let cells = render(kind, facing);
      for (x, &len) in ROWS.iter().enumerate() {
        let x = x as i32;
        for z in 0..8 {
          let want = if z < len { BRICK } else { BlockKind::Air };
          let deck = at(&cells, kind, facing, [x, 5, z]);
          assert_eq!(deck, want, "{facing:?} deck at ({x}, {z})");
        }
      }
      for (x, len) in [(0, ROWS[0]), (4, ROWS[4])] {
        for z in 0..8 {
          let want = if z < len { BRICK } else { BlockKind::Air };
          let wall = at(&cells, kind, facing, [x, 7, z]);
          assert_eq!(wall, want, "{facing:?} wall at ({x}, {z})");
        }
      }
      assert_all(&cells, kind, facing, [1, 7, 0], [3, 9, 7], AIR);
    }
  }

  #[test]
  #[should_panic(expected = "stub row 0 lies outside 1 to 8")]
  fn s5_a_stub_row_of_zero_cells_is_refused() {
    let _ = bridge_fills(FortressKind::Stub, Facing::North, [0, 1, 2, 3, 4]);
  }

  #[test]
  #[should_panic(expected = "is not a bridge family kind or the stub")]
  fn s5_a_corridor_kind_is_refused() {
    let _ = bridge_fills(FortressKind::CorridorSpan, Facing::North, ROWS);
  }

  #[test]
  fn s5_the_recipes_are_a_pure_function_of_their_input() {
    for kind in every_kind() {
      for facing in every_facing() {
        let first = bridge_fills(kind, facing, ROWS);
        let second = bridge_fills(kind, facing, ROWS);
        assert_eq!(first, second, "{kind:?} {facing:?}");
      }
    }
  }
}
