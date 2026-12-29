//! Spec 4.4.6 (L1673-L1679): expected rows 24 (R218).
//!
//! Kinds: `Leaves(l)` for the 14 `LeafType`s (`PropertySpec::LEAVES`,
//! `BlockLoot::Leaves` (L1677), 30 / 60) and `Sapling(w)` for the 10
//! `WoodType`s (`BlockRow::PLANT`, `PropertySpec::SAPLING`; Mangrove uses
//! `PropertySpec::PROPAGULE`).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, Flammability, FortuneRule, ItemKind, LeafType,
  PropertySpec, RenderLayer, StateFlags, TintKind, ToolKind, WoodType,
};
use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Stick chance of leaves at Fortune 1, 2, 3, and higher (L1677).
const STICK_CHANCES: [f32; 4] = [0.0222, 0.025, 0.0333, 0.1];

/// The Apple chance of Oak and Dark Oak Leaves at Fortune 1, 2, 3, and
/// higher (L1677).
const APPLE_CHANCES: [f32; 4] = [0.0056, 0.00625, 0.0083, 0.025];

/// What Fortune makes of the chances of the standard tree (L1677). A leaf
/// without a sapling or an apple has none with it either.
const LEAF_FORTUNE: FortuneRule = FortuneRule::Leaves {
  sapling: [0.0625, 0.0833, 0.1],
  stick: STICK_CHANCES,
  apple: APPLE_CHANCES,
};

/// What Fortune makes of the chances of Jungle Leaves, whose sapling is
/// rarer than that of the other trees (L1677).
const JUNGLE_FORTUNE: FortuneRule = FortuneRule::Leaves {
  sapling: [0.0278, 0.03125, 0.0417],
  stick: STICK_CHANCES,
  apple: APPLE_CHANCES,
};

/// Leaves (L1675): hoe (L1780), burns 30 / 60 (L2040), lava ignites
/// (L1496), random ticks for decay (L1508), no spawn surface and no
/// redstone (L1675), cut-out (L6045). Opacity 1 is APPROX.
const LEAF_RULE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Hoe),
  flammability: Some(Flammability::LEAVES),
  ignited_by_lava: true,
  opacity: 1,
  flags: StateFlags::RANDOM_TICKS,
  render_layer: RenderLayer::Cutout,
  properties: PropertySpec::LEAVES,
  fortune: LEAF_FORTUNE,
  ..BlockRow::SOLID
};

/// Saplings (L1679): 0 hardness, no collision, random ticks (L1508),
/// washed away by fluids (L1862).
const SAPLING_RULE: BlockRow = BlockRow {
  properties: PropertySpec::SAPLING,
  flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
  ..BlockRow::PLANT
};

