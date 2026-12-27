//! ArmorTrim: the pattern and material an armour piece carries (Spec 6.7;
//! R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, TrimMaterial, TrimPattern};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A trim: a pattern plus a material, applied on a smithing table and
/// carried by the item (elytra spec, Armor trims; description 6.7.1,
/// L2615; R566). A trim changes the look only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArmorTrim {
  /// The pattern, from the smithing template.
  pub pattern: TrimPattern,
  /// The material, from the item in the addition slot.
  pub material: TrimMaterial,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmorTrim {
  /// Whether an item of `kind` accepts a trim: every helmet, chestplate,
  /// leggings and boots of every armour material (description 6.7.1,
  /// L2616), and the Elytra, which the elytra spec adds ("Addition: trims
  /// on elytra"). A creature's head is worn but is no armour, so it takes
  /// none.
  pub fn fits(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Armor(..) | ItemKind::Elytra)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ArmorMaterial, ArmorPiece, HeadKind, ToolKind, ToolMaterial};

  #[test]
  fn r566_every_armour_piece_and_the_elytra_take_a_trim() {
    for material in ArmorMaterial::ALL {
      for piece in ArmorPiece::ALL {
        if material.has_piece(piece) {
          let kind = ItemKind::Armor(piece, material);
          assert!(ArmorTrim::fits(kind), "{kind:?}");
        }
      }
    }
    assert!(ArmorTrim::fits(ItemKind::Elytra), "the addition");
  }

  #[test]
  fn r566_tools_heads_and_plain_items_take_no_trim() {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);
    assert!(!ArmorTrim::fits(sword));
    assert!(!ArmorTrim::fits(ItemKind::Head(HeadKind::Zombie)));
    assert!(!ArmorTrim::fits(ItemKind::Shield));
    assert!(!ArmorTrim::fits(ItemKind::Stick));
  }

  #[test]
  fn r566_two_trims_are_equal_only_with_both_parts_equal() {
    let a = ArmorTrim {
      pattern: TrimPattern::Coast,
      material: TrimMaterial::Gold,
    };
    let same = ArmorTrim {
      pattern: TrimPattern::Coast,
      material: TrimMaterial::Gold,
    };
    let other_pattern = ArmorTrim {
      pattern: TrimPattern::Dune,
      ..a
    };
    let other_material = ArmorTrim {
      material: TrimMaterial::Iron,
      ..a
    };
    assert_eq!(a, same);
    assert_ne!(a, other_pattern);
    assert_ne!(a, other_material);
  }
}
