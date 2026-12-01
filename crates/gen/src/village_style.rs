//! VillageStyle: the five village styles of Spec 3.4, with the blocks,
//! farm crops and cobweb odds that each one uses (R357).
//!
//! The spec names the templates of each style (L1151 to L1155) but not
//! the blocks of a laid-out village, so the materials below are APPROX,
//! read from the blocks the spec names for those templates. The farm crop
//! shares and the cobweb odds are the spec's own numbers (the farm and
//! zombie lists of 3.3.1, L1118 and L1119), applied at plan time since
//! processors are not built.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, CropKind, RockKind, SmallFlower, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The abandoned odds of the town centre pool, as `(abandoned, total)`
/// weights [L1145]. Snowy villages never start abandoned, since their
/// start pool lists only the normal centres (306 weight, L1145).
const PLAINS_POOL: (u32, u32) = (4, 204);

/// Desert town centre pool: 5 of 250 abandoned [L1145].
const DESERT_POOL: (u32, u32) = (5, 250);

/// Savanna town centre pool: 9 of 459 abandoned [L1145].
const SAVANNA_POOL: (u32, u32) = (9, 459);

/// Snowy town centre pool: none abandoned, of 306 [L1145].
const SNOWY_POOL: (u32, u32) = (0, 306);

/// Taiga town centre pool: 2 of 100 abandoned [L1145].
const TAIGA_POOL: (u32, u32) = (2, 100);

/// Plains farm crops: carrots 0.3, potatoes 0.2, beetroots 0.1, the rest
/// wheat [L1118].
const PLAINS_CROPS: [(BlockKind, f64); 3] = [
  (BlockKind::Crop(CropKind::Carrots), 0.3),
  (BlockKind::Crop(CropKind::Potatoes), 0.2),
  (BlockKind::Crop(CropKind::Beetroots), 0.1),
];

/// Desert farm crops: beetroots 0.2, melon stems 0.1, the rest wheat.
const DESERT_CROPS: [(BlockKind, f64); 2] = [
  (BlockKind::Crop(CropKind::Beetroots), 0.2),
  (BlockKind::MelonStem, 0.1),
];

/// Savanna farm crops: melon stems 0.1, the rest wheat.
const SAVANNA_CROPS: [(BlockKind, f64); 1] = [(BlockKind::MelonStem, 0.1)];

/// Snowy farm crops: carrots 0.1, potatoes 0.8, the rest wheat.
const SNOWY_CROPS: [(BlockKind, f64); 2] = [
  (BlockKind::Crop(CropKind::Carrots), 0.1),
  (BlockKind::Crop(CropKind::Potatoes), 0.8),
];

