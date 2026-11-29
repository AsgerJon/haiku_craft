//! PlantPatch: scattered plant features and their per-biome rules
//! (Spec 2.10.1, 2.10.3, 2.10.4).
//!
//! A patch makes tries at random offsets around a centre. A try places
//! a column of one plant, or a two-block plant, when the target space
//! and the block below allow it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, BlockStateId, Content, DoubleBlockHalf, PropertyKey,
};
use haiku_core::{BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::{ChunkRegion, HeightmapKind};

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
/// Tries of a short grass patch (L851).
const GRASS_TRIES: u32 = 32;
/// Short grass to fern weight in taiga (L851).
const TAIGA_GRASS_WEIGHT: u32 = 4;
/// Fern weight in taiga (L851).
const TAIGA_FERN_WEIGHT: u32 = 1;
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
/// Tries of a desert dead bush patch (L851, default).
const DEAD_BUSH_TRIES: u32 = 32;
/// Dry grass: desert, one chunk in this many (L854).
const DRY_GRASS_ONE_IN: u32 = 3;
/// Tries of a dry grass patch (L854).
const DRY_GRASS_TRIES: u32 = 64;
/// Bush patches: one chunk in this many (L855).
const BUSH_ONE_IN: u32 = 4;
/// Tries of a bush patch (L855).
const BUSH_TRIES: u32 = 24;
/// Flower patches: one chunk in this many (L857).
const FLOWER_ONE_IN: u32 = 32;
/// Tries of a flower patch (L857).
const FLOWER_TRIES: u32 = 64;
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
/// Reed tries (L863).
const REED_TRIES: u32 = 20;
/// Reed column height range, biased low (L863).
const REED_COLUMN: (u32, u32) = (2, 4);
/// Cactus: one chunk in this many (L864).
const CACTUS_ONE_IN: u32 = 6;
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
/// Ground under most land plants (L851, L1679 for dirt-type ground).
const GRASS_GROUND: &[BlockKind] = &[
  BlockKind::GrassBlock,
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::Podzol,
  BlockKind::Mycelium,
];
/// Ground under cactus (L864).
const SAND_GROUND: &[BlockKind] = &[BlockKind::Sand, BlockKind::RedSand];
/// Ground under dead bush, dry grass and reeds (L853, L854, L863).
const SOIL_GROUND: &[BlockKind] = &[
  BlockKind::Sand,
  BlockKind::RedSand,
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::GrassBlock,
  BlockKind::Mud,
  BlockKind::Podzol,
];
/// Seabed under underwater plants (L870).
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
/// Reed (L863).
const SUGAR_CANE: &[(BlockKind, u32)] = &[(BlockKind::SugarCane, 1)];
/// Cactus (L864).
const CACTUS: &[(BlockKind, u32)] = &[(BlockKind::Cactus, 1)];
/// Pumpkin (L865).
const PUMPKIN: &[(BlockKind, u32)] = &[(BlockKind::Pumpkin, 1)];
/// Lily pad (L867).
const LILY_PAD: &[(BlockKind, u32)] = &[(BlockKind::LilyPad, 1)];
/// Kelp stalk (L870).
const KELP: &[(BlockKind, u32)] = &[(BlockKind::KelpPlant, 1)];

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
  in_water: bool,
  column: (u32, u32),
  low_bias: bool,
  adjacent_water: bool,
  cap: Option<(BlockKind, f64)>,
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
      in_water: false,
      column: (1, 1),
      low_bias: false,
      adjacent_water: false,
      cap: None,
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
      let s = plant_state(c, kind, i, double);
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
      Some(s) => self.ground.contains(&c.blocks.kind_of(s)),
      None => false,
    };
    on_ground && (!self.adjacent_water || water_beside(target, c, ground))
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

