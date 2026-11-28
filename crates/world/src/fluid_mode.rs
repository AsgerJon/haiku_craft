//! FluidMode: which fluids a raycast stops at.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which fluid cells `World::raycast` treats as hittable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FluidMode {
  /// Rays pass through every fluid.
  Ignore,
  /// Rays stop at source blocks only (bucket filling, Spec 5.2.1).
  SourcesOnly,
  /// Rays stop at any fluid cell.
  Any,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn modes_are_distinct() {
    assert_ne!(FluidMode::Ignore, FluidMode::SourcesOnly);
    assert_ne!(FluidMode::SourcesOnly, FluidMode::Any);
  }
}
