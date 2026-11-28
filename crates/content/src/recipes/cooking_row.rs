//! CookingRow: a furnace-style recipe as a catalog row writes it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::{CookingKind, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One smelting, blasting, or smoking recipe (Spec 7.4.3, 7.4.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CookingRow {
  /// The station kind.
  pub kind: CookingKind,
  /// Accepted inputs.
  pub input: IngredientRow,
  /// The cooked item.
  pub result: ItemKind,
  /// Experience per item.
  pub xp: f32,
  /// Base cooking time in ticks.
  pub ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
