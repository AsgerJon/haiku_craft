//! The enchantments of the standard book pool (villager document, 11.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Enchantment;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The 40 enchantments of the standard book pool, whatever the biome type
/// (villager document, 11.9; R573). All 40 exist in this game. The books
/// for items that it lacks (the fishing rod, trident, crossbow, mace and
/// spear) are sold as any other.
pub const STANDARD_BOOKS: [Enchantment; 40] = [
  // Armour.
  Enchantment::Protection,
  Enchantment::FireProtection,
  Enchantment::FeatherFalling,
  Enchantment::BlastProtection,
  Enchantment::ProjectileProtection,
  Enchantment::Respiration,
  Enchantment::AquaAffinity,
  Enchantment::Thorns,
  Enchantment::DepthStrider,
  Enchantment::FrostWalker,
  // Melee.
  Enchantment::Sharpness,
  Enchantment::Smite,
  Enchantment::BaneOfArthropods,
  Enchantment::Knockback,
  Enchantment::FireAspect,
  Enchantment::Looting,
  Enchantment::SweepingEdge,
  Enchantment::Density,
  Enchantment::Breach,
  Enchantment::Lunge,
  // Tools.
  Enchantment::Efficiency,
  Enchantment::SilkTouch,
  Enchantment::Fortune,
  Enchantment::Unbreaking,
  Enchantment::Mending,
  // Bow and crossbow.
  Enchantment::Power,
  Enchantment::Punch,
  Enchantment::Flame,
  Enchantment::Infinity,
  Enchantment::Multishot,
  Enchantment::QuickCharge,
  Enchantment::Piercing,
  // Fishing rod and trident.
  Enchantment::LuckOfTheSea,
  Enchantment::Lure,
  Enchantment::Loyalty,
  Enchantment::Impaling,
  Enchantment::Riptide,
  Enchantment::Channeling,
  // Curses.
  Enchantment::CurseOfBinding,
  Enchantment::CurseOfVanishing,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::VillagerType;

  /// The enchantments that section 3 calls treasure enchantments.
  const DOUBLE: [Enchantment; 4] = [
    Enchantment::Mending,
    Enchantment::FrostWalker,
    Enchantment::CurseOfBinding,
    Enchantment::CurseOfVanishing,
  ];

  #[test]
  fn r573_the_forty_books_differ_and_four_are_treasure() {
    for (i, book) in STANDARD_BOOKS.iter().enumerate() {
      assert!(!STANDARD_BOOKS[..i].contains(book), "{book:?} twice");
      assert_eq!(book.is_treasure(), DOUBLE.contains(book), "{book:?}");
    }
  }

  #[test]
  fn r573_twelve_enchantments_are_not_sold_under_the_rebalance() {
    // Villager document 12.4: Lure, Luck of the Sea, Loyalty, Impaling,
    // Riptide, Channeling, Multishot, Quick Charge, Piercing, Density,
    // Breach and Lunge.
    let sold = |book: &Enchantment| {
      VillagerType::ALL.into_iter().any(|home| {
        home.common_books().contains(book)
          || home.special_book(false).0 == *book
      })
    };
    let unsold: Vec<Enchantment> =
      STANDARD_BOOKS.into_iter().filter(|book| !sold(book)).collect();
    assert_eq!(
      unsold,
      [
        Enchantment::Density,
        Enchantment::Breach,
        Enchantment::Lunge,
        Enchantment::Multishot,
        Enchantment::QuickCharge,
        Enchantment::Piercing,
        Enchantment::LuckOfTheSea,
        Enchantment::Lure,
        Enchantment::Loyalty,
        Enchantment::Impaling,
        Enchantment::Riptide,
        Enchantment::Channeling,
      ]
    );
  }
}
