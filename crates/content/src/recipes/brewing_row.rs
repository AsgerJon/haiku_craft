//! BrewingRow: one brewing recipe as the catalog writes it (Spec 7.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, PotionType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A modifier recipe: a potion type, a reagent item, and the potion type
/// the reagent gives (Spec 7.6.1). The bottle's form is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BrewingRow {
  /// The potion type the bottle holds before the brew.
  pub input: PotionType,
  /// The ingredient that makes the change.
  pub reagent: ItemKind,
  /// The potion type after the brew.
  pub output: PotionType,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BrewingRow {
  /// A row of `input`, `reagent`, and `output`.
  pub(crate) const fn new(
    input: PotionType,
    reagent: ItemKind,
    output: PotionType,
  ) -> BrewingRow {
    BrewingRow {
      input,
      reagent,
      output,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