/// Whether a horizontal neighbour of `ground` holds water.
fn water_beside<T: TreeTarget>(
  target: &T,
  c: &Content,
  ground: BlockPos,
) -> bool {
  HORIZONTAL.iter().any(|&d| {
    let n = ground.offset(d);
    let kind = target.block(n).map(|s| c.blocks.kind_of(s));
    matches!(kind, Some(BlockKind::Water))
  })
}

/// Scatters the plants of one chunk for its centre biome (2.10.3, 2.10.4).
///
/// `grass_noise` is a noise sample in -1 to 1 for the chunk, used for the
/// Plains grass count (2.10.3). The biome is the one at the chunk centre,
/// which is an APPROX reading of the per-position biome filter (2.10.1).
/// Returns the number of plants placed.
///
/// # Panics
///
/// When the region does not hold the centre chunk's columns, which a
/// region from the world always does.
pub(crate) fn decorate_plants(
  region: &mut ChunkRegion,
  grass_noise: f64,
  rng: &mut Rng,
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
      placed += patch.place(region, c, BlockPos::new(x, y, z), rng);
    }
  }
  placed
}

/// The plant rules of `biome` (2.10.3, 2.10.4).
///
/// Rows the spec gives without a biome go to the ordinary land biomes
/// (APPROX). Flowers come from `BiomeDef.flowers` for every biome.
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
      out.push(short_grass(count));
      push_normal(&mut out);
    }
    Biome::Forest => {
      out.push(short_grass(FOREST_GRASS_PATCHES));
      push_normal(&mut out);
    }
    Biome::BirchForest => {
      out.push(short_grass(BIRCH_GRASS_PATCHES));
      push_normal(&mut out);
    }
    Biome::Savanna => {
      out.push(short_grass(SAVANNA_GRASS_PATCHES));
      push_normal(&mut out);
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
      out.push(dry_grass());
      out.push(reed(REED_DESERT_ONE_IN));
      out.push(cactus());
    }
    Biome::River | Biome::FrozenRiver => {
      out.push(seagrass(SEAGRASS_RIVER));
    }
    Biome::Ocean => {
      out.push(seagrass(SEAGRASS_NORMAL));
      out.push(kelp(KELP_WARM_TRIES));
    }
    Biome::FrozenOcean => {
      out.push(seagrass(SEAGRASS_NORMAL));
      out.push(kelp(KELP_COLD_TRIES));
    }
    Biome::SnowyPlains | Biome::Beach => {}
    // Stage A variants reach the rules of their fold.
    Biome::SunflowerPlains => {
      return patches_for(Biome::Plains, c, grass_noise);
    }
    Biome::Meadow => return patches_for(Biome::Plains, c, grass_noise),
    Biome::CherryGrove => return patches_for(Biome::Plains, c, grass_noise),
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
    Biome::FlowerForest => {
      return patches_for(Biome::Forest, c, grass_noise)
    }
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
    Biome::Jungle => return patches_for(Biome::Swamp, c, grass_noise),
    Biome::SparseJungle => return patches_for(Biome::Swamp, c, grass_noise),
    Biome::BambooJungle => return patches_for(Biome::Swamp, c, grass_noise),
    Biome::Badlands => return patches_for(Biome::Desert, c, grass_noise),
    Biome::ErodedBadlands => {
      return patches_for(Biome::Desert, c, grass_noise);
    }
    Biome::WoodedBadlands => {
      return patches_for(Biome::Savanna, c, grass_noise);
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
    Biome::LukewarmOcean => {
      return patches_for(Biome::Ocean, c, grass_noise)
    }
    Biome::DeepLukewarmOcean => {
      return patches_for(Biome::Ocean, c, grass_noise);
    }
    Biome::WarmOcean => return patches_for(Biome::Ocean, c, grass_noise),
  }
  let flowers = c.biome(biome).flowers;
  if !flowers.is_empty() {
    out.push(flower_patch(flowers));
  }
  out
}

