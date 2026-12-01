//! BrewingBook: every brewing recipe, and the bottle form rules of the
//! brewing stand (Spec 7.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::brewing_row::BrewingRow;
use crate::{ItemKind, ItemRegistry, PotionBase, PotionForm, PotionType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The brewing recipes of Spec 7.6.2 (63 modifier rows, each applying to
/// the three bottle forms), plus the Gunpowder and Dragon Breath rules
/// that change the form (45 each).
#[derive(Clone, Debug, PartialEq)]
pub struct BrewingBook {
  rows: Vec<BrewingRow>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BrewingBook {
  /// Resolves `rows` in order.
  ///
  /// # Panics
  ///
  /// When a potion type names no potion (Spec 10.11), a reagent is not a
  /// registered item, or one input takes the same reagent twice.
  pub(crate) fn build(
    items: &ItemRegistry,
    rows: &[BrewingRow],
  ) -> BrewingBook {
    for row in rows {
      assert!(
        row.input.exists() && row.output.exists(),
        "{row:?} names no potion type"
      );
      let _reagent = items.id(row.reagent);
      let twice = rows
        .iter()
        .filter(|r| r.input == row.input && r.reagent == row.reagent)
        .count();
      assert_eq!(twice, 1, "{row:?} is listed twice");
    }
    BrewingBook {
      rows: rows.to_vec(),
    }
  }

  /// The number of modifier rows (63 in Spec 7.6.2).
  pub fn modifier_count(&self) -> usize {
    self.rows.len()
  }

  /// The potion type a modifier reagent makes of `input`, or None when
  /// the reagent does nothing to it. The form of the bottle is not part
  /// of the rule; see `brew`.
  pub fn modifier(
    &self,
    input: PotionType,
    reagent: ItemKind,
  ) -> Option<PotionType> {
    self
      .rows
      .iter()
      .find(|r| r.input == input && r.reagent == reagent)
      .map(|r| r.output)
  }

  /// Whether `kind` is an ingredient the brewing stand accepts (Spec
  /// 7.6.1): a modifier reagent, Gunpowder, or Dragon Breath.
  pub fn is_reagent(&self, kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Gunpowder | ItemKind::DragonBreath)
      || self.rows.iter().any(|r| r.reagent == kind)
  }

  /// The bottle a brew of `reagent` makes of a bottle with `form` and
  /// `potion`, or None when the reagent does nothing to it (Spec 7.6.2).
  ///
  /// Gunpowder turns an ordinary potion into a splash potion, and Dragon
  /// Breath turns a splash potion into a lingering one, both keeping the
  /// type. The Luck potion has no such change. Every other reagent uses
  /// its modifier row and keeps the form.
  pub fn brew(
    &self,
    form: PotionForm,
    potion: PotionType,
    reagent: ItemKind,
  ) -> Option<(PotionForm, PotionType)> {
    match reagent {
      ItemKind::Gunpowder
        if form == PotionForm::Ordinary
          && potion.base != PotionBase::Luck =>
      {
        Some((PotionForm::Splash, potion))
      }
      ItemKind::DragonBreath
        if form == PotionForm::Splash
          && potion.base != PotionBase::Luck =>
      {
        Some((PotionForm::Lingering, potion))
      }
      _ => self.modifier(potion, reagent).map(|out| (form, out)),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::catalog::recipes::brewing::BREWING;
  use crate::{Content, FoodKind, PotionTier};

  fn plain(base: PotionBase) -> PotionType {
    PotionType::new(base, PotionTier::Normal)
  }

  #[test]
  fn r402_the_brewing_book_has_279_recipes_over_the_three_forms() {
    let c = Content::get();
    let book = &c.brewing;
    assert_eq!(book.modifier_count(), 63, "Spec 7.6.2 modifier rows");
    let listed = BREWING.iter().map(|r| r.reagent);
    let mut reagents: Vec<ItemKind> = Vec::new();
    for kind in listed.chain([ItemKind::Gunpowder, ItemKind::DragonBreath]) {
      if !reagents.contains(&kind) {
        reagents.push(kind);
      }
    }
    let forms = [
      PotionForm::Ordinary,
      PotionForm::Splash,
      PotionForm::Lingering,
    ];
    let mut count = 0_usize;
    for form in forms {
      for potion in PotionType::all() {
        for &reagent in &reagents {
          if book.brew(form, potion, reagent).is_some() {
            count += 1;
          }
        }
      }
    }
    assert_eq!(count, 279, "63 times 3, plus 45 and 45 (Spec 7.6.2)");
  }

  #[test]
  fn r402_gunpowder_and_dragon_breath_change_the_form_and_not_the_type() {
    let c = Content::get();
    let book = &c.brewing;
    let water = plain(PotionBase::Water);
    let splash = book.brew(PotionForm::Ordinary, water, ItemKind::Gunpowder);
    assert_eq!(splash, Some((PotionForm::Splash, water)));
    let lingering =
      book.brew(PotionForm::Splash, water, ItemKind::DragonBreath);
    assert_eq!(lingering, Some((PotionForm::Lingering, water)));
    let again = book.brew(PotionForm::Lingering, water, ItemKind::Gunpowder);
    assert_eq!(again, None, "a lingering potion takes no gunpowder");
    let luck = plain(PotionBase::Luck);
    let no_luck = book.brew(PotionForm::Ordinary, luck, ItemKind::Gunpowder);
    assert_eq!(no_luck, None, "Luck has no splash form (Spec 7.6.2)");
  }

  #[test]
  fn r402_a_golden_carrot_on_awkward_gives_night_vision_in_each_form() {
    let c = Content::get();
    let book = &c.brewing;
    let awkward = plain(PotionBase::Awkward);
    let carrot = ItemKind::Food(FoodKind::GoldenCarrot);
    let night = plain(PotionBase::NightVision);
    assert_eq!(
      book.brew(PotionForm::Ordinary, awkward, carrot),
      Some((PotionForm::Ordinary, night)),
      "Spec 7.6.2"
    );
    assert_eq!(
      book.brew(PotionForm::Splash, awkward, carrot),
      Some((PotionForm::Splash, night)),
      "the splash form is kept"
    );
  }

  #[test]
  fn r402_the_brewing_stand_takes_the_chain_reagents_only() {
    let c = Content::get();
    let book = &c.brewing;
    assert!(book.is_reagent(ItemKind::BlazePowder));
    assert!(book.is_reagent(ItemKind::Block(crate::BlockKind::Cobweb)));
    assert!(book.is_reagent(ItemKind::DragonBreath));
    assert!(!book.is_reagent(ItemKind::Diamond), "not in the chains");
  }
}
