//! Trade pools of the craft professions: Cartographer, Cleric, Fletcher,
//! and Leatherworker (villager document, 11.3, 11.4, 11.7 and 11.8; R431,
//! R573).
//!
//! These rows are left out, because their items are not in the catalog.
//! Cartographer: the regional maps (level 2), the compass, the ocean
//! monument map and the trial chambers map (level 3), the item frame
//! (level 4) and the woodland mansion map (level 5). Fletcher: the crossbow
//! (level 3) and the enchanted crossbow (level 5). Leatherworker: the
//! leather horse armour (level 4). A map of this game points to no place,
//! so no map row could be told from another.
//!
//! The leather of the Leatherworker stands here undyed: `draw_offers` of
//! `haiku_items` dyes each item as it draws the offer (10.2, Dyed leather;
//! R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::rows::{
  buy, one, plain, sell, sell_dear, EM,
};
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, FoodKind, ItemKind,
  PatternItem, Trade, TradeGoods, VillagerType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The banners a Cartographer sells at level 4, each with the biome types
/// that have it (11.3, Banners at level 4).
const BANNERS: [(DyeColor, &[VillagerType]); 15] = [
  (DyeColor::White, &[VillagerType::Plains, VillagerType::Snow]),
  (DyeColor::Orange, &[VillagerType::Desert, VillagerType::Savanna]),
  (DyeColor::Magenta, &[VillagerType::Savanna]),
  (DyeColor::LightBlue, &[VillagerType::Snow, VillagerType::Swamp]),
  (DyeColor::Yellow, &[VillagerType::Jungle, VillagerType::Plains]),
  (DyeColor::Lime, &[VillagerType::Desert, VillagerType::Taiga]),
  (DyeColor::Pink, &[VillagerType::Plains, VillagerType::Taiga]),
  (DyeColor::Gray, &[VillagerType::Desert]),
  (DyeColor::Cyan, &[VillagerType::Desert, VillagerType::Snow]),
  (DyeColor::Purple, &[VillagerType::Swamp, VillagerType::Taiga]),
  (DyeColor::Blue, &[VillagerType::Snow, VillagerType::Taiga]),
  (DyeColor::Brown, &[VillagerType::Jungle, VillagerType::Plains]),
  (
    DyeColor::Green,
    &[
      VillagerType::Desert,
      VillagerType::Jungle,
      VillagerType::Savanna,
    ],
  ),
  (DyeColor::Red, &[VillagerType::Savanna, VillagerType::Snow]),
  (DyeColor::Black, &[VillagerType::Swamp]),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Cartographer, levels 1 to 5 (11.3). No item of its level 3 is in the
/// catalog, so that pool is empty. The Globe pattern of level 5 came with
/// R652.
pub(crate) fn cartographer() -> [Vec<Trade>; 5] {
  let banner = |(dye, homes): (DyeColor, &'static [VillagerType])| {
    sell(2, one(ItemKind::Block(BlockKind::Banner(dye))), 12, 15).only(homes)
  };
  [
    vec![
      buy(ItemKind::Paper, 24, 12, 2),
      sell(7, one(ItemKind::EmptyMap), 12, 1),
    ],
    vec![buy(ItemKind::Block(BlockKind::GlassPane), 11, 12, 10)],
    Vec::new(),
    BANNERS.into_iter().map(banner).collect(),
    vec![sell(8, one(ItemKind::BannerPattern(PatternItem::Globe)), 12, 30)],
  ]
}

/// Cleric, levels 1 to 5 (11.4).
pub(crate) fn cleric() -> [Vec<Trade>; 5] {
  [
    vec![
      buy(ItemKind::Food(FoodKind::RottenFlesh), 32, 16, 2),
      sell(1, plain(ItemKind::Redstone, 2), 12, 1),
    ],
    vec![
      buy(ItemKind::GoldIngot, 3, 12, 10),
      sell(1, one(ItemKind::LapisLazuli), 12, 5),
    ],
    vec![
      buy(ItemKind::RabbitFoot, 2, 12, 20),
      sell(4, one(ItemKind::Block(BlockKind::Glowstone)), 12, 10),
    ],
    vec![
      buy(ItemKind::TurtleScute, 4, 12, 30),
      buy(ItemKind::GlassBottle, 9, 12, 30),
      sell(5, one(ItemKind::EnderPearl), 12, 15),
    ],
    vec![
      buy(ItemKind::NetherWart, 22, 12, 30),
      sell(3, one(ItemKind::ExperienceBottle), 12, 30),
    ],
  ]
}

/// Fletcher, levels 1 to 5 (11.7).
pub(crate) fn fletcher() -> [Vec<Trade>; 5] {
  let gravel = ItemKind::Block(BlockKind::Gravel);
  [
    vec![
      buy(ItemKind::Stick, 32, 16, 2),
      sell(1, plain(ItemKind::Arrow, 16), 12, 1),
      // The gravel is the first wanted item, so its count moves (10.3).
      Trade {
        gives: plain(ItemKind::Flint, 10),
        ..buy(gravel, 10, 12, 1).and(EM, 1)
      },
    ],
    vec![
      buy(ItemKind::Flint, 26, 12, 10),
      sell(2, one(ItemKind::Bow), 12, 5),
    ],
    vec![buy(ItemKind::String, 14, 16, 20)],
    vec![
      buy(ItemKind::Feather, 24, 16, 30),
      sell(2, TradeGoods::TableEnchanted(ItemKind::Bow), 3, 15),
    ],
    vec![
      buy(ItemKind::Block(BlockKind::TripwireHook), 8, 12, 30),
      sell(2, TradeGoods::TippedArrows(5), 12, 30).and(ItemKind::Arrow, 5),
    ],
  ]
}

/// Leatherworker, levels 1 to 5 (11.8), before the leather is dyed.
pub(crate) fn leatherworker() -> [Vec<Trade>; 5] {
  let leather = |piece| one(ItemKind::Armor(piece, ArmorMaterial::Leather));
  [
    vec![
      buy(ItemKind::Leather, 6, 16, 2),
      sell_dear(3, leather(ArmorPiece::Leggings), 12, 1),
      sell_dear(7, leather(ArmorPiece::Chestplate), 12, 1),
    ],
    vec![
      buy(ItemKind::Flint, 26, 12, 10),
      sell_dear(5, leather(ArmorPiece::Helmet), 12, 5),
      sell_dear(4, leather(ArmorPiece::Boots), 12, 5),
    ],
    vec![
      buy(ItemKind::RabbitHide, 9, 12, 20),
      sell_dear(7, leather(ArmorPiece::Chestplate), 12, 1),
    ],
    vec![buy(ItemKind::TurtleScute, 4, 12, 30)],
    vec![
      sell_dear(6, one(ItemKind::Saddle), 12, 30),
      sell_dear(5, leather(ArmorPiece::Helmet), 12, 5),
    ],
  ]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
