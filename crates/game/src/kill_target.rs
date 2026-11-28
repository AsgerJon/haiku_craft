//! KillTarget: what the kill command removes (Spec 9.13.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the kill command removes (Spec 9.13.2, L4305).
///
/// A living target takes generic kill damage, which ignores armor and
/// every other protection (Spec 10.1.2, L4580). A kill with no target
/// removes the sender; the word for each target is our own (APPROX).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KillTarget {
  /// The player who ran the command.
  Sender,
  /// Every entity in the loaded world except players.
  Entities,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl KillTarget {
  /// Both targets, in declaration order (R119).
  pub const ALL: [KillTarget; 2] =
    [KillTarget::Sender, KillTarget::Entities];

  /// The word the command takes for this target.
  pub fn name(self) -> &'static str {
    match self {
      KillTarget::Sender => "self",
      KillTarget::Entities => "entities",
    }
  }

  /// The target whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<KillTarget> {
    KillTarget::ALL.into_iter().find(|t| t.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn names_round_trip() {
    for target in KillTarget::ALL {
      assert_eq!(KillTarget::from_name(target.name()), Some(target));
    }
    assert_eq!(KillTarget::from_name("players"), None);
  }
}
