//! The Ancient City of Spec 3.7: a deepslate city with a central hall, four
//! corner rooms with chests, and sculk in the hall, planned from the seed
//! of its start (R358).
//!
//! The spec describes the city's walls, paths and structure pools (L1220)
//! by name and gives its loot (L1223), but no places, so the layout is
//! procedural (APPROX): a square of 45 blocks, four rooms of 13 blocks at
//! the corners, and a central hall, joined by open streets. Gaps: the
//! templates' 165 reinforced deepslate, 131 soul lanterns and 10 sculk
//! sensors are not counted, since the template pools are not built (Spec
//! 3.2); the sculk patch feature pool (L1220) is replaced by a fixed sculk
//! pattern (APPROX), and sculk events (the shrieker summons the Warden)
//! are not built; the Warden and every mob are absent; the processors of
//! Spec 3.3.2 (cracked deepslate, rot and lantern loss) are not built; and
//! the enchantments and discs of the main chest are gaps.
//!
//! Deep Dark is not in the v1 biome enum, so the structure type has no
//! biome and is never placed (`structure_types.rs`, R351). This plan is
//! built and tested directly until the biome exists.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// APPROX: the footprint is 45 blocks square, narrower than the 48 block
/// band of a drawn origin (R351), and 11 high, which the spec does not give.
pub(crate) const SIZE: [i32; 3] = [45, 11, 45];

/// The side of a corner room, in blocks (APPROX).
const ROOM: i32 = 13;

/// The first column of the east and south rooms (APPROX).
const FAR: i32 = 32;

/// The first and last column of the central hall (APPROX).
const HALL_LOW: i32 = 13;

/// The last column of the central hall (APPROX).
const HALL_HIGH: i32 = 31;

/// The highest wall layer of a room, under its roof (APPROX).
const WALL_TOP: i32 = 7;

/// The roof layer of a room (APPROX).
const ROOM_ROOF: i32 = 8;

/// The roof layer of the central hall (APPROX).
const HALL_ROOF: i32 = 10;

/// The highest layer of a doorway, so each doorway is 3 high (APPROX).
const DOOR_HIGH: i32 = 3;

/// The corner of the hall where the ice box stands (APPROX).
const ICE_BOX: (i32, i32) = (HALL_LOW + 1, HALL_LOW + 1);

/// The centre of the hall, where the sculk catalyst and shrieker stand
/// (APPROX).
const CORE: i32 = 22;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of an Ancient City, grown from `seed` (R358).
///
/// The seed shifts the pattern of sculk patches on the hall floor, so each
/// city has its own sculk, in place of the feature pool of L1220 (APPROX).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let phase = i32::try_from(seed % 4).expect("a phase below 4 fits i32");
  let mut grid = PlanGrid::new(SIZE);
  floor_and_streets(&mut grid);
  hall(&mut grid, phase);
  for (x0, z0) in [(0, 0), (FAR, 0), (0, FAR), (FAR, FAR)] {
    room(&mut grid, x0, z0);
  }
  hall_features(&mut grid);
  grid
}

/// Whether column `x`, `z` lies in one of the four corner rooms.
fn in_room(x: i32, z: i32) -> bool {
  let x_room = !(ROOM..FAR).contains(&x);
  let z_room = !(ROOM..FAR).contains(&z);
  x_room && z_room
}

/// Paints the floor of deepslate tiles across the city, and leaves the
/// streets and the hall open above it (APPROX: the spec's path pieces are
/// not built, so the streets are open air).
fn floor_and_streets(grid: &mut PlanGrid) {
  let tiles = BlockKind::Rock(RockKind::DeepslateTiles);
  for z in 0..SIZE[2] {
    for x in 0..SIZE[0] {
      grid.set(x, 0, z, PlannedCell::block(tiles));
      if in_room(x, z) {
        continue;
      }
      for y in 1..SIZE[1] {
        grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
      }
    }
  }
}

/// Paints the central hall: a roof of deepslate tiles, and the sculk
/// patches of the floor, placed where `(x + z + phase)` is a multiple of 4.
fn hall(grid: &mut PlanGrid, phase: i32) {
  let tiles = BlockKind::Rock(RockKind::DeepslateTiles);
  for z in HALL_LOW..=HALL_HIGH {
    for x in HALL_LOW..=HALL_HIGH {
      grid.set(x, HALL_ROOF, z, PlannedCell::block(tiles));
      if (x + z + phase) % 4 == 0 {
        grid.set(x, 0, z, PlannedCell::block(BlockKind::Sculk));
      }
    }
  }
}

