//! XpUnit: points or levels (Spec 9.7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The unit of the experience command (Spec 9.7.5, L4094).
///
/// Points are the experience total; levels are the level counter (9.7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum XpUnit {
  /// Experience points.
  Points,
  /// Experience levels.
  Levels,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl XpUnit {
  /// Both units, in declaration order (R119).
  pub const ALL: [XpUnit; 2] = [XpUnit::Points, XpUnit::Levels];

  /// The word the command takes for this unit.
  pub fn name(self) -> &'static str {
    match self {
      XpUnit::Points => "points",
      XpUnit::Levels => "levels",
    }
  }

  /// The unit whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<XpUnit> {
    XpUnit::ALL.into_iter().find(|u| u.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_9_7_5_names_round_trip() {
    for unit in XpUnit::ALL {
      assert_eq!(XpUnit::from_name(unit.name()), Some(unit));
    }
    assert_eq!(XpUnit::from_name("point"), None);
  }
}
