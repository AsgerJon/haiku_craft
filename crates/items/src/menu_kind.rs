//! MenuKind: which container screen is open.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::CookingStation;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The v1 container screens (Spec 12.4 (L5518-L5521)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuKind {
  /// The player inventory: armor, off-hand, 2 by 2 grid (E).
  Inventory,
  /// The Crafting Table's 3 by 3 grid ("Crafting").
  Crafting,
  /// The Stonecutter: a block station screen, like the Crafting Table
  /// (Spec 7.3, L5531).
  Stonecutter,
  /// A Furnace, Blast Furnace, or Smoker.
  Furnace(CookingStation),
  /// A chest (3 rows) or large chest (6 rows).
  Chest {
    /// Rows of nine slots.
    rows: u8,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
