//! PotionForm: the container of a potion, drinkable, splash, lingering or
//! a tipped arrow (potion spec, Overview and Forms; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The duration scale of a drinkable potion (potion spec, Forms).
const DRINK_SCALE: f64 = 1.0;

/// The duration scale of a splash potion before the proximity of the
/// target is applied (potion spec, Forms: "1 x proximity").
const SPLASH_SCALE: f64 = 1.0;

/// The duration scale of one use of a lingering cloud (potion spec,
/// Forms).
const LINGERING_SCALE: f64 = 0.25;

/// The duration scale of a tipped arrow (potion spec, Forms).
const ARROW_SCALE: f64 = 0.125;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The form of a potion item: an ordinary potion to drink, a splash
/// potion thrown at creatures, a lingering potion that leaves a cloud, or
/// a tipped arrow (potion spec, Overview). The three bottles can be
/// brewed; the arrow cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PotionForm {
  /// An ordinary potion, drunk (the Potion item).
  Ordinary,
  /// A splash potion (potion spec, Forms).
  Splash,
  /// A lingering potion (potion spec, Forms).
  Lingering,
  /// A tipped arrow (potion spec, Forms; R547).
  TippedArrow,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionForm {
  /// Every form, bottles first.
  pub const ALL: [PotionForm; 4] = [
    PotionForm::Ordinary,
    PotionForm::Splash,
    PotionForm::Lingering,
    PotionForm::TippedArrow,
  ];

  /// The item kind of a potion item of this form.
  pub fn item(self) -> ItemKind {
    match self {
      PotionForm::Ordinary => ItemKind::Potion,
      PotionForm::Splash => ItemKind::SplashPotion,
      PotionForm::Lingering => ItemKind::LingeringPotion,
      PotionForm::TippedArrow => ItemKind::TippedArrow,
    }
  }

  /// The form of a potion item kind, or None for any other item.
  pub fn of_item(kind: ItemKind) -> Option<PotionForm> {
    match kind {
      ItemKind::Potion => Some(PotionForm::Ordinary),
      ItemKind::SplashPotion => Some(PotionForm::Splash),
      ItemKind::LingeringPotion => Some(PotionForm::Lingering),
      ItemKind::TippedArrow => Some(PotionForm::TippedArrow),
      _ => None,
    }
  }

  /// Whether this form is a bottle, which a brewing stand takes in its
  /// bottle slots (potion spec, Brewing stand). A tipped arrow is not.
  pub fn is_bottle(self) -> bool {
    !matches!(self, PotionForm::TippedArrow)
  }

  /// Whether an item of `kind` goes in a bottle slot of the brewing stand:
  /// a potion, a splash potion, a lingering potion or a glass bottle
  /// (potion spec, Brewing stand, slots 0 to 2; R547). A tipped arrow
  /// does not.
  pub fn is_stand_bottle(kind: ItemKind) -> bool {
    kind == ItemKind::GlassBottle
      || PotionForm::of_item(kind).is_some_and(PotionForm::is_bottle)
  }

  /// The form's `potion_duration_scale` (potion spec, Forms): 1 for a
  /// drink, 1 for a splash potion before its proximity factor, 0.25 for
  /// one use of a lingering cloud and 0.125 for a tipped arrow.
  pub fn duration_scale(self) -> f64 {
    match self {
      PotionForm::Ordinary => DRINK_SCALE,
      PotionForm::Splash => SPLASH_SCALE,
      PotionForm::Lingering => LINGERING_SCALE,
      PotionForm::TippedArrow => ARROW_SCALE,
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
    for form in PotionForm::ALL {
      assert_eq!(PotionForm::of_item(form.item()), Some(form));
    }
    assert_eq!(PotionForm::of_item(ItemKind::GlassBottle), None);
  }

  #[test]
  fn r547_the_forms_have_the_spec_duration_scales() {
    assert_eq!(PotionForm::Ordinary.duration_scale(), 1.0);
    assert_eq!(PotionForm::Splash.duration_scale(), 1.0);
    assert_eq!(PotionForm::Lingering.duration_scale(), 0.25);
    assert_eq!(PotionForm::TippedArrow.duration_scale(), 0.125);
  }

  #[test]
  fn r547_the_stand_takes_the_three_bottles_and_the_glass_bottle() {
    assert!(PotionForm::is_stand_bottle(ItemKind::Potion));
    assert!(PotionForm::is_stand_bottle(ItemKind::SplashPotion));
    assert!(PotionForm::is_stand_bottle(ItemKind::LingeringPotion));
    assert!(PotionForm::is_stand_bottle(ItemKind::GlassBottle));
    assert!(!PotionForm::is_stand_bottle(ItemKind::TippedArrow));
    assert!(!PotionForm::is_stand_bottle(ItemKind::Arrow));
  }

  #[test]
  fn r547_only_the_three_bottles_go_in_a_brewing_stand() {
    let bottles: Vec<PotionForm> =
      PotionForm::ALL.into_iter().filter(|f| f.is_bottle()).collect();
    assert_eq!(
      bottles,
      vec![
        PotionForm::Ordinary,
        PotionForm::Splash,
        PotionForm::Lingering
      ]
    );
  }
}
