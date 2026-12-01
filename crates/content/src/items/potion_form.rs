//! PotionForm: the container of a potion, drinkable, splash, or lingering
//! (Spec 10.10, 7.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The form of a potion bottle: an ordinary potion to drink, a splash
/// potion thrown at creatures, or a lingering potion that leaves a cloud
/// (Spec 10.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PotionForm {
  /// An ordinary potion, drunk (the Potion item).
  Ordinary,
  /// A splash potion (Spec 10.12.1).
  Splash,
  /// A lingering potion (Spec 10.12.2).
  Lingering,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionForm {
  /// The item kind of a bottle of this form.
  pub fn item(self) -> ItemKind {
    match self {
      PotionForm::Ordinary => ItemKind::Potion,
      PotionForm::Splash => ItemKind::SplashPotion,
      PotionForm::Lingering => ItemKind::LingeringPotion,
    }
  }

  /// The form of a potion item kind, or None for any other item.
  pub fn of_item(kind: ItemKind) -> Option<PotionForm> {
    match kind {
      ItemKind::Potion => Some(PotionForm::Ordinary),
      ItemKind::SplashPotion => Some(PotionForm::Splash),
      ItemKind::LingeringPotion => Some(PotionForm::Lingering),
      _ => None,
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
  fn r402_each_form_is_its_own_item_and_back() {
    for form in [
      PotionForm::Ordinary,
      PotionForm::Splash,
      PotionForm::Lingering,
    ] {
      assert_eq!(PotionForm::of_item(form.item()), Some(form));
    }
    assert_eq!(PotionForm::of_item(ItemKind::GlassBottle), None);
  }
}
