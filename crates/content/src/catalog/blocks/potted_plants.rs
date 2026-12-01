//! Spec 4.4.14 (L1741, L1754, L1862): expected rows 38 (R377).
//!
//! Kinds: `BlockKind::Potted`, one per `PottedPlant` in `PottedPlant::all`
//! order: the ten saplings, Azalea and Flowering Azalea, the fifteen small
//! flowers, the two Eyeblossoms, and nine small plants. The spec gives the
//! potted variants as a count of 41 (L1741, L1754; 40 at L1788) and names
//! none, so the set is APPROX (R377). Each row is a flower pot holding one
//! plant: instant break (L1741), drops the pot and the plant (L1741), and
//! washed away by flowing fluid (L1862). The pot's box stands in for the
//! plant, so the plant picture is a gap.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, ItemKind, PottedPlant, SmallFlower,
  StateFlags, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1741, L1754, L1862; R377): a potted plant is a flower pot
/// holding one plant. It breaks at once (hardness 0, L1741) and drops the
/// pot and the plant (L1741). APPROX: resistance 0 and no tool, as the
/// spec names none. APPROX: no own item, since the pot is the item. It is
/// washed away by flowing fluid (L1862), and it stands on a solid top as
/// the flower pot does (R239).
const fn potted(
  plant: PottedPlant,
  name: &'static str,
  display_name: &'static str,
) -> BlockRow {
  BlockRow {
    kind: BlockKind::Potted(plant),
    name,
    display_name,
    hardness: 0.0,
    resistance: 0.0,
    loot: BlockLoot::Potted {
      plant: ItemKind::Block(plant.plant()),
    },
    model: BlockModel::FlowerPot,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    item_stack: None,
    ..BlockRow::SOLID
  }
}

