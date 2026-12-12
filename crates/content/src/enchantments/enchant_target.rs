//! EnchantTarget: the item groups an enchantment applies to (Spec
//! 10.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArmorPiece, ItemKind, ToolKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An item group named by the enchantment tables (L4811, L4817-L4881).
///
/// Elytra, skulls and Carved Pumpkin, Compass, Spear, Mace, Trident,
/// Crossbow, and Fishing Rod match no item yet, because the v1 catalog
/// has no such kind (R330).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnchantTarget {
  /// Any armour piece ("armor", L4811).
  Armor,
  /// Helmets (L4822, L4823).
  Helmet,
  /// Leggings (L4828).
  Leggings,
  /// Boots (L4821, L4825 to L4827).
  Boots,
  /// Elytra (L4829).
  Elytra,
  /// Skulls and Carved Pumpkin (L4829, L4879).
  SkullOrPumpkin,
  /// Swords (L4839 to L4849).
  Sword,
  /// Spears (L4839 to L4850).
  Spear,
  /// Axes (L4839, L4852, L4853).
  Axe,
  /// Pickaxes (L4852, L4853).
  Pickaxe,
  /// Shovels (L4852, L4853).
  Shovel,
  /// Hoes (L4852, L4853).
  Hoe,
  /// Shears, which are mining tools but not mining loot (L4811).
  Shears,
  /// Maces (L4843 to L4845).
  Mace,
  /// Tridents (L4842, L4861 to L4863).
  Trident,
  /// Bows (L4854 to L4857).
  Bow,
  /// Crossbows (L4858 to L4860).
  Crossbow,
  /// Fishing Rods (L4880, L4881).
  FishingRod,
  /// Compass (L4879).
  Compass,
  /// Every item with durability ("durability", L4811).
  Durability,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EnchantTarget {
  /// Whether `kind` is in this group.
  ///
  /// Kinds that the v1 catalog does not have never match.
  pub fn matches(self, kind: ItemKind) -> bool {
    match self {
      EnchantTarget::Armor => matches!(kind, ItemKind::Armor(..)),
      EnchantTarget::Helmet => {
        matches!(kind, ItemKind::Armor(ArmorPiece::Helmet, _))
      }
      EnchantTarget::Leggings => {
        matches!(kind, ItemKind::Armor(ArmorPiece::Leggings, _))
      }
      EnchantTarget::Boots => {
        matches!(kind, ItemKind::Armor(ArmorPiece::Boots, _))
      }
      EnchantTarget::Sword => {
        matches!(kind, ItemKind::Tool(ToolKind::Sword, _))
      }
      EnchantTarget::Axe => matches!(kind, ItemKind::Tool(ToolKind::Axe, _)),
      EnchantTarget::Pickaxe => {
        matches!(kind, ItemKind::Tool(ToolKind::Pickaxe, _))
      }
      EnchantTarget::Shovel => {
        matches!(kind, ItemKind::Tool(ToolKind::Shovel, _))
      }
      EnchantTarget::Hoe => matches!(kind, ItemKind::Tool(ToolKind::Hoe, _)),
      EnchantTarget::Shears => kind == ItemKind::Shears,
      EnchantTarget::Bow => kind == ItemKind::Bow,
      EnchantTarget::Durability => matches!(
        kind,
        ItemKind::Armor(..)
          | ItemKind::Tool(..)
          | ItemKind::Bow
          | ItemKind::Shield
          | ItemKind::FlintAndSteel
          | ItemKind::Shears
          | ItemKind::Elytra
      ),
      EnchantTarget::Elytra => kind == ItemKind::Elytra,
      EnchantTarget::SkullOrPumpkin
      | EnchantTarget::Spear
      | EnchantTarget::Mace
      | EnchantTarget::Trident
      | EnchantTarget::Crossbow
      | EnchantTarget::FishingRod
      | EnchantTarget::Compass => false,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ArmorMaterial, ToolMaterial};

  #[test]
  fn r330_groups_match_the_built_kinds_only() {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    assert!(EnchantTarget::Sword.matches(sword));
    assert!(!EnchantTarget::Axe.matches(sword));
    assert!(EnchantTarget::Boots.matches(boots));
    assert!(!EnchantTarget::Helmet.matches(boots));
    assert!(EnchantTarget::Armor.matches(boots));
    assert!(EnchantTarget::Durability.matches(ItemKind::Shield));
    assert!(EnchantTarget::Durability.matches(ItemKind::Shears));
    assert!(!EnchantTarget::Shears.matches(ItemKind::Shield));
    // R558: wings wear, and have the curse's group of their own.
    assert!(EnchantTarget::Durability.matches(ItemKind::Elytra));
    assert!(EnchantTarget::Elytra.matches(ItemKind::Elytra));
    // Spears, maces, and tridents are not built yet (L2505, L2524,
    // L2534), so no kind matches them.
    assert!(!EnchantTarget::Spear.matches(sword));
    assert!(!EnchantTarget::Trident.matches(ItemKind::Bow));
  }
}
