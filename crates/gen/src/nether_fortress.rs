//! NetherFortress: a fortress of bridges and castle halls in a Nether
//! biome (Spec 3.11, L1338 to L1341) (R356).
//!
//! The spec builds the fortress from pieces, each chosen by weight with a
//! maximum count (L1340). The spec gives no template for a piece, and the
//! clean-room rule forbids the template files, so each piece is painted
//! here from a few rules (APPROX). The pieces are laid end to end along x,
//! on the middle line of z, until the box is full. The spec's turns, its
//! rails and its spawners are gaps (see `PIECES` and the row in
//! `structure_types.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The size of a fortress, as width, height and depth in blocks (R356).
///
/// APPROX: the spec gives the pieces but no size. A width of 40 stays inside
/// the origin band of the framework (`ORIGIN_SPAN`, R351).
pub(crate) const SIZE: [i32; 3] = [40, 12, 40];

/// The middle line of the fortress along z, where the pieces run (R356).
const MIDDLE: i32 = 20;

/// The index of the straight bridge piece in `PIECES` (L1340).
const STRAIGHT_BRIDGE: usize = 0;

/// The index of the bridge crossing piece in `PIECES` (L1340).
const CROSSING_BRIDGE: usize = 1;

/// The index of the room crossing piece in `PIECES` (L1340).
const ROOM_CROSSING: usize = 2;

/// The index of the stairs room piece in `PIECES` (L1340).
const STAIRS_ROOM: usize = 3;

/// The index of the monster throne piece in `PIECES` (L1340).
const MONSTER_THRONE: usize = 4;

/// The index of the castle entrance piece in `PIECES` (L1340).
const CASTLE_ENTRANCE: usize = 5;

/// The index of the small corridor piece in `PIECES` (L1340).
const SMALL_CORRIDOR: usize = 6;

/// The index of the small corridor crossing piece in `PIECES` (L1340).
const CORRIDOR_CROSSING: usize = 7;

/// The index of the right turn piece in `PIECES` (L1340).
const RIGHT_TURN: usize = 8;

/// The index of the left turn piece in `PIECES` (L1340).
const LEFT_TURN: usize = 9;

/// The index of the corridor stairs piece in `PIECES` (L1340).
const CORRIDOR_STAIRS: usize = 10;

/// The index of the corridor T balcony piece in `PIECES` (L1340).
const CORRIDOR_BALCONY: usize = 11;

/// The index of the stalk room piece in `PIECES` (L1340).
const STALK_ROOM: usize = 12;

/// The pieces of the fortress, as (weight, maximum count, length in blocks)
/// (L1340). A maximum of `u32::MAX` is unlimited.
///
/// The lengths are ours (APPROX): the spec gives the pieces but not their
/// sizes. The turns are drawn as straight corridors, since a turn is not
/// built (a gap, R356).
const PIECES: [(u32, u32, i32); 13] = [
  (30, u32::MAX, 5),
  (10, 4, 5),
  (10, 4, 7),
  (10, 3, 7),
  (5, 2, 9),
  (5, 1, 9),
  (25, u32::MAX, 5),
  (15, 5, 5),
  (10, 5, 5),
  (10, 5, 5),
  (10, 3, 5),
  (7, 2, 5),
  (5, 2, 7),
];

/// The block of the fortress's bricks, the nether brick (L1340).
const BRICKS: BlockKind = BlockKind::Rock(RockKind::NetherBricks);

/// The block of the stalk room's floor, a Nether Wart Block (APPROX, for
/// the stalk room of L1340).
const WART: BlockKind = BlockKind::NetherWartBlock;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a fortress from `seed`: pieces in a chain along x, each
/// drawn by weight from those still under their maximum count (R356).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let mut grid = PlanGrid::new(SIZE);
  let mut counts = [0_u32; PIECES.len()];
  let mut x = 0;
  loop {
    let eligible: Vec<usize> = (0..PIECES.len())
      .filter(|&i| counts[i] < PIECES[i].1 && PIECES[i].2 <= SIZE[0] - x)
      .collect();
    if eligible.is_empty() {
      break;
    }
    let piece = weighted(&eligible, &mut rng);
    paint(&mut grid, piece, x);
    counts[piece] += 1;
    x += PIECES[piece].2;
  }
  grid
}

/// One of `eligible`, chosen by the weight of `PIECES` (R356).
///
/// # Panics
///
/// Never, since a roll below the total weight always lands on a piece.
fn weighted(eligible: &[usize], rng: &mut Rng) -> usize {
  let total: u32 = eligible.iter().map(|&i| PIECES[i].0).sum();
  let mut roll = rng.below(total);
  for &i in eligible {
    if roll < PIECES[i].0 {
      return i;
    }
    roll -= PIECES[i].0;
  }
  unreachable!("a roll below the total weight picks a piece")
}

/// Paints piece `piece` into the grid, starting at column `x0` (R356).
///
/// # Panics
///
/// When `piece` is not an index of `PIECES`.
fn paint(grid: &mut PlanGrid, piece: usize, x0: i32) {
  match piece {
    STRAIGHT_BRIDGE => bridge(grid, x0, false),
    CROSSING_BRIDGE => bridge(grid, x0, true),
    ROOM_CROSSING => hall(grid, x0, 7, 3, 6, BRICKS, false),
    STAIRS_ROOM => hall(grid, x0, 7, 3, 6, BRICKS, true),
    MONSTER_THRONE => hall(grid, x0, 9, 4, 8, BRICKS, false),
    CASTLE_ENTRANCE => hall(grid, x0, 9, 4, 10, BRICKS, false),
    SMALL_CORRIDOR | RIGHT_TURN | LEFT_TURN => {
      hall(grid, x0, 5, 2, 5, BRICKS, false);
    }
    CORRIDOR_CROSSING => {
      hall(grid, x0, 5, 2, 5, BRICKS, false);
      spur(grid, x0 + 2);
    }
    CORRIDOR_STAIRS => hall(grid, x0, 5, 2, 5, BRICKS, true),
    CORRIDOR_BALCONY => {
      hall(grid, x0, 5, 2, 5, BRICKS, false);
      ledge(grid, x0);
    }
    STALK_ROOM => hall(grid, x0, 7, 3, 6, WART, false),
    _ => panic!("the fortress has no piece {piece}"),
  }
}

