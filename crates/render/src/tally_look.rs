//! TallyLook: the colours in which a gate before the challenge rooms shines
//! (docs/challenge_gates_design.md, 4; R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the three looks of what shines in a gate. Each is a layer of tiles
/// over the dull picture, which takes the light of the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TallyLook {
  /// Nobody is in the room before it: the marks alone, and dully.
  Rest,
  /// It is awake.
  Calm,
  /// A fight runs behind it.
  Wave,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyLook {
  /// All looks, in the order of `index` and of the columns of `INKS` in the
  /// files of the art.
  #[cfg(test)]
  pub(crate) const ALL: [TallyLook; 3] =
    [TallyLook::Rest, TallyLook::Calm, TallyLook::Wave];

  /// The place of the look in `ALL`.
  pub(crate) fn index(self) -> usize {
    self as usize
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_a_look_has_the_number_of_its_column() {
    for (at, look) in TallyLook::ALL.into_iter().enumerate() {
      assert_eq!(look.index(), at, "{look:?}");
    }
  }
}
