//! ScoreScene: the scenes whose light and sound the command `dragon score`
//! plays without the dragon (docs/dragon_design.md, 10.6 and 11.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A scene of the score by its word (APPROX, R640).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreScene {
  /// She comes.
  Coming,
  /// A crystal falls and blows up.
  Crystal,
  /// Her end by arrows.
  Arrows,
  /// Her end by hand.
  Hand,
  /// The island breaks.
  Wreck,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreScene {
  /// Every one, in the order of the command.
  pub const ALL: [ScoreScene; 5] = [
    ScoreScene::Coming,
    ScoreScene::Crystal,
    ScoreScene::Arrows,
    ScoreScene::Hand,
    ScoreScene::Wreck,
  ];

  /// The word by which the command takes it.
  pub fn name(self) -> &'static str {
    match self {
      ScoreScene::Coming => "coming",
      ScoreScene::Crystal => "crystal",
      ScoreScene::Arrows => "arrows",
      ScoreScene::Hand => "hand",
      ScoreScene::Wreck => "wreck",
    }
  }

  /// The one whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<ScoreScene> {
    ScoreScene::ALL.into_iter().find(|one| one.name() == n)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_the_words_of_the_scenes_round_trip() {
    for one in ScoreScene::ALL {
      assert_eq!(ScoreScene::from_name(one.name()), Some(one));
    }
    assert_eq!(ScoreScene::from_name("fall"), None);
  }
}
