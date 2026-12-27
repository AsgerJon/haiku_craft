//! Trade pools of the smith professions: Armorer, Toolsmith, and
//! Weaponsmith (villager document, 11.1, 11.12 and 11.13; R431, R573).
//!
//! Every row of the three tables is here. The armorer of the trade
//! rebalance is in `rebalance.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::rows::{buy, one, sell_dear};
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, ItemKind, ToolKind, ToolMaterial,
  Trade, TradeGoods,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Bell.
const BELL: ItemKind = ItemKind::Block(BlockKind::Bell);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The armour piece `piece` of `material`.
const fn worn(piece: ArmorPiece, material: ArmorMaterial) -> ItemKind {
  ItemKind::Armor(piece, material)
}

/// The tool `kind` of `material`, enchanted at the power E.
const fn sharp(kind: ToolKind, material: ToolMaterial) -> TradeGoods {
  TradeGoods::TableEnchanted(ItemKind::Tool(kind, material))
}

/// The diamond armour piece `piece`, enchanted at the power E.
const fn warded(piece: ArmorPiece) -> TradeGoods {
  TradeGoods::TableEnchanted(worn(piece, ArmorMaterial::Diamond))
}

/// Armorer, levels 1 to 5 (11.1).
pub(crate) fn armorer() -> [Vec<Trade>; 5] {
  use ArmorMaterial::{Chainmail, Iron};
  use ArmorPiece::{Boots, Chestplate, Helmet, Leggings};
  [
    vec![
      buy(ItemKind::Coal, 15, 16, 2),
      sell_dear(7, one(worn(Leggings, Iron)), 12, 1),
      sell_dear(4, one(worn(Boots, Iron)), 12, 1),
      sell_dear(5, one(worn(Helmet, Iron)), 12, 1),
      sell_dear(9, one(worn(Chestplate, Iron)), 12, 1),
    ],
    vec![
      buy(ItemKind::IronIngot, 4, 12, 10),
      sell_dear(36, one(BELL), 12, 5),
      sell_dear(1, one(worn(Boots, Chainmail)), 12, 5),
      sell_dear(3, one(worn(Leggings, Chainmail)), 12, 5),
    ],
    vec![
      buy(ItemKind::LavaBucket, 1, 12, 20),
      sell_dear(1, one(worn(Helmet, Chainmail)), 12, 10),
      sell_dear(4, one(worn(Chestplate, Chainmail)), 12, 10),
      sell_dear(5, one(ItemKind::Shield), 12, 10),
      buy(ItemKind::Diamond, 1, 12, 20),
    ],
    vec![
      sell_dear(14, warded(Leggings), 3, 15),
      sell_dear(8, warded(Boots), 3, 15),
    ],
    vec![
      sell_dear(8, warded(Helmet), 3, 30),
      sell_dear(16, warded(Chestplate), 3, 30),
    ],
  ]
}

/// Toolsmith, levels 1 to 5 (11.12).
pub(crate) fn toolsmith() -> [Vec<Trade>; 5] {
  use ToolKind::{Axe, Hoe, Pickaxe, Shovel};
  use ToolMaterial::{Diamond, Iron, Stone};
  let stone = |kind| one(ItemKind::Tool(kind, Stone));
  [
    vec![
      buy(ItemKind::Coal, 15, 16, 2),
      sell_dear(1, stone(Axe), 12, 1),
      sell_dear(1, stone(Shovel), 12, 1),
      sell_dear(1, stone(Pickaxe), 12, 1),
      sell_dear(1, stone(Hoe), 12, 1),
    ],
    vec![
      buy(ItemKind::IronIngot, 4, 12, 10),
      sell_dear(36, one(BELL), 12, 5),
    ],
    vec![
      buy(ItemKind::Flint, 30, 12, 20),
      sell_dear(1, sharp(Axe, Iron), 3, 10),
      sell_dear(2, sharp(Shovel, Iron), 3, 10),
      sell_dear(3, sharp(Pickaxe, Iron), 3, 10),
      sell_dear(4, one(ItemKind::Tool(Hoe, Diamond)), 3, 10),
    ],
    vec![
      sell_dear(12, sharp(Axe, Diamond), 3, 15),
      sell_dear(5, sharp(Shovel, Diamond), 3, 15),
      buy(ItemKind::Diamond, 1, 12, 30),
    ],
    vec![sell_dear(13, sharp(Pickaxe, Diamond), 3, 30)],
  ]
}

/// Weaponsmith, levels 1 to 5 (11.13).
pub(crate) fn weaponsmith() -> [Vec<Trade>; 5] {
  use ToolKind::{Axe, Sword};
  use ToolMaterial::{Diamond, Iron};
  [
    vec![
      buy(ItemKind::Coal, 15, 16, 2),
      sell_dear(3, one(ItemKind::Tool(Axe, Iron)), 12, 1),
      sell_dear(2, sharp(Sword, Iron), 3, 1),
    ],
    vec![
      buy(ItemKind::IronIngot, 4, 12, 10),
      sell_dear(36, one(BELL), 12, 5),
    ],
    vec![buy(ItemKind::Flint, 24, 12, 20)],
    vec![
      sell_dear(12, sharp(Axe, Diamond), 3, 15),
      buy(ItemKind::Diamond, 1, 12, 30),
    ],
    vec![sell_dear(8, sharp(Sword, Diamond), 3, 30)],
  ]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
