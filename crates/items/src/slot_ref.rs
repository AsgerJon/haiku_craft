//! SlotRef: the address of one slot in a menu.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One slot of an open menu (Spec 12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlotRef {
  /// A `PlayerInventory` slot: 0 to 35 in every menu but the Item
  /// Selection screen, which has 0 to 8 only (R561); 36 to 41 (armor,
  /// off-hand, and the slot of the Super Ender Pearl, R694) in the
  /// inventory menu only.
  Player(usize),
  /// A crafting grid cell, row-major from the top left.
  Grid(usize),
  /// The crafting output; take only.
  GridResult,
  /// The stonecutter input: one item whose conversions are offered.
  StonecutterInput,
  /// The stonecutter output: one use of the chosen conversion; take
  /// only (Spec 7.3, L5531).
  StonecutterOutput,
  /// The enchanting table's item slot: one enchantable item, not a
  /// stack (Spec 7.9.2). Not an output.
  EnchantItem,
  /// The enchanting table's Lapis Lazuli slot: Lapis only (Spec 7.9.3).
  EnchantLapis,
  /// A chest slot.
  Container {
    /// Index into `Menu::targets`; 0 is the top chest. The chest of a
    /// boat is 0 too, with no target behind it (R568).
    target: usize,
    /// Slot of that chest, 0 to 26.
    index: usize,
  },
  /// The anvil's left input: the item worked on (Spec 7.7; R401).
  AnvilLeft,
  /// The anvil's right input: the material, the sacrifice, or an
  /// enchanted book (Spec 7.7; R401).
  AnvilRight,
  /// The anvil's result; take only (Spec 7.7; R401).
  AnvilResult,
  /// The smithing table's template slot (Spec 7.5; R401). It takes the
  /// netherite upgrade template and the trim templates (R566).
  SmithTemplate,
  /// The smithing table's base slot: the item upgraded (Spec 7.5; R401).
  SmithBase,
  /// The smithing table's addition slot: the Netherite Ingot (Spec 7.5;
  /// R401) or another trim material (R566).
  SmithAddition,
  /// The smithing table's result; take only (Spec 7.5; R401).
  SmithResult,
  /// The furnace input slot.
  FurnaceInput,
  /// The furnace fuel slot; fuel items only.
  FurnaceFuel,
  /// The furnace output slot; take only.
  FurnaceOutput,
  /// One bottle slot of a brewing stand, 0 to 2 (Spec 7.6.1; R402). It
  /// takes a potion.
  BrewBottle(usize),
  /// The brewing stand's ingredient slot: one reagent (Spec 7.6.1; R402).
  BrewIngredient,
  /// The brewing stand's fuel slot: Blaze Powder only (Spec 7.6.1; R402).
  BrewFuel,
  /// The grindstone's top input: an item to combine or disenchant (Spec
  /// 7.8, L5527; R403).
  GrindTop,
  /// The grindstone's bottom input (Spec 7.8, L5527; R403).
  GrindBottom,
  /// The grindstone's result; take only (Spec 7.8; R403).
  GrindResult,
  /// The cartography table's map input: one filled map (Spec L5530,
  /// L2867; R403).
  CartMap,
  /// The cartography table's other input: blank maps, or paper (Spec
  /// L5530; R403).
  CartOther,
  /// The cartography table's result; take only (Spec L5530; R403).
  CartResult,
  /// The Wing Loom's fruit slot: Chorus Fruit only (the End ship design,
  /// 7.6; R601).
  LoomFruit,
  /// The Wing Loom's wings slot; take only (R601).
  LoomWings,
  /// The Loom's banner slot (L5529; R652).
  WeaveBanner,
  /// The Loom's dye slot (L5529; R652).
  WeaveDye,
  /// The Loom's slot for a banner pattern item (L5529; R652).
  WeavePattern,
  /// The Loom's result; take only (R652).
  WeaveResult,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
