//! PlantPatch: scattered plant features and their per-biome rules
//! (Spec 2.10.1, 2.10.3, 2.10.4).
//!
//! A patch makes tries at random offsets around a centre. A try places
//! a column of one plant, or a two-block plant, when the target space
//! and the block below allow it. The ground each plant accepts follows
//! the general plant rules (L1683) and the support tags (L1793).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, BlockStateId, Content, DoubleBlockHalf, PropertyKey,
  SmallFlower, TallFlower,
};
use haiku_core::{BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::{ChunkRegion, HeightmapKind};

use crate::cell_box::CellBox;
use crate::keep_out::KeepOut;
use crate::tree_kind::pick_weighted;
use crate::tree_target::TreeTarget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Horizontal patch spread from the centre (L791).
const PATCH_SPREAD_XZ: i32 = 7;
/// Vertical patch spread from the centre (L791).
const PATCH_SPREAD_Y: i32 = 3;
/// Flower patch horizontal spread (L791).
const FLOWER_SPREAD_XZ: i32 = 6;
/// Flower patch vertical spread (L791).
const FLOWER_SPREAD_Y: i32 = 2;
/// Bush patch horizontal spread (L791).
const BUSH_SPREAD_XZ: i32 = 5;
/// Bush patch vertical spread (L791).
const BUSH_SPREAD_Y: i32 = 3;
/// Reed tries stay within this many blocks (L863).
const REED_SPREAD: i32 = 4;
/// Plains short grass patches below the noise threshold (L851).
const PLAINS_GRASS_LOW: u32 = 10;
/// Plains short grass patches above the noise threshold (L851).
const PLAINS_GRASS_HIGH: u32 = 5;
/// Grass noise below this takes the low count (APPROX, arch 3.4).
const GRASS_NOISE_THRESHOLD: f64 = 0.0;
/// Forest short grass patches per chunk (L851).
const FOREST_GRASS_PATCHES: u32 = 2;
/// Birch forest short grass patches per chunk (L851).
const BIRCH_GRASS_PATCHES: u32 = 5;
/// Taiga short grass patches per chunk (L851).
const TAIGA_GRASS_PATCHES: u32 = 7;
/// Savanna short grass patches per chunk (L851).
const SAVANNA_GRASS_PATCHES: u32 = 20;
/// Badlands short grass patches per chunk (L851, "badlands (1)").
const BADLANDS_GRASS_PATCHES: u32 = 1;
/// Jungle short grass patches per chunk (L851, L642).
const JUNGLE_GRASS_PATCHES: u32 = 25;
/// Meadow short grass patches (APPROX: L851 gives the tries only).
const MEADOW_GRASS_PATCHES: u32 = 1;
/// Meadow short grass tries (L851).
const MEADOW_GRASS_TRIES: u32 = 16;
/// Cherry Grove short grass patches (APPROX: L623 names grass only).
const CHERRY_GRASS_PATCHES: u32 = 1;
/// Beach short grass patches (APPROX: L658 names grass only).
const BEACH_GRASS_PATCHES: u32 = 1;
/// Tries of a short grass patch (L851).
const GRASS_TRIES: u32 = 32;
/// Short grass to fern weight in taiga (L851).
const TAIGA_GRASS_WEIGHT: u32 = 4;
/// Fern weight in taiga (L851).
const TAIGA_FERN_WEIGHT: u32 = 1;
/// Short grass weight in jungle, from "Fern 1:3" (L851, APPROX reading).
const JUNGLE_GRASS_WEIGHT: u32 = 3;
/// Fern weight in jungle, from "Fern 1:3" (L851, APPROX reading).
const JUNGLE_FERN_WEIGHT: u32 = 1;
/// Tall grass patches: one chunk in this many (L852).
const TALL_GRASS_ONE_IN: u32 = 32;
/// Tries of a tall grass patch (L852).
const TALL_GRASS_TRIES: u32 = 96;
/// Large fern patches in taiga: one chunk in this many (L852).
const LARGE_FERN_ONE_IN: u32 = 5;
/// Dead bush tries in swamp (L853).
const DEAD_BUSH_SWAMP_TRIES: u32 = 4;
/// Dead bush patches per chunk in desert (L853).
const DEAD_BUSH_DESERT_PATCHES: u32 = 2;
/// Dead bush patches per chunk in badlands (L853).
const DEAD_BUSH_BADLANDS_PATCHES: u32 = 20;
/// Tries of a dead bush patch (L851, default).
const DEAD_BUSH_TRIES: u32 = 32;
/// Dry grass in desert: one chunk in this many (L854).
const DRY_GRASS_DESERT_ONE_IN: u32 = 3;
/// Dry grass in badlands: one chunk in this many (L854).
const DRY_GRASS_BADLANDS_ONE_IN: u32 = 6;
/// Tries of a dry grass patch (L854, badlands; desert is APPROX).
const DRY_GRASS_TRIES: u32 = 64;
/// Bush patches: one chunk in this many (L855).
const BUSH_ONE_IN: u32 = 4;
/// Tries of a bush patch (L855).
const BUSH_TRIES: u32 = 24;
/// Flower patches: one chunk in this many (L857).
const FLOWER_ONE_IN: u32 = 32;
/// Tries of a flower patch (L857).
const FLOWER_TRIES: u32 = 64;
/// Warm flowers, jungle and savanna: one chunk in this many (L857).
const WARM_FLOWER_ONE_IN: u32 = 16;
/// Meadow flower tries (L857).
const MEADOW_FLOWER_TRIES: u32 = 96;
/// Sunflower patches: one chunk in this many (L858).
const SUNFLOWER_ONE_IN: u32 = 3;
/// Sunflower patch tries (L858).
const SUNFLOWER_TRIES: u32 = 96;
/// Flower Forest patches per chunk (L857).
const FLOWER_FOREST_PATCHES: u32 = 3;
/// Flower Forest patches: one chunk in this many (L857).
const FLOWER_FOREST_ONE_IN: u32 = 2;
/// Flower Forest tries (L857).
const FLOWER_FOREST_TRIES: u32 = 96;
/// Forest flowers: one chunk in this many (L857).
const FOREST_FLOWER_ONE_IN: u32 = 7;
/// Brown mushroom tries (L862).
const MUSHROOM_TRIES: u32 = 96;
/// Brown mushroom: one chunk in this many, normal biomes (L862).
const BROWN_MUSHROOM_ONE_IN: u32 = 256;
/// Brown mushroom: one chunk in this many, taiga (L862).
const BROWN_MUSHROOM_TAIGA_ONE_IN: u32 = 4;
/// Brown mushroom attempts per chunk, swamp (L862).
const BROWN_MUSHROOM_SWAMP_ATTEMPTS: u32 = 2;
/// Red mushroom: one chunk in this many, normal biomes (L862).
const RED_MUSHROOM_ONE_IN: u32 = 512;
/// Reeds: one chunk in this many, normal biomes (L863).
const REED_NORMAL_ONE_IN: u32 = 6;
/// Reeds: one chunk in this many, swamp (L863).
const REED_SWAMP_ONE_IN: u32 = 3;
/// Reeds: one chunk in this many, desert, which is every chunk (L863).
const REED_DESERT_ONE_IN: u32 = 1;
/// Reeds: one chunk in this many, badlands (L863).
const REED_BADLANDS_ONE_IN: u32 = 5;
/// Reed tries (L863).
const REED_TRIES: u32 = 20;
/// Reed column height range, biased low (L863).
const REED_COLUMN: (u32, u32) = (2, 4);
/// Cactus: one chunk in this many, desert (L864).
const CACTUS_ONE_IN: u32 = 6;
/// Cactus: one chunk in this many, badlands (L864).
const CACTUS_BADLANDS_ONE_IN: u32 = 13;
/// Cactus tries (L864).
const CACTUS_TRIES: u32 = 10;
/// Cactus column height range (L864).
const CACTUS_COLUMN: (u32, u32) = (1, 3);
/// Chance that a cactus blooms (L864).
const CACTUS_FLOWER_CHANCE: f64 = 0.25;
/// Pumpkins: one chunk in this many (L865).
const PUMPKIN_ONE_IN: u32 = 300;
/// Pumpkin tries (L865).
const PUMPKIN_TRIES: u32 = 96;
/// Lily pad patches in swamp (L867).
const LILY_PAD_PATCHES: u32 = 4;
/// Lily pad tries per patch (L867).
const LILY_PAD_TRIES: u32 = 10;
/// Underwater plant tries, the low and high counts (L870).
const SEAGRASS_TRIES: (u32, u32) = (32, 80);
/// Kelp tries in a cold ocean (L870).
const KELP_COLD_TRIES: u32 = 120;
/// Kelp tries in a warm ocean (L870).
const KELP_WARM_TRIES: u32 = 80;
/// Kelp stalk height range, the top tip extra (L870).
const KELP_COLUMN: (u32, u32) = (1, 8);
/// The default vegetation ground (L1683, L1793).
///
/// Grass-type blocks read as Grass Block, Podzol and Mycelium (APPROX:
/// the spec names no more). Farmland is in the list because L1683 names it.
const GRASS_GROUND: &[BlockKind] = &[
  BlockKind::GrassBlock,
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::RootedDirt,
  BlockKind::MossBlock,
  BlockKind::Mud,
  BlockKind::Farmland,
  BlockKind::Podzol,
  BlockKind::Mycelium,
];
/// Ground under sugar cane (L1683, L1793): the vegetation ground and Sand.
const REED_GROUND: &[BlockKind] = &[
  BlockKind::Sand,
  BlockKind::GrassBlock,
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::RootedDirt,
  BlockKind::MossBlock,
  BlockKind::Mud,
  BlockKind::Farmland,
  BlockKind::Podzol,
  BlockKind::Mycelium,
];
/// Ground under cactus (L1683, L1793): Sand only, not Red Sand.
const CACTUS_GROUND: &[BlockKind] = &[BlockKind::Sand];
/// Ground under water-plant patches, the seabed (L870).
const SEABED_GROUND: &[BlockKind] = &[
  BlockKind::Sand,
  BlockKind::Gravel,
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::Clay,
  BlockKind::Mud,
];
/// Ground under lily pads: water (L867).
const WATER_GROUND: &[BlockKind] = &[BlockKind::Water];
/// Ground under pumpkins (L865).
const PUMPKIN_GROUND: &[BlockKind] = &[BlockKind::GrassBlock];
/// The four horizontal neighbours (R124, structural).
const HORIZONTAL: [Direction; 4] = [
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];
/// Seagrass mix for normal water: 30 percent tall (L870).
const SEAGRASS_NORMAL: &[(BlockKind, u32)] =
  &[(BlockKind::Seagrass, 70), (BlockKind::TallSeagrass, 30)];
/// Seagrass mix for rivers: 40 percent tall (L870).
const SEAGRASS_RIVER: &[(BlockKind, u32)] =
  &[(BlockKind::Seagrass, 60), (BlockKind::TallSeagrass, 40)];
/// Seagrass mix for swamp: 60 percent tall (L870).
const SEAGRASS_SWAMP: &[(BlockKind, u32)] =
  &[(BlockKind::Seagrass, 40), (BlockKind::TallSeagrass, 60)];
/// Short grass alone (L851).
const SHORT_GRASS: &[(BlockKind, u32)] = &[(BlockKind::ShortGrass, 1)];
/// Short grass and ferns in taiga, 4 to 1 (L851).
const TAIGA_GRASS: &[(BlockKind, u32)] = &[
  (BlockKind::ShortGrass, TAIGA_GRASS_WEIGHT),
  (BlockKind::Fern, TAIGA_FERN_WEIGHT),
];
/// Short grass and ferns in jungle, 3 to 1 (L851, APPROX reading).
const JUNGLE_GRASS: &[(BlockKind, u32)] = &[
  (BlockKind::ShortGrass, JUNGLE_GRASS_WEIGHT),
  (BlockKind::Fern, JUNGLE_FERN_WEIGHT),
];
/// Tall grass (L852).
const TALL_GRASS: &[(BlockKind, u32)] = &[(BlockKind::TallGrass, 1)];
/// Large fern (L852).
const LARGE_FERN: &[(BlockKind, u32)] = &[(BlockKind::LargeFern, 1)];
/// Dead bush (L853).
const DEAD_BUSH: &[(BlockKind, u32)] = &[(BlockKind::DeadBush, 1)];
/// Dry grass, half short and half tall (L854).
const DRY_GRASS: &[(BlockKind, u32)] =
  &[(BlockKind::ShortDryGrass, 1), (BlockKind::TallDryGrass, 1)];
/// Bush, the shrub block (L855).
const BUSH: &[(BlockKind, u32)] = &[(BlockKind::Bush, 1)];
/// Brown mushroom (L862).
const BROWN_MUSHROOM: &[(BlockKind, u32)] = &[(BlockKind::BrownMushroom, 1)];
/// Red mushroom (L862).
const RED_MUSHROOM: &[(BlockKind, u32)] = &[(BlockKind::RedMushroom, 1)];
/// Reed, sugar cane (L863).
const SUGAR_CANE: &[(BlockKind, u32)] = &[(BlockKind::SugarCane, 1)];
/// Cactus (L864).
const CACTUS: &[(BlockKind, u32)] = &[(BlockKind::Cactus, 1)];
/// Pumpkin (L865).
const PUMPKIN: &[(BlockKind, u32)] = &[(BlockKind::Pumpkin, 1)];
/// Lily pad (L867).
const LILY_PAD: &[(BlockKind, u32)] = &[(BlockKind::LilyPad, 1)];
/// Kelp stalk (L870).
const KELP: &[(BlockKind, u32)] = &[(BlockKind::KelpPlant, 1)];
/// The default flower mix: Poppy 2 to Dandelion 1 (L857, R46).
///
/// The warm biomes plant this mix (L857 "same flowers"). The Jungle row of
/// the catalog copies Swamp's Blue Orchid for the Stage A fold (R193), so
/// the jungle family takes this list here instead (R371).
const DEFAULT_FLOWERS: &[(BlockKind, u32)] = &[
  (BlockKind::Flower(SmallFlower::Poppy), 2),
  (BlockKind::Flower(SmallFlower::Dandelion), 1),
];
/// The Forest Flowers mix, equal weights (L857, APPROX: no weights given).
const FOREST_FLOWERS: &[(BlockKind, u32)] = &[
  (BlockKind::TallFlower(TallFlower::Lilac), 1),
  (BlockKind::TallFlower(TallFlower::RoseBush), 1),
  (BlockKind::TallFlower(TallFlower::Peony), 1),
  (BlockKind::Flower(SmallFlower::LilyOfTheValley), 1),
];
/// Wildflowers, a flower bed of 1 to 4 per block (L857, L1685).
const WILDFLOWERS: &[(BlockKind, u32)] = &[(BlockKind::Wildflowers, 1)];
/// Pink Petals, a flower bed of 1 to 4 per block (L857, L1685).
const PINK_PETALS: &[(BlockKind, u32)] = &[(BlockKind::PinkPetals, 1)];
/// Sunflower, a two-block flower (L858, L1685).
const SUNFLOWER: &[(BlockKind, u32)] =
  &[(BlockKind::TallFlower(TallFlower::Sunflower), 1)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One plant rule: a weighted plant, its chunk rate, and its spread.
///
/// `attempts` patches run in a chunk with chance one in `one_in`. Each
/// patch makes `tries` tries from its centre (2.10.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PlantPatch {
  blocks: &'static [(BlockKind, u32)],
  attempts: u32,
  one_in: u32,
  tries: (u32, u32),
  spread_xz: i32,
  spread_y: i32,
  ground: &'static [BlockKind],
  terracotta: bool,
  in_water: bool,
  column: (u32, u32),
  low_bias: bool,
  adjacent_water: bool,
  cap: Option<(BlockKind, f64)>,
  random_amount: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlantPatch {
  /// A single-block patch with the default spread (L791).
  fn new(
    blocks: &'static [(BlockKind, u32)],
    attempts: u32,
    one_in: u32,
    tries: (u32, u32),
    ground: &'static [BlockKind],
  ) -> PlantPatch {
    PlantPatch {
      blocks,
      attempts,
      one_in,
      tries,
      spread_xz: PATCH_SPREAD_XZ,
      spread_y: PATCH_SPREAD_Y,
      ground,
      terracotta: false,
      in_water: false,
      column: (1, 1),
      low_bias: false,
      adjacent_water: false,
      cap: None,
      random_amount: false,
    }
  }

  /// Runs this patch around `center`; returns the plants placed.
  ///
  /// The number of tries is drawn once per call. Each try picks an
  /// offset within the spread, then places a plant only when the target
  /// and the ground allow it (2.10.1).
  ///
  /// # Panics
  ///
  /// When the catalog lacks a row for a plant this patch names.
  pub(crate) fn place<T: TreeTarget>(
    &self,
    target: &mut T,
    c: &Content,
    center: BlockPos,
    rng: &mut Rng,
  ) -> u32 {
    let tries = draw(self.tries, rng);
    let mut placed = 0;
    for _ in 0..tries {
      let dx = rng.range_i32(-self.spread_xz, self.spread_xz);
      let dy = rng.range_i32(-self.spread_y, self.spread_y);
      let dz = rng.range_i32(-self.spread_xz, self.spread_xz);
      let base = center.add(dx, dy, dz);
      if self.try_at(target, c, base, rng) {
        placed += 1;
      }
    }
    placed
  }

  /// One try at `base`: a plant, or a column or pair of plants.
  fn try_at<T: TreeTarget>(
    &self,
    target: &mut T,
    c: &Content,
    base: BlockPos,
    rng: &mut Rng,
  ) -> bool {
    if !self.supported(target, c, base) {
      return false;
    }
    let kind = pick_weighted(self.blocks, rng);
    let double = is_double(c, kind);
    let wanted = if double { 2 } else { self.height(rng) as i32 };
    let mut fit = 0;
    while fit < wanted && self.open(target, c, base.add(0, fit, 0)) {
      fit += 1;
    }
    if fit == 0 || (double && fit < 2) {
      return false;
    }
    for i in 0..fit {
      let mut s = plant_state(c, kind, i, double);
      if self.random_amount {
        let amount = (1 + rng.below(4)) as u8;
        s = c.blocks.with_value(s, PropertyKey::FlowerAmount, amount);
      }
      target.set(base.add(0, i, 0), s);
    }
    if let Some((cap, chance)) = self.cap {
      let top = base.add(0, fit, 0);
      if rng.chance(chance) && self.open(target, c, top) {
        target.set(top, c.blocks.default_state(cap));
      }
    }
    true
  }

  /// A column height, drawn from `column`, biased low when asked.
  fn height(&self, rng: &mut Rng) -> u32 {
    let first = draw(self.column, rng);
    if self.low_bias {
      first.min(draw(self.column, rng))
    } else {
      first
    }
  }

  /// Whether the block below `base` lets this plant grow at `base`.
  fn supported<T: TreeTarget>(
    &self,
    target: &T,
    c: &Content,
    base: BlockPos,
  ) -> bool {
    let ground = base.add(0, -1, 0);
    let on_ground = match target.block(ground) {
      Some(s) => self.accepts(c.blocks.kind_of(s)),
      None => false,
    };
    on_ground && (!self.adjacent_water || water_beside(target, c, ground))
  }

  /// Whether `kind` is ground this plant grows on (L1683, L1793).
  ///
  /// The terracotta family is ground only for the drying plants (L1683).
  fn accepts(&self, kind: BlockKind) -> bool {
    self.ground.contains(&kind)
      || (self.terracotta && is_terracotta(kind))
  }

  /// Whether the cell at `p` is free for this plant.
  ///
  /// Water-plant patches need water there, the rest need air.
  fn open<T: TreeTarget>(
    &self,
    target: &T,
    c: &Content,
    p: BlockPos,
  ) -> bool {
    match target.block(p) {
      Some(s) => {
        let kind = c.blocks.kind_of(s);
        if self.in_water {
          matches!(kind, BlockKind::Water)
        } else {
          matches!(kind, BlockKind::Air)
        }
      }
      None => false,
    }
  }
}

/// A uniform draw from the inclusive range `lo` to `hi`.
///
/// # Panics
///
/// When `lo` exceeds `hi`.
fn draw(range: (u32, u32), rng: &mut Rng) -> u32 {
  let (lo, hi) = range;
  assert!(lo <= hi, "a plant range needs lo {lo} <= hi {hi}");
  lo + rng.below(hi - lo + 1)
}

/// Whether `kind` is a terracotta block, plain or dyed (L1706).
///
/// Glazed Terracotta is a separate family and is not ground (R371).
fn is_terracotta(kind: BlockKind) -> bool {
  matches!(kind, BlockKind::Terracotta | BlockKind::DyedTerracotta(_))
}

/// Whether `kind` is a two-block plant (its `DoubleBlockHalf` property).
fn is_double(c: &Content, kind: BlockKind) -> bool {
  let def = c.blocks.def(c.blocks.id(kind));
  def.property_index(PropertyKey::DoubleBlockHalf).is_some()
}

/// The state of cell `i` of a plant of `kind`, lower half first.
fn plant_state(
  c: &Content,
  kind: BlockKind,
  i: i32,
  double: bool,
) -> BlockStateId {
  let s = c.blocks.default_state(kind);
  if !double {
    return s;
  }
  let half = if i == 0 {
    DoubleBlockHalf::Lower
  } else {
    DoubleBlockHalf::Upper
  };
  c.blocks
    .with_value(s, PropertyKey::DoubleBlockHalf, half.index())
}

/// Whether a horizontal neighbour of `ground` holds water or Frosted Ice.
///
/// Sugar cane takes either: L1683 says "an adjacent water block (or
/// Frosted Ice)".
fn water_beside<T: TreeTarget>(
  target: &T,
  c: &Content,
  ground: BlockPos,
) -> bool {
  HORIZONTAL.iter().any(|&d| {
    let n = ground.offset(d);
    let kind = target.block(n).map(|s| c.blocks.kind_of(s));
    matches!(kind, Some(BlockKind::Water | BlockKind::FrostedIce))
  })
}

/// Scatters the plants of one chunk for its centre biome (2.10.3, 2.10.4).
///
/// `grass_noise` is a noise sample in -1 to 1 for the chunk, used for the
/// Plains grass count (2.10.3). The biome is the one at the chunk centre,
/// which is an APPROX reading of the per-position biome filter (2.10.1).
/// Returns the number of plants placed. A plant in a column of `keep`
/// is not placed (R531).
///
/// # Panics
///
/// When the region does not hold the centre chunk's columns, which a
/// region from the world always does.
pub(crate) fn decorate_plants(
  region: &mut ChunkRegion,
  grass_noise: f64,
  rng: &mut Rng,
  keep: &[CellBox],
) -> u32 {
  let origin = region.center();
  let x0 = origin.min_block_x();
  let z0 = origin.min_block_z();
  let half = CHUNK_WIDTH / 2;
  let biome = region.biome(BlockPos::new(x0 + half, 0, z0 + half));
  let c = region.content();
  let mut placed = 0;
  for patch in patches_for(biome, c, grass_noise) {
    if rng.below(patch.one_in) != 0 {
      continue;
    }
    let kind = if patch.in_water {
      HeightmapKind::OceanFloor
    } else {
      HeightmapKind::MotionBlocking
    };
    for _ in 0..patch.attempts {
      let x = x0 + rng.range_i32(0, CHUNK_WIDTH - 1);
      let z = z0 + rng.range_i32(0, CHUNK_WIDTH - 1);
      let y = region.height(kind, x, z);
      let mut target = KeepOut::new(region, keep);
      placed += patch.place(&mut target, c, BlockPos::new(x, y, z), rng);
    }
  }
  placed
}

/// The plant rules of `biome` (2.10.3, 2.10.4).
///
/// Rows the spec gives without a biome go to the ordinary land biomes
/// (APPROX). A biome whose spec line names its own features gets only
/// those (R371). A Stage A variant takes the rules of its fold, unless it
/// has a rule of its own here. Flowers come from `BiomeDef.flowers` unless
/// the rule names a mix.
///
/// Gaps, not built (R371): melons (L642, L643, L644, L865), sweet berry
/// bushes (L634, L635, L866), red shrubs and leaf litter (L857), firefly
/// bushes (L868), bamboo and vines (L866), and the Pale Garden closed
/// Eyeblossom (L857, a range of one chunk in 8 to 32 with no choice given).
/// Pale Garden keeps the Forest rules, which add Forest Flowers that its
/// spec line does not name (APPROX, via the fold).
fn patches_for(
  biome: Biome,
  c: &Content,
  grass_noise: f64,
) -> Vec<PlantPatch> {
  let mut out = Vec::new();
  match biome {
    Biome::Plains => {
      let count = if grass_noise < GRASS_NOISE_THRESHOLD {
        PLAINS_GRASS_LOW
      } else {
        PLAINS_GRASS_HIGH
      };
      out.push(short_grass(count, GRASS_TRIES));
      push_normal(&mut out);
    }
    Biome::SunflowerPlains => {
      // L621: as Plains, with a Sunflower patch.
      let mut out = patches_for(Biome::Plains, c, grass_noise);
      out.push(sunflower());
      return out;
    }
    Biome::Meadow => {
      // L622: tall grass, grass, meadow flowers, wildflowers.
      out.push(short_grass(MEADOW_GRASS_PATCHES, MEADOW_GRASS_TRIES));
      out.push(tall_grass());
      let flowers = c.biome(biome).flowers;
      let tries = MEADOW_FLOWER_TRIES;
      out.push(flower_patch(flowers, 1, FLOWER_ONE_IN, tries));
      out.push(wildflowers());
      return out;
    }
    Biome::CherryGrove => {
      // L623: tall grass, grass, Pink Petals patches.
      out.push(short_grass(CHERRY_GRASS_PATCHES, GRASS_TRIES));
      out.push(tall_grass());
      out.push(pink_petals());
      return out;
    }
    Biome::Forest => {
      // L627: forest flowers, bushes, flowers, grass.
      out.push(short_grass(FOREST_GRASS_PATCHES, GRASS_TRIES));
      push_normal(&mut out);
      out.push(forest_flowers());
    }
    Biome::BirchForest => {
      // L628: forest flowers and wildflowers.
      out.push(short_grass(BIRCH_GRASS_PATCHES, GRASS_TRIES));
      push_normal(&mut out);
      out.push(forest_flowers());
      out.push(wildflowers());
      return out;
    }
    Biome::FlowerForest => {
      // L631: the full flower list, 3 patches one chunk in 2, 96 tries.
      out.push(short_grass(FOREST_GRASS_PATCHES, GRASS_TRIES));
      push_normal(&mut out);
      out.push(forest_flowers());
      let flowers = c.biome(biome).flowers;
      out.push(flower_patch(
        flowers,
        FLOWER_FOREST_PATCHES,
        FLOWER_FOREST_ONE_IN,
        FLOWER_FOREST_TRIES,
      ));
      return out;
    }
    Biome::Savanna => {
      // L624: savanna grass (20 clusters), warm flowers.
      out.push(short_grass(SAVANNA_GRASS_PATCHES, GRASS_TRIES));
      push_normal(&mut out);
      out.push(warm_flowers());
      return out;
    }
    Biome::WindsweptHills => push_normal(&mut out),
    Biome::Taiga => {
      out.push(taiga_grass());
      out.push(large_fern());
      out.push(brown_mushroom(BROWN_MUSHROOM_TAIGA_ONE_IN));
    }
    Biome::Swamp => {
      out.push(dead_bush(1, DEAD_BUSH_SWAMP_TRIES));
      out.push(reed(REED_SWAMP_ONE_IN));
      out.push(brown_mushroom_swamp());
      out.push(lily_pad());
      out.push(seagrass(SEAGRASS_SWAMP));
    }
    Biome::Desert => {
      out.push(dead_bush(DEAD_BUSH_DESERT_PATCHES, DEAD_BUSH_TRIES));
      out.push(dry_grass(DRY_GRASS_DESERT_ONE_IN));
      out.push(reed(REED_DESERT_ONE_IN));
      out.push(cactus(CACTUS_ONE_IN));
    }
    Biome::Badlands | Biome::ErodedBadlands | Biome::WoodedBadlands => {
      // L648 and L649: grass, dry grass, dead bushes (20), cactus, sugar
      // cane. The spec names no flowers here.
      out.push(short_grass(BADLANDS_GRASS_PATCHES, GRASS_TRIES));
      out.push(dry_grass(DRY_GRASS_BADLANDS_ONE_IN));
      out.push(dead_bush(DEAD_BUSH_BADLANDS_PATCHES, DEAD_BUSH_TRIES));
      out.push(cactus(CACTUS_BADLANDS_ONE_IN));
      out.push(reed(REED_BADLANDS_ONE_IN));
      return out;
    }
    Biome::Jungle | Biome::SparseJungle | Biome::BambooJungle => {
      // L642: grass and ferns (25 attempts), warm flowers. The two
      // variants name no grass or flower of their own (APPROX: they take
      // the jungle rule).
      out.push(jungle_grass());
      out.push(warm_flowers());
      return out;
    }
    Biome::River => {
      // L661: seagrass (river), sugar cane. The sugar cane rate is the
      // normal one (APPROX: L863 gives no River rate).
      out.push(seagrass(SEAGRASS_RIVER));
      out.push(reed(REED_NORMAL_ONE_IN));
    }
    Biome::FrozenRiver => out.push(seagrass(SEAGRASS_RIVER)),
    Biome::Ocean => {
      // L669: kelp (cold), seagrass.
      out.push(seagrass(SEAGRASS_NORMAL));
      out.push(kelp(KELP_COLD_TRIES));
    }
    // L672 names no kelp for the frozen oceans.
    Biome::FrozenOcean => out.push(seagrass(SEAGRASS_NORMAL)),
    Biome::Beach => out.push(short_grass(BEACH_GRASS_PATCHES, GRASS_TRIES)),
    Biome::SnowyPlains => {}
    // Stage A variants reach the rules of their fold.
    Biome::SavannaPlateau => {
      return patches_for(Biome::Savanna, c, grass_noise);
    }
    Biome::WindsweptSavanna => {
      return patches_for(Biome::Savanna, c, grass_noise);
    }
    Biome::OldGrowthBirchForest => {
      return patches_for(Biome::BirchForest, c, grass_noise);
    }
    Biome::DarkForest => return patches_for(Biome::Forest, c, grass_noise),
    Biome::DappledForest => {
      return patches_for(Biome::Forest, c, grass_noise);
    }
    Biome::PaleGarden => return patches_for(Biome::Forest, c, grass_noise),
    Biome::SnowyTaiga => return patches_for(Biome::Taiga, c, grass_noise),
    Biome::OldGrowthPineTaiga => {
      return patches_for(Biome::Taiga, c, grass_noise);
    }
    Biome::OldGrowthSpruceTaiga => {
      return patches_for(Biome::Taiga, c, grass_noise);
    }
    Biome::Grove => return patches_for(Biome::Taiga, c, grass_noise),
    Biome::WindsweptGravellyHills => {
      return patches_for(Biome::WindsweptHills, c, grass_noise);
    }
    Biome::WindsweptForest => {
      return patches_for(Biome::WindsweptHills, c, grass_noise);
    }
    Biome::IceSpikes => {
      return patches_for(Biome::SnowyPlains, c, grass_noise);
    }
    Biome::SnowySlopes => {
      return patches_for(Biome::SnowyPlains, c, grass_noise);
    }
    Biome::FrozenPeaks => {
      return patches_for(Biome::SnowyPlains, c, grass_noise);
    }
    Biome::JaggedPeaks => {
      return patches_for(Biome::WindsweptHills, c, grass_noise);
    }
    Biome::StonyPeaks => {
      return patches_for(Biome::WindsweptHills, c, grass_noise);
    }
    Biome::SnowyBeach => return patches_for(Biome::Beach, c, grass_noise),
    Biome::StonyShore => return patches_for(Biome::Beach, c, grass_noise),
    Biome::MangroveSwamp => {
      return patches_for(Biome::Swamp, c, grass_noise)
    }
    Biome::MushroomFields => {
      return patches_for(Biome::Ocean, c, grass_noise);
    }
    Biome::DeepOcean => return patches_for(Biome::Ocean, c, grass_noise),
    Biome::ColdOcean => return patches_for(Biome::Ocean, c, grass_noise),
    Biome::DeepColdOcean => {
      return patches_for(Biome::Ocean, c, grass_noise)
    }
    Biome::DeepFrozenOcean => {
      return patches_for(Biome::FrozenOcean, c, grass_noise);
    }
    Biome::LukewarmOcean | Biome::DeepLukewarmOcean => {
      // L673: kelp (warm) and seagrass.
      out.push(seagrass(SEAGRASS_NORMAL));
      out.push(kelp(KELP_WARM_TRIES));
    }
    // L674: seagrass, and no kelp.
    Biome::WarmOcean => out.push(seagrass(SEAGRASS_NORMAL)),
    // The Nether biomes have no Overworld plant rules; the Nether's own
    // decoration places its fungi and roots (R249).
    Biome::NetherWastes
    | Biome::SoulSandValley
    | Biome::CrimsonForest
    | Biome::WarpedForest
    | Biome::BasaltDeltas => {}
  }
  let flowers = c.biome(biome).flowers;
  if !flowers.is_empty() {
    out.push(flower_patch(flowers, 1, FLOWER_ONE_IN, FLOWER_TRIES));
  }
  out
}

/// The rules of the ordinary land biomes (L855 to L865, APPROX).
fn push_normal(out: &mut Vec<PlantPatch>) {
  out.push(tall_grass());
  let bush_tries = (BUSH_TRIES, BUSH_TRIES);
  let bush = PlantPatch {
    spread_xz: BUSH_SPREAD_XZ,
    spread_y: BUSH_SPREAD_Y,
    ..PlantPatch::new(BUSH, 1, BUSH_ONE_IN, bush_tries, GRASS_GROUND)
  };
  out.push(bush);
  out.push(brown_mushroom(BROWN_MUSHROOM_ONE_IN));
  let red = (MUSHROOM_TRIES, MUSHROOM_TRIES);
  out.push(PlantPatch::new(
    RED_MUSHROOM,
    1,
    RED_MUSHROOM_ONE_IN,
    red,
    GRASS_GROUND,
  ));
  let pumpkin = (PUMPKIN_TRIES, PUMPKIN_TRIES);
  out.push(PlantPatch::new(
    PUMPKIN,
    1,
    PUMPKIN_ONE_IN,
    pumpkin,
    PUMPKIN_GROUND,
  ));
  out.push(reed(REED_NORMAL_ONE_IN));
}

/// Short grass patches with the given count and tries (L851).
fn short_grass(count: u32, tries: u32) -> PlantPatch {
  let tries = (tries, tries);
  PlantPatch::new(SHORT_GRASS, count, 1, tries, GRASS_GROUND)
}

/// Taiga grass: short grass and ferns in 4 to 1 (L851).
fn taiga_grass() -> PlantPatch {
  let tries = (GRASS_TRIES, GRASS_TRIES);
  let blocks = TAIGA_GRASS;
  PlantPatch::new(blocks, TAIGA_GRASS_PATCHES, 1, tries, GRASS_GROUND)
}

/// Jungle grass: 25 patches of short grass and ferns, 3 to 1 (L851).
fn jungle_grass() -> PlantPatch {
  let tries = (GRASS_TRIES, GRASS_TRIES);
  let count = JUNGLE_GRASS_PATCHES;
  PlantPatch::new(JUNGLE_GRASS, count, 1, tries, GRASS_GROUND)
}

/// Tall grass patches, one chunk in 32 (L852).
fn tall_grass() -> PlantPatch {
  let tries = (TALL_GRASS_TRIES, TALL_GRASS_TRIES);
  PlantPatch::new(TALL_GRASS, 1, TALL_GRASS_ONE_IN, tries, GRASS_GROUND)
}

/// Large fern patches in taiga (L852).
fn large_fern() -> PlantPatch {
  let tries = (TALL_GRASS_TRIES, TALL_GRASS_TRIES);
  let blocks = LARGE_FERN;
  PlantPatch::new(blocks, 1, LARGE_FERN_ONE_IN, tries, GRASS_GROUND)
}

/// Dead bush patches on the drying ground (L853, L1683).
fn dead_bush(count: u32, tries: u32) -> PlantPatch {
  let tries = (tries, tries);
  PlantPatch {
    terracotta: true,
    ..PlantPatch::new(DEAD_BUSH, count, 1, tries, REED_GROUND)
  }
}

/// Dry grass, half short and half tall, on the drying ground (L854).
fn dry_grass(one_in: u32) -> PlantPatch {
  let tries = (DRY_GRASS_TRIES, DRY_GRASS_TRIES);
  PlantPatch {
    terracotta: true,
    ..PlantPatch::new(DRY_GRASS, 1, one_in, tries, REED_GROUND)
  }
}

/// A flower patch of `count` patches, one chunk in `one_in`, `tries`.
fn flower_patch(
  flowers: &'static [(BlockKind, u32)],
  count: u32,
  one_in: u32,
  tries: u32,
) -> PlantPatch {
  PlantPatch {
    spread_xz: FLOWER_SPREAD_XZ,
    spread_y: FLOWER_SPREAD_Y,
    ..PlantPatch::new(flowers, count, one_in, (tries, tries), GRASS_GROUND)
  }
}

/// A flower bed patch: each placed cell takes 1 to 4 petals (L1685).
fn flower_bed(
  blocks: &'static [(BlockKind, u32)],
  one_in: u32,
  tries: u32,
) -> PlantPatch {
  PlantPatch {
    random_amount: true,
    ..flower_patch(blocks, 1, one_in, tries)
  }
}

/// The warm flowers of jungle and savanna, one chunk in 16 (L857).
fn warm_flowers() -> PlantPatch {
  flower_patch(DEFAULT_FLOWERS, 1, WARM_FLOWER_ONE_IN, FLOWER_TRIES)
}

/// The Forest Flowers, one chunk in 7 (L857).
///
/// The tries are APPROX: the spec gives none for this mix.
fn forest_flowers() -> PlantPatch {
  flower_patch(FOREST_FLOWERS, 1, FOREST_FLOWER_ONE_IN, FLOWER_TRIES)
}

/// Wildflowers, a flower bed, at the default flower rate (L857).
///
/// The rate and tries are APPROX: L857 names the patches but no rate.
fn wildflowers() -> PlantPatch {
  flower_bed(WILDFLOWERS, FLOWER_ONE_IN, FLOWER_TRIES)
}

/// Pink Petals, a flower bed, at the default flower rate (L857).
///
/// The rate and tries are APPROX: L857 names the patches but no rate.
fn pink_petals() -> PlantPatch {
  flower_bed(PINK_PETALS, FLOWER_ONE_IN, FLOWER_TRIES)
}

/// The Sunflower patch of Sunflower Plains, one chunk in 3 (L858).
fn sunflower() -> PlantPatch {
  flower_patch(SUNFLOWER, 1, SUNFLOWER_ONE_IN, SUNFLOWER_TRIES)
}

/// Brown mushroom patches, one chunk in `one_in` (L862).
fn brown_mushroom(one_in: u32) -> PlantPatch {
  let tries = (MUSHROOM_TRIES, MUSHROOM_TRIES);
  PlantPatch::new(BROWN_MUSHROOM, 1, one_in, tries, GRASS_GROUND)
}

/// Brown mushroom patches in swamp, two attempts a chunk (L862).
fn brown_mushroom_swamp() -> PlantPatch {
  let tries = (MUSHROOM_TRIES, MUSHROOM_TRIES);
  let attempts = BROWN_MUSHROOM_SWAMP_ATTEMPTS;
  PlantPatch::new(BROWN_MUSHROOM, attempts, 1, tries, GRASS_GROUND)
}

/// Sugar cane columns beside water, one chunk in `one_in` (L863).
fn reed(one_in: u32) -> PlantPatch {
  let tries = (REED_TRIES, REED_TRIES);
  PlantPatch {
    column: REED_COLUMN,
    low_bias: true,
    adjacent_water: true,
    spread_xz: REED_SPREAD,
    spread_y: REED_SPREAD,
    ..PlantPatch::new(SUGAR_CANE, 1, one_in, tries, REED_GROUND)
  }
}

/// Cactus columns on sand, one chunk in `one_in` (L864).
fn cactus(one_in: u32) -> PlantPatch {
  let tries = (CACTUS_TRIES, CACTUS_TRIES);
  PlantPatch {
    column: CACTUS_COLUMN,
    cap: Some((BlockKind::CactusFlower, CACTUS_FLOWER_CHANCE)),
    ..PlantPatch::new(CACTUS, 1, one_in, tries, CACTUS_GROUND)
  }
}

/// Lily pads on water in swamp (L867).
fn lily_pad() -> PlantPatch {
  let tries = (LILY_PAD_TRIES, LILY_PAD_TRIES);
  PlantPatch::new(LILY_PAD, LILY_PAD_PATCHES, 1, tries, WATER_GROUND)
}

/// Seagrass patches under water (L870).
fn seagrass(blocks: &'static [(BlockKind, u32)]) -> PlantPatch {
  PlantPatch {
    in_water: true,
    ..PlantPatch::new(blocks, 1, 1, SEAGRASS_TRIES, SEABED_GROUND)
  }
}

/// Kelp columns with a top tip under water (L870).
fn kelp(tries: u32) -> PlantPatch {
  PlantPatch {
    in_water: true,
    column: KELP_COLUMN,
    cap: Some((BlockKind::Kelp, 1.0)),
    ..PlantPatch::new(KELP, 1, 1, (tries, tries), SEABED_GROUND)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::patches_for;
  use crate::biome_source::STAGE_A_FOLD;
  use std::collections::HashMap;

  use haiku_content::{
    Biome, BlockKind, BlockStateId, Content, DyeColor, PropertyKey,
    RockKind,
  };
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  use super::{
    cactus, decorate_plants, dead_bush, draw, dry_grass, flower_bed,
    reed, sunflower, PlantPatch, CACTUS_ONE_IN, DEAD_BUSH,
    DEFAULT_FLOWERS, FLOWER_ONE_IN, FLOWER_TRIES, JUNGLE_GRASS, KELP,
    LILY_PAD, PINK_PETALS, SEAGRASS_NORMAL, SUGAR_CANE, SUNFLOWER,
    SUNFLOWER_ONE_IN, SUNFLOWER_TRIES, WARM_FLOWER_ONE_IN,
  };

  /// Sand at y 0 with air above, over a yard around the origin.
  ///
  /// The cell `water`, when given, holds water instead of sand.
  fn yard(
    c: &Content,
    water: Option<BlockPos>,
  ) -> HashMap<BlockPos, BlockStateId> {
    let mut map = HashMap::new();
    for x in -8..=8 {
      for z in -8..=8 {
        for y in 0..=6 {
          let p = BlockPos::new(x, y, z);
          let kind = match y {
            0 if water == Some(p) => BlockKind::Water,
            0 => BlockKind::Sand,
            _ => BlockKind::Air,
          };
          map.insert(p, c.blocks.default_state(kind));
        }
      }
    }
    map
  }

  /// A yard whose floor at y 0 is `ground(x, z)`, with air above.
  fn floor_of(
    c: &Content,
    ground: impl Fn(i32, i32) -> BlockKind,
  ) -> HashMap<BlockPos, BlockStateId> {
    let mut map = HashMap::new();
    for x in -8..=8 {
      for z in -8..=8 {
        for y in 0..=6 {
          let kind = if y == 0 { ground(x, z) } else { BlockKind::Air };
          map.insert(BlockPos::new(x, y, z), c.blocks.default_state(kind));
        }
      }
    }
    map
  }

  /// The kind of the block at `p` in `map`.
  fn kind_in(
    c: &Content,
    map: &HashMap<BlockPos, BlockStateId>,
    p: BlockPos,
  ) -> BlockKind {
    c.blocks.kind_of(map[&p])
  }

  /// A region with Stone to Y 59 and `ground` at Y 60, in `biome`.
  ///
  /// The air starts at Y 61, so a plant stands on the ground at Y 61. The
  /// columns for which `water(lx, lz)` holds take water in place of the
  /// ground, in the centre chunk only.
  fn region_of(
    ground: BlockKind,
    biome: Biome,
    water: &dyn Fn(u8, u8) -> bool,
  ) -> ChunkRegion {
    let content = Content::get();
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let top = content.blocks.default_state(ground);
    let wet = content.blocks.default_state(BlockKind::Water);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        let centre = dx == 0 && dz == 0;
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in 56..=59 {
              chunk.set_raw(lx, y, lz, stone, content);
            }
            let pool = centre && water(lx, lz);
            let here = if pool { wet } else { top };
            chunk.set_raw(lx, 60, lz, here, content);
          }
        }
        if centre {
          for cz in 0..4 {
            for cx in 0..4 {
              chunk.set_biome(cx, cz, biome);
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

  #[test]
  fn reed_needs_water_beside_its_ground() {
    let c = Content::get();
    let mut map = yard(c, None);
    let before = map.clone();
    let mut rng = Rng::new(2);
    let patch = reed(1);
    let center = BlockPos::new(0, 1, 0);
    assert_eq!(patch.place(&mut map, c, center, &mut rng), 0);
    assert_eq!(map, before);
  }

  #[test]
  fn reed_grows_only_beside_water() {
    let c = Content::get();
    let water = BlockPos::new(2, 0, 0);
    let mut map = yard(c, Some(water));
    let mut rng = Rng::new(4);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..reed(1)
    };
    let placed = many.place(&mut map, c, BlockPos::new(1, 1, 0), &mut rng);
    assert!(placed > 0, "a reed beside water");
    let beside = [(1, 0), (3, 0), (2, 1), (2, -1)];
    for (&p, &s) in &map {
      if c.blocks.kind_of(s) != BlockKind::SugarCane {
        continue;
      }
      let ground = p.add(0, -1, 0);
      if c.blocks.kind_of(map[&ground]) != BlockKind::Sand {
        continue;
      }
      let ok = beside
        .iter()
        .any(|&(x, z)| ground == BlockPos::new(x, 0, z));
      assert!(ok, "reed at {p:?} is not beside the water");
    }
  }

  #[test]
  fn cactus_stands_on_sand() {
    let c = Content::get();
    let mut map = yard(c, None);
    let mut rng = Rng::new(6);
    let many = PlantPatch {
      tries: (200, 200),
      ..cactus(CACTUS_ONE_IN)
    };
    let placed = many.place(&mut map, c, BlockPos::new(0, 1, 0), &mut rng);
    assert!(placed > 0, "a cactus on sand");
    for (&p, &s) in &map {
      if c.blocks.kind_of(s) != BlockKind::Cactus {
        continue;
      }
      let below = c.blocks.kind_of(map[&p.add(0, -1, 0)]);
      let ok = below == BlockKind::Sand || below == BlockKind::Cactus;
      assert!(ok, "cactus at {p:?} sits on {below:?}");
    }
  }

  #[test]
  fn r371_cacti_appear_only_on_sand() {
    let c = Content::get();
    let mut map = floor_of(c, |x, _| {
      if x < 0 {
        BlockKind::Sand
      } else {
        BlockKind::RedSand
      }
    });
    let mut rng = Rng::new(10);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..cactus(1)
    };
    let placed = many.place(&mut map, c, BlockPos::new(0, 1, 0), &mut rng);
    assert!(placed > 0, "a cactus on the sand half");
    for (&p, &s) in &map {
      if c.blocks.kind_of(s) != BlockKind::Cactus {
        continue;
      }
      let below = kind_in(c, &map, p.add(0, -1, 0));
      let ok = below == BlockKind::Sand || below == BlockKind::Cactus;
      assert!(ok, "cactus at {p:?} sits on {below:?}");
    }
  }

  #[test]
  fn r371_cacti_do_not_grow_on_red_sand() {
    let c = Content::get();
    let mut map = floor_of(c, |_, _| BlockKind::RedSand);
    let mut rng = Rng::new(12);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..cactus(1)
    };
    let placed = many.place(&mut map, c, BlockPos::new(0, 1, 0), &mut rng);
    assert_eq!(placed, 0, "a cactus grew on red sand");
  }

  #[test]
  fn r371_sugar_cane_takes_frosted_ice_as_water() {
    let c = Content::get();
    let ice = BlockPos::new(2, 0, 0);
    let mut map = floor_of(c, |x, z| {
      if BlockPos::new(x, 0, z) == ice {
        BlockKind::FrostedIce
      } else {
        BlockKind::Sand
      }
    });
    let mut rng = Rng::new(14);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..reed(1)
    };
    let placed = many.place(&mut map, c, BlockPos::new(1, 1, 0), &mut rng);
    assert!(placed > 0, "a cane beside frosted ice");
  }

  #[test]
  fn r371_sugar_cane_needs_sand_or_vegetation_ground() {
    let c = Content::get();
    let water = BlockPos::new(2, 0, 0);
    let mut map = floor_of(c, |x, z| {
      if BlockPos::new(x, 0, z) == water {
        BlockKind::Water
      } else {
        BlockKind::RedSand
      }
    });
    let mut rng = Rng::new(16);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..reed(1)
    };
    let placed = many.place(&mut map, c, BlockPos::new(1, 1, 0), &mut rng);
    assert_eq!(placed, 0, "sugar cane grew on red sand");
  }

  #[test]
  fn r371_dead_bush_grows_on_terracotta() {
    let c = Content::get();
    let dyed = BlockKind::DyedTerracotta(DyeColor::Red);
    let mut map = floor_of(c, |_, _| dyed);
    let mut rng = Rng::new(18);
    let origin = BlockPos::new(0, 1, 0);
    let placed = dead_bush(1, 500).place(&mut map, c, origin, &mut rng);
    assert!(placed > 0, "no dead bush on dyed terracotta");
    let mut plain = floor_of(c, |_, _| BlockKind::Terracotta);
    let placed = dry_grass(1).place(&mut plain, c, origin, &mut rng);
    assert!(placed > 0, "no dry grass on terracotta");
  }

  #[test]
  fn r371_flower_beds_hold_one_to_four_petals() {
    let c = Content::get();
    let mut map = floor_of(c, |_, _| BlockKind::GrassBlock);
    let mut rng = Rng::new(20);
    let many = PlantPatch {
      tries: (300, 300),
      ..flower_bed(PINK_PETALS, 1, FLOWER_TRIES)
    };
    let placed = many.place(&mut map, c, BlockPos::new(0, 1, 0), &mut rng);
    assert!(placed > 0, "no pink petals on grass");
    let mut seen = 0;
    for &s in map.values() {
      if c.blocks.kind_of(s) != BlockKind::PinkPetals {
        continue;
      }
      seen += 1;
      let v = c.blocks.value(s, PropertyKey::FlowerAmount);
      let v = v.expect("a flower bed has an amount");
      assert!((1..=4).contains(&v), "petals {v}");
    }
    assert!(seen > 0, "no pink petals cell was found");
  }

  #[test]
  fn r371_the_same_seed_gives_the_same_decoration() {
    let c = Content::get();
    let dry = |_: u8, _: u8| false;
    let mut first = region_of(BlockKind::GrassBlock, Biome::Plains, &dry);
    let mut second = region_of(BlockKind::GrassBlock, Biome::Plains, &dry);
    decorate_plants(&mut first, 0.0, &mut Rng::new(42), &[]);
    decorate_plants(&mut second, 0.0, &mut Rng::new(42), &[]);
    let air = c.blocks.default_state(BlockKind::Air);
    let mut plants = 0;
    for y in 60..=70 {
      for z in 0..16 {
        for x in 0..16 {
          let p = BlockPos::new(x, y, z);
          assert_eq!(first.block(p), second.block(p), "at {p:?}");
          if y > 60 && first.block(p) != air {
            plants += 1;
          }
        }
      }
    }
    assert!(plants > 0, "the seed placed no decoration");
  }

  /// Asserts that each sugar cane base of the centre has water beside its
  /// ground, and returns how many canes it found, stacked ones included.
  fn check_canes_wet(region: &ChunkRegion) -> u32 {
    let c = Content::get();
    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut canes = 0;
    for z in 0..16 {
      for x in 0..16 {
        for y in 60..=70 {
          let p = BlockPos::new(x, y, z);
          if c.blocks.kind_of(region.block(p)) != BlockKind::SugarCane {
            continue;
          }
          canes += 1;
          let ground = p.add(0, -1, 0);
          let below = c.blocks.kind_of(region.block(ground));
          if below == BlockKind::SugarCane {
            continue;
          }
          let wet = sides.iter().any(|&(dx, dz)| {
            let n = ground.add(dx, 0, dz);
            c.blocks.kind_of(region.block(n)) == BlockKind::Water
          });
          assert!(wet, "cane at {p:?} has no water beside its base");
        }
      }
    }
    canes
  }

  #[test]
  fn r371_sugar_cane_needs_water_beside_its_base() {
    let c = Content::get();
    // Water fills every other column of the centre (x 0, 2, ..., 14), so
    // each ground column between two water columns has water beside it.
    // One pool left a single ground column in reach of a reed patch, and
    // the seed sweep then placed no cane (R371).
    let alternate = |lx: u8, _: u8| lx.is_multiple_of(2);
    let mut dense = region_of(BlockKind::Sand, Biome::River, &alternate);
    let many = PlantPatch {
      tries: (2000, 2000),
      ..reed(1)
    };
    let mut rng = Rng::new(22);
    let spot = BlockPos::new(8, 61, 8);
    let placed = many.place(&mut dense, c, spot, &mut rng);
    assert!(placed > 0, "no cane was placed beside the water");
    assert!(check_canes_wet(&dense) > 0, "no cane in the dense pass");
    let mut canes = 0;
    for seed in 1..=64_u64 {
      let mut region = region_of(BlockKind::Sand, Biome::River, &alternate);
      decorate_plants(&mut region, 0.0, &mut Rng::new(seed), &[]);
      canes += check_canes_wet(&region);
    }
    assert!(canes > 0, "no seed of 1 to 64 placed a cane");
  }

  #[test]
  fn draws_stay_in_their_range() {
    let mut rng = Rng::new(8);
    for _ in 0..50 {
      let v = draw((2, 4), &mut rng);
      assert!((2..=4).contains(&v), "draw {v}");
    }
    assert_eq!(draw((3, 3), &mut rng), 3);
  }

  #[test]
  fn r371_badlands_has_its_own_plant_rules() {
    let c = Content::get();
    for biome in [Biome::Badlands, Biome::ErodedBadlands] {
      let rules = patches_for(biome, c, 0.0);
      let dead = rules.iter().find(|p| p.blocks == DEAD_BUSH);
      assert_eq!(dead.map(|p| p.attempts), Some(20), "{biome:?}");
      assert!(!rules.iter().any(|p| p.blocks == LILY_PAD), "{biome:?}");
      assert!(rules.iter().any(|p| p.blocks == SUGAR_CANE), "{biome:?}");
    }
  }

  #[test]
  fn r371_jungle_grows_no_swamp_plants() {
    let c = Content::get();
    let rules = patches_for(Biome::Jungle, c, 0.0);
    assert!(!rules.iter().any(|p| p.blocks == DEAD_BUSH));
    assert!(!rules.iter().any(|p| p.blocks == LILY_PAD));
    let grass = rules.iter().find(|p| p.blocks == JUNGLE_GRASS);
    assert_eq!(grass.map(|p| p.attempts), Some(25));
  }

  #[test]
  fn r371_warm_flowers_come_one_chunk_in_sixteen() {
    let c = Content::get();
    for biome in [Biome::Savanna, Biome::Jungle] {
      let rules = patches_for(biome, c, 0.0);
      let warm = rules.iter().any(|p| {
        p.blocks == DEFAULT_FLOWERS && p.one_in == WARM_FLOWER_ONE_IN
      });
      assert!(warm, "{biome:?} has no warm flower patch");
    }
    let plains = patches_for(Biome::Plains, c, 0.0);
    let rate = plains.iter().any(|p| {
      p.one_in == FLOWER_ONE_IN && p.tries == (FLOWER_TRIES, FLOWER_TRIES)
    });
    assert!(rate, "plains keeps the default flower rate");
  }

  #[test]
  fn r371_sunflower_plains_adds_a_sunflower_patch() {
    let c = Content::get();
    let rules = patches_for(Biome::SunflowerPlains, c, 0.0);
    let found = rules.iter().find(|p| p.blocks == SUNFLOWER);
    assert_eq!(found.map(|p| p.one_in), Some(SUNFLOWER_ONE_IN));
    let tries = found.map(|p| p.tries);
    assert_eq!(tries, Some((SUNFLOWER_TRIES, SUNFLOWER_TRIES)));
    assert_eq!(sunflower().blocks, SUNFLOWER);
  }

  #[test]
  fn r371_river_takes_sugar_cane() {
    let c = Content::get();
    let rules = patches_for(Biome::River, c, 0.0);
    assert!(rules.iter().any(|p| p.blocks == SUGAR_CANE));
  }

  #[test]
  fn r572_each_ocean_takes_the_kelp_of_its_line() {
    let c = Content::get();
    let cases = [
      // L669 and L670: kelp (cold), 120 tries (L870). The cold oceans
      // of L671 follow the Ocean.
      (Biome::Ocean, Some((120, 120))),
      (Biome::DeepOcean, Some((120, 120))),
      (Biome::ColdOcean, Some((120, 120))),
      (Biome::DeepColdOcean, Some((120, 120))),
      // L673: kelp (warm), 80 tries (L870).
      (Biome::LukewarmOcean, Some((80, 80))),
      (Biome::DeepLukewarmOcean, Some((80, 80))),
      // L672 and L674 name no kelp.
      (Biome::FrozenOcean, None),
      (Biome::DeepFrozenOcean, None),
      (Biome::WarmOcean, None),
    ];
    for (biome, tries) in cases {
      let rules = patches_for(biome, c, 0.0);
      let kelp = rules.iter().find(|p| p.blocks == KELP);
      assert_eq!(kelp.map(|p| p.tries), tries, "{biome:?}");
      let grass = rules.iter().any(|p| p.blocks == SEAGRASS_NORMAL);
      assert!(grass, "{biome:?} has no seagrass");
    }
  }

  #[test]
  fn stage_a_variants_plant_like_their_fold() {
    // R371: these variants have rules of their own, so they no longer
    // plant like their fold: Sunflower Plains, Meadow, Cherry Grove, the
    // Flower Forest, the jungle family and the badlands. R572 adds the
    // oceans whose kelp differs from the Ocean's.
    const OWN_PLANT_RULES: [Biome; 13] = [
      Biome::SunflowerPlains,
      Biome::Meadow,
      Biome::CherryGrove,
      Biome::FlowerForest,
      Biome::Jungle,
      Biome::SparseJungle,
      Biome::BambooJungle,
      Biome::Badlands,
      Biome::ErodedBadlands,
      Biome::WoodedBadlands,
      Biome::LukewarmOcean,
      Biome::DeepLukewarmOcean,
      Biome::WarmOcean,
    ];
    let c = Content::get();
    for (new, fold) in STAGE_A_FOLD {
      if OWN_PLANT_RULES.contains(&new) {
        continue;
      }
      for noise in [-1.0, 0.0, 1.0] {
        assert_eq!(
          patches_for(new, c, noise),
          patches_for(fold, c, noise),
          "{new:?} plants at noise {noise}"
        );
      }
    }
  }
}
