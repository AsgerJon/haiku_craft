//! The Buried Treasure of Spec 3.15.1: one chest buried under beach sand,
//! in the candidate chunk of its set, at offset 9 in x and z (R352).
//!
//! The set `BuriedTreasures` gives every chunk one candidate, and a
//! frequency of 0.01 keeps 1 in 100 of them [L982]. The footprint is one
//! block, so it lies in one chunk, and the start stage writes it only in
//! that chunk. Its loot is `ChestLoot::BuriedTreasure`, which the session
//! fills from `BURIED_TREASURE_CHEST` (R352).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chest's x and z offset from the candidate chunk's corner, in
/// blocks [L982, L1377] (R352).
pub(crate) const LOCATE: (i32, i32) = (9, 9);

/// The footprint: one chest, one block wide, high and deep [L1377] (R352).
pub(crate) const SIZE: [i32; 3] = [1, 1, 1];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell rule of the footprint: a chest in its only cell (R352).
pub(crate) fn chest(_x: i32, _y: i32, _z: i32) -> Option<BlockKind> {
  Some(BlockKind::Chest)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{chest, LOCATE, SIZE};
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_from, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on: the chest lies one block below it.
  const GROUND: i32 = 64;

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

  /// The first seed whose frequency roll keeps the chunk (0, 0) of the
  /// buried treasure set (R352).
  fn seed_rolling_a_treasure_at_origin() -> i64 {
    let Placement::Spread(spread) = SetKind::BuriedTreasures.placement()
    else {
      panic!("the buried treasure set is a spread set");
    };
    (0..100_000_i64)
      .find(|&seed| spread.passes_frequency(seed, ChunkPos::new(0, 0)))
      .expect("some seed rolls a buried treasure at (0, 0)")
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  #[test]
  fn r352_the_chest_is_one_block_at_the_locate_offset() {
    assert_eq!(LOCATE, (9, 9), "the offset of L982 and L1377");
    assert_eq!(SIZE, [1, 1, 1], "one chest");
    assert_eq!(chest(0, 0, 0), Some(BlockKind::Chest));
  }

  #[test]
  fn r352_buried_treasure_appears_on_a_beach_under_the_sand() {
    let seed = seed_rolling_a_treasure_at_origin();
    let centre = ChunkPos::new(0, 0);
    let mut region = biome_region(centre, Biome::Beach);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let start = starts
      .iter()
      .find(|s| s.ty.name == "Buried Treasure")
      .expect("a buried treasure on the beach of the seed");
    assert_eq!(start.candidate, centre);
    let at = BlockPos::new(9, GROUND - 1, 9);
    assert_eq!(start.origin, at, "the chest sits one block under sand");
    let stage = FeatureStep::UndergroundStructures;
    write_step(&mut region, &starts, stage, &ground);
    assert_eq!(kind(&region, at), BlockKind::Chest, "no chest at {at:?}");
    let pending = region.take_pending_chests();
    assert_eq!(pending, vec![(at, ChestLoot::BuriedTreasure)]);
  }

  #[test]
  fn r352_buried_treasure_is_not_placed_off_the_beach() {
    let seed = seed_rolling_a_treasure_at_origin();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let treasure = starts.iter().any(|s| s.ty.name == "Buried Treasure");
    assert!(!treasure, "a buried treasure was placed on plains");
  }

  #[test]
  fn r352_the_same_seed_places_the_chest_at_the_same_place() {
    let seed = seed_rolling_a_treasure_at_origin();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Beach);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert!(!first.is_empty(), "no start to compare");
    assert_eq!(first, again);
  }
}
