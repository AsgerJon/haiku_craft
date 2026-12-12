//! ThrownKind: the items that fly as projectiles when thrown (Spec 6.6.4,
//! 8.10.6; R367).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A thrown item, and the projectile it becomes when used (L2610; R367).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThrownKind {
  /// A Snowball (L2610, L3841).
  Snowball,
  /// An Egg (L2610, L3842).
  Egg,
  /// A Fire Charge (L2610).
  FireCharge,
  /// A Wind Charge (L2610, L3850).
  WindCharge,
  /// An Experience Bottle, the Bottle o' Enchanting (L2610, L3845).
  ExperienceBottle,
  /// An Eye of Ender thrown in the air: it rises, drifts toward the
  /// nearest Gatehouse door, then falls and lies as an item (design 6.5;
  /// R536). It is last in the list so that saved indexes keep meaning.
  EyeOfEnder,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ThrownKind {
  /// Every member in declaration order.
  pub const ALL: [ThrownKind; 6] = [
    ThrownKind::Snowball,
    ThrownKind::Egg,
    ThrownKind::FireCharge,
    ThrownKind::WindCharge,
    ThrownKind::ExperienceBottle,
    ThrownKind::EyeOfEnder,
  ];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r367_there_are_six_thrown_kinds() {
    // Five from R367, and the thrown eye of R536 at the end.
    assert_eq!(ThrownKind::ALL.len(), 6, "the six throwables (R536)");
    assert_eq!(ThrownKind::ALL[5], ThrownKind::EyeOfEnder);
  }
}
