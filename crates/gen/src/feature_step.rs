//! FeatureStep: the decoration steps of Spec 2.12 in placement order.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, BlockStateId, RockKind};
use haiku_core::{BlockPos, DimensionHeights, Direction, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::feature::Feature;
use crate::igloo;
use crate::large_vein::LargeVein;
use crate::ore_feature::OreFeature;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Y of the top water block at sea level (L423).
const TOP_WATER_Y: i32 = 62;

/// Temperature below which water freezes (L614).
const FREEZE_TEMPERATURE: f64 = 0.15;

/// Fewest underwater magma attempts in a chunk (L761).
const MAGMA_MIN_ATTEMPTS: i32 = 44;

/// Most underwater magma attempts in a chunk (L761).
const MAGMA_MAX_ATTEMPTS: i32 = 52;

/// Depths a magma candidate may take below the ocean floor (L761).
///
/// The choices are the floor itself and up to 2 blocks under it.
const MAGMA_DEPTH_CHOICES: u32 = 3;

/// Chance that a magma candidate is placed (L761).
const MAGMA_CHANCE: f64 = 0.5;

/// The biomes whose ocean floors take underwater magma (L669, L672).
///
/// Stage A: the variants that fold to Ocean or Frozen Ocean are listed
/// too, so each keeps the magma rule of its fold (biome_source.rs).
const MAGMA_BIOMES: [Biome; 10] = [
  Biome::Ocean,
  Biome::FrozenOcean,
  Biome::MushroomFields,
  Biome::DeepOcean,
  Biome::ColdOcean,
  Biome::DeepColdOcean,
  Biome::DeepFrozenOcean,
  Biome::LukewarmOcean,
  Biome::DeepLukewarmOcean,
  Biome::WarmOcean,
];

/// Salt of the underwater magma stream (architecture 4.9).
const MAGMA_SALT: u64 = 10_100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the decoration steps of Spec 2.12 that v1 runs.
///
/// The variants are listed in spec order, so iterating `ALL` runs the
/// steps in placement order. Steps 0 to 3, 5 and 7 to 8 are SHOULD or
/// DEFER (architecture section 3.12) and join this enum with their
/// features. Step 4 holds the igloo alone, since structures are DEFER
/// in the v1 scope and the igloo is the one set the user asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FeatureStep {
  /// Surface structures: the igloo (step 4, Spec 3.1.4, L1046 to L1058).
  SurfaceStructures,
  /// Underground ores, large veins and underwater magma (step 6, L902).
  UndergroundOres,
  /// Trees, flowers, grass, mushrooms and plants (step 9, L905).
  VegetalDecoration,
  /// The freeze-top-layer pass (step 10, L906).
  TopLayerModification,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FeatureStep {
  /// The v1 steps in the order of Spec 2.12.
  pub(crate) const ALL: [FeatureStep; 4] = [
    FeatureStep::SurfaceStructures,
    FeatureStep::UndergroundOres,
    FeatureStep::VegetalDecoration,
    FeatureStep::TopLayerModification,
  ];

  /// Places this step into the centre chunk of `region`.
  ///
  /// `temperature` gives the biome temperature at a position (L614), which
  /// the top layer reads. `vegetal` places the trees and plants of step
  /// 9 (section 2.10): their types TreeKind and PlantPatch are not this
  /// file's, so the caller supplies that placement and this step only
  /// fixes its place in the order.
  pub(crate) fn run(
    self,
    region: &mut ChunkRegion,
    seed: i64,
    temperature: &dyn Fn(BlockPos) -> f64,
    vegetal: &dyn Fn(&mut ChunkRegion, i64),
  ) {
    match self {
      FeatureStep::SurfaceStructures => igloo::place(region, seed),
      FeatureStep::UndergroundOres => place_underground_ores(region, seed),
      FeatureStep::VegetalDecoration => vegetal(region, seed),
      FeatureStep::TopLayerModification => {
        freeze_top_layer(region, temperature);
      }
    }
  }
}

/// Writes the large veins, then the ore table, then underwater magma.
///
/// The veins come first so that the ordinary ores are added after them
/// (L758).
fn place_underground_ores(region: &mut ChunkRegion, seed: i64) {
  LargeVein::new(seed).apply(region);
  for feature in OreFeature::overworld() {
    feature.place(region, seed);
  }
  place_underwater_magma(region, seed);
}

/// Places magma blocks on the ocean floors of the centre chunk (L761).
///
/// Each attempt picks a column, the depth below its floor, and a random
/// half of the candidates that sit on a floor material.
fn place_underwater_magma(region: &mut ChunkRegion, seed: i64) {
  let center = region.center();
  let content = region.content();
  let magma = content.blocks.default_state(BlockKind::MagmaBlock);
  let mut rng = Rng::for_chunk(seed, MAGMA_SALT, center);
  let attempts = rng.range_i32(MAGMA_MIN_ATTEMPTS, MAGMA_MAX_ATTEMPTS);
  for _ in 0..attempts {
    let x = center.min_block_x() + rng.range_i32(0, CHUNK_WIDTH - 1);
    let z = center.min_block_z() + rng.range_i32(0, CHUNK_WIDTH - 1);
    let depth = rng.below(MAGMA_DEPTH_CHOICES) as i32;
    if !MAGMA_BIOMES.contains(&region.biome(BlockPos::new(x, 0, z))) {
      continue;
    }
    let Some(floor) = ocean_floor_y(region, x, z) else {
      continue;
    };
    let pos = BlockPos::new(x, floor - depth, z);
    if !is_magma_floor(kind_at(region, pos)) {
      continue;
    }
    if rng.chance(MAGMA_CHANCE) {
      region.set_block(pos, magma);
    }
  }
}

/// The y of the solid floor under open water in column (`x`, `z`).
///
/// Scans down from the top water block. Returns `None` when there is no
/// water over the floor, or when air lies under the water.
fn ocean_floor_y(region: &ChunkRegion, x: i32, z: i32) -> Option<i32> {
  let lowest = DimensionHeights::OVERWORLD.min_y;
  let mut water_above = false;
  for y in (lowest..=TOP_WATER_Y).rev() {
    match kind_at(region, BlockPos::new(x, y, z)) {
      BlockKind::Water => water_above = true,
      BlockKind::Air => return None,
      _ => return water_above.then_some(y),
    }
  }
  None
}

/// Whether `kind` is a floor material that underwater magma may take.
fn is_magma_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Gravel
      | BlockKind::Sand
      | BlockKind::Dirt
      | BlockKind::Clay
      | BlockKind::Rock(RockKind::Stone)
  )
}

