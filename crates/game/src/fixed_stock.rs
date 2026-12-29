//! The contents that the containers of a great End ship and of the house at
//! her harbour hold at first (docs/end_ship_design.md, 14; R600).
//!
//! They are fixed and not rolled, and all of them are our own (APPROX,
//! R600): no document names them. What the owner asked for is the chest full
//! of Chorus Fruit on one side of the machine and the one with several worn
//! Elytras on the other (features/end_ships.md, points 6 and 7). No whole
//! Elytra lies in any of them, since the machine is to give the first one.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DyeColor, FoodKind, ItemKind, ToolKind, ToolMaterial,
};
use haiku_items::ItemStack;
use haiku_world::ShipStock;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The slots of the fruit chest, every slot of a chest (APPROX, R600).
const FRUIT_SLOTS: usize = 27;

/// The damage of the worn Elytras, in the order of their slots (APPROX,
/// R600). An Elytra has 432 points: at 431 it carries nobody, 428 is worth
/// three seconds in the air and 420 is worth eleven. A stack of damage 432
/// is a broken one and cannot be saved.
const WORN: [u16; 5] = [431, 431, 428, 431, 420];

/// The slot of the first worn Elytra: they lie in the middle of the middle
/// row (APPROX, R600).
const FIRST_WORN_SLOT: usize = 11;

/// The damage of the Elytra in the cloth loft of the harbour: it is worn out
/// and waits for a needle (APPROX, R642).
const LOFT_DAMAGE: u16 = 431;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// What `stock` puts into its chest or barrel, as slots and their stacks:
/// the table of section 14 of the design. The slots are filled from 0 on,
/// but for the worn Elytras.
///
/// `Chart` gives nothing here: that chest is rolled, out of the table
/// `SHIP_CHART_CHEST`.
///
/// # Panics
///
/// When `stock` is that of a lectern, which has no slots.
pub(crate) fn fixed_stock(
  stock: ShipStock,
  c: &Content,
) -> Vec<(usize, ItemStack)> {
  let block = ItemKind::Block;
  let meal = ItemKind::Food;
  let iron = |tool: ToolKind| ItemKind::Tool(tool, ToolMaterial::Iron);
  let list: Vec<(ItemKind, u8)> = match stock {
    ShipStock::Fruit => vec![(meal(FoodKind::ChorusFruit), 64); FRUIT_SLOTS],
    ShipStock::WornWings => return worn_wings(c),
    ShipStock::Chart => Vec::new(),
    ShipStock::Master => vec![
      (ItemKind::FireworkRocket(1), 16),
      (block(BlockKind::Candle), 4),
      (meal(FoodKind::GoldenCarrot), 3),
    ],
    ShipStock::SailLocker => vec![
      (block(BlockKind::Wool(DyeColor::LightGray)), 16),
      (ItemKind::String, 12),
      (ItemKind::Leather, 6),
    ],
    ShipStock::Letters => vec![
      (ItemKind::Paper, 12),
      (ItemKind::Feather, 4),
      (ItemKind::InkSac, 3),
    ],
    ShipStock::Cook => vec![
      (meal(FoodKind::Cookie), 8),
      (meal(FoodKind::Apple), 5),
      (meal(FoodKind::Bread), 3),
    ],
    ShipStock::GalleyBread => vec![
      (meal(FoodKind::Bread), 12),
      (meal(FoodKind::BakedPotato), 8),
    ],
    ShipStock::GalleyCarrot => vec![(meal(FoodKind::GoldenCarrot), 6)],
    ShipStock::Stores => vec![
      (block(BlockKind::EndRod), 12),
      (block(BlockKind::Candle), 8),
    ],
    ShipStock::HoldPearls => {
      vec![(ItemKind::EnderPearl, 4), (ItemKind::GoldIngot, 7)]
    }
    ShipStock::HoldDiamonds => vec![
      (ItemKind::Diamond, 3),
      (ItemKind::IronIngot, 11),
      (ItemKind::Saddle, 1),
    ],
    ShipStock::GardenFull => vec![(meal(FoodKind::ChorusFruit), 40)],
    ShipStock::GardenHalf => vec![
      (meal(FoodKind::ChorusFruit), 23),
      (block(BlockKind::ChorusFlower), 3),
    ],
    ShipStock::HouseFood => vec![
      (meal(FoodKind::Bread), 16),
      (meal(FoodKind::CookedBeef), 12),
      (meal(FoodKind::BakedPotato), 8),
      (meal(FoodKind::GoldenCarrot), 6),
      (meal(FoodKind::Apple), 4),
    ],
    ShipStock::HouseGear => vec![
      (iron(ToolKind::Pickaxe), 1),
      (iron(ToolKind::Axe), 1),
      (iron(ToolKind::Shovel), 1),
      (ItemKind::Shield, 1),
      (ItemKind::Bow, 1),
      (ItemKind::Arrow, 32),
      (ItemKind::FireworkRocket(1), 16),
      (ItemKind::EnderPearl, 4),
    ],
    // The town at the harbour and the stage of the dragon: the table of
    // docs/dragon_design.md, 9.2 (APPROX, R642).
    ShipStock::LoftChest => vec![
      (block(BlockKind::Wool(DyeColor::LightGray)), 16),
      (ItemKind::String, 12),
      (ItemKind::Elytra, 1),
    ],
    ShipStock::CottageChest => vec![
      (meal(FoodKind::Cookie), 8),
      (meal(FoodKind::Apple), 3),
      (block(BlockKind::Carpet(DyeColor::LightBlue)), 2),
    ],
    ShipStock::UnclaimedGold => vec![
      (ItemKind::Paper, 6),
      (ItemKind::GoldIngot, 3),
      (ItemKind::EnderPearl, 2),
    ],
    ShipStock::UnclaimedBread => {
      vec![(meal(FoodKind::Bread), 4), (ItemKind::Saddle, 1)]
    }
    ShipStock::KeeperBarrel => vec![
      (block(BlockKind::Candle), 12),
      (meal(FoodKind::GoldenCarrot), 2),
    ],
    ShipStock::OilLeft | ShipStock::OilRight | ShipStock::Quiver => {
      vec![(ItemKind::Arrow, 32)]
    }
    ShipStock::ShipBook
    | ShipStock::HousePoem
    | ShipStock::HouseBathBook
    | ShipStock::HouseBare
    | ShipStock::AetherBook
    | ShipStock::HarbourLog
    | ShipStock::Tally
    | ShipStock::HouseRule => {
      panic!("{stock:?} is the stock of a lectern, which has no slots")
    }
  };
  list
    .into_iter()
    .map(|(kind, count)| {
      let mut stack = ItemStack::of(kind, count, c);
      // Only the loft has wings among other things, and they are worn out.
      if kind == ItemKind::Elytra {
        stack.damage = LOFT_DAMAGE;
      }
      stack
    })
    .enumerate()
    .collect()
}