/// The 38 potted plants (L1741, L1754; R377). The saplings are flower-pot
/// capable (L1679); the rest of the list is APPROX.
pub(crate) const POTTED_ROWS: &[BlockRow] = &[
  // [L1679] The ten tree saplings, Poplar last.
  potted(
    PottedPlant::Sapling(WoodType::Oak),
    "potted_oak_sapling",
    "Potted Oak Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Spruce),
    "potted_spruce_sapling",
    "Potted Spruce Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Birch),
    "potted_birch_sapling",
    "Potted Birch Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Jungle),
    "potted_jungle_sapling",
    "Potted Jungle Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Acacia),
    "potted_acacia_sapling",
    "Potted Acacia Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Cherry),
    "potted_cherry_sapling",
    "Potted Cherry Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::DarkOak),
    "potted_dark_oak_sapling",
    "Potted Dark Oak Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::PaleOak),
    "potted_pale_oak_sapling",
    "Potted Pale Oak Sapling",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Mangrove),
    "potted_mangrove_propagule",
    "Potted Mangrove Propagule",
  ),
  potted(
    PottedPlant::Sapling(WoodType::Poplar),
    "potted_poplar_sapling",
    "Potted Poplar Sapling",
  ),
  // [L1679] Azalea and Flowering Azalea (APPROX: pottable).
  potted(PottedPlant::Azalea, "potted_azalea", "Potted Azalea"),
  potted(
    PottedPlant::FloweringAzalea,
    "potted_flowering_azalea",
    "Potted Flowering Azalea",
  ),
  // [L1685][L1788] The fifteen small flowers (APPROX: pottable).
  potted(
    PottedPlant::Flower(SmallFlower::Dandelion),
    "potted_dandelion",
    "Potted Dandelion",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::Poppy),
    "potted_poppy",
    "Potted Poppy",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::BlueOrchid),
    "potted_blue_orchid",
    "Potted Blue Orchid",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::Allium),
    "potted_allium",
    "Potted Allium",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::AzureBluet),
    "potted_azure_bluet",
    "Potted Azure Bluet",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::RedTulip),
    "potted_red_tulip",
    "Potted Red Tulip",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::OrangeTulip),
    "potted_orange_tulip",
    "Potted Orange Tulip",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::WhiteTulip),
    "potted_white_tulip",
    "Potted White Tulip",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::PinkTulip),
    "potted_pink_tulip",
    "Potted Pink Tulip",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::OxeyeDaisy),
    "potted_oxeye_daisy",
    "Potted Oxeye Daisy",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::Cornflower),
    "potted_cornflower",
    "Potted Cornflower",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::LilyOfTheValley),
    "potted_lily_of_the_valley",
    "Potted Lily of the Valley",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::Torchflower),
    "potted_torchflower",
    "Potted Torchflower",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::GoldenDandelion),
    "potted_golden_dandelion",
    "Potted Golden Dandelion",
  ),
  potted(
    PottedPlant::Flower(SmallFlower::WitherRose),
    "potted_wither_rose",
    "Potted Wither Rose",
  ),
  // [L1685] The two Eyeblossoms (APPROX: pottable).
  potted(
    PottedPlant::OpenEyeblossom,
    "potted_open_eyeblossom",
    "Potted Open Eyeblossom",
  ),
  potted(
    PottedPlant::ClosedEyeblossom,
    "potted_closed_eyeblossom",
    "Potted Closed Eyeblossom",
  ),
  // [L1687] The nine small plants (APPROX: pottable).
  potted(PottedPlant::Fern, "potted_fern", "Potted Fern"),
  potted(PottedPlant::DeadBush, "potted_dead_bush", "Potted Dead Bush"),
  potted(PottedPlant::Cactus, "potted_cactus", "Potted Cactus"),
  potted(
    PottedPlant::BrownMushroom,
    "potted_brown_mushroom",
    "Potted Brown Mushroom",
  ),
  potted(
    PottedPlant::RedMushroom,
    "potted_red_mushroom",
    "Potted Red Mushroom",
  ),
  potted(
    PottedPlant::CrimsonFungus,
    "potted_crimson_fungus",
    "Potted Crimson Fungus",
  ),
  potted(
    PottedPlant::WarpedFungus,
    "potted_warped_fungus",
    "Potted Warped Fungus",
  ),
  potted(
    PottedPlant::CrimsonRoots,
    "potted_crimson_roots",
    "Potted Crimson Roots",
  ),
  potted(
    PottedPlant::WarpedRoots,
    "potted_warped_roots",
    "Potted Warped Roots",
  ),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r377_the_potted_rows_are_the_38_kinds_in_all_order() {
    let kinds: Vec<BlockKind> = POTTED_ROWS.iter().map(|r| r.kind).collect();
    let want: Vec<BlockKind> =
      PottedPlant::all().into_iter().map(BlockKind::Potted).collect();
    assert_eq!(kinds.len(), 38);
    assert_eq!(kinds, want);
  }

  #[test]
  fn r377_a_potted_row_breaks_at_once_and_drops_the_pot_and_the_plant() {
    for r in POTTED_ROWS {
      assert_eq!(r.hardness, 0.0, "instant break (L1741)");
      assert_eq!(r.item_stack, None, "no item of its own");
      assert!(r.flags.contains(StateFlags::WASHABLE), "L1862");
      assert_eq!(r.model, BlockModel::FlowerPot, "APPROX: pot box");
      let BlockKind::Potted(p) = r.kind else {
        panic!("{} is not a potted kind", r.name);
      };
      let plant = BlockLoot::Potted {
        plant: ItemKind::Block(p.plant()),
      };
      assert_eq!(r.loot, plant, "drops the pot and the plant (L1741)");
    }
  }

  #[test]
  fn r377_each_potted_row_has_a_potted_name_and_display_name() {
    for r in POTTED_ROWS {
      assert!(r.name.starts_with("potted_"), "{}", r.name);
      assert!(r.display_name.starts_with("Potted "), "{}", r.display_name);
    }
  }
}
