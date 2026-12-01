//! The Desert Pyramid of Spec 3.14.1: a sandstone pyramid about 21 blocks
//! square, with an inner chamber of four chests around a central pillar
//! and TNT under the chamber floor (R353).
//!
//! The footprint is 21 by 21 [L1363]. Its height is APPROX: the spec
//! gives the base only, so the pyramid steps in one block on each side
//! per layer, over 11 layers. The chamber, its entrance, and the pillar
//! are APPROX too, since the spec names them without places, and the
//! block use of the pyramid is inferred or partial [L1419]. The TNT trap
//! is built (R359): a stone pressure plate lies on the chamber floor, and
//! the TNT sits under the floor beneath it, so the plate's power primes the
//! TNT through the floor (R305). The suspicious sand loot of [L1363] is a
//! gap, since archaeology is not built.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width and the depth of the footprint, in blocks (R353).
///
/// STATED: "about 21 blocks square" [L1363], read as exact.
const BASE: i32 = 21;

/// The height of the footprint, in blocks (R353).
///
/// APPROX: the spec gives no height. The pyramid is one layer per block,
/// each layer one block narrower on every side than the one below it, so
/// the top layer is a single block.
const HEIGHT: i32 = 11;

/// The column of the pillar and the centre of the chamber (R353).
///
/// APPROX: the spec puts the pillar in the middle of the chamber [L1363],
/// so it sits in the middle of the footprint.
const CENTRE: i32 = BASE / 2;

/// How far the chamber's air reaches on each side of the centre (R353).
///
/// APPROX: the spec gives no size for the chamber. Air covers two blocks
/// either side of the pillar, so the chamber is 5 by 5.
const HALF: i32 = 2;

/// The lowest air layer of the chamber, above its floor (R353).
///
/// APPROX: the spec gives no chamber height. Three air layers stand
/// between a one block floor and a one block ceiling.
const CHAMBER_LOW: i32 = 2;

/// The highest air layer of the chamber, below its ceiling (R353).
const CHAMBER_HIGH: i32 = 4;

/// The four chest cells, one on each side of the pillar (R353).
///
/// STATED: four chests, one on each side of a central pillar [L1363].
/// APPROX: the place of each side is ours.
const CHESTS: [(i32, i32, i32); 4] = [
  (CENTRE - 1, CHAMBER_LOW, CENTRE),
  (CENTRE + 1, CHAMBER_LOW, CENTRE),
  (CENTRE, CHAMBER_LOW, CENTRE - 1),
  (CENTRE, CHAMBER_LOW, CENTRE + 1),
];

/// The column on x of the trap, a corner of the chamber floor (R359).
///
/// APPROX: the spec puts the trap's TNT beneath the floor and its plate on
/// the floor [L1363], but names no place. The pillar stands over the
/// centre, so the trap takes the corner that lies at `CENTRE - 1`.
const TRAP_X: i32 = CENTRE - 1;

/// The column on z of the trap, a corner of the chamber floor (R359).
///
/// APPROX, as for `TRAP_X`.
const TRAP_Z: i32 = CENTRE - 1;

/// The footprint's size as width, height and depth, in blocks (R353).
pub(crate) const SIZE: [i32; 3] = [BASE, HEIGHT, BASE];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The block of a footprint cell, from its local x, y and z (R353).
///
/// Local x and z run from the footprint's west and north edges, and y from
/// its floor. Inside the chamber the cell is air, a chest on one of the
/// four chest cells, the chiselled pillar, or the stone pressure plate of
/// the trap (R359). A passage of two air blocks high leads from the north
/// face to the chamber's corner, and TNT sits under the trap's corner of
/// the chamber floor. Other cells of a layer are sandstone, and cells
/// outside the layers are `None`, so the terrain stays.
pub(crate) fn cell(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  if in_chamber(x, y, z) {
    if x == CENTRE && z == CENTRE {
      return Some(BlockKind::Rock(RockKind::ChiseledSandstone));
    }
    if (x, y, z) == (TRAP_X, CHAMBER_LOW, TRAP_Z) {
      return Some(BlockKind::StonePressurePlate);
    }
    if CHESTS.contains(&(x, y, z)) {
      return Some(BlockKind::Chest);
    }
    return Some(BlockKind::Air);
  }
  if in_passage(x, y, z) {
    return Some(BlockKind::Air);
  }
  if (x, y, z) == (TRAP_X, 0, TRAP_Z) {
    return Some(BlockKind::Tnt);
  }
  if in_layer(x, y, z) {
    return Some(BlockKind::Rock(RockKind::Sandstone));
  }
  None
}

