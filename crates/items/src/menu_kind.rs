//! MenuKind: which container screen is open.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::CookingStation;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The v1 container screens (Spec 12.4 (L5518-L5521)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuKind {
  /// The player inventory: armor, off-hand, the slot of the Super Ender
  /// Pearl (R694), 2 by 2 grid (E).
  Inventory,
  /// The Crafting Table's 3 by 3 grid ("Crafting").
  Crafting,
  /// The Stonecutter: a block station screen, like the Crafting Table
  /// (Spec 7.3, L5531).
  Stonecutter,
  /// The Enchanting Table: an item slot, a Lapis Lazuli slot, and three
  /// offers, titled "Enchant" (Spec 7.9, L5525).
  EnchantingTable,
  /// A Furnace, Blast Furnace, or Smoker.
  Furnace(CookingStation),
  /// A Brewing Stand: three bottles, an ingredient, and a fuel slot,
  /// titled "Brewing Stand" (Spec 7.6.1, L5516; R402).
  BrewingStand,
  /// A chest (3 rows) or large chest (6 rows).
  Chest {
    /// Rows of nine slots.
    rows: u8,
  },
  /// A barrel: 3 rows of nine slots, titled "Barrel" (R223).
  Barrel,
  /// A shulker box: 3 rows of nine slots, titled "Shulker Box", laid out
  /// as the barrel's (R237).
  ShulkerBox,
  /// A provision chest of a staging hall: 3 rows of nine slots, titled
  /// "Provisions", laid out as the barrel's (design 10.2; R535).
  Provisions,
  /// A Dispenser: a 3 by 3 grid of nine slots, titled "Dispenser" (Spec
  /// 5.10, L5522; R307). The grid is laid out as the crafting grid's.
  Dispenser,
  /// A Dropper: a 3 by 3 grid of nine slots, titled "Dropper" (Spec 5.10,
  /// L5522; R307).
  Dropper,
  /// A Crafter: a 3 by 3 grid of nine ingredient slots, titled "Crafter"
  /// (Spec 5.8.11, L5523; R307). Its disabled slots are a gap.
  Crafter,
  /// A Grindstone: two inputs and a result, titled "Repair & Disenchant"
  /// (Spec 7.8, L5527; R403).
  Grindstone,
  /// A Cartography Table: a map, another input, and a result, titled
  /// "Cartography Table" from the block name (Spec L5516, L5530; R403).
  CartographyTable,
  /// A Hopper: one row of five slots, titled "Item Hopper" (Spec 5.11,
  /// L5522; R308).
  Hopper,
  /// An Anvil: two inputs, a result, and a name, titled "Repair & Name"
  /// (Spec 7.7, L5526; R401). It is worn by its uses at its block.
  Anvil,
  /// A Smithing Table: a template, a base, and an addition, with a
  /// result, titled "Upgrade Gear" (Spec 7.5, L5528; R401).
  SmithingTable,
  /// A villager's trading screen: one button per offer and the player's
  /// inventory, titled "(profession) - (level name)" (Spec 7.11.5,
  /// 12.4.1, L5539). The offers are the villager's, not slots.
  Trading,
  /// The Item Selection screen of Creative mode (Spec 12.4.2, L5545,
  /// L5546; R561). The catalogue above the hotbar is not made of slots:
  /// the game lists it and takes from it with
  /// `ClickAction::CreativeTake`. The only slots are the nine of the
  /// hotbar.
  Creative,
  /// A Wing Loom: a fruit slot and a wings slot, titled "Wing Loom" (the
  /// End ship design, 7.6; R601).
  WingLoom,
  /// A Loom: a banner, a dye and a pattern item, a grid of patterns, and a
  /// result, titled "Loom" from the block name (L5529; R652).
  Loom,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