/// Taiga farm crops: pumpkin stems 0.3, potatoes 0.2, the rest wheat.
const TAIGA_CROPS: [(BlockKind, f64); 2] = [
  (BlockKind::PumpkinStem, 0.3),
  (BlockKind::Crop(CropKind::Potatoes), 0.2),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the five village styles of Spec 3.4.1 (L1141).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VillageStyle {
  /// The plains village, also in Meadow [L1141, L1037].
  Plains,
  /// The desert village [L1038].
  Desert,
  /// The savanna village [L1039].
  Savanna,
  /// The snowy village [L1040].
  Snowy,
  /// The taiga village [L1041].
  Taiga,
}

/// The blocks a village of one style is built from (R357).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Palette {
  /// The walls of a house (APPROX: from the named templates).
  pub(crate) wall: BlockKind,
  /// The floor of a house, at the village's floor layer.
  pub(crate) floor: BlockKind,
  /// The flat roof of a house.
  pub(crate) roof: BlockKind,
  /// The meeting point's paving.
  pub(crate) plaza: BlockKind,
  /// The street surface (L1156; the path block).
  pub(crate) street: BlockKind,
  /// The fence of the lamp posts and the animal pens (APPROX).
  pub(crate) fence: BlockKind,
  /// The decoration of the verges (L1157, per style).
  pub(crate) decor: &'static [BlockKind],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VillageStyle {
  /// The palette of the style.
  pub(crate) const fn palette(self) -> Palette {
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    match self {
      VillageStyle::Plains => Palette {
        wall: stone,
        floor: BlockKind::Planks(WoodType::Oak),
        roof: BlockKind::Planks(WoodType::Oak),
        plaza: stone,
        street: BlockKind::DirtPath,
        fence: BlockKind::Fence(WoodType::Oak),
        decor: &[
          BlockKind::Flower(SmallFlower::Dandelion),
          BlockKind::Flower(SmallFlower::Poppy),
        ],
      },
      VillageStyle::Desert => Palette {
        wall: BlockKind::Rock(RockKind::Sandstone),
        floor: BlockKind::Rock(RockKind::Sandstone),
        roof: BlockKind::Rock(RockKind::Sandstone),
        plaza: BlockKind::Rock(RockKind::Sandstone),
        street: BlockKind::DirtPath,
        fence: BlockKind::Fence(WoodType::Oak),
        decor: &[BlockKind::Cactus],
      },
      VillageStyle::Savanna => Palette {
        wall: BlockKind::Planks(WoodType::Acacia),
        floor: BlockKind::Planks(WoodType::Acacia),
        roof: BlockKind::Planks(WoodType::Acacia),
        plaza: stone,
        street: BlockKind::DirtPath,
        fence: BlockKind::Fence(WoodType::Acacia),
        decor: &[BlockKind::HayBale, BlockKind::Melon],
      },
      VillageStyle::Snowy => Palette {
        wall: BlockKind::Planks(WoodType::Spruce),
        floor: BlockKind::Planks(WoodType::Spruce),
        roof: BlockKind::Planks(WoodType::Spruce),
        plaza: stone,
        street: BlockKind::DirtPath,
        fence: BlockKind::Fence(WoodType::Spruce),
        decor: &[BlockKind::SnowBlock, BlockKind::Ice],
      },
      VillageStyle::Taiga => Palette {
        wall: stone,
        floor: BlockKind::Planks(WoodType::Spruce),
        roof: BlockKind::Planks(WoodType::Spruce),
        plaza: stone,
        street: BlockKind::DirtPath,
        fence: BlockKind::Fence(WoodType::Spruce),
        decor: &[BlockKind::SweetBerryBush, BlockKind::Pumpkin],
      },
    }
  }

  /// The chance that a village of this style starts abandoned (L1145):
  /// its abandoned weight over the total of the centre pool.
  pub(crate) fn abandoned_odds(self) -> f64 {
    let (abandoned, total) = self.abandoned_pool();
    f64::from(abandoned) / f64::from(total)
  }

  /// The abandoned and total weights of the style's centre pool (L1145).
  const fn abandoned_pool(self) -> (u32, u32) {
    match self {
      VillageStyle::Plains => PLAINS_POOL,
      VillageStyle::Desert => DESERT_POOL,
      VillageStyle::Savanna => SAVANNA_POOL,
      VillageStyle::Snowy => SNOWY_POOL,
      VillageStyle::Taiga => TAIGA_POOL,
    }
  }

  /// The farm crop of a cell, from `roll` in [0, 1) (L1118).
  ///
  /// The listed crops take their shares in order, and wheat takes the
  /// rest. A cell with `roll` past the listed shares is wheat.
  pub(crate) fn crop(self, roll: f64) -> BlockKind {
    let mut low = 0.0;
    for &(kind, share) in self.crops() {
      if roll < low + share {
        return kind;
      }
      low += share;
    }
    BlockKind::Crop(CropKind::Wheat)
  }

  /// The listed farm crops of the style, with their shares [L1118].
  const fn crops(self) -> &'static [(BlockKind, f64)] {
    match self {
      VillageStyle::Plains => &PLAINS_CROPS,
      VillageStyle::Desert => &DESERT_CROPS,
      VillageStyle::Savanna => &SAVANNA_CROPS,
      VillageStyle::Snowy => &SNOWY_CROPS,
      VillageStyle::Taiga => &TAIGA_CROPS,
    }
  }

  /// The chance that a block of an abandoned village becomes cobweb
  /// (the zombie lists of 3.3.1, L1119). Blocks the style does not name
  /// keep 0.
  pub(crate) fn cobweb_odds(self, kind: BlockKind) -> f64 {
    match (self, kind) {
      (VillageStyle::Plains, BlockKind::Rock(RockKind::Cobblestone)) => 0.07,
      (VillageStyle::Plains, BlockKind::Planks(WoodType::Oak)) => 0.1,
      (VillageStyle::Desert, BlockKind::Rock(RockKind::Sandstone)) => 0.1,
      (VillageStyle::Savanna, BlockKind::Planks(WoodType::Acacia)) => 0.2,
      (VillageStyle::Snowy, BlockKind::Planks(WoodType::Spruce)) => 0.2,
      (VillageStyle::Taiga, BlockKind::Rock(RockKind::Cobblestone)) => 0.08,
      _ => 0.0,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::VillageStyle;
  use haiku_content::{BlockKind, CropKind};

  #[test]
  fn r357_the_abandoned_odds_are_the_pool_weights() {
    let plains = VillageStyle::Plains.abandoned_odds();
    assert!((plains - 4.0 / 204.0).abs() < 1e-12, "plains 4 of 204");
    let desert = VillageStyle::Desert.abandoned_odds();
    assert!((desert - 5.0 / 250.0).abs() < 1e-12, "desert 5 of 250");
    let savanna = VillageStyle::Savanna.abandoned_odds();
    assert!((savanna - 9.0 / 459.0).abs() < 1e-12, "savanna 9 of 459");
    let taiga = VillageStyle::Taiga.abandoned_odds();
    assert!((taiga - 2.0 / 100.0).abs() < 1e-12, "taiga 2 of 100");
  }

  #[test]
  fn r357_snowy_villages_never_start_abandoned() {
    assert_eq!(VillageStyle::Snowy.abandoned_odds(), 0.0, "L1145");
  }

  #[test]
  fn r357_plains_crops_take_their_shares_in_order() {
    let style = VillageStyle::Plains;
    assert_eq!(style.crop(0.0), BlockKind::Crop(CropKind::Carrots));
    assert_eq!(style.crop(0.31), BlockKind::Crop(CropKind::Potatoes));
    assert_eq!(style.crop(0.55), BlockKind::Crop(CropKind::Beetroots));
    assert_eq!(style.crop(0.65), BlockKind::Crop(CropKind::Wheat));
  }

  #[test]
  fn r357_taiga_farms_grow_pumpkin_stems_first() {
    let style = VillageStyle::Taiga;
    assert_eq!(style.crop(0.1), BlockKind::PumpkinStem);
    assert_eq!(style.crop(0.99), BlockKind::Crop(CropKind::Wheat));
  }

  #[test]
  fn r357_cobweb_odds_follow_the_zombie_lists() {
    let stone = BlockKind::Rock(haiku_content::RockKind::Cobblestone);
    assert_eq!(VillageStyle::Plains.cobweb_odds(stone), 0.07);
    assert_eq!(VillageStyle::Taiga.cobweb_odds(stone), 0.08);
    assert_eq!(VillageStyle::Snowy.cobweb_odds(stone), 0.0);
  }
}
