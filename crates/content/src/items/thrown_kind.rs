//! ThrownKind: the items that fly as projectiles when thrown (Spec 6.6.4,
//! 8.10.6; R367).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PotionForm;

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
  /// R536). Appended, so that saved indexes keep meaning.
  EyeOfEnder,
  /// A Splash Potion, which bursts over the living things near its
  /// impact (potion spec, Forms; L2610, L3844; R548). Appended, so that
  /// saved indexes keep meaning.
  SplashPotion,
  /// A Lingering Potion, which leaves a cloud at its impact (potion
  /// spec, Forms; L2610, L3844; R548). Appended, as the splash potion.
  LingeringPotion,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ThrownKind {
  /// Every member in declaration order.
  pub const ALL: [ThrownKind; 8] = [
    ThrownKind::Snowball,
    ThrownKind::Egg,
    ThrownKind::FireCharge,
    ThrownKind::WindCharge,
    ThrownKind::ExperienceBottle,
    ThrownKind::EyeOfEnder,
    ThrownKind::SplashPotion,
    ThrownKind::LingeringPotion,
  ];

  /// The potion form of a thrown potion, or None for every other thrown
  /// item (R548). A thrown item of such a kind carries its potion stack.
  pub fn potion_form(self) -> Option<PotionForm> {
    match self {
      ThrownKind::SplashPotion => Some(PotionForm::Splash),
      ThrownKind::LingeringPotion => Some(PotionForm::Lingering),
      ThrownKind::Snowball
      | ThrownKind::Egg
      | ThrownKind::FireCharge
      | ThrownKind::WindCharge
      | ThrownKind::ExperienceBottle
      | ThrownKind::EyeOfEnder => None,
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
  fn r367_there_are_six_thrown_kinds() {
    // Five from R367, and the thrown eye of R536 after them. R548 added
    // the two thrown potions at the end, so the list holds 8 now and the
    // first six keep their places.
    assert_eq!(ThrownKind::ALL.len(), 8, "six and the two potions (R548)");
    assert_eq!(ThrownKind::ALL[5], ThrownKind::EyeOfEnder);
  }

  #[test]
  fn r548_the_thrown_potions_are_appended_and_name_their_form() {
    assert_eq!(ThrownKind::ALL[6], ThrownKind::SplashPotion);
    assert_eq!(ThrownKind::ALL[7], ThrownKind::LingeringPotion);
    let forms: Vec<Option<PotionForm>> = ThrownKind::ALL
      .into_iter()
      .map(ThrownKind::potion_form)
      .collect();
    let older = forms[..6].iter().all(Option::is_none);
    assert!(older, "the older kinds are no potions: {forms:?}");
    assert_eq!(forms[6], Some(PotionForm::Splash));
    assert_eq!(forms[7], Some(PotionForm::Lingering));
  }
}
