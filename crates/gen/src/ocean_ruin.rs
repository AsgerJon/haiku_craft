//! The Ocean Ruins of Spec 3.15.3: sunken stone ruins on the ocean floor,
//! cold ones of stone bricks and warm ones of sandstone (R354).
//!
//! The spec gives the two sizes, the variant counts, the chance of a big
//! ruin and the chest loot [L1383], but no shape. APPROX: each size is
//! one procedural room, a shell of floor, walls and roof with one doorway
//! in the south wall and one chest on the room floor. Gaps: the templates
//! and their variant counts (32 and 8 small, 12 and 4 big) are not
//! reproduced; the cluster of small ruins around a main piece (chance
//! 0.9, [L1383]) is not built, since each start writes one footprint; the
//! Drowned markers are mobs and are absent; the archaeology sites are not
//! built. The big ruin's chance is realised as weights in
//! `structure_types.rs`, not here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint of a small ruin, as width, height and length, in blocks
/// (R354). STATED: 6 by 7 by 7 [L1383]; the order is APPROX.
pub(crate) const SMALL_SIZE: [i32; 3] = [6, 7, 7];

/// The footprint of a big ruin, in blocks (R354). STATED: 16 by 16 by 16
/// [L1383].
pub(crate) const BIG_SIZE: [i32; 3] = [16, 16, 16];

/// The share of cold blocks kept, in percent (R354).
///
/// STATED: the program uses integrity values 0.8 and 0.9 [L1383]. APPROX:
/// the pairing with the styles is not verified [L1421], so cold ruins
/// keep 90 and warm ruins keep 80.
const COLD_KEPT: i32 = 90;

/// The share of warm blocks kept, in percent (R354). APPROX, see
/// `COLD_KEPT`.
const WARM_KEPT: i32 = 80;

/// The floor layer of a ruin, at its base (R354).
const FLOOR: i32 = 0;

/// The lowest layer of the doorway, above the floor (R354). APPROX.
const DOOR_LOW: i32 = 1;

/// The highest layer of the doorway, below the roof (R354). APPROX.
const DOOR_HIGH: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A hash of a cell's place, from 0 to 99 (R354).
///
/// A cell rule takes no seed, so every ruin of one size and style erodes
/// in the same places (APPROX, a gap).
fn roll(x: i32, y: i32, z: i32) -> i32 {
  let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
    ^ (y as u32).wrapping_mul(0x85EB_CA77)
    ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
  h ^= h >> 15;
  h = h.wrapping_mul(0x2C1B_3C6D);
  h ^= h >> 12;
  i32::try_from(h % 100).expect("a remainder of 100 fits in i32")
}

/// The chest of a ruin of `size`, on the room floor (R354).
///
/// APPROX: the spec names the chest [L1383] but not its place. It stands
/// one block west of the doorway's column, at the middle of the depth.
fn chest_cell(size: [i32; 3]) -> (i32, i32, i32) {
  let [w, _, d] = size;
  (w / 2 - 1, DOOR_LOW, d / 2)
}

/// The block of a ruin cell of `size` from its local `x`, `y` and `z`
/// (R354).
///
/// `cold` gives stone bricks, mossy and cracked, and otherwise sandstone,
/// cut, chiselled and plain. The shell is kept as it is, except that
/// cells whose `roll` reaches the share kept are eroded to `None`, so the
/// terrain shows through. The room inside the shell and the doorway are
/// `None`, so water or air stays there.
fn cell(
  size: [i32; 3],
  cold: bool,
  x: i32,
  y: i32,
  z: i32,
) -> Option<BlockKind> {
  let [w, h, d] = size;
  if (x, y, z) == chest_cell(size) {
    return Some(BlockKind::Chest);
  }
  if !(0..w).contains(&x) || !(0..h).contains(&y) || !(0..d).contains(&z) {
    return None;
  }
  let shell = x == 0 || x == w - 1 || z == 0 || z == d - 1;
  let shell = shell || y == FLOOR || y == h - 1;
  if !shell {
    return None;
  }
  let doorway = z == d - 1 && x == w / 2;
  if doorway && (DOOR_LOW..=DOOR_HIGH).contains(&y) {
    return None;
  }
  let kept = if cold { COLD_KEPT } else { WARM_KEPT };
  let r = roll(x, y, z);
  if r >= kept {
    return None;
  }
  let kind = match (cold, r % 5, r % 3) {
    (true, 0, _) => RockKind::MossyStoneBricks,
    (true, 1, _) => RockKind::CrackedStoneBricks,
    (true, _, _) => RockKind::StoneBricks,
    (false, _, 0) => RockKind::ChiseledSandstone,
    (false, _, 1) => RockKind::CutSandstone,
    (false, _, _) => RockKind::Sandstone,
  };
  Some(BlockKind::Rock(kind))
}

