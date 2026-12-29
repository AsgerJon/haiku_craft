//! SurfaceBuilder: surface rules and the deepslate gradient (Spec 2.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, Content, RockKind};
use haiku_core::{
  mix64, BlockPos, ChunkPos, DimensionHeights, OctaveNoise, Rng, CHUNK_WIDTH,
};
use haiku_world::Chunk;

use crate::terrain_shaper::{TerrainShaper, SEA_LEVEL};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Layers of Sandstone that a sandy column holds below its surface depth
/// (APPROX, R572: L697 puts Sandstone "further down" and names no depth).
const SANDSTONE_EXTRA: f64 = 4.0;

/// Constant part of the surface depth, in blocks (L688).
const DEPTH_BASE: f64 = 3.0;

/// Scale of the surface noise in the surface depth (L688).
const DEPTH_SCALE: f64 = 2.75;

/// Largest random addition to the surface depth (L688, inferred).
const DEPTH_JITTER: f64 = 0.25;

/// Wavelength of the first octave of the surface noises, in blocks
/// (L460: first octave 2^6).
const SURFACE_WAVELENGTH: f64 = 64.0;

/// Amplitudes of the three octaves of each surface noise (L460 gives the
/// octave count; the amplitudes are own tunables, R125, APPROX).
const SURFACE_AMPLITUDES: [f64; 3] = [1.0, 0.5, 0.25];

/// Secondary surface noise above which windswept hills keep their stone
/// (L702).
const WINDSWEPT_LIMIT: f64 = 0.12;

/// Y of the swamp water patches: the top water block of the world (L699).
///
/// L699 says 62, from a sea whose top block is 62 (L423). The sea of this
/// world fills Y 63 too (L499, R522), so the patches lie there (APPROX,
/// R572).
const SWAMP_WATER_Y: i32 = SEA_LEVEL;

/// Salt of the per-column jitter of the surface depth (architecture 4.9).
const SALT_DEPTH_JITTER: u64 = 30_000;

/// Salt of the ragged deepslate gradient (architecture 4.9).
const SALT_DEEPSLATE: u64 = 30_001;

/// Salt of the surface depth noise (architecture 4.9).
const SALT_SURFACE_DEPTH: u64 = 30_002;

/// Salt of the secondary surface noise (architecture 4.9).
const SALT_SECONDARY: u64 = 30_003;

/// Salt of the swamp noise (architecture 4.9).
const SALT_SWAMP: u64 = 30_004;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The surface rules and the deepslate gradient of one world (Spec 2.7).
///
/// `apply` rewrites the stone of a chunk after the terrain is shaped:
/// the floor under open air or water takes the top layer of its biome,
/// the stone below it takes the subsurface layer while it lies within
/// the column's surface depth, and stone between Y 0 and Y 8 turns into
/// deepslate by a ragged gradient.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SurfaceBuilder {
  /// World seed, for the per-column jitter and the deepslate rolls.
  seed: i64,
  /// Surface depth noise (L460).
  depth: OctaveNoise,
  /// Secondary surface noise, read by windswept hills (L460).
  secondary: OctaveNoise,
  /// Swamp noise, read by the swamp water patches (L460).
  swamp: OctaveNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SurfaceBuilder {
  /// The surface rules of the world with `seed`.
  pub(crate) fn new(seed: i64) -> SurfaceBuilder {
    SurfaceBuilder {
      seed,
      depth: surface_noise(seed, SALT_SURFACE_DEPTH),
      secondary: surface_noise(seed, SALT_SECONDARY),
      swamp: surface_noise(seed, SALT_SWAMP),
    }
  }

  /// Rewrites the surface and deepslate blocks of `chunk`.
  ///
  /// Each column is read in full before any of its blocks is written, so
  /// every rule sees the terrain as it was shaped. The biome of a column
  /// is the chunk's biome cell for it.
  pub(crate) fn apply(&self, chunk: &mut Chunk, content: &Content) {
    let origin = chunk.pos;
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        self.column(chunk, origin, lx, lz, content);
      }
    }
  }

  /// Applies the rules to one column of `chunk`, from the top down.
  fn column(
    &self,
    chunk: &mut Chunk,
    origin: ChunkPos,
    lx: u8,
    lz: u8,
    content: &Content,
  ) {
    let x = origin.min_block_x() + i32::from(lx);
    let z = origin.min_block_z() + i32::from(lz);
    let biome = chunk.biome(lx, lz);
    let noise = self.column_noise(x, z);
    let heights = DimensionHeights::OVERWORLD;
    let (min_y, max_y) = (heights.min_y, heights.max_y());
    let kinds: Vec<BlockKind> = (min_y..=max_y)
      .map(|y| content.blocks.kind_of(chunk.block(lx, y, lz)))
      .collect();
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut run = 0_i32;
    for (i, &kind) in kinds.iter().enumerate().rev() {
      if kind != stone {
        run = 0;
        continue;
      }
      let y = min_y + i as i32;
      let above = if i + 1 < kinds.len() {
        kinds[i + 1]
      } else {
        BlockKind::Air
      };
      let mut result = surface_rule(biome, y, run, above, noise);
      let ceiling = i > 0 && is_empty(kinds[i - 1]);
      if result.is_none() && ceiling && has_sandstone(biome) {
        result = Some(BlockKind::Rock(RockKind::Sandstone));
      }
      if result.is_none() && deepslate_roll(self.seed, x, y, z) {
        result = Some(BlockKind::Rock(RockKind::Deepslate));
      }
      if let Some(new) = result {
        let state = content.blocks.default_state(new);
        chunk.set_raw(lx, y, lz, state, content);
      }
      run += 1;
    }
  }

  /// The depth, the secondary noise and the swamp noise of column
  /// (`x`, `z`).
  fn column_noise(&self, x: i32, z: i32) -> [f64; 3] {
    let (fx, fz) = (f64::from(x), f64::from(z));
    let column = BlockPos::new(x, 0, z);
    let jitter = Rng::for_block(self.seed, SALT_DEPTH_JITTER, column)
      .next_f64()
      * DEPTH_JITTER;
    let depth = self.depth.sample2(fx, fz) * DEPTH_SCALE + DEPTH_BASE;
    let depth = depth + jitter;
    [
      depth,
      self.secondary.sample2(fx, fz),
      self.swamp.sample2(fx, fz),
    ]
  }
}