/// Whether the cell lies in the chamber's air (R353).
fn in_chamber(x: i32, y: i32, z: i32) -> bool {
  (CHAMBER_LOW..=CHAMBER_HIGH).contains(&y)
    && (CENTRE - HALF..=CENTRE + HALF).contains(&x)
    && (CENTRE - HALF..=CENTRE + HALF).contains(&z)
}

/// Whether the cell lies in the passage from the north face to the
/// chamber's north-west corner (R353).
fn in_passage(x: i32, y: i32, z: i32) -> bool {
  x == CENTRE - HALF
    && (CHAMBER_LOW..=CHAMBER_LOW + 1).contains(&y)
    && (CHAMBER_LOW..=CENTRE - HALF - 1).contains(&z)
}

/// Whether the cell lies in the solid layer of its height (R353).
///
/// Layer `y` covers the columns from `y` to `BASE - 1 - y` on x and z, so
/// each layer is one block narrower on each side than the one below.
fn in_layer(x: i32, y: i32, z: i32) -> bool {
  let span = y..=BASE - 1 - y;
  (0..HEIGHT).contains(&y) && span.contains(&x) && span.contains(&z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cell, CENTRE, CHAMBER_LOW, CHESTS, SIZE, TRAP_X, TRAP_Z};
  use crate::feature_step::FeatureStep;
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_starts::{collect_from, write_step};
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the world the tests build.
  const SEED: i64 = 7;

  /// The ground the tests stand on: the footprint floor sits at Y 64.
  const GROUND: i32 = 64;

  /// The sandstone of a layer.
  fn sandstone() -> Option<BlockKind> {
    Some(BlockKind::Rock(RockKind::Sandstone))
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

  /// Whether every chest of the pyramid lies in the chunk `k` for an
  /// origin at `origin`.
  fn chests_in_chunk(origin: BlockPos, k: ChunkPos) -> bool {
    let xs = k.min_block_x()..k.min_block_x() + CHUNK_WIDTH;
    let zs = k.min_block_z()..k.min_block_z() + CHUNK_WIDTH;
    CHESTS.iter().all(|&(cx, _, cz)| {
      xs.contains(&(origin.x + cx)) && zs.contains(&(origin.z + cz))
    })
  }

  /// The first seed that puts a desert pyramid in chunk (0, 0) with all
  /// of its chests inside that chunk, and the origin it gives (R353).
  fn seed_with_pyramid_in_chunk() -> (i64, BlockPos) {
    let Placement::Spread(spread) = SetKind::DesertPyramids.placement()
    else {
      panic!("the desert pyramid set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..100_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, Biome::Desert);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      let found = starts.iter().find(|s| s.ty.name == "Desert Pyramid");
      if let Some(start) = found {
        if chests_in_chunk(start.origin, k) {
          return (seed, start.origin);
        }
      }
    }
    panic!("no seed in 100000 gives a pyramid with its chests in (0, 0)");
  }

  /// How many cells of the footprint hold `kind`.
  fn count_of(kind: BlockKind) -> usize {
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if cell(x, y, z) == Some(kind) {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r353_the_base_is_21_blocks_square_and_11_high() {
    assert_eq!(SIZE, [21, 11, 21], "21 square [L1363], 11 high (APPROX)");
  }

  #[test]
  fn r353_the_pyramid_steps_in_one_block_per_layer() {
    assert_eq!(cell(0, 0, 0), sandstone(), "the base is solid");
    assert_eq!(cell(0, 1, 0), None, "the layer above is inset");
    assert_eq!(cell(1, 1, 1), sandstone(), "the layer above is solid");
    assert_eq!(cell(10, 10, 10), sandstone(), "the top is one block");
  }

  #[test]
  fn r353_the_chamber_has_four_chests_around_a_pillar() {
    assert_eq!(count_of(BlockKind::Chest), 4, "four chests [L1363]");
    let pillar = BlockKind::Rock(RockKind::ChiseledSandstone);
    assert_eq!(count_of(pillar), 3, "a pillar three blocks high");
    for &(x, y, z) in &CHESTS {
      assert_eq!(cell(x, y, z), Some(BlockKind::Chest), "{x} {y} {z}");
      let beside = (x - CENTRE).abs() + (z - CENTRE).abs();
      assert_eq!(beside, 1, "a chest is beside the pillar");
    }
  }

  #[test]
  fn r353_tnt_lies_under_the_chamber_floor() {
    // R359: the TNT moved from the pillar's column to the trap's corner,
    // so the plate can lie on the floor above it (see the r359 test).
    assert_eq!(count_of(BlockKind::Tnt), 1, "one TNT [L1363]");
    assert_eq!(cell(TRAP_X, 0, TRAP_Z), Some(BlockKind::Tnt));
    assert_eq!(cell(TRAP_X, 1, TRAP_Z), sandstone(), "the floor");
  }

  #[test]
  fn r359_the_stone_plate_lies_on_the_floor_above_the_tnt() {
    let plate = Some(BlockKind::StonePressurePlate);
    assert_eq!(count_of(BlockKind::StonePressurePlate), 1, "one plate");
    assert_eq!(cell(TRAP_X, CHAMBER_LOW, TRAP_Z), plate, "the plate");
    assert_eq!(cell(TRAP_X, 1, TRAP_Z), sandstone(), "the floor under it");
    assert_eq!(cell(TRAP_X, 0, TRAP_Z), Some(BlockKind::Tnt), "the TNT");
  }

  #[test]
  fn r359_the_plate_is_clear_of_the_pillar_and_the_chests() {
    let pillar = BlockKind::Rock(RockKind::ChiseledSandstone);
    let plate = Some(BlockKind::StonePressurePlate);
    assert_eq!(cell(CENTRE, CHAMBER_LOW, CENTRE), Some(pillar));
    assert_eq!(cell(TRAP_X, CHAMBER_LOW, TRAP_Z), plate);
    for &(x, y, z) in &CHESTS {
      assert_ne!((x, y, z), (TRAP_X, CHAMBER_LOW, TRAP_Z), "a chest");
    }
    let dx = (TRAP_X - CENTRE).abs();
    let dz = (TRAP_Z - CENTRE).abs();
    assert!(dx == 1 && dz == 1, "the plate is a corner of the chamber");
  }

  #[test]
  fn r353_a_passage_opens_the_chamber_wall() {
    let air = Some(BlockKind::Air);
    assert_eq!(cell(CENTRE - 2, 2, 2), air, "the passage from the face");
    assert_eq!(cell(CENTRE - 2, 3, 7), air, "the opening in the wall");
    assert_eq!(cell(CENTRE - 1, 2, 7), sandstone(), "the wall beside it");
  }

  #[test]
  fn r353_the_chests_are_written_with_the_desert_pyramid_loot() {
    let (seed, origin) = seed_with_pyramid_in_chunk();
    let k = ChunkPos::new(0, 0);
    let mut region = biome_region(k, Biome::Desert);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let start = starts
      .iter()
      .find(|s| s.ty.name == "Desert Pyramid")
      .expect("the seed gives a pyramid");
    assert_eq!(start.origin, origin, "the origin of the seed");
    write_step(
      &mut region,
      &starts,
      FeatureStep::SurfaceStructures,
      &ground,
    );
    let pending = region.take_pending_chests();
    assert_eq!(pending.len(), 4, "four chests are pending");
    for &(cx, cy, cz) in &CHESTS {
      let at = BlockPos::new(origin.x + cx, origin.y + cy, origin.z + cz);
      let entry = (at, ChestLoot::DesertPyramid);
      assert!(pending.contains(&entry), "no chest at {at:?}");
    }
  }

  #[test]
  fn r353_a_pyramid_is_not_placed_outside_the_desert() {
    let (seed, _) = seed_with_pyramid_in_chunk();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let pyramid = starts.iter().any(|s| s.ty.name == "Desert Pyramid");
    assert!(!pyramid, "a pyramid was placed on plains");
  }

  #[test]
  fn r353_the_same_seed_places_the_same_pyramid() {
    let (seed, origin) = seed_with_pyramid_in_chunk();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Desert);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == "Desert Pyramid");
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }
}
