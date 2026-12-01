//! The Trial Chamber of Spec 3.8: a complex of copper and tuff rooms and
//! corridors, with a trial spawner and chests, planned from the seed of its
//! start (R358).
//!
//! The spec gives the complex's pools and containers (L1231 to L1255), but
//! no layout, so the plan here is procedural (APPROX): a random tree of 5
//! by 5 rooms on the lattice that the mineshaft uses (`lattice.rs`), joined
//! by corridors 3 blocks long and 3 wide. Each room has a copper floor, a
//! tuff brick roof and corner pillars, with a copper bulb under the roof.
//! Gaps: the vaults (Spec 3.8.6), since the vault block has no key or
//! reward behaviour, so no vault is placed; the dispensers of the corridors
//! and the rooms are built (R359), with APPROX shares, and hold loot through
//! the pending pipeline; the water dispensers [L1254] are a gap, since the
//! spec gives no place for them and no room of this plan holds water; the
//! decorated pots, whose loot needs a pot container that the chest pipeline
//! does not fill; the
//! spawner's waves and the ominous state (Spec 3.8.3 to 3.8.5), since the
//! spawner only waits, and every mob of the spawners is absent; the copper
//! bulbs are not waxed (honeycomb is DEFER, R36) and do not age (Spec 3.3.4,
//! R351).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, CopperStage, RockKind};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::lattice::{Lattice, CENTRE};
use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// APPROX: the complex is 41 blocks square (narrower than the 48 block
/// band of a drawn origin, R351) and 6 high, which the spec does not give.
pub(crate) const SIZE: [i32; 3] = [41, 6, 41];

/// The fewest rooms in a plan (APPROX, R358).
const ROOMS_MIN: i32 = 12;

/// The most rooms in a plan (APPROX, R358).
const ROOMS_MAX: i32 = 16;

/// The deepest a chain of rooms may go, which is the spec's depth of 20
/// (L1076).
const MAX_DEPTH: u8 = 20;

/// Half the width of a room, so a room is 5 by 5 blocks (APPROX).
const HALF: i32 = 2;

/// The offset from a room's centre to the first block of a corridor
/// (APPROX).
const CORRIDOR_START: i32 = HALF + 1;

/// The length of a corridor, in blocks, between two rooms (APPROX).
const CORRIDOR_LEN: i32 = 3;

/// The width of a corridor, in blocks (APPROX).
const CORRIDOR_WIDTH: i32 = 3;

/// The middle lane of a corridor (APPROX).
const MIDDLE: i32 = 1;

/// The lowest air layer of a room or corridor (APPROX).
const AIR_LOW: i32 = 1;

/// The highest air layer of a room or corridor, so air is 4 high (APPROX).
const AIR_HIGH: i32 = 4;

/// The roof layer of a room or corridor (APPROX).
const ROOF_Y: i32 = 5;

/// One room in this many, other than the centre and the junctions, holds a
/// supply chest (APPROX, R358: the spec gives no count).
const SUPPLY_ODDS: u32 = 3;

/// One corridor in this many holds a corridor chest (APPROX, R358).
const CORRIDOR_ODDS: u32 = 4;

/// One corridor in this many holds a corridor dispenser (APPROX, R359: the
/// spec gives the dispenser's loot [L1252] but not how many there are).
const CORRIDOR_DISPENSER_ODDS: u32 = 4;

/// One room in this many, other than the centre, holds a chamber dispenser
/// (APPROX, R359: the spec gives the loot [L1253] but not how many).
const CHAMBER_DISPENSER_ODDS: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a Trial Chamber, grown from `seed` (R358).
///
/// The centre room holds the trial spawner and the entrance chest. A room
/// with three corridors holds an intersection chest and barrel (APPROX: a
/// junction, L1250), and other rooms hold a supply chest one time in
/// `SUPPLY_ODDS`. A corridor holds a corridor chest one time in
/// `CORRIDOR_ODDS`.
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let rooms = u32::try_from(rng.range_i32(ROOMS_MIN, ROOMS_MAX))
    .expect("a room count is positive");
  let lattice = Lattice::grow(&mut rng, rooms, MAX_DEPTH);
  let mut grid = PlanGrid::new(SIZE);
  for (i, j, east) in lattice.corridors() {
    corridor(&mut grid, &mut rng, (i, j), east);
  }
  for (i, j) in lattice.rooms() {
    let centre = (i, j) == (CENTRE, CENTRE);
    let junction = lattice.degree(i, j) >= 3;
    room(&mut grid, &mut rng, (i, j), (centre, junction));
  }
  grid
}