/// An octave noise of the world with `seed` and the surface wavelength.
fn surface_noise(seed: i64, salt: u64) -> OctaveNoise {
  let mut rng = Rng::new(mix64(seed as u64 ^ salt));
  OctaveNoise::new(&mut rng, SURFACE_WAVELENGTH, &SURFACE_AMPLITUDES)
}

/// Whether the stone at (`x`, `y`, `z`) turns into deepslate.
///
/// Certain at Y 0 and below, certain stone at Y 8 and above, and a ragged
/// chance in between (L427). The roll is a function of the block.
fn deepslate_roll(seed: i64, x: i32, y: i32, z: i32) -> bool {
  let chance = TerrainShaper::deepslate_chance(y);
  if chance <= 0.0 {
    return false;
  }
  let pos = BlockPos::new(x, y, z);
  Rng::for_block(seed, SALT_DEEPSLATE, pos).chance(chance)
}

/// Whether `kind` is empty space of the shaped terrain: air or a fluid.
fn is_empty(kind: BlockKind) -> bool {
  matches!(kind, BlockKind::Air | BlockKind::Water | BlockKind::Lava)
}

/// Whether the ground of `biome` is sand over sandstone, whose ceilings
/// are sandstone at any depth (L697). The Stage A variants of the beach
/// and the desert are listed with their fold.
fn has_sandstone(biome: Biome) -> bool {
  matches!(
    biome,
    Biome::Beach
      | Biome::SnowyBeach
      | Biome::StonyShore
      | Biome::Desert
      | Biome::Badlands
      | Biome::ErodedBadlands
  )
}

