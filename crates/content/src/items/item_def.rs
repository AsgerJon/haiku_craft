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

impl ItemDef {
  /// The armour slot this item is worn in, or None when it is not worn.
  ///
  /// A piece of armour goes in its own slot. A creature's head goes in
  /// the head slot, the helmet's, and gives no armour (four-creatures
  /// spec 3.2; R530). Elytra go in the chest slot (L2587; R558).
  pub fn worn_piece(&self) -> Option<ArmorPiece> {
    match (self.armor, self.kind) {
      (Some((piece, _)), _) => Some(piece),
      (None, ItemKind::Head(_)) => Some(ArmorPiece::Helmet),
      (None, ItemKind::Elytra) => Some(ArmorPiece::Chestplate),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use crate::{
    ArmorMaterial, ArmorPiece, Content, HeadKind, ItemKind, ToolKind,
    ToolMaterial,
  };

  #[test]
  fn r530_a_head_is_worn_as_a_helmet_and_gives_no_armour() {
    let content = Content::get();
    for head in HeadKind::ALL {
      let def = content.items.def(content.items.id(ItemKind::Head(head)));
      assert_eq!(def.worn_piece(), Some(ArmorPiece::Helmet), "{head:?}");
      assert!(def.armor.is_none(), "{head:?} gives no armour points");
      assert_eq!(def.max_damage, 0, "{head:?} does not wear");
    }
  }

  #[test]
  fn r530_armour_goes_in_its_own_slot_and_a_tool_is_not_worn() {
    let content = Content::get();
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let boots = content.items.def(content.items.id(boots));
    let sword = content.items.def(content.items.id(sword));
    assert_eq!(boots.worn_piece(), Some(ArmorPiece::Boots));
    assert_eq!(sword.worn_piece(), None);
  }
}
