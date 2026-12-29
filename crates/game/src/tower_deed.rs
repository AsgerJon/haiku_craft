//! TowerDeed: what the command `dragon tower` does to a tower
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

/// How far the command takes one of the four towers (APPROX, R640).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerDeed {
  /// As if he had broken its glass.
  Glass,
  /// Its crystal strikes the floor now.
  Land,
  /// Three seconds before the wave that pushes him off (R702).
  Push,
  /// Three seconds before the blast.
  Blast,
  /// A ruin at once, as she leaves it.
  Down,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TowerDeed {
  /// Every one, in the order of the command.
  pub const ALL: [TowerDeed; 5] = [
    TowerDeed::Glass,
    TowerDeed::Land,
    TowerDeed::Push,
    TowerDeed::Blast,
    TowerDeed::Down,
  ];

  /// The word by which the command takes it.
  pub fn name(self) -> &'static str {
    match self {
      TowerDeed::Glass => "glass",
      TowerDeed::Land => "land",
      TowerDeed::Push => "push",
      TowerDeed::Blast => "blast",
      TowerDeed::Down => "down",
    }
  }

  /// The one whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<TowerDeed> {
    TowerDeed::ALL.into_iter().find(|one| one.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_the_words_of_a_tower_round_trip() {
    for one in TowerDeed::ALL {
      assert_eq!(TowerDeed::from_name(one.name()), Some(one));
    }
    assert_eq!(TowerDeed::from_name("up"), None);
  }
}