/// The block that a stone block becomes under the surface rules, or
/// `None` when it stays stone.
///
/// `run` counts the stone blocks directly above and `above` is the block
/// directly above. `noise` holds the surface depth, the secondary noise
/// and the swamp noise of the column.
fn surface_rule(
  biome: Biome,
  y: i32,
  run: i32,
  above: BlockKind,
  noise: [f64; 3],
) -> Option<BlockKind> {
  let [depth, secondary, swamp] = noise;
  if run == 0 {
    let underwater = above == BlockKind::Water;
    return floor_block(biome, y, underwater, secondary, swamp);
  }
  match biome {
    // Sandstone under the sand (L697), for the top layers only (L687),
    // so the rock below them holds deepslate, ores and caves (R572).
    Biome::Beach | Biome::Desert
      if f64::from(run) < depth + SANDSTONE_EXTRA =>
    {
      Some(BlockKind::Rock(RockKind::Sandstone))
    }
    // Stage A variants reach the surface rule of their fold.
    Biome::WindsweptGravellyHills => {
      surface_rule(Biome::WindsweptHills, y, run, above, noise)
    }
    Biome::WindsweptForest => {
      surface_rule(Biome::WindsweptHills, y, run, above, noise)
    }
    Biome::Badlands => surface_rule(Biome::Desert, y, run, above, noise),
    Biome::ErodedBadlands => {
      surface_rule(Biome::Desert, y, run, above, noise)
    }
    Biome::JaggedPeaks => {
      surface_rule(Biome::WindsweptHills, y, run, above, noise)
    }
    Biome::StonyPeaks => {
      surface_rule(Biome::WindsweptHills, y, run, above, noise)
    }
    Biome::SnowyBeach => surface_rule(Biome::Beach, y, run, above, noise),
    Biome::StonyShore => surface_rule(Biome::Beach, y, run, above, noise),
    Biome::WindsweptHills if secondary > WINDSWEPT_LIMIT => None,
    _ if f64::from(run) < depth => Some(BlockKind::Dirt),
    _ => None,
  }
}

