//! ExperienceError: why setting experience points failed (Spec 9.7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `Experience::set_points` refused a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExperienceError {
  /// The points are above what the current level holds.
  PointsExceedLevel {
    /// The largest number of points the level accepts.
    max: u32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for ExperienceError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      ExperienceError::PointsExceedLevel { max } => {
        write!(f, "points exceed the {max} needed for this level")
      }
    }
  }
}

impl Error for ExperienceError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_9_7_5_message_names_the_maximum() {
    let e = ExperienceError::PointsExceedLevel { max: 7 };
    assert_eq!(e.to_string(), "points exceed the 7 needed for this level");
  }
}
