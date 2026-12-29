//! PoseName: the poses in which the command `dragon pose` shows the dragon
//! (docs/dragon_design.md, 11.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A pose by its word (APPROX, R640). The first five are those of
/// `DragonPose` of haiku_mobs, and the two others are what her face does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseName {
  /// She glides.
  Glide,
  /// Her wings are up.
  Up,
  /// Her wings are down.
  Down,
  /// She comes at him, the breast open.
  Dive,
  /// She lies before him.
  Lie,
  /// She cries.
  Cry,
  /// She smiles.
  Smile,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PoseName {
  /// Every one, in the order of the command.
  pub const ALL: [PoseName; 7] = [
    PoseName::Glide,
    PoseName::Up,
    PoseName::Down,
    PoseName::Dive,
    PoseName::Lie,
    PoseName::Cry,
    PoseName::Smile,
  ];

  /// The word by which the command takes it.
  pub fn name(self) -> &'static str {
    match self {
      PoseName::Glide => "glide",
      PoseName::Up => "up",
      PoseName::Down => "down",
      PoseName::Dive => "dive",
      PoseName::Lie => "lie",
      PoseName::Cry => "cry",
      PoseName::Smile => "smile",
    }
  }

  /// The one whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<PoseName> {
    PoseName::ALL.into_iter().find(|one| one.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_the_words_of_the_poses_round_trip() {
    for one in PoseName::ALL {
      assert_eq!(PoseName::from_name(one.name()), Some(one));
    }
    assert_eq!(PoseName::from_name("off"), None);
  }
}