/// Freezes the still water of the centre chunk that is cold enough (L614).
///
/// A top water block that is a source, lies under open sky, has a
/// temperature below the freezing limit, and is not surrounded by water on
/// all four sides turns into ice, with a snow layer on top.
///
/// The block-light test of the rule (below 10) is not coded: no block
/// emits light before this step, so block light is zero at generation.
fn freeze_top_layer(
  region: &mut ChunkRegion,
  temperature: &dyn Fn(BlockPos) -> f64,
) {
  let center = region.center();
  let content = region.content();
  let ice = content.blocks.default_state(BlockKind::Ice);
  let snow = content.blocks.default_state(BlockKind::SnowLayer);
  for lz in 0..CHUNK_WIDTH {
    for lx in 0..CHUNK_WIDTH {
      let x = center.min_block_x() + lx;
      let z = center.min_block_z() + lz;
      let Some(top) = top_block_y(region, x, z) else {
        continue;
      };
      let pos = BlockPos::new(x, top, z);
      if !is_still_water(region, pos) {
        continue;
      }
      if temperature(pos) >= FREEZE_TEMPERATURE {
        continue;
      }
      if surrounded_by_water(region, pos) {
        continue;
      }
      region.set_block(pos, ice);
      let above = pos.add(0, 1, 0);
      if region.contains(above) {
        region.set_block(above, snow);
      }
    }
  }
}

