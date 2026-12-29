//! MoodName: the moods of the End by their words, for the command
//! `dragon mood` (docs/dragon_design.md, 10.5 and 11.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_mobs::EndMood;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the eight moods of `EndMood` (APPROX, R640).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoodName {
  /// The End as it is without her.
  Still,
  /// She rules.
  Hers,
  /// Her towers have fallen.
  Bleeding,
  /// She is angry.
  Anger,
  /// The last ascent, and before the smile.
  Hush,
  /// The explosion.
  White,
  /// The island breaks.
  Ember,
  /// The fall.
  Clear,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MoodName {
  /// Every one, in the order of the command.
  pub const ALL: [MoodName; 8] = [
    MoodName::Still,
    MoodName::Hers,
    MoodName::Bleeding,
    MoodName::Anger,
    MoodName::Hush,
    MoodName::White,
    MoodName::Ember,
    MoodName::Clear,
  ];

  /// The word by which the command takes it.
  pub fn name(self) -> &'static str {
    match self {
      MoodName::Still => "still",
      MoodName::Hers => "hers",
      MoodName::Bleeding => "bleeding",
      MoodName::Anger => "anger",
      MoodName::Hush => "hush",
      MoodName::White => "white",
      MoodName::Ember => "ember",
      MoodName::Clear => "clear",
    }
  }

  /// The one whose word is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<MoodName> {
    MoodName::ALL.into_iter().find(|one| one.name() == n)
  }

  /// The mood itself.
  pub fn mood(self) -> EndMood {
    match self {
      MoodName::Still => EndMood::STILL,
      MoodName::Hers => EndMood::HERS,
      MoodName::Bleeding => EndMood::BLEEDING,
      MoodName::Anger => EndMood::ANGER,
      MoodName::Hush => EndMood::HUSH,
      MoodName::White => EndMood::WHITE,
      MoodName::Ember => EndMood::EMBER,
      MoodName::Clear => EndMood::CLEAR,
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
  fn r640_the_words_of_the_moods_round_trip() {
    for one in MoodName::ALL {
      assert_eq!(MoodName::from_name(one.name()), Some(one));
    }
    assert_eq!(MoodName::from_name("glad"), None);
    // Each has a look of its own.
    let looks = MoodName::ALL.map(MoodName::mood);
    for (i, look) in looks.iter().enumerate() {
      assert!(!looks[..i].contains(look), "{:?}", MoodName::ALL[i]);
    }
  }
}
