//! The Stronghold of Spec 3.12: an underground labyrinth of stone bricks
//! with a portal room, planned from the seed of its start (R355).
//!
//! The spec joins 11 piece kinds up to depth 50, not below Y 10, from a
//! starting staircase at Y 64 [L1344]. APPROX: the plan is a random tree
//! of rooms on the lattice (lattice.rs), with 14 to 18 rooms, inside a box
//! of stone bricks 41 blocks square and 5 high. Each room has a 3 by 3
//! interior, a wall of bricks around it, and a corridor of 5 blocks to
//! each neighbour, which runs through the walls. The floor is drawn
//! between Y 10 and Y 40 (vertical.rs), since the spec's stairs that step
//! the labyrinth down are not built.
//!
//! Gaps: the stairs and the prison hall, since the spec gives no shape for
//! them (every piece here is a flat room or corridor); the depth of 50
//! pieces, since the grid bounds the plan; the stronghold-biased choice of
//! exact positions (L970, the ring points are used as they are); the
//! Silverfish spawner, which spawns nothing since mobs are absent; the End
//! portal, which is not filled (the End is out of v1); and the Eyes of
//! Ender, which are not placed (R229). A portal room has three walls of
//! frames, nine in all, since its entry side holds the corridor, where the
//! spec's twelfth frame would stand (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::{mix64, Rng};
use haiku_world::ChestLoot;

use crate::lattice::{Lattice, CENTRE};
use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R355).
///
/// APPROX: the box is 41 by 5 by 41, a floor, three blocks of air and a
/// roof. The spec gives the labyrinth no size.
pub(crate) const SIZE: [i32; 3] = [41, 5, 41];

/// The fewest rooms in a plan (APPROX, R355).
const ROOMS_MIN: i32 = 14;

/// The most rooms in a plan (APPROX, R355).
const ROOMS_MAX: i32 = 18;

/// The distance from a room's centre to its walls (APPROX, R355).
///
/// The walls stand at this distance, so a room's interior is `HALF - 1`
/// blocks either side of its centre.
const HALF: i32 = 2;

/// The reach of a room's interior from its centre, in blocks (APPROX).
const INTERIOR: i32 = 1;

/// The length of a corridor, in blocks, from wall to wall (APPROX).
///
/// A corridor starts at one room's wall and ends at the next room's wall,
/// so it is the gap between two rooms, 5 blocks.
const CORRIDOR_LEN: i32 = 5;

/// The width of a corridor, in blocks (APPROX).
const CORRIDOR_WIDTH: i32 = 3;

/// The middle index of a corridor across and along (APPROX).
const MIDDLE: i32 = 1;

/// The middle index of a corridor along its length (APPROX).
const MIDDLE_LEN: i32 = CORRIDOR_LEN / 2;

/// The offset of a corridor's first block from its room's centre (APPROX).
const CORRIDOR_START: i32 = HALF;

/// The lowest air layer of a room or corridor (APPROX).
const AIR_LOW: i32 = 1;

/// The highest air layer of a room or corridor (APPROX).
const AIR_HIGH: i32 = 3;

/// The most library rooms in a plan (L1344, max 2).
const LIBRARIES_MAX: u32 = 2;

/// One leaf room in this many becomes a library (APPROX).
const LIBRARY_ODDS: u32 = 3;

/// The most corridors with a chest in a plan (L1344, chest corridor max 4).
const CHEST_CORRIDORS_MAX: u32 = 4;

/// One corridor in this many holds a chest, while the cap allows (APPROX).
const CHEST_CORRIDOR_ODDS: u32 = 6;