/// The rules of the ordinary land biomes (L855 to L865, APPROX).
fn push_normal(out: &mut Vec<PlantPatch>) {
  let tall = (TALL_GRASS_TRIES, TALL_GRASS_TRIES);
  out.push(PlantPatch::new(
    TALL_GRASS,
    1,
    TALL_GRASS_ONE_IN,
    tall,
    GRASS_GROUND,
  ));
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

/// Short grass patches with the given count (L851).
fn short_grass(count: u32) -> PlantPatch {
  let tries = (GRASS_TRIES, GRASS_TRIES);
  PlantPatch::new(SHORT_GRASS, count, 1, tries, GRASS_GROUND)
}

/// Taiga grass: short grass and ferns in 4 to 1 (L851).
fn taiga_grass() -> PlantPatch {
  let tries = (GRASS_TRIES, GRASS_TRIES);
  let blocks = TAIGA_GRASS;
  PlantPatch::new(blocks, TAIGA_GRASS_PATCHES, 1, tries, GRASS_GROUND)
}

/// Large fern patches in taiga (L852).
fn large_fern() -> PlantPatch {
  let tries = (TALL_GRASS_TRIES, TALL_GRASS_TRIES);
  let blocks = LARGE_FERN;
  PlantPatch::new(blocks, 1, LARGE_FERN_ONE_IN, tries, GRASS_GROUND)
}

/// Dead bush patches on soil (L853).
fn dead_bush(count: u32, tries: u32) -> PlantPatch {
  let tries = (tries, tries);
  PlantPatch::new(DEAD_BUSH, count, 1, tries, SOIL_GROUND)
}

/// Dry grass in desert, half short and half tall (L854).
fn dry_grass() -> PlantPatch {
  let tries = (DRY_GRASS_TRIES, DRY_GRASS_TRIES);
  let blocks = DRY_GRASS;
  PlantPatch::new(blocks, 1, DRY_GRASS_ONE_IN, tries, SOIL_GROUND)
}

/// Flower patches drawn from a biome's weighted flower list (L857).
fn flower_patch(flowers: &'static [(BlockKind, u32)]) -> PlantPatch {
  let tries = (FLOWER_TRIES, FLOWER_TRIES);
  PlantPatch {
    spread_xz: FLOWER_SPREAD_XZ,
    spread_y: FLOWER_SPREAD_Y,
    ..PlantPatch::new(flowers, 1, FLOWER_ONE_IN, tries, GRASS_GROUND)
  }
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

/// Reed columns beside water, one chunk in `one_in` (L863).
fn reed(one_in: u32) -> PlantPatch {
  let tries = (REED_TRIES, REED_TRIES);
  PlantPatch {
    column: REED_COLUMN,
    low_bias: true,
    adjacent_water: true,
    spread_xz: REED_SPREAD,
    spread_y: REED_SPREAD,
    ..PlantPatch::new(SUGAR_CANE, 1, one_in, tries, SOIL_GROUND)
  }
}

/// Cactus columns on sand, one chunk in `CACTUS_ONE_IN` (L864).
fn cactus() -> PlantPatch {
  let tries = (CACTUS_TRIES, CACTUS_TRIES);
  PlantPatch {
    column: CACTUS_COLUMN,
    cap: Some((BlockKind::CactusFlower, CACTUS_FLOWER_CHANCE)),
    ..PlantPatch::new(CACTUS, 1, CACTUS_ONE_IN, tries, SAND_GROUND)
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

  use haiku_content::{BlockKind, BlockStateId, Content};
  use haiku_core::{BlockPos, Rng};

  use super::{cactus, draw, reed, PlantPatch};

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
      ..cactus()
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
  fn draws_stay_in_their_range() {
    let mut rng = Rng::new(8);
    for _ in 0..50 {
      let v = draw((2, 4), &mut rng);
      assert!((2..=4).contains(&v), "draw {v}");
    }
    assert_eq!(draw((3, 3), &mut rng), 3);
  }

  #[test]
  fn stage_a_variants_plant_like_their_fold() {
    let c = Content::get();
    for (new, fold) in STAGE_A_FOLD {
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
