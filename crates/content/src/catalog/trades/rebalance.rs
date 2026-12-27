//! Trade pools of the trade rebalance: the Librarian and the Armorer
//! (villager document, 12.1 and 12.2; R573).
//!
//! With the rebalance on they replace the pools of 11.9 and 11.1. The
//! Librarian of level 4 is left without a row, because the book and quill,
//! the clock and the compass are not in the catalog.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::rows::{
  book_row, buy, one, plain, sell, sell_dear, EM,
};
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, Enchantment, ItemKind,
  MineralKind, Trade, TradeGoods, VillagerType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The types whose armorers work iron at the levels 1 and 2 (12.2): all
/// but jungle and swamp.
const IRON_HOMES: &[VillagerType] = &[
  VillagerType::Desert,
  VillagerType::Plains,
  VillagerType::Savanna,
  VillagerType::Snow,
  VillagerType::Taiga,
];

/// The types whose armorers work chainmail (12.2).
const CHAIN_HOMES: &[VillagerType] =
  &[VillagerType::Jungle, VillagerType::Swamp];

/// The types of the row "All but taiga" of level 5 (12.2).
const NOT_TAIGA: &[VillagerType] = &[
  VillagerType::Desert,
  VillagerType::Jungle,
  VillagerType::Plains,
  VillagerType::Savanna,
  VillagerType::Snow,
  VillagerType::Swamp,
];

/// The Expert prices of a full set in emeralds (12.2, Expert).
const FULL_SET: &[(ArmorPiece, u8)] = &[
  (ArmorPiece::Boots, 8),
  (ArmorPiece::Helmet, 9),
  (ArmorPiece::Leggings, 11),
  (ArmorPiece::Chestplate, 13),
];

