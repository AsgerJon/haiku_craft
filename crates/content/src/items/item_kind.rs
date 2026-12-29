//! ItemKind: code-facing name of an item (Spec 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, FoodKind, HeadKind,
  MobKind, SeedKind, ToolKind, ToolMaterial, WoodType,
};
use crate::{PatternItem, TrimPattern};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plain items, in catalog file order (89 with the Saddle of R433,
/// the Netherite Upgrade Smithing Template of R401, the three potion items
/// of R402, the Empty Map and Filled Map of R403, and the Ender Compass of
/// R528, and the Tipped Arrow of R547; 91 with the Ship Book of R600).
const PLAIN: [ItemKind; 91] = [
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
  ItemKind::EmptyMap,
  ItemKind::FilledMap,
  ItemKind::Book,
  ItemKind::EnchantedBook,
  ItemKind::Bowl,
  ItemKind::Snowball,
  ItemKind::ClayBall,
  ItemKind::Brick,
  ItemKind::Egg,
  ItemKind::GlassBottle,
  ItemKind::NetheriteIngot,
  ItemKind::NetheriteScrap,
  ItemKind::NetheriteUpgradeSmithingTemplate,
  ItemKind::TurtleScute,
  ItemKind::CocoaBeans,
  ItemKind::BlazePowder,
  ItemKind::EnderPearl,
  ItemKind::EyeOfEnder,
  ItemKind::GhastTear,
  ItemKind::MagmaCream,
  ItemKind::NetherStar,
  ItemKind::FermentedSpiderEye,
  ItemKind::GlisteringMelonSlice,
  ItemKind::GlowstoneDust,
  ItemKind::Honeycomb,
  ItemKind::InkSac,
  ItemKind::GlowInkSac,
  ItemKind::NautilusShell,
  ItemKind::HeartOfTheSea,
  ItemKind::PrismarineShard,
  ItemKind::PrismarineCrystals,
  ItemKind::RabbitHide,
  ItemKind::RabbitFoot,
  ItemKind::ShulkerShell,
  ItemKind::SlimeBall,
  ItemKind::EchoShard,
  ItemKind::AmethystShard,
  ItemKind::PhantomMembrane,
  ItemKind::Bucket,
  ItemKind::WaterBucket,
  ItemKind::LavaBucket,
  ItemKind::MilkBucket,
  ItemKind::PowderSnowBucket,
  ItemKind::TotemOfUndying,
  ItemKind::Saddle,
  ItemKind::Shears,
  ItemKind::FlintAndSteel,
  ItemKind::Arrow,
  ItemKind::NetherQuartz,
  ItemKind::NetherWart,
  ItemKind::BreezeRod,
  ItemKind::BlueEgg,
  ItemKind::BrownEgg,
  ItemKind::DragonBreath,
  ItemKind::DiscFragment,
  ItemKind::BlazeRod,
  ItemKind::FireCharge,
  ItemKind::WindCharge,
  ItemKind::ExperienceBottle,
  ItemKind::Potion,
  ItemKind::SplashPotion,
  ItemKind::LingeringPotion,
  ItemKind::EnderCompass,
  ItemKind::TippedArrow,
  ItemKind::ShipBook,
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
  /// Empty Map: a blank map that a Cartography Table copies (Spec 6.11,
  /// L2774, L2867; R403). Its stack is the default (APPROX).
  EmptyMap,
  /// Filled Map: a map that a Cartography Table copies (Spec 6.11,
  /// L2774, L2867; R403). It keeps no scale or lock (gaps of R403).
  FilledMap,
  /// Book.
  Book,
  /// Enchanted Book, a book that holds enchantments (Spec 6.1.2
  /// (L2367), 6.1.3 (L2374); R331). Its stack is 1.
  EnchantedBook,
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
  // catalog/items/materials.rs (R197): plain materials with pack sprites.
  /// Blaze Powder.
  BlazePowder,
  /// Ender Pearl.
  EnderPearl,
  /// Eye of Ender.
  EyeOfEnder,
  /// Ghast Tear.
  GhastTear,
  /// Magma Cream.
  MagmaCream,
  /// Nether Star.
  NetherStar,
  /// Fermented Spider Eye.
  FermentedSpiderEye,
  /// Glistering Melon Slice.
  GlisteringMelonSlice,
  /// Glowstone Dust.
  GlowstoneDust,
  /// Honeycomb.
  Honeycomb,
  /// Ink Sac.
  InkSac,
  /// Glow Ink Sac.
  GlowInkSac,
  /// Nautilus Shell.
  NautilusShell,
  /// Heart of the Sea.
  HeartOfTheSea,
  /// Prismarine Shard.
  PrismarineShard,
  /// Prismarine Crystals.
  PrismarineCrystals,
  /// Rabbit Hide.
  RabbitHide,
  /// Rabbit Foot.
  RabbitFoot,
  /// Shulker Shell.
  ShulkerShell,
  /// Slime Ball.
  SlimeBall,
  /// Echo Shard.
  EchoShard,
  /// Amethyst Shard.
  AmethystShard,
  /// Phantom Membrane.
  PhantomMembrane,
  /// Glass Bottle.
  GlassBottle,
  /// Netherite Ingot, the Block of Netherite and netherite repair
  /// material (Spec 6.1.4 (L2381), 7.2.3 (L2856)).
  NetheriteIngot,
  /// Netherite Scrap, for the Netherite Ingot (Spec 6.1.4 (L2381),
  /// 7.2.3 (L2856)).
  NetheriteScrap,
  /// Netherite Upgrade Smithing Template: the template of the netherite
  /// upgrade, which turns diamond gear into netherite gear (Spec 6.7.3
  /// (L2627, Uncommon), 7.5 (L2947)). Its duplication recipe and its
  /// loot sources are gaps (R401).
  NetheriteUpgradeSmithingTemplate,
  /// Turtle Scute, for the Turtle Shell (Spec 6.5.3 (L2569), 7.2.2
  /// (L2825)).
  TurtleScute,
  /// Cocoa Beans; they place Cocoa (Spec 4.4.7 (L1687), 7.2.3 (L2853)).
  CocoaBeans,
  /// Nether Quartz, the drop of Nether Quartz Ore (Spec 4.4.4 (L1636)).
  /// It is smelted (L2932) and blasted (L2940) from that ore (R400), and
  /// it is the item of the Quartz trim material (L2620; R566).
  NetherQuartz,
  /// Nether Wart, the item that places the Nether Wart plant on Soul Sand
  /// (Spec 4.4.7 (L1687, L1793)). Its drop is 2 to 4 from the plant. The
  /// brewing use (L2963, 7.6) is a gap (R256).
  NetherWart,
  // catalog/items/materials.rs (R257): plain items with no use of their own.
  /// Breeze Rod, the Wind Charge and Mace material (Spec 6.3.6 (L2525),
  /// 7.2.3 (L2853)). The breeze mob that drops it is a gap (R257).
  BreezeRod,
  /// Blue Egg, an Egg of the chicken variant (Spec 6.1.2 (L2366)). The
  /// chicken variants are outside v1, so no mob drops it (R257).
  BlueEgg,
  /// Brown Egg, an Egg of the chicken variant (Spec 6.1.2 (L2366)). The
  /// chicken variants are outside v1, so no mob drops it (R257).
  BrownEgg,
  /// Dragon Breath, which leaves a Glass Bottle in crafting (Spec 6.1.7
  /// (L2389)). Its brewing use (L2968) is built in R402.
  DragonBreath,
  /// Disc Fragment, the Music Disc 5 material (Spec 6.9.1 (L2732),
  /// 7.2.3 (L2853)). Music Disc 5 is not built, so the disc is a gap.
  DiscFragment,
  /// Blaze Rod, a furnace fuel of 2400 ticks (Spec 6.1.9 (L2396),
  /// 7.4.2 (L2910)). Its recipes (L2853) are gaps (R257).
  BlazeRod,
  // catalog/items/materials.rs (R367): the throwables that were gaps.
  /// Fire Charge, thrown to set fire in front of a flammable block
  /// (L2610, L2011). Its recipe is a gap (R367).
  FireCharge,
  /// Wind Charge, thrown for a burst that presses switches and pushes
  /// entities (L2610, L2085). Its recipe is a gap.
  WindCharge,
  /// Experience Bottle, the Bottle o' Enchanting, thrown to release
  /// experience orbs on impact (Spec 6.6.4 (L2610), 8.10.6 (L3845)).
  ExperienceBottle,
  /// The Potion item: a drinkable bottle of a potion type, which the
  /// type carries on the stack (Spec 6.1.2 (L2367), 6.8.4 (L2696); R402).
  /// Stack 1.
  Potion,
  /// The Splash Potion item, thrown (Spec 10.12.1; R402). Stack 1.
  SplashPotion,
  /// The Lingering Potion item, which leaves a cloud (Spec 10.12.2;
  /// R402). Stack 1.
  LingeringPotion,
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
  /// Saddle, which equips a horse (Spec 6.11, L2590; R433).
  Saddle,
  /// Ender Compass (stronghold spec 4, 6.4; R528): the item the ritual
  /// makes, whose needle later points to a Gatehouse door. Stack 1. Here
  /// only the item exists, with no recipe and no needle.
  EnderCompass,
  /// The Tipped Arrow item: an arrow of a potion type, which the type
  /// carries on the stack (potion spec, Overview and Forms; R547). It
  /// stacks to 64, and a bow shoots it as it shoots an Arrow (R548).
  TippedArrow,
  /// The Ship Book, "To Steer Her" (end ship design 7.1; R600, APPROX):
  /// the book in the master's cabin of a great End ship, which belongs on
  /// the bare stand of the house. Stack 1. Its text and its use are R601.
  ShipBook,
  /// A spawn egg (Spec 8.2.10, R9).
  SpawnEgg(MobKind),
  /// The head of a hostile creature, worn in the head slot (four
  /// creatures spec 3.2, 6.5, 7.6, 8.5; R530). It gives no armour.
  Head(HeadKind),
  /// The boat of a tree wood, or the Bamboo Raft (Spec 8.10.4; R554).
  Boat(WoodType),
  /// Elytra, the wings worn in the chest slot (Spec 6.5.3 (L2587); R558).
  Elytra,
  /// Firework Rocket of a flight duration, 1 to 3: the gunpowder it was
  /// made with (Spec 7.2.3 (L2869); R558). The duration is part of the
  /// kind, as a stack holds no such value.
  FireworkRocket(u8),
  /// The boat of a tree wood with a chest in it, or the Bamboo Chest Raft
  /// (Spec 8.10.4 (L3828), 7.2.3 (L2834); R568).
  ChestBoat(WoodType),
  // catalog/items/trims.rs (6.7; R566)
  /// The smithing template of an armour trim pattern (Spec 6.7.3 (L2623);
  /// elytra spec, Armor trims; R566). With a trimmable base and a trim
  /// material it gives the base with that pattern on a smithing table.
  /// Where the templates are found, and their duplication (L2855), are
  /// gaps.
  TrimTemplate(TrimPattern),
  /// Resin Brick, the item of the Resin trim material (Spec 6.7.2
  /// (L2620), 7.4.3 (L2936); R566). Its smelting from a Resin Clump is a
  /// gap.
  ResinBrick,
  // catalog/items/patterns.rs (6.10.1; R652)
  /// The item that shows the Loom one of the ten patterns it does not know
  /// by itself (Spec 6.10.1 (L2742); R652). Stack 1 (L2367).
  BannerPattern(PatternItem),
  // catalog/items/super_pearl.rs (R693)
  /// The Super Ender Pearl (the owner, 28 December 2026; R693): a pearl
  /// that is thrown and never used up. One who comes into the End is given
  /// it, there is one for a player, and it cannot leave him. Stack 1.
  SuperEnderPearl,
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
    out.extend(HeadKind::ALL.map(ItemKind::Head));
    out.extend(WoodType::WITH_BOAT.map(ItemKind::Boat));
    out.push(ItemKind::Elytra);
    out.extend([1, 2, 3].map(ItemKind::FireworkRocket));
    out.extend(WoodType::WITH_BOAT.map(ItemKind::ChestBoat));
    out.extend(TrimPattern::ALL.map(ItemKind::TrimTemplate));
    out.push(ItemKind::ResinBrick);
    out.extend(PatternItem::ALL.map(ItemKind::BannerPattern));
    out.push(ItemKind::SuperEnderPearl);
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
  fn r256_nether_wart_is_listed_once_among_the_plain_items() {
    let all = ItemKind::all_without_blocks();
    let wart = all.iter().filter(|k| **k == ItemKind::NetherWart).count();
    assert_eq!(wart, 1, "one Nether Wart item (L1687)");
    assert_eq!(
      all.len(),
      299,
      "204 before R256, plus the Nether Wart and the six of R257, plus \
       the Enchanted Book of R331, plus the three throwables of R367, plus \
       the Netherite Upgrade Smithing Template of R401, plus the three \
       potion items of R402, plus the Empty Map and Filled Map of R403, \
       plus the Villager Spawn Egg of R430, and the Saddle and the Wolf, \
       Cat, and Horse Spawn Eggs of R433, the Rabbit Spawn Egg of R440, \
       the Fox Spawn Egg of R441, the Armadillo Spawn Egg of R442, the \
       Llama Spawn Egg of R444, and the Camel Spawn Egg of R445, less \
       the Spider Spawn Egg, which Cleanroom spec four hostile \
       creatures (section 1) removed, plus the Wither Skeleton Spawn \
       Egg of the four-creatures spec (section 8), plus the Ender \
       Compass of R528, plus the four heads of R530, plus the Vex Spawn Egg \
       of R540, plus the Tipped Arrow of R547, plus the eleven boats of \
       R554, plus the Elytra and the three rockets of R558 (253), plus \
       the eleven boats with chests of R568 (264), plus the eighteen \
       trim templates and the Resin Brick of R566 (283), plus the \
       Iron Golem, Zombie Villager and Witch Spawn Eggs of R576 (286), \
       plus the Mooshroom Spawn Egg of R596 and the Ship Book of R600 \
       (288), plus the ten banner patterns of R652 (298), plus the \
       Super Ender Pearl of R693"
    );
  }

  #[test]
  fn r528_the_ender_compass_is_listed_once_among_the_plain_items() {
    let all = ItemKind::all_without_blocks();
    let count = all.iter().filter(|k| **k == ItemKind::EnderCompass).count();
    assert_eq!(count, 1, "one Ender Compass (stronghold spec 6.4)");
  }

  #[test]
  fn r600_the_ship_book_is_listed_once_among_the_plain_items() {
    let all = ItemKind::all_without_blocks();
    let count = all.iter().filter(|k| **k == ItemKind::ShipBook).count();
    assert_eq!(count, 1, "one Ship Book (end ship design 7.1)");
  }

  #[test]
  fn four_creatures_the_wither_skeleton_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::WitherSkeleton);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Wither Skeleton Spawn Egg (section 8)");
  }

  #[test]
  fn r441_the_fox_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Fox);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Fox Spawn Egg (L3462)");
  }

  #[test]
  fn r442_the_armadillo_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Armadillo);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Armadillo Spawn Egg (L3462)");
  }

  #[test]
  fn r440_the_rabbit_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Rabbit);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Rabbit Spawn Egg (L3462)");
  }

  #[test]
  fn r430_the_villager_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Villager);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Villager Spawn Egg (L3462)");
  }

  #[test]
  fn r433_the_saddle_is_listed_once_and_the_three_eggs_too() {
    let all = ItemKind::all_without_blocks();
    let saddles = all.iter().filter(|k| **k == ItemKind::Saddle).count();
    assert_eq!(saddles, 1, "one Saddle (L2590)");
    for kind in [MobKind::Wolf, MobKind::Cat, MobKind::Horse] {
      let egg = ItemKind::SpawnEgg(kind);
      let count = all.iter().filter(|k| **k == egg).count();
      assert_eq!(count, 1, "one {kind:?} Spawn Egg (L3462)");
    }
  }

  #[test]
  fn r444_the_llama_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Llama);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Llama Spawn Egg (L3462)");
  }

  #[test]
  fn r445_the_camel_spawn_egg_is_listed_once() {
    let all = ItemKind::all_without_blocks();
    let egg = ItemKind::SpawnEgg(MobKind::Camel);
    let count = all.iter().filter(|k| **k == egg).count();
    assert_eq!(count, 1, "one Camel Spawn Egg (L3462)");
  }

  #[test]
  fn r367_the_three_throwables_are_listed_once() {
    let all = ItemKind::all_without_blocks();
    let added = [
      ItemKind::FireCharge,
      ItemKind::WindCharge,
      ItemKind::ExperienceBottle,
    ];
    for kind in added {
      let count = all.iter().filter(|k| **k == kind).count();
      assert_eq!(count, 1, "{kind:?} is listed once (R367)");
    }
  }

  #[test]
  fn r331_the_enchanted_book_is_listed_once_after_the_book() {
    let all = ItemKind::all_without_blocks();
    let at = all.iter().position(|k| *k == ItemKind::Book);
    let enchanted = all.iter().position(|k| *k == ItemKind::EnchantedBook);
    assert_eq!(enchanted, at.map(|i| i + 1), "listed after the Book");
    let count = all
      .iter()
      .filter(|k| **k == ItemKind::EnchantedBook)
      .count();
    assert_eq!(count, 1, "one Enchanted Book item (R331)");
  }

  #[test]
  fn r257_the_six_plain_items_are_listed_once() {
    let all = ItemKind::all_without_blocks();
    let added = [
      ItemKind::BreezeRod,
      ItemKind::BlueEgg,
      ItemKind::BrownEgg,
      ItemKind::DragonBreath,
      ItemKind::DiscFragment,
      ItemKind::BlazeRod,
    ];
    for kind in added {
      let count = all.iter().filter(|k| **k == kind).count();
      assert_eq!(count, 1, "{kind:?} is listed once (R257)");
    }
  }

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

  #[test]
  fn r652_the_ten_banner_patterns_come_after_all_the_others() {
    let all = ItemKind::all_without_blocks();
    let patterns = PatternItem::ALL.map(ItemKind::BannerPattern);
    assert_eq!(all[288..298], patterns, "the older items keep their places");
    assert_eq!(all[287], ItemKind::ResinBrick);
  }

  #[test]
  fn r693_the_super_ender_pearl_is_the_last_item_and_listed_once() {
    let all = ItemKind::all_without_blocks();
    assert_eq!(all.last(), Some(&ItemKind::SuperEnderPearl));
    let count = all
      .iter()
      .filter(|k| **k == ItemKind::SuperEnderPearl)
      .count();
    assert_eq!(count, 1);
  }

  #[test]
  fn r566_the_18_templates_and_the_resin_brick_are_listed_once_each() {
    let all = ItemKind::all_without_blocks();
    for pattern in TrimPattern::ALL {
      let template = ItemKind::TrimTemplate(pattern);
      let count = all.iter().filter(|k| **k == template).count();
      assert_eq!(count, 1, "one template of {pattern:?} (L2623)");
    }
    let templates = all
      .iter()
      .filter(|k| matches!(k, ItemKind::TrimTemplate(_)))
      .count();
    assert_eq!(templates, 18, "elytra spec: 18 patterns");
    let resin = all.iter().filter(|k| **k == ItemKind::ResinBrick).count();
    assert_eq!(resin, 1, "one Resin Brick (L2620)");
  }
}
