//! The Mineshaft and the Mesa Mineshaft of Spec 3.13: abandoned mine
//! networks of rooms and corridors, planned from the seed of the start
//! (R355).
//!
//! The spec gives the assembly as a central room that grows corridors
//! (about 70 percent of added pieces), crossings (about 20) and stairs
//! (about 10), up to depth 8 or 80 blocks from the start [L1354]. APPROX:
//! the plan is a random tree of rooms on the lattice (lattice.rs), with 9
//! to 13 rooms, and each corridor is flat. The rails of the corridors are
//! built (R359): some corridors hold rails along their middle lane, which
//! join by their shape (R310), and the Mesa Mineshaft holds them more often
//! [L1352, L1357]. Gaps: the stairs, which are not built, so every corridor
//! is flat; the chest minecarts [L1357], since minecarts are absent; and the
//! cave spiders of the spider corridors, since mobs are absent (the spawner
//! stays and spawns nothing). The footprint is 41 blocks square, not 80,
//! because a footprint is narrower than 48 blocks (structure_starts.rs,
//! R351).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey, RailShape, WoodType};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::lattice::{Lattice, CENTRE};
use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R355).
///
/// APPROX: the footprint is a box of 41 by 5 by 41 around the plan. The
/// height is ours: a floor, three blocks of air and a roof (L1354 gives no
/// height).
pub(crate) const SIZE: [i32; 3] = [41, 5, 41];

/// The fewest rooms in a plan (APPROX, R355).
const ROOMS_MIN: i32 = 9;

/// The most rooms in a plan (APPROX, R355).
const ROOMS_MAX: i32 = 13;

/// The most corridors from the centre to a room (L1354, depth 8).
const MAX_DEPTH: u8 = 8;

/// One corridor in this many is a spider corridor, about 1 in 23 (L1357).
const SPIDER_ODDS: u32 = 23;

/// One corridor of a Mineshaft in this many holds rails (APPROX, R359).
///
/// The spec says only that "some" corridors have rails [L1357], so the share
/// is ours.
const RAIL_ODDS: u32 = 3;

/// One corridor of a Mesa Mineshaft in this many holds rails (APPROX, R359).
///
/// The spec says the Mesa Mineshaft has "more rails" [L1352], so its share
/// is larger than `RAIL_ODDS`.
const MESA_RAIL_ODDS: u32 = 2;

/// One room in this many, other than the centre, holds a chest (APPROX).
///
/// The spec gives the mineshaft's chest table [L1358] but not how many
/// chests a mineshaft holds, so the centre room always holds one and the
/// others one in this many.
const CHEST_ODDS: u32 = 3;

/// Half the width of a room, so a room is 5 by 5 blocks (APPROX).
const HALF: i32 = 2;

/// The offset from a room's centre of the first block of a corridor
/// (APPROX). A room reaches `HALF` blocks from its centre, so the corridor
/// begins one block past it.
const CORRIDOR_START: i32 = HALF + 1;

/// The length of a corridor, in blocks, between two rooms (APPROX).
const CORRIDOR_LEN: i32 = 3;

/// The width of a corridor, in blocks (APPROX).
const CORRIDOR_WIDTH: i32 = 3;

/// The middle index of a corridor across and along (APPROX).
const MIDDLE: i32 = 1;

/// The lowest air layer of a room or corridor (APPROX).
const AIR_LOW: i32 = 1;

/// The highest air layer of a room or corridor, so air is 3 high (APPROX).
const AIR_HIGH: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a Mineshaft, built with oak wood (Spec 3.13, R355).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  paint(seed, WoodType::Oak, RAIL_ODDS)
}

/// The plan of a Mesa Mineshaft, built with dark oak wood, the darker wood
/// of L1352 (R355), and with rails in more of its corridors (R359).
pub(crate) fn mesa_grid(seed: u64) -> PlanGrid {
  paint(seed, WoodType::DarkOak, MESA_RAIL_ODDS)
}

