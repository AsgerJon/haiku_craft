//! Enchantability of items (Spec 6.1.4, 6.2.1, 6.5.3, 7.9.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fixed enchantability of the bow and the book (L2601, L2378).
const FIXED_ONE: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The enchantability of `kind`, or `None` when the kind has none.
///
/// Tools and swords take their material's value (L2405-L2411), and
/// armour takes its material's value (L2563-L2570). The bow and the book
/// are 1 (L2601, L2378). The shield, shears, and flint and steel have
/// none (L2378). The mace (15), crossbow (1), trident (1), and fishing
/// rod (1) (L2378), spears (the material's value, L2506), and the
/// armadillo armour (10, L3080) are not item kinds yet (gap, R330).
pub fn enchantability(kind: ItemKind) -> Option<u8> {
  match kind {
    ItemKind::Tool(_, material) => Some(material.enchantability()),
    ItemKind::Armor(_, material) => Some(material.enchantability()),
    ItemKind::Bow | ItemKind::Book => Some(FIXED_ONE),
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ArmorMaterial, ArmorPiece, ToolKind, ToolMaterial};

  #[test]
  fn r330_tools_and_swords_take_the_material_value() {
    // [L2405] to [L2411], the enchantability column of 6.2.1.
    let rows = [
      (ToolMaterial::Wood, 15),
      (ToolMaterial::Stone, 5),
      (ToolMaterial::Copper, 13),
      (ToolMaterial::Iron, 14),
      (ToolMaterial::Gold, 22),
      (ToolMaterial::Diamond, 10),
      (ToolMaterial::Netherite, 15),
    ];
    let tools = [
      ToolKind::Pickaxe,
      ToolKind::Axe,
      ToolKind::Shovel,
      ToolKind::Hoe,
      ToolKind::Sword,
    ];
    for (material, value) in rows {
      for tool in tools {
        let kind = ItemKind::Tool(tool, material);
        assert_eq!(enchantability(kind), Some(value), "{kind:?}");
      }
    }
  }

  #[test]
  fn r330_armour_takes_the_material_value() {
    // [L2563] to [L2570], the enchantability column of 6.5.3.
    let rows = [
      (ArmorMaterial::Leather, 15),
      (ArmorMaterial::Copper, 8),
      (ArmorMaterial::Chainmail, 12),
      (ArmorMaterial::Iron, 9),
      (ArmorMaterial::Golden, 25),
      (ArmorMaterial::Diamond, 10),
      (ArmorMaterial::TurtleShell, 9),
      (ArmorMaterial::Netherite, 15),
    ];
    for (material, value) in rows {
      for piece in ArmorPiece::ALL {
        if !material.has_piece(piece) {
          continue;
        }
        let kind = ItemKind::Armor(piece, material);
        assert_eq!(enchantability(kind), Some(value), "{kind:?}");
      }
    }
  }

  #[test]
  fn r330_bow_and_book_are_1_and_the_other_kinds_have_none() {
    // [L2601] bow, [L2378] book and the kinds with no value.
    assert_eq!(enchantability(ItemKind::Bow), Some(1));
    assert_eq!(enchantability(ItemKind::Book), Some(1));
    assert_eq!(enchantability(ItemKind::Shield), None);
    assert_eq!(enchantability(ItemKind::Shears), None);
    assert_eq!(enchantability(ItemKind::FlintAndSteel), None);
    assert_eq!(enchantability(ItemKind::Stick), None);
  }
}