/// The worn Elytras of the chest on the right of the loom.
fn worn_wings(c: &Content) -> Vec<(usize, ItemStack)> {
  (FIRST_WORN_SLOT..)
    .zip(WORN)
    .map(|(slot, damage)| {
      let mut wings = ItemStack::of(ItemKind::Elytra, 1, c);
      wings.damage = damage;
      (slot, wings)
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::DecodeContext;
  use haiku_core::{BinReader, BinWriter};

  use super::*;

  /// Every stock of a chest or a barrel.
  const WITH_SLOTS: [ShipStock; 24] = [
    ShipStock::Fruit,
    ShipStock::WornWings,
    ShipStock::Master,
    ShipStock::Chart,
    ShipStock::SailLocker,
    ShipStock::Letters,
    ShipStock::Cook,
    ShipStock::GalleyBread,
    ShipStock::GalleyCarrot,
    ShipStock::Stores,
    ShipStock::HoldPearls,
    ShipStock::HoldDiamonds,
    ShipStock::GardenFull,
    ShipStock::GardenHalf,
    ShipStock::HouseFood,
    ShipStock::HouseGear,
    ShipStock::LoftChest,
    ShipStock::CottageChest,
    ShipStock::UnclaimedGold,
    ShipStock::UnclaimedBread,
    ShipStock::KeeperBarrel,
    ShipStock::OilLeft,
    ShipStock::OilRight,
    ShipStock::Quiver,
  ];

  /// The names and the counts of the stacks of `stock`, slot by slot.
  fn names(stock: ShipStock) -> Vec<(String, u8)> {
    let c = Content::get();
    fixed_stock(stock, c)
      .into_iter()
      .map(|(_, stack)| (stack.def(c).name.to_string(), stack.count))
      .collect()
  }

  #[test]
  fn r600_every_stock_fits_a_chest() {
    let c = Content::get();
    for stock in WITH_SLOTS {
      let list = fixed_stock(stock, c);
      // Only the chest beside the map is rolled.
      let rolled = stock == ShipStock::Chart;
      assert_eq!(list.is_empty(), rolled, "{stock:?}");
      let mut slots: Vec<usize> = list.iter().map(|(at, _)| *at).collect();
      assert!(slots.iter().all(|&at| at < 27), "{stock:?}: {slots:?}");
      slots.dedup();
      assert_eq!(slots.len(), list.len(), "{stock:?} fills a slot twice");
      for (at, stack) in list {
        let most = stack.max_stack(c);
        assert!((1..=most).contains(&stack.count), "{stock:?} slot {at}");
      }
    }
  }

  #[test]
  fn r600_the_fruit_of_the_loom_fills_its_chest() {
    let fruit = names(ShipStock::Fruit);
    assert_eq!(fruit, vec![("chorus_fruit".to_string(), 64); 27]);
  }

  #[test]
  fn r600_the_five_elytras_are_worn_out_or_nearly_and_never_broken() {
    let c = Content::get();
    let wings = fixed_stock(ShipStock::WornWings, c);
    let slots: Vec<usize> = wings.iter().map(|(at, _)| *at).collect();
    assert_eq!(slots, [11, 12, 13, 14, 15]);
    let damage: Vec<u16> = wings.iter().map(|(_, w)| w.damage).collect();
    assert_eq!(damage, [431, 431, 428, 431, 420]);
    for (at, stack) in wings {
      assert_eq!(stack.def(c).kind, ItemKind::Elytra, "slot {at}");
      assert_eq!(stack.def(c).max_damage, 432, "432 would be broken");
      assert_eq!(stack.is_worn_out(c), stack.damage == 431, "slot {at}");
      // They come out of the save as they went in.
      let slot = Some(stack);
      let mut w = BinWriter::new();
      ItemStack::encode_slot(&slot, &mut w, c);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(c);
      let back = ItemStack::decode_slot(&mut r, &mut ctx);
      assert_eq!(back, Ok(slot), "slot {at}");
    }
  }

  #[test]
  fn r600_no_stock_holds_a_whole_elytra_or_a_way_to_mend_one() {
    let c = Content::get();
    for stock in WITH_SLOTS {
      for (at, stack) in fixed_stock(stock, c) {
        let kind = stack.def(c).kind;
        let whole = kind == ItemKind::Elytra && stack.damage < 420;
        assert!(!whole, "{stock:?} slot {at} flies");
        assert_ne!(kind, ItemKind::PhantomMembrane, "{stock:?} mends");
      }
    }
  }

  #[test]
  fn r600_the_stocks_are_those_of_the_design() {
    let of = |list: &[(&str, u8)]| -> Vec<(String, u8)> {
      list.iter().map(|&(name, n)| (name.to_string(), n)).collect()
    };
    let master =
      of(&[("firework_rocket", 16), ("candle", 4), ("golden_carrot", 3)]);
    assert_eq!(names(ShipStock::Master), master);
    let sails =
      of(&[("light_gray_wool", 16), ("string", 12), ("leather", 6)]);
    assert_eq!(names(ShipStock::SailLocker), sails);
    let hold = of(&[("diamond", 3), ("iron_ingot", 11), ("saddle", 1)]);
    assert_eq!(names(ShipStock::HoldDiamonds), hold);
    let half = of(&[("chorus_fruit", 23), ("chorus_flower", 3)]);
    assert_eq!(names(ShipStock::GardenHalf), half);
    let gear = of(&[
      ("iron_pickaxe", 1),
      ("iron_axe", 1),
      ("iron_shovel", 1),
      ("shield", 1),
      ("bow", 1),
      ("arrow", 32),
      ("firework_rocket", 16),
      ("ender_pearl", 4),
    ]);
    assert_eq!(names(ShipStock::HouseGear), gear);
  }

  #[test]
  fn r642_the_stocks_of_the_town_and_the_stage_are_those_of_the_design() {
    let of = |list: &[(&str, u8)]| -> Vec<(String, u8)> {
      list.iter().map(|&(name, n)| (name.to_string(), n)).collect()
    };
    for (stock, want) in [
      (
        ShipStock::LoftChest,
        of(&[("light_gray_wool", 16), ("string", 12), ("elytra", 1)]),
      ),
      (
        ShipStock::CottageChest,
        of(&[("cookie", 8), ("apple", 3), ("light_blue_carpet", 2)]),
      ),
      (
        ShipStock::UnclaimedGold,
        of(&[("paper", 6), ("gold_ingot", 3), ("ender_pearl", 2)]),
      ),
      (ShipStock::UnclaimedBread, of(&[("bread", 4), ("saddle", 1)])),
      (
        ShipStock::KeeperBarrel,
        of(&[("candle", 12), ("golden_carrot", 2)]),
      ),
      (ShipStock::OilLeft, of(&[("arrow", 32)])),
      (ShipStock::OilRight, of(&[("arrow", 32)])),
      (ShipStock::Quiver, of(&[("arrow", 32)])),
    ] {
      assert_eq!(names(stock), want, "{stock:?}");
    }
    let c = Content::get();
    let (_, wings) = &fixed_stock(ShipStock::LoftChest, c)[2];
    assert!(wings.is_worn_out(c), "they carry nobody");
  }

  #[test]
  #[should_panic(expected = "is the stock of a lectern")]
  fn r600_a_lectern_has_no_slots_to_fill() {
    fixed_stock(ShipStock::ShipBook, Content::get());
  }
}
