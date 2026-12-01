//! RecipeStation: the four station tabs of the recipe book (Spec 7.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::CookingKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A station tab of the recipe book (L3095, L5555).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeStation {
  /// Crafting: the crafting-grid recipes (L3095).
  Crafting,
  /// Furnace: smelting recipes (L3095).
  Furnace,
  /// Blast Furnace: blasting recipes (L3095).
  BlastFurnace,
  /// Smoker: smoking recipes (L3095).
  Smoker,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RecipeStation {
  /// The tab that lists the cooking recipes of `kind` (L2895, L3095).
  pub fn of_kind(kind: CookingKind) -> RecipeStation {
    match kind {
      CookingKind::Smelting => RecipeStation::Furnace,
      CookingKind::Blasting => RecipeStation::BlastFurnace,
      CookingKind::Smoking => RecipeStation::Smoker,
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
  fn r404_each_cooking_kind_has_its_own_station_tab() {
    let furnace = RecipeStation::of_kind(CookingKind::Smelting);
    let blast = RecipeStation::of_kind(CookingKind::Blasting);
    let smoker = RecipeStation::of_kind(CookingKind::Smoking);
    assert_eq!(furnace, RecipeStation::Furnace, "smelting (L3095)");
    assert_eq!(blast, RecipeStation::BlastFurnace, "blasting (L3095)");
    assert_eq!(smoker, RecipeStation::Smoker, "smoking (L3095)");
  }
}
