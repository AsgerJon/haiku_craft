//! ExclusivityGroup: the groups whose members exclude each other (Spec
//! 10.8.1, L4801 to L4809).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Enchantment;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A named exclusivity group of Spec 10.8.1 (L4803 to L4809).
///
/// An item cannot hold two members of one group, except the Trident
/// pair of Loyalty and Channeling (see `excludes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExclusivityGroup {
  /// Protection, Blast Protection, Fire Protection, and Projectile
  /// Protection (L4803).
  ArmorProtection,
  /// Frost Walker and Depth Strider (L4804).
  Boots,
  /// Infinity and Mending (L4805).
  Bow,
  /// Multishot and Piercing (L4806).
  Crossbow,
  /// Sharpness, Smite, Bane of Arthropods, Impaling, Density, and
  /// Breach (L4807).
  Damage,
  /// Fortune and Silk Touch (L4808).
  Mining,
  /// Riptide, Loyalty, and Channeling (L4809).
  Trident,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ExclusivityGroup {
  /// Every member in declaration order.
  pub const ALL: [ExclusivityGroup; 7] = [
    ExclusivityGroup::ArmorProtection,
    ExclusivityGroup::Boots,
    ExclusivityGroup::Bow,
    ExclusivityGroup::Crossbow,
    ExclusivityGroup::Damage,
    ExclusivityGroup::Mining,
    ExclusivityGroup::Trident,
  ];

  /// Whether the two distinct members `a` and `b` exclude each other.
  ///
  /// Every pair excludes, except in the Trident group, where only
  /// Riptide excludes Loyalty and Channeling (L4809). The answer is the
  /// same with `a` and `b` swapped.
  pub fn excludes(self, a: Enchantment, b: Enchantment) -> bool {
    match self {
      ExclusivityGroup::Trident => {
        a == Enchantment::Riptide || b == Enchantment::Riptide
      }
      _ => true,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r330_only_riptide_excludes_within_the_trident_group() {
    let r = Enchantment::Riptide;
    let l = Enchantment::Loyalty;
    let c = Enchantment::Channeling;
    // [L4809] Riptide cannot be combined with Loyalty or Channeling.
    assert!(ExclusivityGroup::Trident.excludes(r, l));
    assert!(ExclusivityGroup::Trident.excludes(l, r));
    assert!(ExclusivityGroup::Trident.excludes(c, r));
    // [L4809] Loyalty and Channeling can be combined.
    assert!(!ExclusivityGroup::Trident.excludes(l, c));
    assert!(!ExclusivityGroup::Trident.excludes(c, l));
    // Every other group excludes all of its distinct pairs.
    let f = Enchantment::FrostWalker;
    let d = Enchantment::DepthStrider;
    assert!(ExclusivityGroup::Boots.excludes(f, d));
  }
}
