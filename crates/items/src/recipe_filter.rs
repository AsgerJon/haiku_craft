//! RecipeFilter: the craftable toggle of the recipe book (Spec 7.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The toggle beside the book's search box (L3095, L5555).
///
/// Every station tab has the same two states. The furnace variants read
/// "Showing Smeltable", "Showing Blastable", and "Showing Smokable"
/// (L3095); each means craftable for its own tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeFilter {
  /// "Showing All": every unlocked recipe of the tab.
  All,
  /// "Showing Craftable": only recipes the inventory can supply now.
  Craftable,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
