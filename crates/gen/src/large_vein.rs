//! LargeVein: noise copper and iron veins (Spec 2.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, MineralKind, OreKind, RockKind};
use haiku_core::{mix64, BlockPos, GradientNoise, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::ore_host::OreHost;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lowest Y of the copper vein band (L755).
const COPPER_MIN_Y: i32 = 0;

/// Highest Y of the copper vein band (L755).
const COPPER_MAX_Y: i32 = 49;

/// Lowest Y of the iron vein band (L756).
const IRON_MIN_Y: i32 = -60;

/// Highest Y of the iron vein band (L756).
const IRON_MAX_Y: i32 = -9;

/// Veininess a position needs to be inside a vein (L757).
const VEIN_SIZE: f64 = 0.4;

/// Blocks from a band edge over which the size needed rises (L757).
const EDGE_FADE_BLOCKS: i32 = 20;

/// Extra veininess needed per block nearer a band edge (L757).
const EDGE_FADE_STEP: f64 = 0.01;

/// Ridge magnitude below which a position is inside a vein (L757).
const RIDGE_LIMIT: f64 = 0.08;

/// Ore chance at the smallest vein size (L757).
const RICHNESS_LOW: f64 = 0.1;

/// Ore chance at the largest vein size (L757).
const RICHNESS_HIGH: f64 = 0.3;

/// Veininess at which the ore chance reaches its highest value (L757).
const RICHNESS_SIZE_HIGH: f64 = 0.6;

/// Gap noise above which ore may appear in a vein (L757).
const GAP_LIMIT: f64 = -0.3;

/// Chance that an ore position is a raw block instead (L755, L756).
const RAW_CHANCE: f64 = 0.02;

/// Wavelength of the veininess noise, in blocks (own tunable, R90).
///
/// The noise is our own gradient field, so its scale is APPROX.
const VEININESS_WAVELENGTH: f64 = 24.0;

/// Wavelength of the two ridge noises, in blocks (own tunable, R90).
const RIDGE_WAVELENGTH: f64 = 6.0;

/// Wavelength of the gap noise, in blocks (own tunable, R90).
const GAP_WAVELENGTH: f64 = 12.0;

/// Salt of the veininess field (architecture 4.9).
const SALT_VEININESS: u64 = 20_000;

/// Salt of the first ridge field (architecture 4.9).
const SALT_RIDGE_A: u64 = 20_001;

/// Salt of the second ridge field (architecture 4.9).
const SALT_RIDGE_B: u64 = 20_002;

/// Salt of the gap field (architecture 4.9).
const SALT_GAP: u64 = 20_003;

/// Salt of the per-block ore and raw rolls (architecture 4.9).
const SALT_VEIN_ROLL: u64 = 20_004;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The large copper and iron veins of one world (Spec 2.8.3).
///
/// A vein is a function of position: four gradient fields decide where
/// it is, and a per-block roll decides ore or filler. Copper veins are
/// positive veininess from Y 0 to Y 49 with granite filler, and iron
/// veins are negative veininess from Y -60 to Y -9 with tuff filler.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LargeVein {
  /// World seed, for the per-block rolls.
  seed: i64,
  /// Veininess: the sign picks copper or iron, the size picks a vein.
  veininess: GradientNoise,
  /// First ridge field, one of the two that carve the vein shape.
  ridge_a: GradientNoise,
  /// Second ridge field, one of the two that carve the vein shape.
  ridge_b: GradientNoise,
  /// Gap field: below its limit a vein has no ore.
  gap: GradientNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LargeVein {
  /// The vein fields of the world with `seed`.
  pub(crate) fn new(seed: i64) -> LargeVein {
    LargeVein {
      seed,
      veininess: field(seed, SALT_VEININESS),
      ridge_a: field(seed, SALT_RIDGE_A),
      ridge_b: field(seed, SALT_RIDGE_B),
      gap: field(seed, SALT_GAP),
    }
  }

  /// The block a large vein wants at `pos`, or `None` outside every vein.
  ///
  /// The caller decides whether the block at `pos` may be replaced (see
  /// `apply`). The answer depends on `pos` and the seed only.
  pub(crate) fn block_at(&self, pos: BlockPos) -> Option<BlockKind> {
    let v = self.veininess.sample3(
      scaled(pos.x, VEININESS_WAVELENGTH),
      scaled(pos.y, VEININESS_WAVELENGTH),
      scaled(pos.z, VEININESS_WAVELENGTH),
    );
    let copper = v > 0.0;
    let (min_y, max_y) = if copper {
      (COPPER_MIN_Y, COPPER_MAX_Y)
    } else {
      (IRON_MIN_Y, IRON_MAX_Y)
    };
    if pos.y < min_y || pos.y > max_y {
      return None;
    }
    let edge = (pos.y - min_y).min(max_y - pos.y);
    let fade = EDGE_FADE_STEP * f64::from((EDGE_FADE_BLOCKS - edge).max(0));
    if v.abs() < VEIN_SIZE + fade {
      return None;
    }
    let ridge_a = self.ridge_a.sample3(
      scaled(pos.x, RIDGE_WAVELENGTH),
      scaled(pos.y, RIDGE_WAVELENGTH),
      scaled(pos.z, RIDGE_WAVELENGTH),
    );
    let ridge_b = self.ridge_b.sample3(
      scaled(pos.x, RIDGE_WAVELENGTH),
      scaled(pos.y, RIDGE_WAVELENGTH),
      scaled(pos.z, RIDGE_WAVELENGTH),
    );
    if ridge_a.abs().max(ridge_b.abs()) >= RIDGE_LIMIT {
      return None;
    }
    let t = (v.abs() - VEIN_SIZE) / (RICHNESS_SIZE_HIGH - VEIN_SIZE);
    let richness =
      RICHNESS_LOW + (RICHNESS_HIGH - RICHNESS_LOW) * t.clamp(0.0, 1.0);
    let gap = self.gap.sample3(
      scaled(pos.x, GAP_WAVELENGTH),
      scaled(pos.y, GAP_WAVELENGTH),
      scaled(pos.z, GAP_WAVELENGTH),
    );
    let mut rng = Rng::for_block(self.seed, SALT_VEIN_ROLL, pos);
    let ore = gap > GAP_LIMIT && rng.chance(richness);
    let (filler, ore_block, raw_block) = if copper {
      (
        BlockKind::Rock(RockKind::Granite),
        BlockKind::Ore(OreKind::Copper),
        BlockKind::MineralBlock(MineralKind::RawCopper),
      )
    } else {
      (
        BlockKind::Rock(RockKind::Tuff),
        BlockKind::DeepslateOre(OreKind::Iron),
        BlockKind::MineralBlock(MineralKind::RawIron),
      )
    };
    if !ore {
      return Some(filler);
    }
    if rng.chance(RAW_CHANCE) {
      Some(raw_block)
    } else {
      Some(ore_block)
    }
  }

  /// Overrides the base rock of the centre chunk with vein blocks.
  ///
  /// Only the centre chunk is visited. A vein is a function of position,
  /// so each decorated chunk writes its own columns and the result does
  /// not depend on which neighbour is decorated first. Runs before the
  /// ordinary ores are placed (L758).
  pub(crate) fn apply(&self, region: &mut ChunkRegion) {
    let center = region.center();
    let content = region.content();
    for lz in 0..CHUNK_WIDTH {
      for lx in 0..CHUNK_WIDTH {
        let x = center.min_block_x() + lx;
        let z = center.min_block_z() + lz;
        for y in IRON_MIN_Y..=COPPER_MAX_Y {
          let pos = BlockPos::new(x, y, z);
          let host = content.blocks.kind_of(region.block(pos));
          if OreHost::of(host).is_none() {
            continue;
          }
          if let Some(kind) = self.block_at(pos) {
            region.set_block(pos, content.blocks.default_state(kind));
          }
        }
      }
    }
  }
}

/// A gradient field seeded from the world seed and `salt` (architecture
/// 4.9).
fn field(seed: i64, salt: u64) -> GradientNoise {
  GradientNoise::new(&mut Rng::new(mix64(seed as u64 ^ salt)))
}

/// A block coordinate in lattice units of a field with `wavelength`.
fn scaled(coordinate: i32, wavelength: f64) -> f64 {
  f64::from(coordinate) / wavelength
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::LargeVein;
  use haiku_content::{BlockKind, Content, MineralKind, OreKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// A region of stone from Y -64 to 100 around the origin chunk.
  fn stone_region() -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=100 {
              chunk.set_raw(lx, y, lz, stone, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  /// Every position of a 128 by 128 square at height `y`.
  fn square(y: i32) -> impl Iterator<Item = BlockPos> {
    (-64..64)
      .flat_map(move |z| (-64..64).map(move |x| BlockPos::new(x, y, z)))
  }

  #[test]
  fn the_same_seed_gives_the_same_veins() {
    let a = LargeVein::new(42);
    let b = LargeVein::new(42);
    for pos in square(20) {
      assert_eq!(a.block_at(pos), b.block_at(pos));
    }
  }

  #[test]
  fn nothing_outside_the_bands() {
    let vein = LargeVein::new(1);
    for y in [50, 80, 120, -8, -4, -1] {
      for pos in square(y) {
        assert_eq!(vein.block_at(pos), None, "a vein at {pos:?}");
      }
    }
  }

  #[test]
  fn copper_and_iron_blocks_sit_in_their_bands() {
    let vein = LargeVein::new(7);
    let copper = [
      BlockKind::Rock(RockKind::Granite),
      BlockKind::Ore(OreKind::Copper),
      BlockKind::MineralBlock(MineralKind::RawCopper),
    ];
    let iron = [
      BlockKind::Rock(RockKind::Tuff),
      BlockKind::DeepslateOre(OreKind::Iron),
      BlockKind::MineralBlock(MineralKind::RawIron),
    ];
    for y in -60..=49 {
      for pos in square(y) {
        let Some(kind) = vein.block_at(pos) else {
          continue;
        };
        if copper.contains(&kind) {
          assert!((0..=49).contains(&y), "copper at {pos:?}");
        } else {
          assert!(iron.contains(&kind), "unexpected {kind:?}");
          assert!((-60..=-9).contains(&y), "iron at {pos:?}");
        }
      }
    }
  }

  #[test]
  fn veins_exist_in_the_bands() {
    let vein = LargeVein::new(7);
    let found = square(25).filter(|p| vein.block_at(*p).is_some()).count();
    assert!(found > 0, "no copper vein in a 128 by 128 square");
  }

  #[test]
  fn r370_large_veins_stay_in_their_bands() {
    let mut written = 0_u32;
    for seed in 1..=4_i64 {
      let mut region = stone_region();
      let stone = region
        .content()
        .blocks
        .default_state(BlockKind::Rock(RockKind::Stone));
      LargeVein::new(seed).apply(&mut region);
      for y in -64..=100 {
        for z in 0..16 {
          for x in 0..16 {
            let pos = BlockPos::new(x, y, z);
            if region.block(pos) == stone {
              continue;
            }
            written += 1;
            assert!((-60..=49).contains(&y), "a vein at {pos:?}");
          }
        }
      }
    }
    assert!(written > 0, "no large vein was written");
  }

  #[test]
  fn r370_the_same_seed_gives_the_same_large_veins() {
    let mut first = stone_region();
    let mut second = stone_region();
    LargeVein::new(7).apply(&mut first);
    LargeVein::new(7).apply(&mut second);
    for y in -64..=100 {
      for z in 0..16 {
        for x in 0..16 {
          let pos = BlockPos::new(x, y, z);
          assert_eq!(first.block(pos), second.block(pos), "at {pos:?}");
        }
      }
    }
  }
}
