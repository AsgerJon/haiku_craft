//! FieldWork: what a farmer does at one cell of a field (villager document,
//! 8.2; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The work that waits at one crop cell. Of two cells that are as near, a
/// farmer does the one listed first (APPROX).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FieldWork {
  /// Breaks a crop that is fully grown, so that its drops fall.
  Harvest,
  /// Plants a seed, a carrot or a potato on empty farmland.
  Plant,
  /// Uses bone meal on a crop that is not fully grown.
  Nourish,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