/// Paints the plan that `seed` grows, with the wood `wood`, and with one
/// corridor in `rail_odds` holding rails (R359).
fn paint(seed: u64, wood: WoodType, rail_odds: u32) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let rooms = u32::try_from(rng.range_i32(ROOMS_MIN, ROOMS_MAX))
    .expect("a room count is positive");
  let lattice = Lattice::grow(&mut rng, rooms, MAX_DEPTH);
  let mut grid = PlanGrid::new(SIZE);
  for (i, j, east) in lattice.corridors() {
    corridor(&mut grid, &mut rng, wood, rail_odds, (i, j), east);
  }
  for (i, j) in lattice.rooms() {
    let centre = (i, j) == (CENTRE, CENTRE);
    room(&mut grid, &mut rng, wood, (i, j), centre);
  }
  grid
}

/// The column of the corridor from the room at `centre`, `u` blocks along
/// it and `v` across it (R355).
///
/// `u` runs from 0 to `CORRIDOR_LEN` and `v` from 0 to `CORRIDOR_WIDTH`.
/// The corridor runs east when `east`, else south.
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

/// Paints the corridor from the room at site `site` to its east or its
/// south neighbour (R355).
///
/// The corridor has a plank floor and air above it. Along its middle,
/// fences stand on each side at floor height (L1357). A spider corridor,
/// one in `SPIDER_ODDS`, holds cobwebs in its air and a spawner in its
/// middle lane (L1357). The spawner spawns nothing, since the cave spider
/// is absent (a gap). A corridor that is not a spider corridor holds rails
/// along its middle lane, one in `rail_odds` (R359). Each rail's shape is
/// the axis of its corridor, so the rails join straight along it (R310).
fn corridor(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  wood: WoodType,
  rail_odds: u32,
  site: (usize, usize),
  east: bool,
) {
  let centre = Lattice::centre(site.0, site.1);
  let spider = rng.below(SPIDER_ODDS) == 0;
  let rails = !spider && rng.below(rail_odds) == 0;
  let axis = if east {
    RailShape::EastWest
  } else {
    RailShape::NorthSouth
  };
  for u in 0..CORRIDOR_LEN {
    for v in 0..CORRIDOR_WIDTH {
      let (x, z) = corridor_column(centre, east, u, v);
      let floor = PlannedCell::block(BlockKind::Planks(wood));
      grid.set(x, 0, z, floor);
      let side = u == MIDDLE && v != MIDDLE;
      for y in AIR_LOW..=AIR_HIGH {
        let cell = if side && y == AIR_LOW {
          PlannedCell::block(BlockKind::Fence(wood))
        } else if spider {
          PlannedCell::block(BlockKind::Cobweb)
        } else if rails && y == AIR_LOW && v == MIDDLE {
          PlannedCell::block(BlockKind::Rail)
            .with_prop(PropertyKey::RailShape, axis.index())
        } else {
          PlannedCell::block(BlockKind::Air)
        };
        grid.set(x, y, z, cell);
      }
    }
  }
  if spider {
    let (x, z) = corridor_column(centre, east, MIDDLE, MIDDLE);
    grid.set(x, AIR_LOW, z, PlannedCell::block(BlockKind::Spawner));
  }
}