/// The leaf and sapling blocks of Spec 4.4.6, one row per block.
pub(crate) const LEAVES_AND_SAPLINGS: &[BlockRow] = &[
  // [L1675][L1677] Oak Leaves 0.2 / 0.2; foliage tint (L6051).
  // Sapling 5 percent, Stick 2 percent, Apple 0.5 percent (fortune 0).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Oak),
    name: "oak_leaves",
    display_name: "Oak Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Oak))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.005,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L1675][L1677][L6052] Spruce Leaves 0.2 / 0.2; sapling 5 percent,
  // Stick 2 percent. Constant tint; the RGB value is APPROX.
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Spruce),
    name: "spruce_leaves",
    display_name: "Spruce Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Spruce))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Fixed(Rgb::from_hex(0x5E8A6B)),
    ..LEAF_RULE
  },
  // [L1675][L1677][L6052] Birch Leaves 0.2 / 0.2; sapling 5 percent,
  // Stick 2 percent. Constant tint; the RGB value is APPROX.
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Birch),
    name: "birch_leaves",
    display_name: "Birch Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Birch))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Fixed(Rgb::from_hex(0x9ABD5A)),
    ..LEAF_RULE
  },
  // [L1675][L1677] Jungle Leaves 0.2 / 0.2; sapling 2.5 percent (the
  // Jungle chance), Stick 2 percent. Foliage tint (L6051).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Jungle),
    name: "jungle_leaves",
    display_name: "Jungle Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Jungle))),
      sapling_chance: 0.025,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    fortune: JUNGLE_FORTUNE,
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L1675][L1677] Acacia Leaves 0.2 / 0.2; sapling 5 percent, Stick 2
  // percent. Foliage tint (L6051).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Acacia),
    name: "acacia_leaves",
    display_name: "Acacia Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Acacia))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L1675][L1677][L6052] Cherry Leaves 0.2 / 0.2; sapling 5 percent,
  // Stick 2 percent. No tint.
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Cherry),
    name: "cherry_leaves",
    display_name: "Cherry Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Cherry))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    ..LEAF_RULE
  },
  // [L1675][L1677] Dark Oak Leaves 0.2 / 0.2; sapling 5 percent, Stick
  // 2 percent, Apple 0.5 percent. Foliage tint (L6051).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::DarkOak),
    name: "dark_oak_leaves",
    display_name: "Dark Oak Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::DarkOak))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.005,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L1675][L1677] Pale Oak Leaves 0.2 / 0.2; sapling 5 percent, Stick
  // 2 percent. No tint (L1675).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::PaleOak),
    name: "pale_oak_leaves",
    display_name: "Pale Oak Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::PaleOak))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    ..LEAF_RULE
  },
  // [L1675][L1677] Mangrove Leaves 0.2 / 0.2; Sticks only (2 percent,
  // fortune 0), no sapling. Foliage tint (L6051).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Mangrove),
    name: "mangrove_leaves",
    display_name: "Mangrove Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: None,
      sapling_chance: 0.0,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L1675][L1677] Red Poplar Leaves 0.2 / 0.2; Poplar Sapling 5 percent
  // (standard tree chance), Stick 2 percent. No tint (L1675).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::RedPoplar),
    name: "red_poplar_leaves",
    display_name: "Red Poplar Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Poplar))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    ..LEAF_RULE
  },
  // [L1675][L1677] Orange Poplar Leaves 0.2 / 0.2; Poplar Sapling 5
  // percent (standard tree chance), Stick 2 percent. No tint (L1675).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::OrangePoplar),
    name: "orange_poplar_leaves",
    display_name: "Orange Poplar Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Poplar))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    ..LEAF_RULE
  },
  // [L1675][L1677] Yellow Poplar Leaves 0.2 / 0.2; Poplar Sapling 5
  // percent (standard tree chance), Stick 2 percent. No tint (L1675).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::YellowPoplar),
    name: "yellow_poplar_leaves",
    display_name: "Yellow Poplar Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Sapling(WoodType::Poplar))),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    ..LEAF_RULE
  },
  // [L1679] Oak Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Oak),
    name: "oak_sapling",
    display_name: "Oak Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Spruce Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Spruce),
    name: "spruce_sapling",
    display_name: "Spruce Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Birch Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Birch),
    name: "birch_sapling",
    display_name: "Birch Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Jungle Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Jungle),
    name: "jungle_sapling",
    display_name: "Jungle Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Acacia Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Acacia),
    name: "acacia_sapling",
    display_name: "Acacia Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Cherry Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Cherry),
    name: "cherry_sapling",
    display_name: "Cherry Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Dark Oak Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::DarkOak),
    name: "dark_oak_sapling",
    display_name: "Dark Oak Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Pale Oak Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::PaleOak),
    name: "pale_oak_sapling",
    display_name: "Pale Oak Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L1679] Mangrove Propagule (hangs): 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Mangrove),
    name: "mangrove_propagule",
    display_name: "Mangrove Propagule",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::PROPAGULE,
    ..SAPLING_RULE
  },
  // [L1679] Poplar Sapling: 0 hardness; resistance APPROX (0.0).
  BlockRow {
    kind: BlockKind::Sapling(WoodType::Poplar),
    name: "poplar_sapling",
    display_name: "Poplar Sapling",
    hardness: 0.0,
    resistance: 0.0,
    ..SAPLING_RULE
  },
  // [L818][L1675][L1677] Azalea Leaves 0.2 / 0.2, hoe (L1780), burns
  // 30 / 60.
  // Drop the Azalea as their sapling (L1677); the chance is the standard 5
  // percent (APPROX). The azalea tree grows from an Oak log (L818), so the
  // leaf's wood is Oak. Foliage tint (APPROX).
  BlockRow {
    kind: BlockKind::Leaves(LeafType::Azalea),
    name: "azalea_leaves",
    display_name: "Azalea Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::Azalea)),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
  // [L818][L1675][L1677] Flowering Azalea Leaves: as Azalea Leaves (R218),
  // dropping the Flowering Azalea as their sapling.
  BlockRow {
    kind: BlockKind::Leaves(LeafType::FloweringAzalea),
    name: "flowering_azalea_leaves",
    display_name: "Flowering Azalea Leaves",
    hardness: 0.2,
    resistance: 0.2,
    loot: BlockLoot::Leaves {
      sapling: Some(ItemKind::Block(BlockKind::FloweringAzalea)),
      sapling_chance: 0.05,
      stick_chance: 0.02,
      apple_chance: 0.0,
    },
    tint: TintKind::Foliage,
    ..LEAF_RULE
  },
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
