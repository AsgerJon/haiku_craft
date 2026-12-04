//! SignSide: the front or the back of a sign (Spec 4.4.5 (L1667); R424).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the two sides of a sign, each with its own four lines (L1667,
/// L5638).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignSide {
  /// The side the sign faces: the one a standing or wall sign shows
  /// first (APPROX, R424: the spec names two sides and no front).
  Front,
  /// The side behind the front.
  Back,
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
  fn r424_the_two_sides_are_distinct() {
    assert_ne!(SignSide::Front, SignSide::Back);
    assert_eq!(SignSide::Front, SignSide::Front);
  }
}