/// The y of the highest non-air block of column (`x`, `z`), if any.
fn top_block_y(region: &ChunkRegion, x: i32, z: i32) -> Option<i32> {
  let heights = DimensionHeights::OVERWORLD;
  (heights.min_y..=heights.max_y())
    .rev()
    .find(|&y| region.block(BlockPos::new(x, y, z)) != BlockStateId::AIR)
}

/// Whether `pos` holds a water source block.
fn is_still_water(region: &ChunkRegion, pos: BlockPos) -> bool {
  let content = region.content();
  let state = region.block(pos);
  content.blocks.kind_of(state) == BlockKind::Water
    && content
      .blocks
      .info(state)
      .fluid
      .is_some_and(|f| f.is_source())
}

/// Whether all four horizontal neighbours of `pos` are water.
///
/// A neighbour outside the region is not water.
fn surrounded_by_water(region: &ChunkRegion, pos: BlockPos) -> bool {
  Direction::HORIZONTAL.into_iter().all(|d| {
    let n = pos.offset(d);
    region.contains(n) && kind_at(region, n) == BlockKind::Water
  })
}

/// The kind of the block at `pos`.
///
/// # Panics
///
/// When `pos` lies outside the region's columns.
fn kind_at(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
  region.content().blocks.kind_of(region.block(pos))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{FeatureStep, MAGMA_BIOMES};
  use crate::biome_source::STAGE_A_FOLD;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// A region of stone to Y 60, with one column of water at (5, 5).
  ///
  /// The water fills Y 61 and Y 62 of the centre chunk's column (5, 5),
  /// so its top block has four dry neighbours.
  fn region_with_pool() -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let water = content.blocks.default_state(BlockKind::Water);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=60 {
              chunk.set_raw(lx, y, lz, stone, content);
            }
          }
        }
        if dx == 0 && dz == 0 {
          for y in 61..=62 {
            chunk.set_raw(5, y, 5, water, content);
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// Runs the top layer with a constant temperature and no vegetation.
  fn run_top_layer(region: &mut ChunkRegion, temperature: f64) {
    let warm = |_: BlockPos| temperature;
    let no_plants = |_: &mut ChunkRegion, _: i64| {};
    FeatureStep::TopLayerModification.run(region, 1, &warm, &no_plants);
  }

  #[test]
  fn steps_run_in_spec_order() {
    assert_eq!(FeatureStep::ALL[0], FeatureStep::SurfaceStructures);
    assert_eq!(FeatureStep::ALL[1], FeatureStep::UndergroundOres);
    assert_eq!(FeatureStep::ALL[2], FeatureStep::VegetalDecoration);
    assert_eq!(FeatureStep::ALL[3], FeatureStep::TopLayerModification);
  }

  #[test]
  fn cold_water_freezes_and_takes_snow() {
    let mut region = region_with_pool();
    run_top_layer(&mut region, 0.0);
    let top = BlockPos::new(5, 62, 5);
    assert_eq!(kind(&region, top), BlockKind::Ice);
    assert_eq!(kind(&region, top.add(0, 1, 0)), BlockKind::SnowLayer);
  }

  #[test]
  fn warm_water_stays_water() {
    let mut region = region_with_pool();
    run_top_layer(&mut region, 0.5);
    assert_eq!(kind(&region, BlockPos::new(5, 62, 5)), BlockKind::Water);
  }

  #[test]
  fn stage_a_variants_keep_the_magma_rule_of_their_fold() {
    for (new, fold) in STAGE_A_FOLD {
      let listed = MAGMA_BIOMES.contains(&new);
      assert_eq!(listed, MAGMA_BIOMES.contains(&fold), "{new:?}");
    }
  }
}