/// The number of brick rolls, so each roll is a twentieth (APPROX).
///
/// The spec says the stone bricks vary with cracked, mossy and infested
/// blocks but gives no chances (L1344), so these are ours: 12 in 20
/// plain, 4 cracked, 3 mossy and 1 infested.
const BRICK_ROLLS: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a Stronghold that `seed` grows (Spec 3.12, R355).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let rooms = u32::try_from(rng.range_i32(ROOMS_MIN, ROOMS_MAX))
    .expect("a room count is positive");
  let lattice = Lattice::grow(&mut rng, rooms, u8::MAX);
  let mut grid = PlanGrid::new(SIZE);
  bricks(&mut grid, seed);
  for (i, j) in lattice.rooms() {
    carve_room(&mut grid, (i, j));
  }
  for (i, j, east) in lattice.corridors() {
    carve_corridor(&mut grid, (i, j), east);
  }
  let portal = portal_room(&mut grid, &lattice);
  libraries(&mut grid, &lattice, &mut rng, portal);
  crossings(&mut grid, &lattice);
  corridor_chests(&mut grid, &lattice, &mut rng);
  grid
}

/// Fills the whole box with stone bricks, each of a variant chosen by a
/// hash of its place and of `seed` (APPROX, L1344).
fn bricks(grid: &mut PlanGrid, seed: u64) {
  let [w, h, d] = grid.size();
  for y in 0..h {
    for z in 0..d {
      for x in 0..w {
        let kind = brick(seed, x, y, z);
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
}

/// The stone brick of the cell at `x`, `y`, `z` for `seed` (APPROX).
fn brick(seed: u64, x: i32, y: i32, z: i32) -> BlockKind {
  let key = u64::from(x.unsigned_abs()) * 4_096
    + u64::from(y.unsigned_abs()) * 64
    + u64::from(z.unsigned_abs());
  let roll = mix64(seed ^ mix64(key)) % BRICK_ROLLS;
  match roll {
    0..=11 => BlockKind::Rock(RockKind::StoneBricks),
    12..=15 => BlockKind::Rock(RockKind::CrackedStoneBricks),
    16..=18 => BlockKind::Rock(RockKind::MossyStoneBricks),
    _ => BlockKind::Rock(RockKind::InfestedStoneBricks),
  }
}

/// The column of the corridor from the room at `centre`, `u` blocks along
/// it and `v` across it (R355).
fn corridor_column(
  centre: (i32, i32),
  east: bool,
  u: i32,
  v: i32,
) -> (i32, i32) {
  let (cx, cz) = centre;
  let along = CORRIDOR_START + u;
  let across = v - MIDDLE;
  if east {
    (cx + along, cz + across)
  } else {
    (cx + across, cz + along)
  }
}

/// The wall columns of a room that a corridor does not pass through
/// (APPROX, R355).
///
/// The room has three columns on each side that are not its corners. A
/// side with a corridor, given by `linked` in the order east, west, south
/// and north, keeps its three columns open, so they are left out.
fn wall_columns(centre: (i32, i32), linked: [bool; 4]) -> Vec<(i32, i32)> {
  let (cx, cz) = centre;
  let mut out = Vec::new();
  for b in -INTERIOR..=INTERIOR {
    if !linked[0] {
      out.push((cx + HALF, cz + b));
    }
    if !linked[1] {
      out.push((cx - HALF, cz + b));
    }
    if !linked[2] {
      out.push((cx + b, cz + HALF));
    }
    if !linked[3] {
      out.push((cx + b, cz - HALF));
    }
  }
  out
}

/// Opens the interior of the room at site `site` (R355).
fn carve_room(grid: &mut PlanGrid, site: (usize, usize)) {
  let (cx, cz) = Lattice::centre(site.0, site.1);
  grid.fill(
    cx - INTERIOR..=cx + INTERIOR,
    AIR_LOW..=AIR_HIGH,
    cz - INTERIOR..=cz + INTERIOR,
    BlockKind::Air,
  );
}

/// Opens the corridor from the room at site `site` to its east or its
/// south neighbour, through both walls (R355).
fn carve_corridor(grid: &mut PlanGrid, site: (usize, usize), east: bool) {
  let centre = Lattice::centre(site.0, site.1);
  for u in 0..CORRIDOR_LEN {
    for v in 0..CORRIDOR_WIDTH {
      let (x, z) = corridor_column(centre, east, u, v);
      for y in AIR_LOW..=AIR_HIGH {
        grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
      }
    }
  }
}

/// The room of the End Portal: the deepest leaf of the plan (APPROX,
/// L1344). Its wall columns on three sides hold End Portal frames at floor
/// height, and a spawner stands at its centre (L1346). Returns its site.
///
/// The spec places twelve frames around the portal (L1346). The entry side
/// of a leaf is the corridor, so nine frames are placed (APPROX).
fn portal_room(grid: &mut PlanGrid, lattice: &Lattice) -> (usize, usize) {
  let site = lattice
    .rooms()
    .into_iter()
    .filter(|&(i, j)| {
      (i, j) != (CENTRE, CENTRE) && lattice.degree(i, j) == 1
    })
    .max_by_key(|&(i, j)| lattice.depth(i, j))
    .expect("a plan of two or more rooms has a leaf");
  let (cx, cz) = Lattice::centre(site.0, site.1);
  let frames = wall_columns((cx, cz), lattice.linked_sides(site.0, site.1));
  for (x, z) in frames {
    let frame = BlockKind::EndPortalFrame;
    grid.set(x, AIR_LOW, z, PlannedCell::block(frame));
  }
  let spawner = PlannedCell::block(BlockKind::Spawner);
  grid.set(cx, AIR_LOW, cz, spawner);
  site
}

/// The libraries of the plan: up to `LIBRARIES_MAX` leaf rooms, other than
/// the portal room, each lined with bookshelves and a chest (L1344, L1348).
fn libraries(
  grid: &mut PlanGrid,
  lattice: &Lattice,
  rng: &mut Rng,
  portal: (usize, usize),
) {
  let mut count = 0;
  for (i, j) in lattice.rooms() {
    let leaf = lattice.degree(i, j) == 1 && (i, j) != (CENTRE, CENTRE);
    if !leaf || (i, j) == portal {
      continue;
    }
    if count == LIBRARIES_MAX || rng.below(LIBRARY_ODDS) != 0 {
      continue;
    }
    count += 1;
    let (cx, cz) = Lattice::centre(i, j);
    for (x, z) in wall_columns((cx, cz), lattice.linked_sides(i, j)) {
      grid.fill(x..=x, AIR_LOW..=AIR_HIGH, z..=z, BlockKind::Bookshelf);
    }
    let chest = PlannedCell::chest(ChestLoot::StrongholdLibrary);
    grid.set(cx, AIR_LOW, cz, chest);
  }
}

/// A chest in the centre of every crossing room, a room with three or more
/// corridors (L1344, the crossing chest of L1348).
fn crossings(grid: &mut PlanGrid, lattice: &Lattice) {
  for (i, j) in lattice.rooms() {
    if lattice.degree(i, j) < 3 {
      continue;
    }
    let (cx, cz) = Lattice::centre(i, j);
    let chest = PlannedCell::chest(ChestLoot::StrongholdCrossing);
    grid.set(cx, AIR_LOW, cz, chest);
  }
}

/// A chest in the middle of up to `CHEST_CORRIDORS_MAX` corridors, drawn
/// one in `CHEST_CORRIDOR_ODDS` (APPROX, L1344, L1348).
fn corridor_chests(grid: &mut PlanGrid, lattice: &Lattice, rng: &mut Rng) {
  let mut count = 0;
  for (i, j, east) in lattice.corridors() {
    if count == CHEST_CORRIDORS_MAX || rng.below(CHEST_CORRIDOR_ODDS) != 0 {
      continue;
    }
    count += 1;
    let centre = Lattice::centre(i, j);
    let (x, z) = corridor_column(centre, east, MIDDLE_LEN, MIDDLE);
    let chest = PlannedCell::chest(ChestLoot::StrongholdCorridor);
    grid.set(x, AIR_LOW, z, chest);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::{BlockKind, RockKind};
  use haiku_world::ChestLoot;

  /// The filled cells of `grid`, in order.
  fn filled(grid: &PlanGrid) -> Vec<PlannedCell> {
    let [w, h, d] = grid.size();
    let mut out = Vec::new();
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          out.extend(grid.get(x, y, z));
        }
      }
    }
    out
  }

  /// How many cells of `grid` hold `kind`.
  fn count(grid: &PlanGrid, kind: BlockKind) -> usize {
    filled(grid).iter().filter(|c| c.kind == kind).count()
  }

  #[test]
  fn r355_the_footprint_is_41_by_5_by_41() {
    assert_eq!(SIZE, [41, 5, 41]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r355_the_same_seed_gives_the_same_layout() {
    assert_eq!(grid(7), grid(7));
    assert_ne!(grid(7), grid(8));
  }

  #[test]
  fn r355_every_portal_room_has_nine_frames_and_one_spawner() {
    for seed in 1..=40 {
      let plan = grid(seed);
      assert_eq!(count(&plan, BlockKind::EndPortalFrame), 9, "seed {seed}");
      assert_eq!(count(&plan, BlockKind::Spawner), 1, "seed {seed}");
    }
  }

  #[test]
  fn r355_a_stronghold_holds_only_its_own_blocks() {
    for seed in 1..=20 {
      for cell in filled(&grid(seed)) {
        let own = matches!(
          cell.kind,
          BlockKind::Air
            | BlockKind::EndPortalFrame
            | BlockKind::Spawner
            | BlockKind::Bookshelf
            | BlockKind::Chest
            | BlockKind::Rock(RockKind::StoneBricks)
            | BlockKind::Rock(RockKind::CrackedStoneBricks)
            | BlockKind::Rock(RockKind::MossyStoneBricks)
            | BlockKind::Rock(RockKind::InfestedStoneBricks)
        );
        assert!(own, "seed {seed} holds {:?}", cell.kind);
      }
    }
  }

  #[test]
  fn r355_the_brick_variants_all_appear_in_a_stronghold() {
    let plan = grid(3);
    let rock = |r| count(&plan, BlockKind::Rock(r));
    assert!(rock(RockKind::StoneBricks) > 0);
    assert!(rock(RockKind::CrackedStoneBricks) > 0);
    assert!(rock(RockKind::MossyStoneBricks) > 0);
    assert!(rock(RockKind::InfestedStoneBricks) > 0);
  }

  #[test]
  fn r355_the_chests_take_the_three_stronghold_tables() {
    let mut libraries = 0;
    let mut crossings = 0;
    for seed in 1..=40 {
      let plan = filled(&grid(seed));
      let mut corridors = 0;
      for cell in plan.iter().filter(|c| c.kind == BlockKind::Chest) {
        match cell.loot {
          Some(ChestLoot::StrongholdCorridor) => corridors += 1,
          Some(ChestLoot::StrongholdCrossing) => crossings += 1,
          Some(ChestLoot::StrongholdLibrary) => libraries += 1,
          other => panic!("seed {seed} has a chest with {other:?}"),
        }
      }
      assert!(
        corridors <= 4,
        "seed {seed} has {corridors} corridor chests"
      );
    }
    assert!(libraries > 0, "no library in 40 seeds");
    assert!(crossings > 0, "no crossing chest in 40 seeds");
  }

  #[test]
  fn r355_each_library_is_lined_with_nine_wall_columns_of_shelves() {
    for seed in 1..=40 {
      let plan = grid(seed);
      let libraries = filled(&plan)
        .iter()
        .filter(|c| c.loot == Some(ChestLoot::StrongholdLibrary))
        .count();
      let shelves = count(&plan, BlockKind::Bookshelf);
      assert_eq!(shelves, 27 * libraries, "seed {seed}");
    }
  }
}