/// The top layer of a floor, or `None` when the floor stays stone.
///
/// A floor under water takes gravel (L694), except on beaches, where it
/// takes sand (L697). Other floors take grass (L692), with the biome
/// overrides of 2.7.2 for desert, beach, windswept hills, swamps and
/// Mushroom Fields.
fn floor_block(
  biome: Biome,
  y: i32,
  underwater: bool,
  secondary: f64,
  swamp: f64,
) -> Option<BlockKind> {
  if underwater {
    return Some(match biome {
      Biome::Beach => BlockKind::Sand,
      // Stage A: the beach variants of the fold take sand.
      Biome::SnowyBeach | Biome::StonyShore => BlockKind::Sand,
      _ => BlockKind::Gravel,
    });
  }
  match biome {
    Biome::Beach | Biome::Desert => Some(BlockKind::Sand),
    // L700. Without it no mooshroom finds its floor (L3368; R596).
    Biome::MushroomFields => Some(BlockKind::Mycelium),
    // Stage A variants reach the floor rule of their fold.
    Biome::WindsweptGravellyHills => {
      floor_block(Biome::WindsweptHills, y, underwater, secondary, swamp)
    }
    Biome::WindsweptForest => {
      floor_block(Biome::WindsweptHills, y, underwater, secondary, swamp)
    }
    // The jungles fold to the Swamp, but no line gives them its water
    // patches (L642 to L644, R572).
    Biome::Jungle | Biome::SparseJungle | Biome::BambooJungle => {
      Some(BlockKind::GrassBlock)
    }
    Biome::Badlands => {
      floor_block(Biome::Desert, y, underwater, secondary, swamp)
    }
    Biome::ErodedBadlands => {
      floor_block(Biome::Desert, y, underwater, secondary, swamp)
    }
    Biome::JaggedPeaks => {
      floor_block(Biome::WindsweptHills, y, underwater, secondary, swamp)
    }
    Biome::StonyPeaks => {
      floor_block(Biome::WindsweptHills, y, underwater, secondary, swamp)
    }
    Biome::SnowyBeach => {
      floor_block(Biome::Beach, y, underwater, secondary, swamp)
    }
    Biome::StonyShore => {
      floor_block(Biome::Beach, y, underwater, secondary, swamp)
    }
    Biome::MangroveSwamp => {
      floor_block(Biome::Swamp, y, underwater, secondary, swamp)
    }
    Biome::WindsweptHills if secondary > WINDSWEPT_LIMIT => None,
    Biome::Swamp if y == SWAMP_WATER_Y && swamp > 0.0 => {
      Some(BlockKind::Water)
    }
    _ => Some(BlockKind::GrassBlock),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{has_sandstone, surface_rule, SurfaceBuilder, SWAMP_WATER_Y};
  use crate::aquifer::Aquifer;
  use crate::biome_source::STAGE_A_FOLD;
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights};
  use haiku_world::Chunk;

  /// A chunk of stone from Y -64 up to `top`, all in `biome`.
  fn stone_chunk(biome: Biome, top: i32) -> Chunk {
    stone_chunk_at(ChunkPos::new(0, 0), biome, top)
  }

  /// The stone chunk of `stone_chunk` at chunk position `pos`.
  fn stone_chunk_at(pos: ChunkPos, biome: Biome, top: i32) -> Chunk {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    for lz in 0..16_u8 {
      for lx in 0..16_u8 {
        for y in -64..=top {
          chunk.set_raw(lx, y, lz, stone, content);
        }
      }
    }
    for cz in 0..4_u8 {
      for cx in 0..4_u8 {
        chunk.set_biome(cx, cz, biome);
      }
    }
    chunk
  }

  /// The kind of the block at local column (`lx`, `y`, `lz`).
  fn kind(chunk: &Chunk, lx: u8, y: i32, lz: u8) -> BlockKind {
    Content::get().blocks.kind_of(chunk.block(lx, y, lz))
  }

  #[test]
  fn plains_floor_is_grass_over_dirt() {
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::Plains, 60);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    assert_eq!(kind(&chunk, 3, 60, 3), BlockKind::GrassBlock);
    assert_eq!(kind(&chunk, 3, 59, 3), BlockKind::Dirt);
    assert_eq!(kind(&chunk, 3, 30, 3), BlockKind::Rock(RockKind::Stone));
  }

  #[test]
  fn r596_the_floor_of_the_mushroom_fields_is_mycelium_over_dirt() {
    // L700, and L692 for the layers below it. The seabed is gravel.
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::MushroomFields, 60);
    let water = content.blocks.default_state(BlockKind::Water);
    chunk.set_raw(9, 61, 9, water, content);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    assert_eq!(kind(&chunk, 3, 60, 3), BlockKind::Mycelium);
    assert_eq!(kind(&chunk, 3, 59, 3), BlockKind::Dirt);
    assert_eq!(kind(&chunk, 9, 60, 9), BlockKind::Gravel);
  }

  #[test]
  fn desert_floor_is_sand_over_sandstone() {
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::Desert, 60);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    assert_eq!(kind(&chunk, 3, 60, 3), BlockKind::Sand);
    let sandstone = BlockKind::Rock(RockKind::Sandstone);
    assert_eq!(kind(&chunk, 3, 59, 3), sandstone);
    // R572: this asserted sandstone at Y 30 too, which was the defect.
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(kind(&chunk, 3, 30, 3), stone);
  }

  #[test]
  fn r572_the_rock_under_a_sandy_floor_is_stone_and_deepslate() {
    // The surface noise stays within its amplitudes, 1.75 in sum, so the
    // surface depth is at most 3 + 2.75 * 1.75 + 0.25, about 8 blocks.
    // With the 4 extra layers no sandstone lies 20 blocks down.
    let content = Content::get();
    let sandy = [
      Biome::Beach,
      Biome::SnowyBeach,
      Biome::StonyShore,
      Biome::Desert,
      Biome::Badlands,
      Biome::ErodedBadlands,
    ];
    for biome in sandy {
      let mut chunk = stone_chunk(biome, 60);
      SurfaceBuilder::new(5).apply(&mut chunk, content);
      for lz in 0..16_u8 {
        for lx in 0..16_u8 {
          let at = |y: i32| kind(&chunk, lx, y, lz);
          assert_eq!(at(60), BlockKind::Sand, "{biome:?}");
          let sandstone = BlockKind::Rock(RockKind::Sandstone);
          assert_eq!(at(59), sandstone, "{biome:?}");
          for y in 8..=40 {
            let stone = BlockKind::Rock(RockKind::Stone);
            assert_eq!(at(y), stone, "{biome:?} at y {y}");
          }
          for y in -64..=0 {
            let deep = BlockKind::Rock(RockKind::Deepslate);
            assert_eq!(at(y), deep, "{biome:?} at y {y}");
          }
        }
      }
    }
  }

  #[test]
  fn beach_ceiling_is_sandstone() {
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::Beach, 60);
    let air = content.blocks.default_state(BlockKind::Air);
    chunk.set_raw(3, 25, 3, air, content);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    // The block at Y 26 is a ceiling of the hole; the block at Y 24 has
    // air above it, so it is a floor and takes the top layer.
    let sandstone = BlockKind::Rock(RockKind::Sandstone);
    assert_eq!(kind(&chunk, 3, 26, 3), sandstone);
    assert_eq!(kind(&chunk, 3, 24, 3), BlockKind::Sand);
  }

  #[test]
  fn deepslate_gradient_is_certain_below_zero() {
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::Plains, 60);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    let deep = BlockKind::Rock(RockKind::Deepslate);
    assert_eq!(kind(&chunk, 3, -5, 3), deep);
    assert_eq!(kind(&chunk, 3, -64, 3), deep);
    assert_eq!(kind(&chunk, 3, 9, 3), BlockKind::Rock(RockKind::Stone));
  }

  #[test]
  fn underwater_floor_is_gravel() {
    let content = Content::get();
    let mut chunk = stone_chunk(Biome::Ocean, 60);
    let water = content.blocks.default_state(BlockKind::Water);
    chunk.set_raw(3, 61, 3, water, content);
    chunk.set_raw(3, 62, 3, water, content);
    SurfaceBuilder::new(5).apply(&mut chunk, content);
    assert_eq!(kind(&chunk, 3, 60, 3), BlockKind::Gravel);
    assert_eq!(kind(&chunk, 3, 59, 3), BlockKind::Dirt);
  }

  #[test]
  fn swamp_patches_are_water_at_the_top_water_block() {
    // One chunk is too small for the 64 block noise to change sign, so
    // the test samples a 4 by 4 block of chunks.
    let content = Content::get();
    let surface = SurfaceBuilder::new(5);
    let (mut patches, mut dry) = (0_u32, 0_u32);
    for cz in -2..2 {
      for cx in -2..2 {
        let pos = ChunkPos::new(cx, cz);
        let mut chunk = stone_chunk_at(pos, Biome::Swamp, SWAMP_WATER_Y);
        surface.apply(&mut chunk, content);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            match kind(&chunk, lx, SWAMP_WATER_Y, lz) {
              BlockKind::Water => patches += 1,
              _ => dry += 1,
            }
          }
        }
      }
    }
    assert!(patches > 0, "the swamp noise should be positive somewhere");
    assert!(dry > 0, "the swamp noise should not be positive everywhere");
  }

  #[test]
  fn r572_a_swamp_patch_lies_where_the_sea_leaves_the_ground_dry() {
    // The generator fills every empty block open to the sky with the
    // global fluid (R522), so a floor stays dry only from the top water
    // block up. The patches need a floor at that height with air above.
    assert_eq!(Aquifer::global_fluid(SWAMP_WATER_Y + 1), None);
    assert!(Aquifer::global_fluid(SWAMP_WATER_Y).is_some());
    let wet = [5.0, 0.0, 1.0];
    let floor = |biome: Biome, y: i32| {
      surface_rule(biome, y, 0, BlockKind::Air, wet)
    };
    for biome in [Biome::Swamp, Biome::MangroveSwamp] {
      let patch = floor(biome, SWAMP_WATER_Y);
      assert_eq!(patch, Some(BlockKind::Water), "{biome:?}");
      let bank = floor(biome, SWAMP_WATER_Y + 1);
      assert_eq!(bank, Some(BlockKind::GrassBlock), "{biome:?}");
    }
    // The jungles fold to the Swamp and take no patches.
    for biome in [Biome::Jungle, Biome::SparseJungle, Biome::BambooJungle] {
      let ground = floor(biome, SWAMP_WATER_Y);
      assert_eq!(ground, Some(BlockKind::GrassBlock), "{biome:?}");
    }
  }

  #[test]
  fn stage_a_variants_build_the_surface_of_their_fold() {
    // R572: the jungles have a floor of their own, the Swamp's without
    // its water patches. R596: so have the Mushroom Fields (L700).
    const OWN_FLOOR: [Biome; 4] = [
      Biome::Jungle,
      Biome::SparseJungle,
      Biome::BambooJungle,
      Biome::MushroomFields,
    ];
    let noises = [
      [0.0, 0.0, 0.0],
      [5.0, 0.5, 1.0],
      [2.0, -0.9, -1.0],
      [9.0, 0.9, 0.5],
    ];
    for (new, fold) in STAGE_A_FOLD {
      assert_eq!(has_sandstone(new), has_sandstone(fold), "{new:?}");
      if OWN_FLOOR.contains(&new) {
        continue;
      }
      for y in [-1, 0, 30, 61, 62, 63, 70] {
        for run in [0, 1, 3, 6] {
          for above in [BlockKind::Air, BlockKind::Water] {
            for noise in noises {
              assert_eq!(
                surface_rule(new, y, run, above, noise),
                surface_rule(fold, y, run, above, noise),
                "{new:?} at y {y} run {run}"
              );
            }
          }
        }
      }
    }
  }
}
