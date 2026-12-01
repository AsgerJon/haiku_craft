//! The Shipwreck of Spec 3.15.2: a ship on the ocean floor, or on a beach
//! for the beached form, built from blocks only (R354).
//!
//! The spec gives the width, height and length of a ship, and its three
//! chest markers [L1380], but no shape. Boats are absent, so the hull is
//! blocks only. APPROX: one procedural spruce hull stands in for the 20
//! templates and their degraded forms, which are not reproduced. The
//! ship has one supply, one map and one treasure chest, each on the keel
//! of its hold (APPROX: the spec names the three kinds, not the count).
//! The integrity erosion of ships [L1135] is a gap, since the spec gives
//! no value for them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, WoodType};
use haiku_world::ChestLoot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the hull across x, in blocks (R354).
///
/// STATED: 9 blocks wide [L1380].
const WIDTH: i32 = 9;

/// The height of the hull and its mast, in blocks (R354).
///
/// APPROX: the spec gives 9 to 21 tall [L1380], and the low end is taken.
const HEIGHT: i32 = 9;

/// The length of the hull along z, in blocks (R354).
///
/// APPROX: the spec gives 16 to 28 long [L1380], and the short end is
/// taken.
const LENGTH: i32 = 16;

/// The column of the mast, and the middle of the hull (R354).
const MID: i32 = WIDTH / 2;

/// The row of the mast along z (R354). APPROX: the spec names no place.
const MAST_Z: i32 = 8;

/// The top layer of the walls, above the keel (R354). APPROX.
const WALL_TOP: i32 = 3;

/// The height of the deck, which covers only the bow and the stern (R354).
/// APPROX.
const DECK: i32 = 4;

/// The number of rows at each end that the deck covers (R354). APPROX.
const END_ROWS: i32 = 4;

/// The height of the hold floor, one block above the keel (R354).
const HOLD: i32 = 1;

/// The cell of the supply chest, on the hold floor (R354). APPROX: the
/// spec names the kinds [L1380] and gives no places.
const SUPPLY: (i32, i32, i32) = (2, HOLD, 5);

/// The cell of the map chest, on the hold floor (R354). APPROX.
const MAP: (i32, i32, i32) = (6, HOLD, 5);

/// The cell of the treasure chest, on the hold floor (R354). APPROX.
const TREASURE: (i32, i32, i32) = (4, HOLD, 11);

/// The footprint's size as width, height and length, in blocks (R354).
pub(crate) const SIZE: [i32; 3] = [WIDTH, HEIGHT, LENGTH];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The half width of the hull at row `z`, in blocks (R354).
///
/// APPROX: the hull is full width at the middle and tapers to a point at
/// each end.
fn half_width(z: i32) -> i32 {
  (WIDTH / 2).min(z).min(LENGTH - 1 - z)
}

/// Whether the hull covers the column `x` of row `z` (R354).
fn in_profile(x: i32, z: i32) -> bool {
  let half = half_width(z);
  (MID - half..=MID + half).contains(&x)
}

/// The block of a footprint cell from its local `x`, `y` and `z` (R354).
///
/// The keel is the floor under the whole profile. The walls rise from the
/// keel edges up to `WALL_TOP`. The deck covers the bow and the stern at
/// `DECK`, and the mast rises from the hold floor. The chests stand on
/// the hold floor. Every other cell is `None`, so the hold keeps the
/// terrain: water under the sea, and air on a beach.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  let planks = Some(BlockKind::Planks(WoodType::Spruce));
  if [SUPPLY, MAP, TREASURE].contains(&(x, y, z)) {
    return Some(BlockKind::Chest);
  }
  if !(0..LENGTH).contains(&z) || !in_profile(x, z) {
    return None;
  }
  if x == MID && z == MAST_Z && (HOLD..HEIGHT).contains(&y) {
    return Some(BlockKind::Log(WoodType::Spruce));
  }
  if y == 0 {
    return planks;
  }
  let edge = x == MID - half_width(z) || x == MID + half_width(z);
  if (HOLD..=WALL_TOP).contains(&y) && edge {
    return planks;
  }
  let at_end = !(END_ROWS..LENGTH - END_ROWS).contains(&z);
  if y == DECK && at_end {
    return planks;
  }
  None
}

