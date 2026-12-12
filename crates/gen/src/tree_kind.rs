//! TreeKind: v1 tree shapes and the per-chunk tree rules (Spec 2.10.2).
//!
//! A tree is planned from the random stream alone. Every cell it would
//! touch is checked through `TreeTarget` before the first write (R52).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, BlockStateId, Content, LeafType, PropertyKey, WoodType,
};
use haiku_core::{Axis, BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::{ChunkRegion, HeightmapKind};

use crate::cell_box::CellBox;
use crate::keep_out::KeepOut;
use crate::tree_target::TreeTarget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Oak trunk height before the random extra (L799).
const OAK_TRUNK_BASE: i32 = 4;
/// Random extra oak trunk height, 0 to this (L799).
const OAK_TRUNK_SPAN: i32 = 2;
/// Oak crown radius (L799).
const OAK_CROWN_RADIUS: i32 = 2;
/// Oak crown height in layers (L799).
const OAK_CROWN_HEIGHT: i32 = 3;
/// Fancy oak trunk height before the random extra (L800).
const FANCY_TRUNK_BASE: i32 = 3;
/// Random extra fancy oak trunk height, 0 to this (L800).
const FANCY_TRUNK_SPAN: i32 = 11;
/// Fancy oak crown radius (L800).
const FANCY_CROWN_RADIUS: i32 = 2;
/// Fancy oak crown height in layers (L800).
const FANCY_CROWN_HEIGHT: i32 = 4;
/// Side branches of a fancy oak (APPROX, architecture 3.4).
const FANCY_BRANCHES: i32 = 3;
/// Steps of a fancy oak branch before its extra (APPROX, arch 3.4).
const FANCY_BRANCH_STEPS: i32 = 4;
/// Random extra branch steps, 0 to this (APPROX, architecture 3.4).
const FANCY_BRANCH_SPAN: i32 = 2;
/// Swamp oak trunk height before the random extra (L801).
const SWAMP_TRUNK_BASE: i32 = 5;
/// Random extra swamp oak trunk height, 0 to this (L801).
const SWAMP_TRUNK_SPAN: i32 = 3;
/// Swamp oak crown radius (L801).
const SWAMP_CROWN_RADIUS: i32 = 3;
/// Swamp oak crown height in layers (L801).
const SWAMP_CROWN_HEIGHT: i32 = 3;
/// Water blocks a swamp oak may stand in, counted up from its base (L801).
const SWAMP_WATER_DEPTH: i32 = 2;
/// Birch trunk height before the random extra (L802).
const BIRCH_TRUNK_BASE: i32 = 5;
/// Random extra birch trunk height, 0 to this (L802).
const BIRCH_TRUNK_SPAN: i32 = 2;
/// Birch crown radius (L802).
const BIRCH_CROWN_RADIUS: i32 = 2;
/// Birch crown height in layers (APPROX, architecture 3.4).
const BIRCH_CROWN_HEIGHT: i32 = 3;
/// Spruce trunk height before the random extras (L804).
const SPRUCE_TRUNK_BASE: i32 = 5;
/// First random extra spruce trunk height, 0 to this (L804).
const SPRUCE_TRUNK_SPAN: i32 = 2;
/// Second random extra spruce trunk height, 0 to this (L804).
const SPRUCE_TRUNK_EXTRA_SPAN: i32 = 1;
/// Smallest spruce cone radius (L804).
const SPRUCE_RADIUS_MIN: i32 = 2;
/// Random extra spruce cone radius, 0 to this (L804).
const SPRUCE_RADIUS_SPAN: i32 = 1;
/// Random gap under the spruce cone, 0 to this (L804).
const SPRUCE_OFFSET_SPAN: i32 = 2;
/// Pine trunk height before the random extra (L805).
const PINE_TRUNK_BASE: i32 = 6;
/// Random extra pine trunk height, 0 to this (L805).
const PINE_TRUNK_SPAN: i32 = 4;
/// Pine crown height in layers before the extra (L805).
const PINE_CROWN_BASE: i32 = 3;
/// Random extra pine crown layers, 0 to this (L805).
const PINE_CROWN_SPAN: i32 = 1;
/// Pine crown radius below its top layer (L805).
const PINE_CROWN_RADIUS: i32 = 1;
/// Pine crown top, this far above the trunk top (L805).
const PINE_CROWN_OFFSET: i32 = 1;
/// Acacia trunk height before the random extras (L811).
const ACACIA_TRUNK_BASE: i32 = 5;
/// First random extra acacia trunk height, 0 to this (L811).
const ACACIA_TRUNK_SPAN: i32 = 2;
/// Second random extra acacia trunk height, 0 to this (L811).
const ACACIA_TRUNK_EXTRA_SPAN: i32 = 2;
/// Acacia fork crown radius (L811).
const ACACIA_CROWN_RADIUS: i32 = 2;
/// Acacia fork crown height in layers (APPROX, architecture 3.4).
const ACACIA_CROWN_HEIGHT: i32 = 3;
/// Layers a fork starts below the trunk top (APPROX, architecture 3.4).
const ACACIA_FORK_DROP: i32 = 1;
/// Jungle trunk height before the random extra (L808).
const JUNGLE_TRUNK_BASE: i32 = 4;
/// Random extra jungle trunk height, 0 to this (L808).
const JUNGLE_TRUNK_SPAN: i32 = 8;
/// Jungle crown radius (L808).
const JUNGLE_CROWN_RADIUS: i32 = 2;
/// Jungle crown height in layers (APPROX, R86: radius only in spec).
const JUNGLE_CROWN_HEIGHT: i32 = 3;
/// Cherry trunk height before the random extra (L813).
const CHERRY_TRUNK_BASE: i32 = 7;
/// Random extra cherry trunk height, 0 to this (L813).
const CHERRY_TRUNK_SPAN: i32 = 1;
/// Cherry crown radius (L813).
const CHERRY_CROWN_RADIUS: i32 = 4;
/// Cherry crown height in layers (L813).
const CHERRY_CROWN_HEIGHT: i32 = 5;
/// Dark oak trunk height before the random extras (L812, L816).
const DARK_OAK_TRUNK_BASE: i32 = 6;
/// First random extra dark oak trunk height, 0 to this (L812, L816).
const DARK_OAK_TRUNK_SPAN: i32 = 2;
/// Second random extra dark oak trunk height, 0 to this (L812, L816).
const DARK_OAK_TRUNK_EXTRA_SPAN: i32 = 1;
/// Dark oak crown radius (APPROX, R89: L812 and L816 give no size).
const DARK_OAK_CROWN_RADIUS: i32 = 3;
/// Dark oak crown height in layers (APPROX, R89).
const DARK_OAK_CROWN_HEIGHT: i32 = 3;
/// Mangrove trunk height before the random extras (L814).
const MANGROVE_TRUNK_BASE: i32 = 2;
/// First random extra mangrove trunk height, 0 to this (L814).
const MANGROVE_TRUNK_SPAN: i32 = 1;
/// Second random extra mangrove trunk height, 0 to this (L814).
const MANGROVE_TRUNK_EXTRA_SPAN: i32 = 4;
/// Mangrove crown radius, the spread leaves (L814).
const MANGROVE_CROWN_RADIUS: i32 = 3;
/// Mangrove crown height in layers (APPROX, R89).
const MANGROVE_CROWN_HEIGHT: i32 = 3;
/// Poplar trunk height before the random extra (L817).
const POPLAR_TRUNK_BASE: i32 = 7;
/// Random extra poplar trunk height, 0 to this (L817).
const POPLAR_TRUNK_SPAN: i32 = 4;
/// Poplar crown height in layers before the extra (L817).
const POPLAR_CROWN_BASE: i32 = 5;
/// Random extra poplar crown layers, 0 to this (L817).
const POPLAR_CROWN_SPAN: i32 = 1;
/// Poplar crown radius with its weight (L817, radii 5 to 8 in order).
const POPLAR_CROWN_RADII: [(i32, u32); 4] = [(5, 5), (6, 5), (7, 1), (8, 1)];
/// Oak saplings that grow fancy, one in this many (APPROX, R87).
const FANCY_SAPLING_ONE_IN: u32 = 10;
/// Blocks a sapling grows on, the dirt-type substrate (L1679).
const SAPLING_SUBSTRATE: [BlockKind; 7] = [
  BlockKind::Dirt,
  BlockKind::CoarseDirt,
  BlockKind::Mud,
  BlockKind::GrassBlock,
  BlockKind::Podzol,
  BlockKind::Mycelium,
  BlockKind::Farmland,
];
/// The six face neighbours, for leaf distances (R124, structural).
const FACES: [Direction; 6] = [
  Direction::Down,
  Direction::Up,
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];
/// Leaf distance of a leaf with no log in reach (L1675).
const LEAF_FAR: u8 = 7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A v1 tree family (Spec 2.10.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TreeKind {
  /// Straight oak trunk with a blob crown (L799).
  Oak,
  /// Branching oak trunk with a large round crown (L800).
  FancyOak,
  /// Straight birch trunk with a blob crown (L802).
  Birch,
  /// Spruce trunk with a stacked cone of leaves (L804).
  Spruce,
  /// Slim spruce-log trunk with a small crown (L805).
  Pine,
  /// Forking acacia trunk with two crowns (L811).
  Acacia,
  /// Straight oak trunk in shallow water (L801).
  SwampOak,
  /// Straight jungle trunk with a blob crown (L808).
  Jungle,
  /// Cherry trunk and crown from L813; branches, corner holes, and
  /// hanging leaves are left out (APPROX, R89).
  Cherry,
  /// Dark oak trunk one log wide with a blob crown (APPROX, R89).
  DarkOak,
  /// Pale oak, planted as the plain dark oak shape (APPROX, R89).
  PaleOak,
  /// Mangrove trunk with a blob crown; no upward branches or stilt
  /// roots (APPROX, R89).
  Mangrove,
  /// Poplar trunk and crown from L817; branches and side holes are
  /// left out, and each tree takes one of its three colours (APPROX,
  /// R89).
  Poplar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TreeKind {
  /// The log wood of this family (L799 to L811).
  pub(crate) fn wood(self) -> WoodType {
    match self {
      TreeKind::Oak | TreeKind::FancyOak | TreeKind::SwampOak => {
        WoodType::Oak
      }
      TreeKind::Birch => WoodType::Birch,
      TreeKind::Spruce | TreeKind::Pine => WoodType::Spruce,
      TreeKind::Acacia => WoodType::Acacia,
      TreeKind::Jungle => WoodType::Jungle,
      TreeKind::Cherry => WoodType::Cherry,
      TreeKind::DarkOak => WoodType::DarkOak,
      TreeKind::PaleOak => WoodType::PaleOak,
      TreeKind::Mangrove => WoodType::Mangrove,
      TreeKind::Poplar => WoodType::Poplar,
    }
  }

  /// The leaf type of this family (L799 to L817).
  ///
  /// Poplar draws one of its three colours from `rng` (APPROX, R89).
  /// The other families draw nothing.
  pub(crate) fn leaves(self, rng: &mut Rng) -> LeafType {
    match self {
      TreeKind::Oak | TreeKind::FancyOak | TreeKind::SwampOak => {
        LeafType::Oak
      }
      TreeKind::Birch => LeafType::Birch,
      TreeKind::Spruce | TreeKind::Pine => LeafType::Spruce,
      TreeKind::Acacia => LeafType::Acacia,
      TreeKind::Jungle => LeafType::Jungle,
      TreeKind::Cherry => LeafType::Cherry,
      TreeKind::DarkOak => LeafType::DarkOak,
      TreeKind::PaleOak => LeafType::PaleOak,
      TreeKind::Mangrove => LeafType::Mangrove,
      TreeKind::Poplar => match rng.below(3) {
        0 => LeafType::RedPoplar,
        1 => LeafType::OrangePoplar,
        _ => LeafType::YellowPoplar,
      },
    }
  }

  /// The tree a sapling of `wood` grows into (L1679).
  ///
  /// Oak saplings grow fancy one time in `FANCY_SAPLING_ONE_IN`. Every
  /// tree wood has a sapling and a tree; the Bamboo, Crimson, and Warped
  /// woods have neither (L1679, R207), so they panic here.
  ///
  /// # Panics
  ///
  /// For Bamboo, Crimson, or Warped, which have no sapling to grow.
  pub(crate) fn grown_from(wood: WoodType, rng: &mut Rng) -> TreeKind {
    match wood {
      WoodType::Oak => {
        if rng.below(FANCY_SAPLING_ONE_IN) == 0 {
          TreeKind::FancyOak
        } else {
          TreeKind::Oak
        }
      }
      WoodType::Birch => TreeKind::Birch,
      WoodType::Spruce => TreeKind::Spruce,
      WoodType::Acacia => TreeKind::Acacia,
      WoodType::Jungle => TreeKind::Jungle,
      WoodType::Cherry => TreeKind::Cherry,
      WoodType::DarkOak => TreeKind::DarkOak,
      WoodType::PaleOak => TreeKind::PaleOak,
      WoodType::Mangrove => TreeKind::Mangrove,
      WoodType::Bamboo | WoodType::Crimson | WoodType::Warped => {
        panic!("{wood:?} has no sapling, so no tree grows from it (L1679)")
      }
      WoodType::Poplar => TreeKind::Poplar,
    }
  }

  /// Plants this tree with its lowest trunk cell at `base`.
  ///
  /// With `sapling` set, `base` must hold a sapling of that wood, which
  /// the trunk replaces (4.4.6). Otherwise `base` must be replaceable.
  /// Returns false and writes nothing when any check fails (R52).
  ///
  /// # Panics
  ///
  /// When the catalog lacks a row this family writes, a broken catalog
  /// invariant (architecture 3.2).
  pub(crate) fn place<T: TreeTarget>(
    self,
    target: &mut T,
    c: &Content,
    base: BlockPos,
    sapling: Option<WoodType>,
    rng: &mut Rng,
  ) -> bool {
    let mut logs = Vec::new();
    let mut leaves = Vec::new();
    self.plan(base, rng, &mut logs, &mut leaves);
    if !self.clear(target, c, base, sapling, &logs, &leaves) {
      return false;
    }
    let dist = leaf_distances(target, c, &logs, &leaves);
    let below = base.add(0, -1, 0);
    target.set(below, c.blocks.default_state(BlockKind::Dirt));
    let log = BlockKind::Log(self.wood());
    for &(p, axis) in &logs {
      let mut s = c.blocks.default_state(log);
      if axis != Axis::Y {
        s = c.blocks.with_value(s, PropertyKey::Axis, axis.index());
      }
      target.set(p, s);
    }
    let leaf = BlockKind::Leaves(self.leaves(rng));
    for (&p, d) in leaves.iter().zip(dist) {
      let s = c.blocks.default_state(leaf);
      target.set(p, c.blocks.with_value(s, PropertyKey::Distance, d));
    }
    true
  }

  /// Whether every cell of the planned tree may be written.
  fn clear<T: TreeTarget>(
    self,
    target: &T,
    c: &Content,
    base: BlockPos,
    sapling: Option<WoodType>,
    logs: &[(BlockPos, Axis)],
    leaves: &[BlockPos],
  ) -> bool {
    let ground = target.block(base.add(0, -1, 0));
    let on_substrate = match ground {
      Some(s) => SAPLING_SUBSTRATE.contains(&c.blocks.kind_of(s)),
      None => false,
    };
    if !on_substrate {
      return false;
    }
    let base_ok = match target.block(base) {
      None => false,
      Some(s) => match sapling {
        Some(wood) => c.blocks.kind_of(s) == BlockKind::Sapling(wood),
        None => self.replaceable(c, s),
      },
    };
    let trunk_ok = logs
      .iter()
      .all(|&(p, _)| p == base || self.clears(target, c, p));
    let leaves_ok = leaves.iter().all(|&p| self.clears(target, c, p));
    let water_ok =
      self != TreeKind::SwampOak || shallow_water(target, c, base);
    base_ok && trunk_ok && leaves_ok && water_ok
  }

  /// Whether the cell at `p` holds a state this tree may replace.
  fn clears<T: TreeTarget>(
    self,
    target: &T,
    c: &Content,
    p: BlockPos,
  ) -> bool {
    match target.block(p) {
      Some(s) => self.replaceable(c, s),
      None => false,
    }
  }

  /// Whether a tree may replace a block in state `s` (2.10.2).
  ///
  /// Trees replace air and leaves. Swamp oaks also stand in water.
  fn replaceable(self, c: &Content, s: BlockStateId) -> bool {
    match c.blocks.kind_of(s) {
      BlockKind::Air | BlockKind::Leaves(_) => true,
      BlockKind::Water => self == TreeKind::SwampOak,
      _ => false,
    }
  }

  /// Fills `logs` and `leaves` with the shape of this family.
  ///
  /// The random draws come in a fixed order, so one seed gives one tree.
  fn plan(
    self,
    base: BlockPos,
    rng: &mut Rng,
    logs: &mut Vec<(BlockPos, Axis)>,
    leaves: &mut Vec<BlockPos>,
  ) {
    match self {
      TreeKind::Oak => {
        let h = OAK_TRUNK_BASE + rng.range_i32(0, OAK_TRUNK_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, OAK_CROWN_RADIUS, OAK_CROWN_HEIGHT);
      }
      TreeKind::FancyOak => fancy(base, rng, logs, leaves),
      TreeKind::Birch => {
        let h = BIRCH_TRUNK_BASE + rng.range_i32(0, BIRCH_TRUNK_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, BIRCH_CROWN_RADIUS, BIRCH_CROWN_HEIGHT);
      }
      TreeKind::Spruce => spruce(base, rng, logs, leaves),
      TreeKind::Pine => pine(base, rng, logs, leaves),
      TreeKind::Acacia => acacia(base, rng, logs, leaves),
      TreeKind::SwampOak => {
        let h = SWAMP_TRUNK_BASE + rng.range_i32(0, SWAMP_TRUNK_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, SWAMP_CROWN_RADIUS, SWAMP_CROWN_HEIGHT);
      }
      TreeKind::Jungle => {
        let h = JUNGLE_TRUNK_BASE + rng.range_i32(0, JUNGLE_TRUNK_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, JUNGLE_CROWN_RADIUS, JUNGLE_CROWN_HEIGHT);
      }
      TreeKind::Cherry => {
        let h = CHERRY_TRUNK_BASE + rng.range_i32(0, CHERRY_TRUNK_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, CHERRY_CROWN_RADIUS, CHERRY_CROWN_HEIGHT);
      }
      TreeKind::DarkOak | TreeKind::PaleOak => {
        dark_oak(base, rng, logs, leaves)
      }
      TreeKind::Mangrove => {
        let h = MANGROVE_TRUNK_BASE
          + rng.range_i32(0, MANGROVE_TRUNK_SPAN)
          + rng.range_i32(0, MANGROVE_TRUNK_EXTRA_SPAN);
        let top = trunk(base, h, logs);
        blob(leaves, top, MANGROVE_CROWN_RADIUS, MANGROVE_CROWN_HEIGHT);
      }
      TreeKind::Poplar => poplar(base, rng, logs, leaves),
    }
    leaves.retain(|p| !logs.iter().any(|(q, _)| q == p));
  }
}

/// Plants trees in one chunk from the biome of its centre (2.10.2).
///
/// Each attempt picks a random column of the chunk and plants on its
/// motion-blocking top (2.10.1). Returns the number of trees placed. A
/// tree with a log or leaf in a column of `keep` is not placed (R531).
///
/// # Panics
///
/// When the region does not hold the centre chunk's columns, which a
/// region from the world always does.
pub(crate) fn decorate_trees(
  region: &mut ChunkRegion,
  rng: &mut Rng,
  keep: &[CellBox],
) -> u32 {
  let origin = region.center();
  let x0 = origin.min_block_x();
  let z0 = origin.min_block_z();
  let half = CHUNK_WIDTH / 2;
  let centre = BlockPos::new(x0 + half, 0, z0 + half);
  let biome = region.biome(centre);
  let c = region.content();
  let attempts = tree_attempts(biome, rng);
  let mut placed = 0;
  for _ in 0..attempts {
    let x = x0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    let z = z0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    let y = region.height(HeightmapKind::MotionBlocking, x, z);
    let kind = pick_weighted(species(biome), rng);
    let mut target = KeepOut::new(region, keep);
    if kind.place(&mut target, c, BlockPos::new(x, y, z), None, rng) {
      placed += 1;
    }
  }
  placed
}

/// Draws one item from a weighted table with the random stream.
///
/// # Panics
///
/// When the table is empty or its weights sum to zero.
pub(crate) fn pick_weighted<T: Copy>(
  table: &[(T, u32)],
  rng: &mut Rng,
) -> T {
  let total: u32 = table.iter().map(|&(_, w)| w).sum();
  assert!(total > 0, "pick_weighted needs a positive total weight");
  let mut roll = rng.below(total);
  for &(item, weight) in table {
    if roll < weight {
      return item;
    }
    roll -= weight;
  }
  panic!("pick_weighted walked past the end of its table")
}

/// Trees to attempt in a chunk of `biome` (L824 to L847).
///
/// Each row gives a low count, a high count and the chance of the high
/// one. Deserts and beaches have no trees in the table.
fn tree_attempts(biome: Biome, rng: &mut Rng) -> u32 {
  let (low, high, chance): (u32, u32, f64) = match biome {
    Biome::Plains => (0, 1, 0.05),
    Biome::Forest | Biome::BirchForest | Biome::Taiga => (10, 11, 0.10),
    Biome::SnowyPlains => (0, 1, 0.10),
    Biome::Savanna => (1, 2, 0.10),
    Biome::WindsweptHills => (0, 1, 0.10),
    Biome::Swamp => (2, 3, 0.10),
    Biome::River | Biome::FrozenRiver => (0, 1, 0.10),
    Biome::Ocean | Biome::FrozenOcean => (0, 1, 0.10),
    Biome::Desert | Biome::Beach => (0, 0, 0.0),
    // Stage A variants reach the row of their fold.
    Biome::SunflowerPlains => return tree_attempts(Biome::Plains, rng),
    Biome::Meadow => return tree_attempts(Biome::Plains, rng),
    Biome::CherryGrove => return tree_attempts(Biome::Plains, rng),
    Biome::SavannaPlateau => return tree_attempts(Biome::Savanna, rng),
    Biome::WindsweptSavanna => return tree_attempts(Biome::Savanna, rng),
    Biome::OldGrowthBirchForest => {
      return tree_attempts(Biome::BirchForest, rng);
    }
    Biome::DarkForest => return tree_attempts(Biome::Forest, rng),
    Biome::FlowerForest => return tree_attempts(Biome::Forest, rng),
    Biome::DappledForest => return tree_attempts(Biome::Forest, rng),
    Biome::PaleGarden => return tree_attempts(Biome::Forest, rng),
    Biome::SnowyTaiga => return tree_attempts(Biome::Taiga, rng),
    Biome::OldGrowthPineTaiga => return tree_attempts(Biome::Taiga, rng),
    Biome::OldGrowthSpruceTaiga => return tree_attempts(Biome::Taiga, rng),
    Biome::Grove => return tree_attempts(Biome::Taiga, rng),
    Biome::WindsweptGravellyHills => {
      return tree_attempts(Biome::WindsweptHills, rng);
    }
    Biome::WindsweptForest => {
      return tree_attempts(Biome::WindsweptHills, rng);
    }
    Biome::Jungle => return tree_attempts(Biome::Swamp, rng),
    Biome::SparseJungle => return tree_attempts(Biome::Swamp, rng),
    Biome::BambooJungle => return tree_attempts(Biome::Swamp, rng),
    Biome::Badlands => return tree_attempts(Biome::Desert, rng),
    Biome::ErodedBadlands => return tree_attempts(Biome::Desert, rng),
    Biome::WoodedBadlands => return tree_attempts(Biome::Savanna, rng),
    Biome::IceSpikes => return tree_attempts(Biome::SnowyPlains, rng),
    Biome::SnowySlopes => return tree_attempts(Biome::SnowyPlains, rng),
    Biome::FrozenPeaks => return tree_attempts(Biome::SnowyPlains, rng),
    Biome::JaggedPeaks => return tree_attempts(Biome::WindsweptHills, rng),
    Biome::StonyPeaks => return tree_attempts(Biome::WindsweptHills, rng),
    Biome::SnowyBeach => return tree_attempts(Biome::Beach, rng),
    Biome::StonyShore => return tree_attempts(Biome::Beach, rng),
    Biome::MangroveSwamp => return tree_attempts(Biome::Swamp, rng),
    Biome::MushroomFields => return tree_attempts(Biome::Ocean, rng),
    Biome::DeepOcean => return tree_attempts(Biome::Ocean, rng),
    Biome::ColdOcean => return tree_attempts(Biome::Ocean, rng),
    Biome::DeepColdOcean => return tree_attempts(Biome::Ocean, rng),
    Biome::DeepFrozenOcean => return tree_attempts(Biome::FrozenOcean, rng),
    Biome::LukewarmOcean => return tree_attempts(Biome::Ocean, rng),
    Biome::DeepLukewarmOcean => return tree_attempts(Biome::Ocean, rng),
    Biome::WarmOcean => return tree_attempts(Biome::Ocean, rng),
    // No Overworld tree grows in a Nether biome (R249).
    Biome::NetherWastes
    | Biome::SoulSandValley
    | Biome::CrimsonForest
    | Biome::WarpedForest
    | Biome::BasaltDeltas => (0, 0, 0.0),
  };
  if rng.chance(chance) {
    high
  } else {
    low
  }
}

/// Weighted tree families of a biome (L824 to L847).
///
/// Weights are per mille where the table gives a percentage with one
/// decimal. The table is empty for deserts and beaches.
fn species(biome: Biome) -> &'static [(TreeKind, u32)] {
  match biome {
    Biome::Plains => &[(TreeKind::Oak, 2), (TreeKind::FancyOak, 1)],
    Biome::Forest => &[
      (TreeKind::Oak, 70),
      (TreeKind::Birch, 20),
      (TreeKind::FancyOak, 10),
    ],
    Biome::BirchForest => &[(TreeKind::Birch, 1)],
    Biome::Taiga => &[(TreeKind::Spruce, 2), (TreeKind::Pine, 1)],
    Biome::SnowyPlains => &[(TreeKind::Spruce, 1)],
    Biome::Savanna => &[(TreeKind::Acacia, 80), (TreeKind::Oak, 20)],
    Biome::WindsweptHills => &[
      (TreeKind::Oak, 234),
      (TreeKind::Spruce, 666),
      (TreeKind::FancyOak, 100),
    ],
    Biome::Swamp => &[(TreeKind::SwampOak, 1)],
    Biome::River | Biome::FrozenRiver => {
      &[(TreeKind::Oak, 90), (TreeKind::FancyOak, 10)]
    }
    Biome::Ocean | Biome::FrozenOcean => {
      &[(TreeKind::Oak, 90), (TreeKind::FancyOak, 10)]
    }
    Biome::Desert | Biome::Beach => &[],
    // Stage A variants reach the table of their fold.
    Biome::SunflowerPlains => species(Biome::Plains),
    Biome::Meadow => species(Biome::Plains),
    Biome::CherryGrove => species(Biome::Plains),
    Biome::SavannaPlateau => species(Biome::Savanna),
    Biome::WindsweptSavanna => species(Biome::Savanna),
    Biome::OldGrowthBirchForest => species(Biome::BirchForest),
    Biome::DarkForest => species(Biome::Forest),
    Biome::FlowerForest => species(Biome::Forest),
    Biome::DappledForest => species(Biome::Forest),
    Biome::PaleGarden => species(Biome::Forest),
    Biome::SnowyTaiga => species(Biome::Taiga),
    Biome::OldGrowthPineTaiga => species(Biome::Taiga),
    Biome::OldGrowthSpruceTaiga => species(Biome::Taiga),
    Biome::Grove => species(Biome::Taiga),
    Biome::WindsweptGravellyHills => species(Biome::WindsweptHills),
    Biome::WindsweptForest => species(Biome::WindsweptHills),
    Biome::Jungle => species(Biome::Swamp),
    Biome::SparseJungle => species(Biome::Swamp),
    Biome::BambooJungle => species(Biome::Swamp),
    Biome::Badlands => species(Biome::Desert),
    Biome::ErodedBadlands => species(Biome::Desert),
    Biome::WoodedBadlands => species(Biome::Savanna),
    Biome::IceSpikes => species(Biome::SnowyPlains),
    Biome::SnowySlopes => species(Biome::SnowyPlains),
    Biome::FrozenPeaks => species(Biome::SnowyPlains),
    Biome::JaggedPeaks => species(Biome::WindsweptHills),
    Biome::StonyPeaks => species(Biome::WindsweptHills),
    Biome::SnowyBeach => species(Biome::Beach),
    Biome::StonyShore => species(Biome::Beach),
    Biome::MangroveSwamp => species(Biome::Swamp),
    Biome::MushroomFields => species(Biome::Ocean),
    Biome::DeepOcean => species(Biome::Ocean),
    Biome::ColdOcean => species(Biome::Ocean),
    Biome::DeepColdOcean => species(Biome::Ocean),
    Biome::DeepFrozenOcean => species(Biome::FrozenOcean),
    Biome::LukewarmOcean => species(Biome::Ocean),
    Biome::DeepLukewarmOcean => species(Biome::Ocean),
    Biome::WarmOcean => species(Biome::Ocean),
    Biome::NetherWastes
    | Biome::SoulSandValley
    | Biome::CrimsonForest
    | Biome::WarpedForest
    | Biome::BasaltDeltas => &[],
  }
}

/// A straight trunk of `height` logs from `base` (L799 to L811).
///
/// Returns the top log.
fn trunk(
  base: BlockPos,
  height: i32,
  logs: &mut Vec<(BlockPos, Axis)>,
) -> BlockPos {
  for i in 0..height {
    push_log(logs, base.add(0, i, 0), Axis::Y);
  }
  base.add(0, height - 1, 0)
}

/// A rounded crown of `height` layers from one above `top` downwards.
///
/// The first and last layers are one block narrower, and square corners
/// are left out (APPROX, architecture 3.4).
fn blob(
  leaves: &mut Vec<BlockPos>,
  top: BlockPos,
  radius: i32,
  height: i32,
) {
  for k in 0..height {
    let edge = k == 0 || k == height - 1;
    let r = if edge { radius - 1 } else { radius };
    let y = top.y + 1 - k;
    for dx in -r..=r {
      for dz in -r..=r {
        if r > 0 && dx.abs() == r && dz.abs() == r {
          continue;
        }
        push_leaf(leaves, BlockPos::new(top.x + dx, y, top.z + dz));
      }
    }
  }
}

/// The cells within Manhattan `radius` of column (`x`, `z`) on layer `y`.
fn diamond(leaves: &mut Vec<BlockPos>, x: i32, y: i32, z: i32, radius: i32) {
  for dx in -radius..=radius {
    for dz in -radius..=radius {
      if dx.abs() + dz.abs() <= radius {
        push_leaf(leaves, BlockPos::new(x + dx, y, z + dz));
      }
    }
  }
}

/// One horizontal unit step, chosen with the random stream.
fn horizontal(rng: &mut Rng) -> (i32, i32) {
  match rng.below(4) {
    0 => (1, 0),
    1 => (-1, 0),
    2 => (0, 1),
    _ => (0, -1),
  }
}

/// The axis a horizontal step of `(dx, dz)` runs along.
fn step_axis(dx: i32) -> Axis {
  if dx == 0 {
    Axis::Z
  } else {
    Axis::X
  }
}

/// Plans a fancy oak: a trunk, a crown and side branches (L800).
///
/// The branches are an APPROX layout; the spec gives no shape for them.
fn fancy(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = FANCY_TRUNK_BASE + rng.range_i32(0, FANCY_TRUNK_SPAN);
  let top = trunk(base, h, logs);
  blob(leaves, top, FANCY_CROWN_RADIUS, FANCY_CROWN_HEIGHT);
  for _ in 0..FANCY_BRANCHES {
    let start = base.add(0, 2 + rng.range_i32(0, h - 3), 0);
    let (dx, dz) = horizontal(rng);
    let axis = step_axis(dx);
    let steps = FANCY_BRANCH_STEPS + rng.range_i32(0, FANCY_BRANCH_SPAN);
    let mut cur = start;
    for i in 0..steps {
      if i % 2 == 0 {
        cur = cur.add(dx, 0, dz);
        push_log(logs, cur, axis);
      } else {
        cur = cur.add(0, 1, 0);
        push_log(logs, cur, Axis::Y);
      }
    }
    blob(leaves, cur, FANCY_CROWN_RADIUS, FANCY_CROWN_HEIGHT);
  }
}

/// Plans a spruce: a trunk and a cone of leaves (L804).
fn spruce(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = SPRUCE_TRUNK_BASE
    + rng.range_i32(0, SPRUCE_TRUNK_SPAN)
    + rng.range_i32(0, SPRUCE_TRUNK_EXTRA_SPAN);
  let top = trunk(base, h, logs);
  let max_r = SPRUCE_RADIUS_MIN + rng.range_i32(0, SPRUCE_RADIUS_SPAN);
  let bottom = base.y + 1 + rng.range_i32(0, SPRUCE_OFFSET_SPAN);
  for y in bottom..=top.y + 1 {
    let depth = top.y + 1 - y;
    let r = ((depth + 1) / 2).min(max_r);
    diamond(leaves, top.x, y, top.z, r);
  }
}

/// Plans a pine: a slim trunk and a small crown (L805).
fn pine(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = PINE_TRUNK_BASE + rng.range_i32(0, PINE_TRUNK_SPAN);
  let top = trunk(base, h, logs);
  let crown_top = top.y + PINE_CROWN_OFFSET;
  let layers = PINE_CROWN_BASE + rng.range_i32(0, PINE_CROWN_SPAN);
  for k in 0..layers {
    let r = if k == 0 { 0 } else { PINE_CROWN_RADIUS };
    diamond(leaves, top.x, crown_top - k, top.z, r);
  }
}

/// Plans an acacia: a trunk that forks into two crowns (L811).
///
/// The forks are an APPROX layout; the spec gives no shape for them.
fn acacia(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = ACACIA_TRUNK_BASE
    + rng.range_i32(0, ACACIA_TRUNK_SPAN)
    + rng.range_i32(0, ACACIA_TRUNK_EXTRA_SPAN);
  let top = trunk(base, h, logs);
  let (dx, dz) = horizontal(rng);
  let axis = step_axis(dx);
  for sign in [1, -1] {
    let (sx, sz) = (sign * dx, sign * dz);
    let start = top.add(0, -ACACIA_FORK_DROP, 0);
    let first = start.add(sx, 0, sz);
    push_log(logs, first, axis);
    let rise = first.add(0, ACACIA_FORK_DROP, 0);
    push_log(logs, rise, Axis::Y);
    let tip = rise.add(sx, 0, sz);
    push_log(logs, tip, axis);
    blob(leaves, tip, ACACIA_CROWN_RADIUS, ACACIA_CROWN_HEIGHT);
  }
}

/// Plans a dark oak or a pale oak: one log wide, with a blob crown.
///
/// The spec gives the height (L812, L816) but no crown size, so the
/// crown is the swamp oak size (APPROX, R89).
fn dark_oak(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = DARK_OAK_TRUNK_BASE
    + rng.range_i32(0, DARK_OAK_TRUNK_SPAN)
    + rng.range_i32(0, DARK_OAK_TRUNK_EXTRA_SPAN);
  let top = trunk(base, h, logs);
  blob(leaves, top, DARK_OAK_CROWN_RADIUS, DARK_OAK_CROWN_HEIGHT);
}

/// Plans a poplar: a trunk and a wide crown (L817).
///
/// The crown radius is drawn by weight from `POPLAR_CROWN_RADII`. The
/// branches and side holes are left out (APPROX, R89).
fn poplar(
  base: BlockPos,
  rng: &mut Rng,
  logs: &mut Vec<(BlockPos, Axis)>,
  leaves: &mut Vec<BlockPos>,
) {
  let h = POPLAR_TRUNK_BASE + rng.range_i32(0, POPLAR_TRUNK_SPAN);
  let top = trunk(base, h, logs);
  let height = POPLAR_CROWN_BASE + rng.range_i32(0, POPLAR_CROWN_SPAN);
  let radius = pick_weighted(&POPLAR_CROWN_RADII, rng);
  blob(leaves, top, radius, height);
}

/// Adds a log unless one is already planned at `p`.
fn push_log(logs: &mut Vec<(BlockPos, Axis)>, p: BlockPos, axis: Axis) {
  if !logs.iter().any(|&(q, _)| q == p) {
    logs.push((p, axis));
  }
}

/// Adds a leaf unless one is already planned at `p`.
fn push_leaf(leaves: &mut Vec<BlockPos>, p: BlockPos) {
  if !leaves.contains(&p) {
    leaves.push(p);
  }
}

/// Whether a swamp oak based at `base` stands in at most its water depth.
fn shallow_water<T: TreeTarget>(
  target: &T,
  c: &Content,
  base: BlockPos,
) -> bool {
  let mut depth = 0;
  let mut p = base;
  while let Some(s) = target.block(p) {
    if !matches!(c.blocks.kind_of(s), BlockKind::Water) {
      break;
    }
    depth += 1;
    if depth > SWAMP_WATER_DEPTH {
      return false;
    }
    p = p.add(0, 1, 0);
  }
  true
}

/// The leaf distance of each planned leaf (L1675).
///
/// The distance is counted through planned leaves from a planned log or
/// from a log already in the target. Leaves out of reach get `LEAF_FAR`.
fn leaf_distances<T: TreeTarget>(
  target: &T,
  c: &Content,
  logs: &[(BlockPos, Axis)],
  leaves: &[BlockPos],
) -> Vec<u8> {
  let mut dist = vec![LEAF_FAR; leaves.len()];
  let mut queue = Vec::new();
  for (i, &p) in leaves.iter().enumerate() {
    let touches = FACES.iter().any(|&f| {
      let n = p.offset(f);
      logs.iter().any(|&(q, _)| q == n)
        || matches!(
          target.block(n).map(|s| c.blocks.kind_of(s)),
          Some(BlockKind::Log(_))
        )
    });
    if touches {
      dist[i] = 1;
      queue.push(i);
    }
  }
  let mut head = 0;
  while head < queue.len() {
    let i = queue[head];
    head += 1;
    for &f in &FACES {
      let n = leaves[i].offset(f);
      if let Some(j) = leaves.iter().position(|&q| q == n) {
        if dist[j] > dist[i] + 1 {
          dist[j] = dist[i] + 1;
          queue.push(j);
        }
      }
    }
  }
  dist
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashMap;

  use haiku_content::{
    BlockKind, BlockStateId, Content, PropertyKey, WoodType,
  };
  use haiku_core::{BlockPos, Rng};

  use super::{pick_weighted, species, tree_attempts, TreeKind};
  use crate::biome_source::STAGE_A_FOLD;

  /// Grass at y 0 and air above, over a square yard around (0, 1, 0).
  fn yard(c: &Content) -> HashMap<BlockPos, BlockStateId> {
    let mut map = HashMap::new();
    for x in -8..=8 {
      for z in -8..=8 {
        for y in 0..=24 {
          let kind = if y == 0 {
            BlockKind::GrassBlock
          } else {
            BlockKind::Air
          };
          map.insert(BlockPos::new(x, y, z), c.blocks.default_state(kind));
        }
      }
    }
    map
  }

  #[test]
  fn every_family_plants_on_open_ground() {
    let c = Content::get();
    let base = BlockPos::new(0, 1, 0);
    for kind in [
      TreeKind::Oak,
      TreeKind::FancyOak,
      TreeKind::Birch,
      TreeKind::Spruce,
      TreeKind::Pine,
      TreeKind::Acacia,
      TreeKind::SwampOak,
      TreeKind::Jungle,
      TreeKind::Cherry,
      TreeKind::DarkOak,
      TreeKind::PaleOak,
      TreeKind::Mangrove,
      TreeKind::Poplar,
    ] {
      let mut map = yard(c);
      let mut rng = Rng::new(7);
      assert!(kind.place(&mut map, c, base, None, &mut rng), "{kind:?}");
      let log = c.blocks.kind_of(map[&base]);
      assert_eq!(log, BlockKind::Log(kind.wood()), "{kind:?} base");
      let ground = c.blocks.kind_of(map[&BlockPos::new(0, 0, 0)]);
      assert_eq!(ground, BlockKind::Dirt, "{kind:?} ground");
    }
  }

  #[test]
  fn leaves_carry_their_distance_to_a_log() {
    let c = Content::get();
    let base = BlockPos::new(0, 1, 0);
    let mut map = yard(c);
    let mut rng = Rng::new(11);
    assert!(TreeKind::Oak.place(&mut map, c, base, None, &mut rng));
    let mut leaves = 0;
    for (&p, &s) in &map {
      if !matches!(c.blocks.kind_of(s), BlockKind::Leaves(_)) {
        continue;
      }
      leaves += 1;
      let d = c.blocks.value(s, PropertyKey::Distance).expect("distance");
      assert!((1..=7).contains(&d), "distance {d} at {p:?}");
      let touches_log = [
        BlockPos::new(p.x + 1, p.y, p.z),
        BlockPos::new(p.x - 1, p.y, p.z),
        BlockPos::new(p.x, p.y + 1, p.z),
        BlockPos::new(p.x, p.y - 1, p.z),
        BlockPos::new(p.x, p.y, p.z + 1),
        BlockPos::new(p.x, p.y, p.z - 1),
      ]
      .iter()
      .any(|n| {
        map
          .get(n)
          .is_some_and(|&t| matches!(c.blocks.kind_of(t), BlockKind::Log(_)))
      });
      if touches_log {
        assert_eq!(d, 1, "leaf beside a log at {p:?}");
      }
    }
    assert!(leaves > 0, "the oak has a crown");
  }

  #[test]
  fn a_missing_cell_refuses_the_whole_tree() {
    let c = Content::get();
    let base = BlockPos::new(0, 1, 0);
    let mut map = yard(c);
    map.remove(&BlockPos::new(0, 2, 0));
    let before = map.clone();
    let mut rng = Rng::new(3);
    assert!(!TreeKind::Oak.place(&mut map, c, base, None, &mut rng));
    assert_eq!(map, before);
  }

  #[test]
  fn growth_needs_the_sapling_it_replaces() {
    let c = Content::get();
    let base = BlockPos::new(0, 1, 0);
    let mut map = yard(c);
    let sapling = BlockKind::Sapling(WoodType::Oak);
    map.insert(base, c.blocks.default_state(sapling));
    let before = map.clone();
    let mut rng = Rng::new(5);
    let wrong = Some(WoodType::Birch);
    assert!(!TreeKind::Oak.place(&mut map, c, base, wrong, &mut rng));
    assert_eq!(map, before);
    let right = Some(WoodType::Oak);
    assert!(TreeKind::Oak.place(&mut map, c, base, right, &mut rng));
    let log = c.blocks.kind_of(map[&base]);
    assert_eq!(log, BlockKind::Log(WoodType::Oak));
  }

  /// Grows a sapling of `wood` on grass and checks the tree it gives.
  ///
  /// The tree is `want` and its base log is of `wood`, as grow_tree
  /// does it (R89).
  fn sapling_grows(wood: WoodType, want: TreeKind, seed: u64) {
    let c = Content::get();
    let base = BlockPos::new(0, 1, 0);
    let mut map = yard(c);
    let sapling = BlockKind::Sapling(wood);
    map.insert(base, c.blocks.default_state(sapling));
    let mut rng = Rng::new(seed);
    let kind = TreeKind::grown_from(wood, &mut rng);
    assert_eq!(kind, want, "{wood:?} sapling");
    let placed = kind.place(&mut map, c, base, Some(wood), &mut rng);
    assert!(placed, "{kind:?} did not grow");
    let log = c.blocks.kind_of(map[&base]);
    assert_eq!(log, BlockKind::Log(wood), "{kind:?} base");
  }

  #[test]
  fn jungle_and_oak_saplings_grow_trees() {
    let mut rng = Rng::new(9);
    let jungle = TreeKind::grown_from(WoodType::Jungle, &mut rng);
    assert_eq!(jungle, TreeKind::Jungle);
    let oak = TreeKind::grown_from(WoodType::Oak, &mut rng);
    assert!(matches!(oak, TreeKind::Oak | TreeKind::FancyOak));
  }

  #[test]
  fn cherry_sapling_grows() {
    sapling_grows(WoodType::Cherry, TreeKind::Cherry, 13);
  }

  #[test]
  fn dark_oak_sapling_grows() {
    sapling_grows(WoodType::DarkOak, TreeKind::DarkOak, 15);
  }

  #[test]
  fn pale_oak_sapling_grows() {
    sapling_grows(WoodType::PaleOak, TreeKind::PaleOak, 17);
  }

  #[test]
  fn mangrove_sapling_grows() {
    sapling_grows(WoodType::Mangrove, TreeKind::Mangrove, 19);
  }

  #[test]
  fn poplar_sapling_grows() {
    sapling_grows(WoodType::Poplar, TreeKind::Poplar, 21);
  }

  #[test]
  fn weighted_pick_returns_the_only_entry() {
    let mut rng = Rng::new(1);
    let table = [(TreeKind::Pine, 5)];
    assert_eq!(pick_weighted(&table, &mut rng), TreeKind::Pine);
  }

  #[test]
  fn stage_a_variants_grow_the_trees_of_their_fold() {
    for (new, fold) in STAGE_A_FOLD {
      assert_eq!(species(new), species(fold), "{new:?} species");
      for seed in 0..64 {
        let mut a = Rng::new(seed);
        let mut b = Rng::new(seed);
        assert_eq!(
          tree_attempts(new, &mut a),
          tree_attempts(fold, &mut b),
          "{new:?} attempts at seed {seed}"
        );
      }
    }
  }
}
