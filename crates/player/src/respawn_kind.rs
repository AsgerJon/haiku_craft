//! RespawnKind: what set a respawn point (Spec 9.9.3; R539).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The device a respawn point stands on (Spec 9.9.3 (L4150); R539): a
/// bed, which works in the Overworld only (L281), or a respawn anchor,
/// which works in the Nether only (L99, L4156).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RespawnKind {
  /// A bed of the Overworld (Spec 9.8, L4116).
  Bed,
  /// A charged respawn anchor of the Nether (L4152, L4156).
  Anchor,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RespawnKind {
  /// The stored code: bed 0, anchor 1 (R539; APPROX: no spec value).
  pub fn code(self) -> u8 {
    match self {
      RespawnKind::Bed => 0,
      RespawnKind::Anchor => 1,
    }
  }

  /// The kind stored as `code`, or `None`.
  pub fn from_code(code: u8) -> Option<RespawnKind> {
    match code {
      0 => Some(RespawnKind::Bed),
      1 => Some(RespawnKind::Anchor),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r539_the_codes_round_trip_and_no_other_code_names_a_kind() {
    for kind in [RespawnKind::Bed, RespawnKind::Anchor] {
      assert_eq!(RespawnKind::from_code(kind.code()), Some(kind));
    }
    assert_eq!(RespawnKind::from_code(2), None);
  }
}