/// The sculk catalyst, the shrieker, two sensors and the ice box of the
/// hall (Spec 3.7, L1220 and L1223).
fn hall_features(grid: &mut PlanGrid) {
  grid.set(CORE, 0, CORE, PlannedCell::block(BlockKind::SculkCatalyst));
  grid.set(CORE, 1, CORE, PlannedCell::block(BlockKind::SculkShrieker));
  grid.set(
    CORE - 4,
    1,
    CORE,
    PlannedCell::block(BlockKind::SculkSensor),
  );
  grid.set(
    CORE + 4,
    1,
    CORE,
    PlannedCell::block(BlockKind::SculkSensor),
  );
  let (x, z) = ICE_BOX;
  grid.set(
    x,
    1,
    z,
    PlannedCell::container(BlockKind::Chest, ChestLoot::AncientCityIceBox),
  );
}

/// Paints the corner room at `x0`, `z0`: deepslate brick walls with
/// reinforced corners, a roof of tiles, a soul lantern, a doorway on each
/// side that faces the hall, and a main chest (L1223).
fn room(grid: &mut PlanGrid, x0: i32, z0: i32) {
  let x1 = x0 + ROOM - 1;
  let z1 = z0 + ROOM - 1;
  let bricks = BlockKind::Rock(RockKind::DeepslateBricks);
  let pillar = BlockKind::ReinforcedDeepslate;
  let tiles = BlockKind::Rock(RockKind::DeepslateTiles);
  for z in z0..=z1 {
    for x in x0..=x1 {
      grid.set(x, ROOM_ROOF, z, PlannedCell::block(tiles));
      let edge = x == x0 || x == x1 || z == z0 || z == z1;
      let corner = (x == x0 || x == x1) && (z == z0 || z == z1);
      for y in 1..=WALL_TOP {
        let kind = if corner {
          pillar
        } else if edge {
          bricks
        } else {
          BlockKind::Air
        };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  let mid_x = (x0 + x1) / 2;
  let mid_z = (z0 + z1) / 2;
  let hall_x = if x0 == 0 { x1 } else { x0 };
  let hall_z = if z0 == 0 { z1 } else { z0 };
  for y in 1..=DOOR_HIGH {
    grid.set(hall_x, y, mid_z, PlannedCell::block(BlockKind::Air));
    grid.set(mid_x, y, hall_z, PlannedCell::block(BlockKind::Air));
  }
  grid.set(
    mid_x,
    WALL_TOP,
    mid_z,
    PlannedCell::block(BlockKind::SoulLantern),
  );
  grid.set(
    x0 + 1,
    1,
    z0 + 1,
    PlannedCell::container(BlockKind::Chest, ChestLoot::AncientCity),
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::BlockKind;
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

  #[test]
  fn r358_the_city_is_forty_five_by_eleven_by_forty_five() {
    assert_eq!(SIZE, [45, 11, 45]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_the_city_holds_four_main_chests_and_an_ice_box() {
    for seed in 0..16 {
      let cells = filled(&grid(seed));
      let main = cells
        .iter()
        .filter(|c| c.loot == Some(ChestLoot::AncientCity))
        .count();
      let ice = cells
        .iter()
        .filter(|c| c.loot == Some(ChestLoot::AncientCityIceBox))
        .count();
      assert_eq!((main, ice), (4, 1), "seed {seed}");
    }
  }

  #[test]
  fn r358_the_hall_holds_sculk_shriekers_sensors_and_a_catalyst() {
    let cells = filled(&grid(2));
    let count = |kind: BlockKind| {
      cells.iter().filter(move |c| c.kind == kind)
    };
    assert_eq!(count(BlockKind::SculkShrieker).count(), 1);
    assert_eq!(count(BlockKind::SculkSensor).count(), 2);
    assert_eq!(count(BlockKind::SculkCatalyst).count(), 1);
    assert!(count(BlockKind::Sculk).count() > 0, "no sculk patch");
  }

  #[test]
  fn r358_the_sculk_pattern_depends_on_the_seed() {
    assert_ne!(grid(0), grid(1));
    assert_eq!(grid(4), grid(4));
  }
}