/// A bridge of `PIECES` length 5: a floor of bricks 3 wide, with air over
/// it. A crossing also runs a floor of bricks across the whole fortress
/// through its middle, and holds one chest there (L1340, R356).
fn bridge(grid: &mut PlanGrid, x0: i32, crossing: bool) {
  for x in x0..=x0 + 4 {
    for z in MIDDLE - 1..=MIDDLE + 1 {
      floor_and_air(grid, x, z);
    }
  }
  if crossing {
    let xc = x0 + 2;
    for z in 0..SIZE[2] {
      for x in xc - 1..=xc + 1 {
        floor_and_air(grid, x, z);
      }
    }
    let chest = PlannedCell::chest(ChestLoot::NetherBridge);
    grid.set(xc, 1, MIDDLE, chest);
  }
}

/// Writes a floor of bricks at `y` 0 of column (`x`, `z`), with air above
/// it up to `y` 3 (R356).
fn floor_and_air(grid: &mut PlanGrid, x: i32, z: i32) {
  grid.set(x, 0, z, PlannedCell::block(BRICKS));
  for y in 1..=3 {
    grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
  }
}

/// A hall of `len` blocks along x and `2 * half + 1` across z, with walls,
/// a roof of `height` and an opening at each end on the middle line.
///
/// The floor is `floor` at `y` 0, and when `ramp` is set it rises by three
/// steps over the length (APPROX: the stairs of L1340). The interior is air.
fn hall(
  grid: &mut PlanGrid,
  x0: i32,
  len: i32,
  half: i32,
  height: i32,
  floor: BlockKind,
  ramp: bool,
) {
  let x1 = x0 + len - 1;
  for x in x0..=x1 {
    let top = if ramp { (x - x0) * 3 / len } else { 0 };
    let end = x == x0 || x == x1;
    for z in MIDDLE - half..=MIDDLE + half {
      let side = z == MIDDLE - half || z == MIDDLE + half;
      let gap = (z - MIDDLE).abs() <= 1;
      for y in 0..height {
        let wall = side || y == height - 1 || (end && !gap);
        let kind = if y <= top {
          floor
        } else if wall {
          BRICKS
        } else {
          BlockKind::Air
        };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
}

/// A floor of bricks across the fortress at the columns `xc - 1` to
/// `xc + 1`, for the crossing of a corridor (R356).
fn spur(grid: &mut PlanGrid, xc: i32) {
  for z in 0..SIZE[2] {
    for x in xc - 1..=xc + 1 {
      grid.set(x, 0, z, PlannedCell::block(BRICKS));
    }
  }
}

/// A balcony of bricks across the middle of a corridor, at `y` 3 (R356).
fn ledge(grid: &mut PlanGrid, x0: i32) {
  for x in x0 + 1..=x0 + 3 {
    for z in MIDDLE - 1..=MIDDLE + 1 {
      grid.set(x, 3, z, PlannedCell::block(BRICKS));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, PIECES, SIZE};
  use haiku_content::BlockKind;
  use haiku_world::ChestLoot;

  use crate::plan_grid::PlanGrid;

  /// The loot of every chest of `grid`, in cell order (R356).
  fn chests(grid: &PlanGrid) -> Vec<ChestLoot> {
    let [w, h, d] = SIZE;
    let mut found = Vec::new();
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if let Some(cell) = grid.get(x, y, z) {
            if cell.kind == BlockKind::Chest {
              found.push(cell.loot.expect("a chest names its loot"));
            }
          }
        }
      }
    }
    found
  }

  #[test]
  fn r356_the_piece_table_has_the_spec_weights_and_maxima() {
    let weights: Vec<u32> = PIECES.iter().map(|p| p.0).collect();
    assert_eq!(weights, [30, 10, 10, 10, 5, 5, 25, 15, 10, 10, 10, 7, 5]);
    let maxima: Vec<u32> = PIECES.iter().map(|p| p.1).collect();
    let inf = u32::MAX;
    let want = [inf, 4, 4, 3, 2, 1, inf, 5, 5, 5, 3, 2, 2];
    assert_eq!(maxima, want, "L1340");
  }

  #[test]
  fn r356_the_same_seed_gives_the_same_fortress() {
    assert_eq!(grid(7), grid(7));
    assert_eq!(grid(120), grid(120));
  }

  #[test]
  fn r356_a_fortress_is_of_the_fortress_box() {
    // The chain stops at the box's end, so every grid is of SIZE and each
    // piece fits, since a piece is only drawn while it fits (R356).
    assert_eq!(grid(3).size(), SIZE);
  }

  #[test]
  fn r356_every_chest_of_a_fortress_holds_the_nether_bridge_table() {
    let mut total = 0;
    for seed in 0..40_u64 {
      for loot in chests(&grid(seed)) {
        assert_eq!(loot, ChestLoot::NetherBridge, "seed {seed}");
        total += 1;
      }
    }
    assert!(total > 0, "no fortress chest in 40 seeds");
  }

  #[test]
  fn r356_a_fortress_has_at_most_four_chests() {
    for seed in 0..40_u64 {
      let n = chests(&grid(seed)).len();
      assert!(n <= 4, "seed {seed} has {n} chests");
    }
  }
}