/// Paints the room at site `site`: a 5 by 5 floor of planks with air
/// above it (R355).
///
/// A torch stands at its centre and logs of `wood` at its corners hold up
/// the roof (L1357). The centre room, `centre`, always holds a chest, and
/// each other room holds one in `CHEST_ODDS` (APPROX). Its chest takes the
/// mineshaft table (L1358).
fn room(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  wood: WoodType,
  site: (usize, usize),
  centre: bool,
) {
  let (cx, cz) = Lattice::centre(site.0, site.1);
  for a in -HALF..=HALF {
    for b in -HALF..=HALF {
      let (x, z) = (cx + a, cz + b);
      grid.set(x, 0, z, PlannedCell::block(BlockKind::Planks(wood)));
      for y in AIR_LOW..=AIR_HIGH {
        grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
      }
    }
  }
  grid.set(cx, AIR_LOW, cz, PlannedCell::block(BlockKind::Torch));
  for a in [-HALF, HALF] {
    for b in [-HALF, HALF] {
      for y in AIR_LOW..=AIR_HIGH {
        let log = BlockKind::Log(wood);
        grid.set(cx + a, y, cz + b, PlannedCell::block(log));
      }
    }
  }
  if centre || rng.below(CHEST_ODDS) == 0 {
    let chest = PlannedCell::chest(ChestLoot::Mineshaft);
    grid.set(cx + 1, AIR_LOW, cz + 1, chest);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, mesa_grid, AIR_LOW, SIZE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::{BlockKind, PropertyKey, RailShape, WoodType};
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

  /// Whether a mineshaft may hold `kind`: its own blocks and its rails
  /// (R355; the rails are built under R359).
  fn allowed(kind: BlockKind) -> bool {
    matches!(
      kind,
      BlockKind::Air
        | BlockKind::Torch
        | BlockKind::Cobweb
        | BlockKind::Spawner
        | BlockKind::Chest
        | BlockKind::Rail
    ) || matches!(
      kind,
      BlockKind::Planks(_) | BlockKind::Log(_) | BlockKind::Fence(_)
    )
  }

  /// The value of key `key` that the cell `c` sets, if it sets one.
  fn prop(c: &PlannedCell, key: PropertyKey) -> Option<u8> {
    c.props.iter().flatten().find(|(k, _)| *k == key).map(|&(_, v)| v)
  }

  #[test]
  fn r355_the_footprint_is_41_by_5_by_41() {
    assert_eq!(SIZE, [41, 5, 41]);
    assert_eq!(grid(1).size(), SIZE);
    assert_eq!(mesa_grid(1).size(), SIZE);
  }

  #[test]
  fn r355_the_same_seed_gives_the_same_layout() {
    assert_eq!(grid(7), grid(7));
    assert_ne!(grid(7), grid(8));
    assert_eq!(mesa_grid(7), mesa_grid(7));
  }

  #[test]
  fn r355_a_mineshaft_holds_chests_with_the_mineshaft_table() {
    for seed in 1..=20 {
      let chests: Vec<PlannedCell> = filled(&grid(seed))
        .into_iter()
        .filter(|c| c.kind == BlockKind::Chest)
        .collect();
      assert!(!chests.is_empty(), "seed {seed} has no chest");
      for chest in chests {
        assert_eq!(chest.loot, Some(ChestLoot::Mineshaft), "seed {seed}");
      }
    }
  }

  #[test]
  fn r355_a_mineshaft_holds_only_its_own_blocks_and_rails() {
    // R355 asserted that a mineshaft has no rails, since rails were absent.
    // R359 builds the rails, so they are allowed here, and the rails of a
    // mineshaft are checked by the r359 tests below.
    for seed in 1..=20 {
      for cell in filled(&grid(seed))
        .into_iter()
        .chain(filled(&mesa_grid(seed)))
      {
        assert!(allowed(cell.kind), "seed {seed} holds {:?}", cell.kind);
      }
    }
  }

  #[test]
  fn r359_a_rail_lies_on_the_floor_of_a_corridor() {
    let mut seen = 0;
    for seed in 1..=40 {
      for shaft in [grid(seed), mesa_grid(seed)] {
        let [w, h, d] = shaft.size();
        for y in 0..h {
          for z in 0..d {
            for x in 0..w {
              let Some(cell) = shaft.get(x, y, z) else {
                continue;
              };
              if cell.kind != BlockKind::Rail {
                continue;
              }
              seen += 1;
              assert_eq!(y, AIR_LOW, "seed {seed}: a rail off the floor");
              let floor = shaft.get(x, 0, z).map(|c| c.kind);
              assert!(
                matches!(floor, Some(BlockKind::Planks(_))),
                "seed {seed}: a rail stands on planks, not {floor:?}"
              );
            }
          }
        }
      }
    }
    assert!(seen > 0, "no rail in 40 seeds");
  }

  #[test]
  fn r359_a_rail_sets_its_shape_to_its_corridor_axis() {
    let axes = [RailShape::EastWest.index(), RailShape::NorthSouth.index()];
    let mut seen = 0;
    for seed in 1..=40 {
      let shafts = [filled(&grid(seed)), filled(&mesa_grid(seed))];
      for shaft in shafts {
        for cell in shaft.iter().filter(|c| c.kind == BlockKind::Rail) {
          seen += 1;
          let shape = prop(cell, PropertyKey::RailShape);
          assert!(shape.is_some_and(|s| axes.contains(&s)), "seed {seed}");
        }
      }
    }
    assert!(seen > 0, "no rail in 40 seeds");
  }

  #[test]
  fn r359_the_mesa_mineshaft_has_more_rails_than_the_mineshaft() {
    let count = |mesa: bool| -> usize {
      (1..=40_u64)
        .map(|seed| {
          let shaft = if mesa { mesa_grid(seed) } else { grid(seed) };
          let cells = filled(&shaft);
          cells.iter().filter(|c| c.kind == BlockKind::Rail).count()
        })
        .sum()
    };
    let (plain, mesa) = (count(false), count(true));
    assert!(mesa > plain, "mesa {mesa} rails, mineshaft {plain}");
  }

  #[test]
  fn r355_the_mesa_mineshaft_uses_dark_oak_and_not_oak() {
    let mesa = filled(&mesa_grid(3));
    assert!(mesa
      .contains(&PlannedCell::block(BlockKind::Planks(WoodType::DarkOak))));
    assert!(
      !mesa.contains(&PlannedCell::block(BlockKind::Planks(WoodType::Oak)))
    );
    let oak = filled(&grid(3));
    assert!(
      oak.contains(&PlannedCell::block(BlockKind::Planks(WoodType::Oak)))
    );
  }

  #[test]
  fn r355_every_room_has_a_torch_and_a_plank_floor() {
    for seed in 1..=20 {
      let cells = filled(&grid(seed));
      let torches =
        cells.iter().filter(|c| c.kind == BlockKind::Torch).count();
      assert!(torches >= 9, "seed {seed} has {torches} torches");
      let planks = cells
        .iter()
        .filter(|c| matches!(c.kind, BlockKind::Planks(WoodType::Oak)))
        .count();
      assert!(planks >= 9 * 25, "seed {seed} has {planks} planks");
    }
  }

  #[test]
  fn r355_corridors_have_fences_and_supports() {
    for seed in 1..=20 {
      let cells = filled(&grid(seed));
      let fences = cells
        .iter()
        .filter(|c| c.kind == BlockKind::Fence(WoodType::Oak))
        .count();
      let logs = cells
        .iter()
        .filter(|c| c.kind == BlockKind::Log(WoodType::Oak))
        .count();
      assert!(fences >= 8, "seed {seed} has {fences} fences");
      assert!(logs >= 9 * 4 * 3, "seed {seed} has {logs} supports");
    }
  }

  #[test]
  fn r355_a_spider_corridor_holds_cobwebs_and_a_spawner() {
    let mut spiders = 0;
    for seed in 1..=200 {
      let cells = filled(&grid(seed));
      let spawners = cells
        .iter()
        .filter(|c| c.kind == BlockKind::Spawner)
        .count();
      let cobwebs =
        cells.iter().filter(|c| c.kind == BlockKind::Cobweb).count();
      assert_eq!(spawners == 0, cobwebs == 0, "seed {seed}");
      spiders += spawners;
    }
    assert!(spiders > 0, "no spider corridor in 200 seeds");
  }
}