/// The column of the corridor from the room at `centre`, `u` blocks along
/// it and `v` across it (R358).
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

/// Paints the corridor from the room at site `site` to its east or south
/// neighbour (R358).
///
/// The corridor has a copper floor and a tuff roof, with tuff walls along
/// both sides, and air between (APPROX). One corridor in `CORRIDOR_ODDS`
/// holds a corridor chest in its middle lane (APPROX, L1249).
fn corridor(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  site: (usize, usize),
  east: bool,
) {
  let centre = Lattice::centre(site.0, site.1);
  let copper = BlockKind::CopperBlock(CopperStage::Unaffected);
  let tuff = BlockKind::Rock(RockKind::TuffBricks);
  for u in 0..CORRIDOR_LEN {
    for v in 0..CORRIDOR_WIDTH {
      let (x, z) = corridor_column(centre, east, u, v);
      grid.set(x, 0, z, PlannedCell::block(copper));
      grid.set(x, ROOF_Y, z, PlannedCell::block(tuff));
      let side = v == 0 || v == CORRIDOR_WIDTH - 1;
      for y in AIR_LOW..=AIR_HIGH {
        let kind = if side { tuff } else { BlockKind::Air };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  if rng.below(CORRIDOR_ODDS) == 0 {
    let (x, z) = corridor_column(centre, east, MIDDLE, MIDDLE);
    let corridor_chest = BlockKind::Chest;
    let chest = PlannedCell::container(
      corridor_chest,
      ChestLoot::TrialChamberCorridor,
    );
    grid.set(x, AIR_LOW, z, chest);
  }
  if rng.below(CORRIDOR_DISPENSER_ODDS) == 0 {
    // The dispenser stands in the middle lane at the corridor's first block,
    // beside the room it leaves (R359, APPROX).
    let (x, z) = corridor_column(centre, east, 0, MIDDLE);
    let dispenser = PlannedCell::container(
      BlockKind::Dispenser,
      ChestLoot::TrialChamberCorridorDispenser,
    );
    grid.set(x, AIR_LOW, z, dispenser);
  }
}

/// Paints the room at site `site`: a copper floor, a tuff roof with a copper
/// bulb under it, and tuff pillars at the corners (R358).
///
/// The centre room holds the trial spawner and the entrance chest. A
/// junction holds an intersection chest and barrel, and any other room
/// holds a supply chest one time in `SUPPLY_ODDS` (APPROX).
fn room(
  grid: &mut PlanGrid,
  rng: &mut Rng,
  site: (usize, usize),
  (centre, junction): (bool, bool),
) {
  let (cx, cz) = Lattice::centre(site.0, site.1);
  let copper = BlockKind::CopperBlock(CopperStage::Unaffected);
  let tuff = BlockKind::Rock(RockKind::TuffBricks);
  for a in -HALF..=HALF {
    for b in -HALF..=HALF {
      let (x, z) = (cx + a, cz + b);
      grid.set(x, 0, z, PlannedCell::block(copper));
      grid.set(x, ROOF_Y, z, PlannedCell::block(tuff));
      let pillar = a.abs() == HALF && b.abs() == HALF;
      for y in AIR_LOW..=AIR_HIGH {
        let kind = if pillar { tuff } else { BlockKind::Air };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  let bulb = BlockKind::CopperBulb(CopperStage::Unaffected);
  grid.set(cx, AIR_HIGH, cz, PlannedCell::block(bulb));
  if centre {
    let chest = BlockKind::Chest;
    let entrance =
      PlannedCell::container(chest, ChestLoot::TrialChamberEntrance);
    grid.set(cx + 1, AIR_LOW, cz + 1, entrance);
    grid.set(cx, AIR_LOW, cz, PlannedCell::block(BlockKind::TrialSpawner));
  } else if junction {
    let chest = PlannedCell::container(
      BlockKind::Chest,
      ChestLoot::TrialChamberIntersection,
    );
    let barrel = PlannedCell::container(
      BlockKind::Barrel,
      ChestLoot::TrialChamberIntersectionBarrel,
    );
    grid.set(cx - 1, AIR_LOW, cz - 1, chest);
    grid.set(cx + 1, AIR_LOW, cz - 1, barrel);
  } else if rng.below(SUPPLY_ODDS) == 0 {
    let chest = BlockKind::Chest;
    let supply =
      PlannedCell::container(chest, ChestLoot::TrialChamberSupply);
    grid.set(cx - 1, AIR_LOW, cz - 1, supply);
  }
  if !centre && rng.below(CHAMBER_DISPENSER_ODDS) == 0 {
    // The chamber dispenser stands at the room's (+1, +1) corner, which no
    // chest or barrel of the room takes (R359, APPROX).
    let dispenser = PlannedCell::container(
      BlockKind::Dispenser,
      ChestLoot::TrialChamberChamberDispenser,
    );
    grid.set(cx + 1, AIR_LOW, cz + 1, dispenser);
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

  /// The loot tables a Trial Chamber may hold (R358).
  fn trial_loot(loot: ChestLoot) -> bool {
    matches!(
      loot,
      ChestLoot::TrialChamberEntrance
        | ChestLoot::TrialChamberSupply
        | ChestLoot::TrialChamberCorridor
        | ChestLoot::TrialChamberIntersection
        | ChestLoot::TrialChamberIntersectionBarrel
        | ChestLoot::TrialChamberCorridorDispenser
        | ChestLoot::TrialChamberChamberDispenser
    )
  }

  #[test]
  fn r358_the_chamber_is_forty_one_by_six_by_forty_one() {
    assert_eq!(SIZE, [41, 6, 41]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_every_chamber_has_an_entrance_and_one_trial_spawner() {
    for seed in 0..24 {
      let cells = filled(&grid(seed));
      let entrances = cells
        .iter()
        .filter(|c| c.loot == Some(ChestLoot::TrialChamberEntrance))
        .count();
      let spawners = cells
        .iter()
        .filter(|c| c.kind == BlockKind::TrialSpawner)
        .count();
      assert_eq!(entrances, 1, "seed {seed}");
      assert_eq!(spawners, 1, "seed {seed}");
    }
  }

  #[test]
  fn r358_every_container_takes_a_trial_table() {
    for seed in 0..24 {
      for cell in filled(&grid(seed)) {
        if let Some(loot) = cell.loot {
          assert!(trial_loot(loot), "seed {seed} names {loot:?}");
        }
      }
    }
  }

  #[test]
  fn r359_the_chamber_has_no_vault_or_pot() {
    // R358 also asserted that a chamber holds no dispenser, since they were
    // left out. R359 builds the dispensers (the r359 tests below), so only
    // the vault and the decorated pot stay absent.
    for seed in 0..16 {
      for cell in filled(&grid(seed)) {
        let absent =
          matches!(cell.kind, BlockKind::Vault | BlockKind::DecoratedPot);
        assert!(!absent, "seed {seed} holds {:?}", cell.kind);
      }
    }
  }

  #[test]
  fn r359_every_dispenser_takes_a_trial_dispenser_table() {
    for seed in 0..24 {
      for cell in filled(&grid(seed)) {
        if cell.kind != BlockKind::Dispenser {
          continue;
        }
        let dispenser = matches!(
          cell.loot,
          Some(
            ChestLoot::TrialChamberCorridorDispenser
              | ChestLoot::TrialChamberChamberDispenser
          )
        );
        assert!(dispenser, "seed {seed} gives {:?}", cell.loot);
        assert_eq!(cell.arrows, None, "seed {seed}: loot, not arrows");
      }
    }
  }

  #[test]
  fn r359_the_corridors_and_rooms_hold_dispensers() {
    let mut corridor = 0;
    let mut chamber = 0;
    for seed in 0..40 {
      for cell in filled(&grid(seed)) {
        match cell.loot {
          Some(ChestLoot::TrialChamberCorridorDispenser) => corridor += 1,
          Some(ChestLoot::TrialChamberChamberDispenser) => chamber += 1,
          _ => {}
        }
      }
    }
    assert!(corridor > 0, "no corridor dispenser in 40 seeds");
    assert!(chamber > 0, "no chamber dispenser in 40 seeds");
  }

  #[test]
  fn r358_the_same_seed_gives_the_same_chamber() {
    assert_eq!(grid(9), grid(9));
    assert_ne!(grid(9), grid(10));
  }
}