/// The loot of the chest at local `x`, `y` and `z` of the hull (R354).
///
/// The supply chest takes the supply table, the map chest the map table
/// and the treasure chest the treasure table [L1380]. Any other cell has
/// no loot.
pub(crate) fn chest_loot(x: i32, y: i32, z: i32) -> Option<ChestLoot> {
  match (x, y, z) {
    SUPPLY => Some(ChestLoot::ShipwreckSupply),
    MAP => Some(ChestLoot::ShipwreckMap),
    TREASURE => Some(ChestLoot::ShipwreckTreasure),
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cell, chest_loot, MAP, SIZE, SUPPLY, TREASURE};
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_from, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content, WoodType};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on, under the sea.
  const GROUND: i32 = 50;

  /// The spruce planks of the hull.
  fn planks() -> Option<BlockKind> {
    Some(BlockKind::Planks(WoodType::Spruce))
  }

  /// A region of empty chunks, every cell of one biome, around `centre`.
  fn biome_region(centre: ChunkPos, biome: Biome) -> ChunkRegion {
    let content = Content::get();
    let mut world = World::new(SEED, Rng::new(SEED as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for cz in 0..4 {
          for cx in 0..4 {
            chunk.set_biome(cx, cz, biome);
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// Whether every chest of the hull lies in the chunk `k` for an origin
  /// at `origin` (R354).
  fn chests_in_chunk(origin: BlockPos, k: ChunkPos) -> bool {
    let xs = k.min_block_x()..k.min_block_x() + CHUNK_WIDTH;
    let zs = k.min_block_z()..k.min_block_z() + CHUNK_WIDTH;
    [SUPPLY, MAP, TREASURE].iter().all(|&(cx, _, cz)| {
      xs.contains(&(origin.x + cx)) && zs.contains(&(origin.z + cz))
    })
  }

  /// The first seed that puts a shipwreck in chunk (0, 0) with its three
  /// chests inside that chunk, and the origin it gives (R354).
  fn seed_with_wreck_in_chunk() -> (i64, BlockPos) {
    let Placement::Spread(spread) = SetKind::Shipwrecks.placement() else {
      panic!("the shipwreck set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, Biome::Ocean);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      let found = starts.iter().find(|s| s.ty.name == "Shipwreck");
      if let Some(start) = found {
        if chests_in_chunk(start.origin, k) {
          return (seed, start.origin);
        }
      }
    }
    panic!("no seed in 1000000 gives a shipwreck with its chests in (0, 0)");
  }

  #[test]
  fn r354_the_hull_is_9_wide_9_tall_and_16_long() {
    assert_eq!(SIZE, [9, 9, 16], "9 wide [L1380], 9 tall and 16 long");
  }

  #[test]
  fn r354_the_keel_is_spruce_under_the_whole_profile() {
    assert_eq!(cell(4, 0, 8), planks(), "the middle of the keel");
    assert_eq!(cell(0, 0, 8), planks(), "the keel edge");
    assert_eq!(cell(4, 0, 0), planks(), "the bow tip");
    assert_eq!(cell(3, 0, 0), None, "the keel ends at the tip");
  }

  #[test]
  fn r354_the_hull_tapers_to_a_point_at_each_end() {
    assert_eq!(cell(0, 1, 0), None, "the bow is narrower than the middle");
    assert_eq!(cell(3, 1, 1), planks(), "the wall one row from the bow");
    assert_eq!(cell(0, 1, 8), planks(), "the wall at the middle");
  }

  #[test]
  fn r354_the_walls_rise_three_blocks_from_the_keel() {
    assert_eq!(cell(0, 3, 8), planks(), "the top of the wall");
    assert_eq!(cell(0, 4, 8), None, "no deck over the middle");
  }

  #[test]
  fn r354_the_deck_covers_only_the_bow_and_the_stern() {
    assert_eq!(cell(4, 4, 2), planks(), "the bow deck");
    assert_eq!(cell(2, 4, 8), None, "the middle is open off the mast");
    assert_eq!(
      cell(4, 4, 8),
      Some(BlockKind::Log(WoodType::Spruce)),
      "the mast passes through the deck"
    );
    assert_eq!(cell(4, 4, 13), planks(), "the stern deck");
  }

  #[test]
  fn r354_the_hold_is_left_to_the_terrain() {
    assert_eq!(cell(2, 2, 8), None, "the hold is open");
    assert_eq!(cell(6, 3, 5), None, "the hold is open beside a chest");
  }

  #[test]
  fn r354_the_mast_stands_eight_blocks_above_the_keel() {
    let [w, h, d] = SIZE;
    let mut logs = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if cell(x, y, z) == Some(BlockKind::Log(WoodType::Spruce)) {
            logs += 1;
          }
        }
      }
    }
    assert_eq!(logs, 8, "the mast runs from the hold floor to Y 8");
  }

  #[test]
  fn r354_the_ship_has_one_chest_of_each_kind() {
    let [w, h, d] = SIZE;
    let mut chests = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if cell(x, y, z) == Some(BlockKind::Chest) {
            chests += 1;
          }
        }
      }
    }
    assert_eq!(chests, 3, "supply, map and treasure [L1380]");
  }

  #[test]
  fn r354_each_chest_cell_takes_its_own_table() {
    assert_eq!(
      chest_loot(SUPPLY.0, SUPPLY.1, SUPPLY.2),
      Some(ChestLoot::ShipwreckSupply)
    );
    assert_eq!(
      chest_loot(MAP.0, MAP.1, MAP.2),
      Some(ChestLoot::ShipwreckMap)
    );
    assert_eq!(
      chest_loot(TREASURE.0, TREASURE.1, TREASURE.2),
      Some(ChestLoot::ShipwreckTreasure)
    );
    assert_eq!(chest_loot(0, 0, 0), None, "a keel cell has no chest");
  }

  #[test]
  fn r354_the_chests_stand_on_the_keel() {
    for (x, y, z) in [SUPPLY, MAP, TREASURE] {
      assert_eq!(y, 1, "a chest stands on the hold floor");
      assert_eq!(cell(x, y - 1, z), planks(), "the keel is under {x} {z}");
    }
  }

  #[test]
  fn r354_the_same_seed_places_the_same_shipwreck() {
    let (seed, origin) = seed_with_wreck_in_chunk();
    let k = ChunkPos::new(0, 0);
    let region = biome_region(k, Biome::Ocean);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == "Shipwreck");
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }

  #[test]
  fn r354_a_shipwreck_writes_its_three_chests_with_their_tables() {
    let (seed, origin) = seed_with_wreck_in_chunk();
    let k = ChunkPos::new(0, 0);
    let mut region = biome_region(k, Biome::Ocean);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    write_step(
      &mut region,
      &starts,
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let pending = region.take_pending_chests();
    assert_eq!(pending.len(), 3, "three chests are pending");
    let kinds = [
      (SUPPLY, ChestLoot::ShipwreckSupply),
      (MAP, ChestLoot::ShipwreckMap),
      (TREASURE, ChestLoot::ShipwreckTreasure),
    ];
    for ((cx, cy, cz), loot) in kinds {
      let at = BlockPos::new(origin.x + cx, origin.y + cy, origin.z + cz);
      assert!(pending.contains(&(at, loot)), "no {loot:?} at {at:?}");
    }
  }

  #[test]
  fn r354_a_shipwreck_is_not_placed_on_plains() {
    let (seed, _) = seed_with_wreck_in_chunk();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let wreck = starts.iter().any(|s| s.ty.name.contains("Shipwreck"));
    assert!(!wreck, "a shipwreck was placed on plains");
  }
}