/// The Expert prices of the savanna, whose pieces are cursed (12.2,
/// Expert).
const CURSED_SET: &[(ArmorPiece, u8)] = &[
  (ArmorPiece::Boots, 2),
  (ArmorPiece::Helmet, 3),
  (ArmorPiece::Leggings, 5),
  (ArmorPiece::Chestplate, 7),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Librarian, levels 1 to 5, with the trade rebalance on (12.1).
pub(crate) fn librarian() -> [Vec<Trade>; 5] {
  let candle = |dye| one(ItemKind::Block(BlockKind::DyedCandle(dye)));
  [
    vec![
      buy(ItemKind::Paper, 24, 16, 2),
      sell(9, one(ItemKind::Block(BlockKind::Bookshelf)), 12, 1),
      book_row(TradeGoods::CommonBook, 1),
    ],
    vec![
      buy(ItemKind::Book, 4, 12, 10),
      sell(1, one(ItemKind::Block(BlockKind::Lantern)), 12, 5),
      book_row(TradeGoods::CommonBook, 5),
    ],
    vec![
      buy(ItemKind::InkSac, 5, 12, 20),
      sell(1, plain(ItemKind::Block(BlockKind::Glass), 4), 12, 10),
      book_row(TradeGoods::CommonBook, 10),
    ],
    Vec::new(),
    vec![
      sell(3, candle(DyeColor::Yellow), 12, 30),
      sell(3, candle(DyeColor::Red), 12, 30),
      book_row(TradeGoods::SpecialBook, 30),
    ],
  ]
}

/// Armorer, levels 1 to 5, with the trade rebalance on (12.2).
pub(crate) fn armorer() -> [Vec<Trade>; 5] {
  let bell = ItemKind::Block(BlockKind::Bell);
  [
    vec![
      buy(ItemKind::Coal, 15, 16, 2),
      buy(ItemKind::IronIngot, 5, 12, 5).only(IRON_HOMES),
    ],
    apprentice(),
    vec![
      buy(ItemKind::LavaBucket, 1, 12, 20),
      sell_dear(5, one(ItemKind::Shield), 12, 10),
      sell_dear(36, one(bell), 12, 10),
    ],
    expert(),
    master(),
  ]
}

/// The Armorer's level 2: the same four prices for iron and for chainmail
/// (12.2).
fn apprentice() -> Vec<Trade> {
  let prices = [
    (ArmorPiece::Boots, 4),
    (ArmorPiece::Helmet, 5),
    (ArmorPiece::Leggings, 7),
    (ArmorPiece::Chestplate, 9),
  ];
  let mut rows = Vec::new();
  for (material, homes) in [
    (ArmorMaterial::Iron, IRON_HOMES),
    (ArmorMaterial::Chainmail, CHAIN_HOMES),
  ] {
    for (piece, price) in prices {
      let armour = one(ItemKind::Armor(piece, material));
      rows.push(sell(price, armour, 12, 5).only(homes));
    }
  }
  rows
}

/// Expert rows that sell the pieces `prices` of `material`, each with
/// `enchantment` at level I, to the types `homes` (12.2, Expert).
fn expert_set(
  homes: &'static [VillagerType],
  material: ArmorMaterial,
  enchantment: Enchantment,
  prices: &[(ArmorPiece, u8)],
) -> Vec<Trade> {
  prices
    .iter()
    .map(|&(piece, price)| {
      let armour = ItemKind::Armor(piece, material);
      let goods = TradeGoods::Enchanted(armour, enchantment, 1);
      sell(price, goods, 3, 15).only(homes)
    })
    .collect()
}

/// The Armorer's level 4 (12.2, Expert).
fn expert() -> Vec<Trade> {
  use ArmorMaterial::{Chainmail, Iron};
  use VillagerType::{Desert, Jungle, Plains, Savanna, Snow, Swamp, Taiga};
  let mut rows = Vec::new();
  let sets: [(_, _, _, &[(ArmorPiece, u8)]); 7] = [
    (&[Desert], Iron, Enchantment::Thorns, FULL_SET),
    (&[Plains], Iron, Enchantment::Protection, FULL_SET),
    (&[Savanna], Iron, Enchantment::CurseOfBinding, CURSED_SET),
    (&[Snow], Iron, Enchantment::FrostWalker, &FULL_SET[..1]),
    (&[Snow], Iron, Enchantment::AquaAffinity, &FULL_SET[1..2]),
    (&[Jungle], Chainmail, Enchantment::Unbreaking, FULL_SET),
    (&[Swamp], Chainmail, Enchantment::Mending, FULL_SET),
  ];
  for (homes, material, enchantment, prices) in sets {
    rows.extend(expert_set(homes, material, enchantment, prices));
  }
  // The taiga swaps one plain diamond piece for another.
  for (price, wanted, given) in [
    (4, ArmorPiece::Boots, ArmorPiece::Leggings),
    (4, ArmorPiece::Leggings, ArmorPiece::Chestplate),
    (4, ArmorPiece::Helmet, ArmorPiece::Boots),
    (2, ArmorPiece::Chestplate, ArmorPiece::Helmet),
  ] {
    let row = sell(price, one(diamond(given)), 3, 15);
    rows.push(row.and(diamond(wanted), 1).only(&[Taiga]));
  }
  rows
}

/// The diamond armour piece `piece`.
const fn diamond(piece: ArmorPiece) -> ItemKind {
  ItemKind::Armor(piece, ArmorMaterial::Diamond)
}

/// A Master row for `price` emeralds that gives `armour` with
/// `enchantment` at level I, with 3 uses and 30 experience (12.2, Master).
const fn master_row(
  price: u8,
  armour: ItemKind,
  enchantment: Enchantment,
  homes: &'static [VillagerType],
) -> Trade {
  let goods = TradeGoods::Enchanted(armour, enchantment, 1);
  sell(price, goods, 3, 30).only(homes)
}

/// The Armorer's level 5 (12.2, Master).
fn master() -> Vec<Trade> {
  use ArmorPiece::{Boots, Chestplate, Helmet, Leggings};
  use VillagerType::{Desert, Jungle, Plains, Savanna, Snow, Swamp, Taiga};
  let gem = ItemKind::Diamond;
  let chain = |piece| ItemKind::Armor(piece, ArmorMaterial::Chainmail);
  let block = |kind| ItemKind::Block(BlockKind::MineralBlock(kind));
  let thorns = Enchantment::Thorns;
  let protection = Enchantment::Protection;
  let binding = Enchantment::CurseOfBinding;
  let blast = Enchantment::BlastProtection;
  let projectile = Enchantment::ProjectileProtection;
  let feather = Enchantment::FeatherFalling;
  let respiration = Enchantment::Respiration;
  let strider = Enchantment::DepthStrider;
  let frost = Enchantment::FrostWalker;
  let aqua = Enchantment::AquaAffinity;
  vec![
    master_row(16, diamond(Chestplate), thorns, &[Desert]).and(gem, 4),
    master_row(16, diamond(Leggings), thorns, &[Desert]).and(gem, 3),
    master_row(16, diamond(Leggings), protection, &[Plains]).and(gem, 3),
    master_row(12, diamond(Boots), protection, &[Plains]).and(gem, 2),
    master_row(6, diamond(Helmet), binding, &[Savanna]).and(gem, 2),
    master_row(8, diamond(Chestplate), binding, &[Savanna]).and(gem, 3),
    master_row(12, diamond(Boots), frost, &[Snow]).and(gem, 2),
    master_row(12, diamond(Helmet), aqua, &[Snow]).and(gem, 3),
    master_row(9, chain(Helmet), projectile, &[Jungle]),
    master_row(8, chain(Boots), feather, &[Jungle]),
    master_row(9, chain(Helmet), respiration, &[Swamp]),
    master_row(8, chain(Boots), strider, &[Swamp]),
    master_row(18, diamond(Chestplate), blast, &[Taiga]).and(gem, 4),
    master_row(18, diamond(Leggings), blast, &[Taiga]).and(gem, 3),
    Trade {
      gives: plain(EM, 42),
      ..buy(block(MineralKind::Diamond), 1, 12, 30).only(&[Taiga])
    },
    Trade {
      gives: plain(EM, 4),
      ..buy(block(MineralKind::Iron), 1, 12, 30).only(NOT_TAIGA)
    },
  ]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
