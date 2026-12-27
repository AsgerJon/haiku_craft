//! Trade pools of the food professions: Butcher, Farmer, and Fisherman
//! (villager document, 11.2, 11.5 and 11.6; R431, R573).
//!
//! Two rows of the Fisherman are left out, because their items are not in
//! the catalog: the bucket of cod (level 1) and the enchanted fishing rod
//! (level 3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::rows::{buy, one, plain, sell, EM};
use crate::{
  BlockKind, FoodKind, ItemKind, Trade, TradeGoods, VillagerType, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Butcher, levels 1 to 5 (11.2).
pub(crate) fn butcher() -> [Vec<Trade>; 5] {
  [
    vec![
      buy(ItemKind::Food(FoodKind::Chicken), 14, 16, 2),
      buy(ItemKind::Food(FoodKind::Porkchop), 7, 16, 2),
      buy(ItemKind::Food(FoodKind::Rabbit), 4, 16, 2),
      sell(1, one(ItemKind::Food(FoodKind::RabbitStew)), 12, 1),
    ],
    vec![
      buy(ItemKind::Coal, 15, 16, 2),
      sell(1, plain(ItemKind::Food(FoodKind::CookedPorkchop), 5), 16, 5),
      sell(1, plain(ItemKind::Food(FoodKind::CookedChicken), 8), 16, 5),
    ],
    vec![
      buy(ItemKind::Food(FoodKind::Mutton), 7, 16, 20),
      buy(ItemKind::Food(FoodKind::Beef), 10, 16, 20),
    ],
    vec![buy(ItemKind::Block(BlockKind::DriedKelpBlock), 10, 12, 30)],
    vec![buy(ItemKind::Food(FoodKind::SweetBerries), 10, 12, 30)],
  ]
}

/// Farmer, levels 1 to 5 (11.5).
pub(crate) fn farmer() -> [Vec<Trade>; 5] {
  [
    vec![
      buy(ItemKind::Wheat, 20, 16, 2),
      buy(ItemKind::Food(FoodKind::Potato), 26, 16, 2),
      buy(ItemKind::Food(FoodKind::Carrot), 22, 16, 2),
      buy(ItemKind::Food(FoodKind::Beetroot), 15, 16, 2),
      sell(1, plain(ItemKind::Food(FoodKind::Bread), 6), 16, 1),
    ],
    vec![
      buy(ItemKind::Block(BlockKind::Pumpkin), 6, 12, 10),
      sell(1, plain(ItemKind::Food(FoodKind::PumpkinPie), 4), 12, 5),
      sell(1, plain(ItemKind::Food(FoodKind::Apple), 4), 16, 5),
    ],
    vec![
      sell(3, plain(ItemKind::Food(FoodKind::Cookie), 18), 12, 10),
      buy(ItemKind::Block(BlockKind::Melon), 4, 12, 20),
    ],
    vec![
      sell(1, one(ItemKind::Block(BlockKind::Cake)), 12, 15),
      sell(1, TradeGoods::Stew, 12, 15),
    ],
    vec![
      sell(3, plain(ItemKind::Food(FoodKind::GoldenCarrot), 3), 12, 30),
      sell(4, plain(ItemKind::GlisteringMelonSlice, 3), 12, 30),
    ],
  ]
}

/// The row that buys 1 boat of `wood` from a Fisherman of the types
/// `homes` (11.6, Boat wood).
const fn boat(wood: WoodType, homes: &'static [VillagerType]) -> Trade {
  buy(ItemKind::Boat(wood), 1, 12, 30).only(homes)
}

/// Fisherman, levels 1 to 5 (11.6).
pub(crate) fn fisherman() -> [Vec<Trade>; 5] {
  let cooked_cod = plain(ItemKind::Food(FoodKind::CookedCod), 6);
  let cooked_salmon = plain(ItemKind::Food(FoodKind::CookedSalmon), 6);
  // The fish is the first wanted item, so its count moves and the emerald
  // beside it does not (10.3).
  let cook = |fish: FoodKind, gives: TradeGoods, xp: u8| Trade {
    gives,
    ..buy(ItemKind::Food(fish), 6, 16, xp).and(EM, 1)
  };
  [
    vec![
      buy(ItemKind::String, 20, 16, 2),
      buy(ItemKind::Coal, 10, 16, 2),
      cook(FoodKind::Cod, cooked_cod, 1),
    ],
    vec![
      buy(ItemKind::Food(FoodKind::Cod), 15, 16, 10),
      cook(FoodKind::Salmon, cooked_salmon, 5),
      sell(2, one(ItemKind::Block(BlockKind::Campfire)), 12, 5),
    ],
    vec![buy(ItemKind::Food(FoodKind::Salmon), 13, 16, 20)],
    vec![buy(ItemKind::Food(FoodKind::TropicalFish), 6, 12, 30)],
    vec![
      buy(ItemKind::Food(FoodKind::Pufferfish), 4, 12, 30),
      boat(WoodType::Oak, &[VillagerType::Plains]),
      boat(WoodType::Spruce, &[VillagerType::Taiga, VillagerType::Snow]),
      boat(WoodType::Jungle, &[VillagerType::Desert, VillagerType::Jungle]),
      boat(WoodType::Acacia, &[VillagerType::Savanna]),
      boat(WoodType::DarkOak, &[VillagerType::Swamp]),
    ],
  ]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
