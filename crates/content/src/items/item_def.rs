//! ItemDef: one registered item.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, FoodDef, ItemKind, ItemUse, Rarity,
  ToolDef,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An item as the registry holds it (architecture 3.2).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemDef {
  /// The item.
  pub kind: ItemKind,
  /// Snake_case name used on disk and in commands.
  pub name: &'static str,
  /// English display name.
  pub display_name: &'static str,
  /// Stack size: 64, 16, or 1 (Spec 6.1.2).
  pub max_stack: u8,
  /// Durability, 0 for none (Spec 6.1.2).
  pub max_damage: u16,
  /// Tooltip rank (Spec 6.1.3).
  pub rarity: Rarity,
  /// Dropped item survives fire (Spec 6.1.5).
  pub fire_resistant: bool,
  /// The block the item places, if any.
  pub places: Option<BlockKind>,
  /// Furnace burn time in ticks, 0 when not fuel (Spec 7.4.2).
  pub fuel_ticks: u32,
  /// What crafting leaves in the grid (Spec 6.1.7).
  pub craft_remainder: Option<ItemKind>,
  /// Food values, for `ItemKind::Food`.
  pub food: Option<FoodDef>,
  /// Tool values, for `ItemKind::Tool`.
  pub tool: Option<ToolDef>,
  /// Piece and material, for `ItemKind::Armor`.
  pub armor: Option<(ArmorPiece, ArmorMaterial)>,
  /// The use action.
  pub use_kind: ItemUse,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
