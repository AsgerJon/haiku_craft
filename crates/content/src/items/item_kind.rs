//! ItemKind: code-facing name of an item (Spec 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, FoodKind, MobKind,
  SeedKind, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plain items, in catalog file order.
const PLAIN: [ItemKind; 46] = [
  ItemKind::Stick,
  ItemKind::Coal,
  ItemKind::Charcoal,
  ItemKind::RawIron,
  ItemKind::RawCopper,
  ItemKind::RawGold,
  ItemKind::IronIngot,
  ItemKind::CopperIngot,
  ItemKind::GoldIngot,
  ItemKind::IronNugget,
  ItemKind::GoldNugget,
  ItemKind::CopperNugget,
  ItemKind::Diamond,
  ItemKind::Emerald,
  ItemKind::LapisLazuli,
  ItemKind::Redstone,
  ItemKind::Flint,
  ItemKind::Feather,
  ItemKind::String,
  ItemKind::Leather,
  ItemKind::Bone,
  ItemKind::BoneMeal,
  ItemKind::Gunpowder,
  ItemKind::Wheat,
  ItemKind::Sugar,
  ItemKind::Paper,
  ItemKind::Book,
  ItemKind::Bowl,
  ItemKind::Snowball,
  ItemKind::ClayBall,
  ItemKind::Brick,
  ItemKind::Egg,
  ItemKind::GlassBottle,
  ItemKind::NetheriteIngot,
  ItemKind::NetheriteScrap,
  ItemKind::TurtleScute,
  ItemKind::CocoaBeans,
  ItemKind::Bucket,
  ItemKind::WaterBucket,
  ItemKind::LavaBucket,
  ItemKind::MilkBucket,
  ItemKind::PowderSnowBucket,
  ItemKind::TotemOfUndying,
  ItemKind::Shears,
  ItemKind::FlintAndSteel,
  ItemKind::Arrow,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every v1 item, with family parameters (architecture 4.2).
///
/// `Block` items come from block rows; every other kind has one row in
/// a catalog/items file. The comment above each group names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
  /// The item form of a block (block rows with an `item_stack`).
  Block(BlockKind),
  // catalog/items/tools.rs (6.2, 6.3)
  /// A material tool or sword.
  Tool(ToolKind, ToolMaterial),
  /// Shears (L2446).
  Shears,
  /// Flint and Steel (L2451).
  FlintAndSteel,
  // catalog/items/armor.rs (6.5)
  /// An armour piece; only `ArmorMaterial::has_piece` pairs exist.
  Armor(ArmorPiece, ArmorMaterial),
  // catalog/items/shield_and_bow.rs (6.4, 6.6)
  /// Bow (L2601).
  Bow,
  /// Arrow (L2604).
  Arrow,
  /// Shield (L2542).
  Shield,
  // catalog/items/food.rs (6.8.3)
  /// A food.
  Food(FoodKind),
  // catalog/items/materials.rs (6.11, 7.2, 7.4)
  /// A dye.
  Dye(DyeColor),
  /// Seeds.
  Seeds(SeedKind),
  /// Stick.
  Stick,
  /// Coal.
  Coal,
  /// Charcoal.
  Charcoal,
  /// Raw Iron.
  RawIron,
  /// Raw Copper.
  RawCopper,
  /// Raw Gold.
  RawGold,
  /// Iron Ingot.
  IronIngot,
  /// Copper Ingot.
  CopperIngot,
  /// Gold Ingot.
  GoldIngot,
  /// Iron Nugget.
  IronNugget,
  /// Gold Nugget.
  GoldNugget,
  /// Copper Nugget.
  CopperNugget,
  /// Diamond.
  Diamond,
  /// Emerald.
  Emerald,
  /// Lapis Lazuli.
  LapisLazuli,
  /// Redstone Dust.
  Redstone,
  /// Flint.
  Flint,
  /// Feather.
  Feather,
  /// String.
  String,
  /// Leather.
  Leather,
  /// Bone.
  Bone,
  /// Bone Meal.
  BoneMeal,
  /// Gunpowder.
  Gunpowder,
  /// Wheat.
  Wheat,
  /// Sugar.
  Sugar,
  /// Paper.
  Paper,
  /// Book.
  Book,
  /// Bowl.
  Bowl,
  /// Snowball.
  Snowball,
  /// Clay Ball.
  ClayBall,
  /// Brick.
  Brick,
  /// Egg.
  Egg,
  /// Glass Bottle.
  GlassBottle,
  /// Netherite Ingot, the Block of Netherite and netherite repair
  /// material (Spec 6.1.4 (L2381), 7.2.3 (L2856)).
  NetheriteIngot,
  /// Netherite Scrap, for the Netherite Ingot (Spec 6.1.4 (L2381),
  /// 7.2.3 (L2856)).
  NetheriteScrap,
  /// Turtle Scute, for the Turtle Shell (Spec 6.5.3 (L2569), 7.2.2
  /// (L2825)).
  TurtleScute,
  /// Cocoa Beans; they place Cocoa (Spec 4.4.7 (L1687), 7.2.3 (L2853)).
  CocoaBeans,
  // catalog/items/utility.rs (6.11, 8.2.10)
  /// Empty Bucket.
  Bucket,
  /// Water Bucket.
  WaterBucket,
  /// Lava Bucket.
  LavaBucket,
  /// Milk Bucket.
  MilkBucket,
  /// Powder Snow Bucket.
  PowderSnowBucket,
  /// Totem of Undying, the death protection item (Spec 10.2.4 (L4692)).
  TotemOfUndying,
  /// A spawn egg (Spec 8.2.10, R9).
  SpawnEgg(MobKind),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemKind {
  /// Every v1 item kind except `Block` items, in catalog file order.
  ///
  /// Block items follow from the block rows (`BlockDef::item_stack`).
  pub fn all_without_blocks() -> Vec<ItemKind> {
    let mut out = Vec::new();
    for kind in ToolKind::ALL {
      out.extend(ToolMaterial::ALL.map(|m| ItemKind::Tool(kind, m)));
    }
    for material in ArmorMaterial::ALL {
      for piece in ArmorPiece::ALL {
        if material.has_piece(piece) {
          out.push(ItemKind::Armor(piece, material));
        }
      }
    }
    out.extend([ItemKind::Bow, ItemKind::Shield]);
    out.extend(FoodKind::ALL.map(ItemKind::Food));
    out.extend(DyeColor::ALL.map(ItemKind::Dye));
    out.extend(SeedKind::ALL.map(ItemKind::Seeds));
    out.extend(PLAIN);
    out.extend(MobKind::ALL.map(ItemKind::SpawnEgg));
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn spec_6_5_3_there_are_29_armor_pieces() {
    let all = ItemKind::all_without_blocks();
    let armor = all
      .iter()
      .filter(|k| matches!(k, ItemKind::Armor(..)))
      .count();
    assert_eq!(armor, 29);
    let unique: HashSet<ItemKind> = all.iter().copied().collect();
    assert_eq!(unique.len(), all.len());
  }
}
