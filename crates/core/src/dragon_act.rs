//! DragonAct: where the story of the dragon stands (docs/dragon_design.md,
//! 2 and 11.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The acts of the story of the dragon, in their order. The numbers are
/// written to disk and only ever added to (APPROX, our own, as is all of
/// the story).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum DragonAct {
  /// He has not met her.
  #[default]
  Unmet = 0,
  /// She comes down out of the dark.
  Coming = 1,
  /// Phase one: she circles, fed by the crystals on the towers.
  Circling = 2,
  /// The last tower is gone, and the lock on her bar breaks.
  LockBreaks = 3,
  /// Phase two: she flies at him, the heart first.
  Angry = 4,
  /// The sixth arrow has struck her heart.
  ByArrows = 5,
  /// One blow of the hand has struck her heart.
  ByHand = 6,
  /// She has blown up, the island breaks, and he falls to the harbour.
  Falling = 7,
  /// She is gone, and so is the stage.
  Gone = 8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonAct {
  /// Every act in the order of the story.
  pub const ALL: [DragonAct; 9] = [
    DragonAct::Unmet,
    DragonAct::Coming,
    DragonAct::Circling,
    DragonAct::LockBreaks,
    DragonAct::Angry,
    DragonAct::ByArrows,
    DragonAct::ByHand,
    DragonAct::Falling,
    DragonAct::Gone,
  ];

  /// The act whose number on disk is `code`, or `None` when no act has it.
  pub fn from_code(code: u8) -> Option<DragonAct> {
    DragonAct::ALL.into_iter().find(|act| *act as u8 == code)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::DragonAct;

  #[test]
  fn r640_the_numbers_of_the_acts_on_disk_stay() {
    let codes = DragonAct::ALL.map(|act| act as u8);
    assert_eq!(codes, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    for act in DragonAct::ALL {
      assert_eq!(DragonAct::from_code(act as u8), Some(act));
    }
    assert_eq!(DragonAct::from_code(9), None);
    assert_eq!(DragonAct::default(), DragonAct::Unmet);
  }

  #[test]
  fn r640_the_acts_are_ordered_as_the_story_is() {
    let mut acts = DragonAct::ALL;
    acts.reverse();
    acts.sort();
    assert_eq!(acts, DragonAct::ALL);
    assert!(DragonAct::Angry < DragonAct::ByArrows);
  }
}
