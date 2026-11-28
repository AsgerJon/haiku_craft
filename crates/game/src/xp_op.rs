//! XpOp: add, set, or query experience (Spec 9.7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The operation of the experience command (Spec 9.7.5, L4094).
///
/// The command adds, sets, or queries points or levels (L4302).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum XpOp {
  /// Add points or levels to the selected players.
  Add,
  /// Set the points or levels of the selected players.
  Set,
  /// Report the points or levels of a player.
  Query,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl XpOp {
  /// Every operation, in declaration order (R119).
  pub const ALL: [XpOp; 3] = [XpOp::Add, XpOp::Set, XpOp::Query];

  /// The word the command takes for this operation.
  pub fn name(self) -> &'static str {
    match self {
      XpOp::Add => "add",
      XpOp::Set => "set",
      XpOp::Query => "query",
    }
  }

  /// The operation whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<XpOp> {
    XpOp::ALL.into_iter().find(|op| op.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_9_13_2_names_round_trip() {
    for op in XpOp::ALL {
      assert_eq!(XpOp::from_name(op.name()), Some(op));
    }
    assert_eq!(XpOp::from_name("remove"), None);
  }
}
