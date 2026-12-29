//! FeatureStep: the decoration steps of Spec 2.12 in placement order.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, BlockStateId, FluidKind, RockKind,
};
use haiku_core::{BlockPos, DimensionHeights, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::carver::Carver;
use crate::carver_kind::CarverKind;
use crate::feature::Feature;
use crate::igloo;
use crate::lake::Lake;
use crate::large_vein::LargeVein;
use crate::monster_room;
use crate::ore_feature::OreFeature;
use crate::structure_start::StructureStart;
use crate::structure_starts;
use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Y of the top water block at sea level: the world fills Y 63 with water
/// too (L499, R522), where L423 names 62 (R572).
const TOP_WATER_Y: i32 = SEA_LEVEL;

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
/// steps in placement order. Step 2 (local modifications), the strongholds,
/// and the fluid springs are SHOULD or DEFER (architecture section 3.12) and
/// join this enum with their features. The two structure steps (Spec 3.1.4,
/// L1052 to L1054) take the starts of their own step (R351). The igloo is
/// built by `SurfaceStructures` on its own confined placement (R192).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FeatureStep {
  /// The classic carvers: caves, the extra underground cave and ravines
  /// (Spec 2.9.2, L777 to L783). Spec 2.12 places them after the surface
  /// rules and before every feature step (L895), so this step comes
  /// first. Built by R368 (`carver.rs`).
  Carving,
  /// Lakes, step 1 (Spec 2.12, L897): the surface and underground lava
  /// lakes of Spec 2.10.5 (L875). Built by R369 (`lake.rs`). The water
  /// lakes and the sulfur pools are not built (`lake.rs` notes).
  Lakes,
  /// Underground structures: the monster rooms (Spec 2.11, L899), then the
  /// starts of Buried Treasure, Mineshafts, Trail Ruins and Trial Chambers
  /// (Spec 3.1.4, L1052). Built so far: the monster rooms (R352), the
  /// Buried Treasure (R352), and the Mineshaft and Mesa Mineshaft (R355).
  /// The other types write nothing (R351).
  UndergroundStructures,
  /// Surface structures: the igloo (Spec 3.1.4, L1046 to L1058), then the
  /// starts of the surface types (L1053).
  SurfaceStructures,
  /// Underground ores, large veins and underwater magma (step 6, L902).
  UndergroundOres,
  /// Underground decoration: Ancient City, Nether Fortress and Nether
  /// Fossil (Spec 3.1.4, L1054). No type is built yet, so the step writes
  /// nothing (R351).
  UndergroundDecoration,
  /// Trees, flowers, grass, mushrooms and plants (step 9, L905).
  VegetalDecoration,
  /// The freeze-top-layer pass (step 10, L906).
  TopLayerModification,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FeatureStep {
  /// The v1 steps in the order of Spec 2.9.2, 2.12 and 3.1.4.
  pub(crate) const ALL: [FeatureStep; 8] = [
    FeatureStep::Carving,
    FeatureStep::Lakes,
    FeatureStep::UndergroundStructures,
    FeatureStep::SurfaceStructures,
    FeatureStep::UndergroundOres,
    FeatureStep::UndergroundDecoration,
    FeatureStep::VegetalDecoration,
    FeatureStep::TopLayerModification,
  ];

  /// Places this step into the centre chunk of `region`.
  ///
  /// `temperature` gives the biome temperature at a position (L614), which
  /// the top layer reads. `vegetal` places the trees and plants of step
  /// 9 (section 2.10): their types TreeKind and PlantPatch are not this
  /// file's, so the caller supplies that placement and this step only
  /// fixes its place in the order. `starts` are the structure starts of
  /// the chunk, fixed before any step ran (Spec 3.1.4, L1048), and `ground`
  /// gives the raw ground height at a column, for terrain adaptation.
  /// `lakes` are the lava lakes of the chunk, drawn before any step ran, in
  /// the order in which they are written (`lake::lakes_near`, R657).
  /// `fluid` is the aquifer answer for a block of the centre chunk, which
  /// the carvers read for the fluid of the space they cut (Spec 2.4).
  #[allow(clippy::too_many_arguments)]
  pub(crate) fn run(
    self,
    region: &mut ChunkRegion,
    seed: i64,
    temperature: &dyn Fn(BlockPos) -> f64,
    vegetal: &dyn Fn(&mut ChunkRegion, i64),
    starts: &[StructureStart<'_>],
    ground: &dyn Fn(i32, i32) -> i32,
    lakes: &[Lake],
    fluid: &dyn Fn(BlockPos) -> Option<Option<FluidKind>>,
  ) {
    match self {
      FeatureStep::Carving => {
        for kind in CarverKind::ALL {
          Carver::new(kind).carve(region, seed, fluid);
        }
      }
      FeatureStep::Lakes => {
        for lake in lakes {
          lake.write(region);
        }
      }
      FeatureStep::UndergroundStructures => {
        monster_room::place(region, seed);
        structure_starts::write_step(region, starts, self, ground);
      }
      FeatureStep::SurfaceStructures => {
        igloo::place(region, seed);
        structure_starts::write_step(region, starts, self, ground);
      }
      FeatureStep::UndergroundOres => place_underground_ores(region, seed),
      FeatureStep::UndergroundDecoration => {
        structure_starts::write_step(region, starts, self, ground);
      }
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
/// A top water block that is a source, lies under open sky and has a
/// temperature below the freezing limit turns into ice, with a snow layer
/// on top. Its neighbours do not count: "only edges freeze" is a rule of
/// the weather (L253), not of this pass, and reading them made the ice
/// depend on the order in which the chunks were decorated (R572). The
/// holes in the ice of a frozen ocean come from the temperature (L613).
/// Snow cannot be put on ice (L1611); what this pass lays there stays by
/// the exception of `block_updates::update` (R581).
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
  use super::{ocean_floor_y, FeatureStep, MAGMA_BIOMES, SEA_LEVEL};
  use crate::biome_source::STAGE_A_FOLD;
  use crate::lake::{lakes_near, Lake};
  use crate::lake_kind::LakeKind;
  use crate::monster_room::MonsterRoom;
  use haiku_content::{BlockKind, Content, FluidKind, RockKind};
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

  /// The fluid answer of a world without aquifers: air everywhere.
  fn air(_: BlockPos) -> Option<Option<FluidKind>> {
    Some(None)
  }

  /// Runs the top layer with a constant temperature and no vegetation.
  fn run_top_layer(region: &mut ChunkRegion, temperature: f64) {
    let warm = |_: BlockPos| temperature;
    let no_plants = |_: &mut ChunkRegion, _: i64| {};
    let ground = |_: i32, _: i32| 64;
    FeatureStep::TopLayerModification.run(
      region,
      1,
      &warm,
      &no_plants,
      &[],
      &ground,
      &[],
      &air,
    );
  }

  #[test]
  fn steps_run_in_spec_order() {
    assert_eq!(FeatureStep::ALL.len(), 8);
    assert_eq!(FeatureStep::ALL[0], FeatureStep::Carving);
    assert_eq!(FeatureStep::ALL[1], FeatureStep::Lakes);
    assert_eq!(FeatureStep::ALL[2], FeatureStep::UndergroundStructures);
    assert_eq!(FeatureStep::ALL[3], FeatureStep::SurfaceStructures);
    assert_eq!(FeatureStep::ALL[4], FeatureStep::UndergroundOres);
    assert_eq!(FeatureStep::ALL[5], FeatureStep::UndergroundDecoration);
    assert_eq!(FeatureStep::ALL[6], FeatureStep::VegetalDecoration);
    assert_eq!(FeatureStep::ALL[7], FeatureStep::TopLayerModification);
  }

  #[test]
  fn r368_the_carvers_come_before_every_other_step() {
    assert_eq!(FeatureStep::ALL.first(), Some(&FeatureStep::Carving));
  }

  #[test]
  fn r369_the_lakes_come_after_the_carvers() {
    let lakes = FeatureStep::ALL
      .iter()
      .position(|s| *s == FeatureStep::Lakes);
    let carving = FeatureStep::ALL
      .iter()
      .position(|s| *s == FeatureStep::Carving);
    assert_eq!(lakes, Some(1), "the lakes are not the second step");
    assert!(carving < lakes, "the lakes run before the carvers");
  }

  #[test]
  fn r369_the_lake_step_writes_lava_into_the_centre() {
    let source = ChunkPos::new(0, 0);
    let seed = (1..=1_000_000_i64)
      .find(|&seed| {
        let mut rng = Rng::for_chunk(seed, LakeKind::Surface.salt(), source);
        Lake::draw(LakeKind::Surface, &mut rng, source, &flat_70).is_some()
      })
      .expect("a seed starts a surface lake in the centre chunk");
    let mut region = region_with_pool();
    let warm = |_: BlockPos| 0.5_f64;
    let no_plants = |_: &mut ChunkRegion, _: i64| {};
    let lakes = lakes_near(seed, source, &flat_70, &flat_70);
    FeatureStep::Lakes.run(
      &mut region,
      seed,
      &warm,
      &no_plants,
      &[],
      &flat_70,
      &lakes,
      &air,
    );
    let mut lava = 0_u32;
    for y in DimensionHeights::OVERWORLD.min_y..=70 {
      for z in 0..16 {
        for x in 0..16 {
          if kind(&region, BlockPos::new(x, y, z)) == BlockKind::Lava {
            lava += 1;
          }
        }
      }
    }
    assert!(lava > 0, "the lake step placed no lava in the centre");
  }

  /// Flat ground at Y 70, for the lake tests of this module.
  fn flat_70(_: i32, _: i32) -> i32 {
    70
  }

  #[test]
  fn r368_the_carving_step_cuts_the_centre_stone() {
    let carved = (1..=8_i64).any(|seed| {
      let mut region = region_with_pool();
      let warm = |_: BlockPos| 0.5_f64;
      let no_plants = |_: &mut ChunkRegion, _: i64| {};
      let ground = |_: i32, _: i32| 64;
      FeatureStep::Carving.run(
        &mut region,
        seed,
        &warm,
        &no_plants,
        &[],
        &ground,
        &[],
        &air,
      );
      let heights = DimensionHeights::OVERWORLD;
      (heights.min_y..=60).any(|y| {
        (0..16).any(|z| {
          (0..16).any(|x| {
            kind(&region, BlockPos::new(x, y, z)) == BlockKind::Air
          })
        })
      })
    });
    assert!(carved, "no seed of 1 to 8 cut the centre chunk's stone");
  }

  #[test]
  fn r351_the_underground_structures_come_before_the_surface() {
    let under = FeatureStep::ALL
      .iter()
      .position(|s| *s == FeatureStep::UndergroundStructures);
    let surface = FeatureStep::ALL
      .iter()
      .position(|s| *s == FeatureStep::SurfaceStructures);
    assert!(under < surface, "underground runs after the surface");
  }

  #[test]
  fn r352_the_monster_rooms_are_written_in_the_underground_step() {
    let mut region = region_with_pool();
    // R578: few attempts are kept, so a seed is taken that has a room here.
    let centre = region.center();
    let seed = (1..1_000)
      .find(|seed| {
        let tried = MonsterRoom::attempts(*seed, centre);
        tried.iter().any(|r| r.is_kept(*seed) && r.spawner().y < 50)
      })
      .expect("a room in 1000 seeds");
    let warm = |_: BlockPos| 0.5_f64;
    let no_plants = |_: &mut ChunkRegion, _: i64| {};
    let ground = |_: i32, _: i32| 64;
    FeatureStep::UndergroundStructures.run(
      &mut region,
      seed,
      &warm,
      &no_plants,
      &[],
      &ground,
      &[],
      &air,
    );
    let heights = DimensionHeights::OVERWORLD;
    let mut spawners = 0_u32;
    for y in heights.min_y..=60 {
      for z in 0..16 {
        for x in 0..16 {
          if kind(&region, BlockPos::new(x, y, z)) == BlockKind::Spawner {
            spawners += 1;
          }
        }
      }
    }
    assert!(spawners > 0, "no monster room in the underground step");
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

  /// Puts one layer of still water at Y 61 over the region's nine chunks,
  /// a sea with no shore in reach, and ice on the columns `frozen` names.
  fn sea_region(frozen: &dyn Fn(i32, i32) -> bool) -> ChunkRegion {
    let mut region = region_with_pool();
    let content = region.content();
    let water = content.blocks.default_state(BlockKind::Water);
    let ice = content.blocks.default_state(BlockKind::Ice);
    let air = content.blocks.default_state(BlockKind::Air);
    // The pool of the shared region stands one block higher.
    region.set_block(BlockPos::new(5, 62, 5), air);
    for z in -16..32 {
      for x in -16..32 {
        let state = if frozen(x, z) { ice } else { water };
        region.set_block(BlockPos::new(x, 61, z), state);
      }
    }
    region
  }

  #[test]
  fn r572_cold_open_water_freezes_whole_whatever_its_neighbours_hold() {
    // A sea with no shore, and the same sea beside a chunk in the west
    // that was decorated first and holds ice: the centre is the same.
    let open = |_: i32, _: i32| false;
    let west = |x: i32, _: i32| x < 0;
    let cases: [&dyn Fn(i32, i32) -> bool; 2] = [&open, &west];
    for frozen in cases {
      let mut region = sea_region(frozen);
      run_top_layer(&mut region, 0.0);
      for z in 0..16 {
        for x in 0..16 {
          let at = BlockPos::new(x, 61, z);
          assert_eq!(kind(&region, at), BlockKind::Ice, "{at:?}");
          let snow = at.add(0, 1, 0);
          assert_eq!(kind(&region, snow), BlockKind::SnowLayer, "{at:?}");
        }
      }
      // The pass writes the centre chunk only.
      let east = BlockPos::new(16, 61, 8);
      assert_eq!(kind(&region, east), BlockKind::Water);
    }
  }

  #[test]
  fn r572_a_floor_just_under_the_top_water_block_is_an_ocean_floor() {
    let mut region = region_with_pool();
    let content = region.content();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let water = content.blocks.default_state(BlockKind::Water);
    // The generator fills the sea up to SEA_LEVEL, so the heights come
    // from there and not from the TOP_WATER_Y that is under test.
    let floor = SEA_LEVEL - 1;
    for y in 61..=floor {
      region.set_block(BlockPos::new(5, y, 5), stone);
    }
    region.set_block(BlockPos::new(5, SEA_LEVEL, 5), water);
    assert_eq!(ocean_floor_y(&region, 5, 5), Some(floor));
  }

  #[test]
  fn stage_a_variants_keep_the_magma_rule_of_their_fold() {
    for (new, fold) in STAGE_A_FOLD {
      let listed = MAGMA_BIOMES.contains(&new);
      assert_eq!(listed, MAGMA_BIOMES.contains(&fold), "{new:?}");
    }
  }
}