/// The block of a cell of a small cold ruin (R354).
pub(crate) fn cold_small(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  cell(SMALL_SIZE, true, x, y, z)
}

/// The block of a cell of a big cold ruin (R354).
pub(crate) fn cold_big(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  cell(BIG_SIZE, true, x, y, z)
}

/// The block of a cell of a small warm ruin (R354).
pub(crate) fn warm_small(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  cell(SMALL_SIZE, false, x, y, z)
}

/// The block of a cell of a big warm ruin (R354).
pub(crate) fn warm_big(x: i32, y: i32, z: i32) -> Option<BlockKind> {
  cell(BIG_SIZE, false, x, y, z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    chest_cell, cold_big, cold_small, warm_big, warm_small, BIG_SIZE,
    SMALL_SIZE,
  };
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

  /// The ground the tests stand on, under the sea.
  const GROUND: i32 = 50;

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

  /// Whether the chest of a ruin at `origin` with `size` lies in `k`.
  fn chest_in_chunk(origin: BlockPos, size: [i32; 3], k: ChunkPos) -> bool {
    let (cx, _, cz) = chest_cell(size);
    let xs = k.min_block_x()..k.min_block_x() + CHUNK_WIDTH;
    let zs = k.min_block_z()..k.min_block_z() + CHUNK_WIDTH;
    xs.contains(&(origin.x + cx)) && zs.contains(&(origin.z + cz))
  }

  /// The first seed that puts an Ocean Ruin in chunk (0, 0) with its
  /// chest inside that chunk, in an ocean that takes the cold ruins
  /// (R354). Returns the seed, the origin and the name of the ruin.
  fn seed_with_ruin_in_chunk() -> (i64, BlockPos, &'static str) {
    let Placement::Spread(spread) = SetKind::OceanRuins.placement() else {
      panic!("the ocean ruin set is a spread set");
    };
    let k = ChunkPos::new(0, 0);
    let ground = |_: i32, _: i32| GROUND;
    for seed in 0..1_000_000_i64 {
      if spread.candidate_at(seed, k).is_none() {
        continue;
      }
      let region = biome_region(k, Biome::Ocean);
      let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
      for start in &starts {
        let size = start.ty.shape.map(|s| s.0);
        let Some(size) = size else {
          continue;
        };
        if chest_in_chunk(start.origin, size, k) {
          return (seed, start.origin, start.ty.name);
        }
      }
    }
    panic!("no seed in 1000000 gives a ruin with its chest in (0, 0)");
  }

  /// The count of cells of `size` that a rule gives, over the footprint.
  fn count_some(
    size: [i32; 3],
    rule: fn(i32, i32, i32) -> Option<BlockKind>,
  ) -> usize {
    let [w, h, d] = size;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if rule(x, y, z).is_some() {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r354_the_sizes_are_6_by_7_by_7_and_16_cubed() {
    assert_eq!(SMALL_SIZE, [6, 7, 7], "the small ruin [L1383]");
    assert_eq!(BIG_SIZE, [16, 16, 16], "the big ruin [L1383]");
  }

  #[test]
  fn r354_the_shell_has_solid_cells_of_both_styles() {
    assert!(count_some(SMALL_SIZE, cold_small) > 0, "cold shell");
    assert!(count_some(SMALL_SIZE, warm_small) > 0, "warm shell");
  }

  #[test]
  fn r354_the_room_is_left_open_except_its_chest() {
    let [w, h, d] = SMALL_SIZE;
    let chest = chest_cell(SMALL_SIZE);
    for y in 1..h - 1 {
      for z in 1..d - 1 {
        for x in 1..w - 1 {
          let want = if (x, y, z) == chest {
            Some(BlockKind::Chest)
          } else {
            None
          };
          assert_eq!(cold_small(x, y, z), want, "room cell {x} {y} {z}");
        }
      }
    }
    assert_eq!(warm_big(8, 8, 8), None, "the room of the big ruin");
  }

  #[test]
  fn r354_the_doorway_is_open_in_the_south_wall() {
    let [w, _, d] = SMALL_SIZE;
    assert_eq!(cold_small(w / 2, 1, d - 1), None, "the doorway");
    assert_eq!(cold_small(w / 2, 2, d - 1), None, "the doorway, higher");
  }

  #[test]
  fn r354_the_chest_is_inside_and_never_eroded() {
    for size in [SMALL_SIZE, BIG_SIZE] {
      let (x, y, z) = chest_cell(size);
      let rule = if size == SMALL_SIZE { cold_small } else { cold_big };
      assert_eq!(rule(x, y, z), Some(BlockKind::Chest), "{size:?}");
      assert!(x > 0 && z > 0, "the chest is inside the shell");
    }
  }

  #[test]
  fn r354_cold_ruins_are_stone_bricks_and_warm_ones_sandstone() {
    let [w, h, d] = BIG_SIZE;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          let Some(cold) = cold_big(x, y, z) else {
            continue;
          };
          let brick = matches!(
            cold,
            BlockKind::Rock(RockKind::StoneBricks)
              | BlockKind::Rock(RockKind::MossyStoneBricks)
              | BlockKind::Rock(RockKind::CrackedStoneBricks)
              | BlockKind::Chest
          );
          assert!(brick, "a cold cell is {cold:?}");
          if let Some(warm) = warm_big(x, y, z) {
            let sand = matches!(
              warm,
              BlockKind::Rock(RockKind::Sandstone)
                | BlockKind::Rock(RockKind::CutSandstone)
                | BlockKind::Rock(RockKind::ChiseledSandstone)
                | BlockKind::Chest
            );
            assert!(sand, "a warm cell is {warm:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r354_erosion_keeps_about_the_integrity_share_of_the_shell() {
    // The shell of the big ruin is 16 cubed less the 14 cubed room, that
    // is 1352 cells; the doorway (2) and the room chest are not kept.
    let shell = 16 * 16 * 16 - 14 * 14 * 14;
    let cold = count_some(BIG_SIZE, cold_big) as f64 / f64::from(shell);
    let warm = count_some(BIG_SIZE, warm_big) as f64 / f64::from(shell);
    assert!((0.85..=0.95).contains(&cold), "cold kept {cold}");
    assert!((0.75..=0.85).contains(&warm), "warm kept {warm}");
    assert!(cold > warm, "cold ruins keep more than warm ones");
  }

  #[test]
  fn r354_an_ocean_ruin_places_a_chest_in_chunk_zero() {
    let (seed, origin, name) = seed_with_ruin_in_chunk();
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
    let size = if name.contains("small") {
      SMALL_SIZE
    } else {
      BIG_SIZE
    };
    let (cx, cy, cz) = chest_cell(size);
    let at = BlockPos::new(origin.x + cx, origin.y + cy, origin.z + cz);
    let loot = if name.contains("small") {
      ChestLoot::OceanRuinSmall
    } else {
      ChestLoot::OceanRuinBig
    };
    assert!(pending.contains(&(at, loot)), "{name} has no chest at {at:?}");
  }

  #[test]
  fn r354_the_same_seed_places_the_same_ruin() {
    let (seed, origin, name) = seed_with_ruin_in_chunk();
    let k = ChunkPos::new(0, 0);
    let region = biome_region(k, Biome::Ocean);
    let ground = |_: i32, _: i32| GROUND;
    let first = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let again = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    assert_eq!(first, again, "the same seed gives the same starts");
    let start = first.iter().find(|s| s.ty.name == name);
    assert_eq!(start.map(|s| s.origin), Some(origin));
  }

  #[test]
  fn r354_a_ruin_is_not_placed_on_plains() {
    let (seed, _, _) = seed_with_ruin_in_chunk();
    let region = biome_region(ChunkPos::new(0, 0), Biome::Plains);
    let ground = |_: i32, _: i32| GROUND;
    let starts = collect_from(&region, seed, &ground, &STRUCTURE_TYPES);
    let ruin = starts.iter().any(|s| s.ty.name.contains("Ocean Ruin"));
    assert!(!ruin, "an ocean ruin was placed on plains");
  }
}
