//! TotemSource: the volume slider that a totem animation's sound belongs
//! to (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The volume slider that the sound of a totem animation belongs to (the
/// README, the field `sound_source`).
///
/// The session says which of its volume sliders each one goes by (R609).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TotemSource {
  /// The master volume.
  Master,
  /// Music.
  Music,
  /// Jukeboxes and note blocks.
  Record,
  /// Weather.
  Weather,
  /// Blocks.
  Block,
  /// Hostile creatures.
  Hostile,
  /// Friendly creatures.
  Neutral,
  /// Players.
  Player,
  /// The surroundings.
  Ambient,
  /// Voices.
  Voice,
  /// The interface.
  Ui,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemSource {
  /// Every source, in declaration order.
  pub const ALL: [TotemSource; 11] = [
    TotemSource::Master,
    TotemSource::Music,
    TotemSource::Record,
    TotemSource::Weather,
    TotemSource::Block,
    TotemSource::Hostile,
    TotemSource::Neutral,
    TotemSource::Player,
    TotemSource::Ambient,
    TotemSource::Voice,
    TotemSource::Ui,
  ];

  /// The word for this source in the file of an animation.
  pub fn name(self) -> &'static str {
    match self {
      TotemSource::Master => "master",
      TotemSource::Music => "music",
      TotemSource::Record => "record",
      TotemSource::Weather => "weather",
      TotemSource::Block => "block",
      TotemSource::Hostile => "hostile",
      TotemSource::Neutral => "neutral",
      TotemSource::Player => "player",
      TotemSource::Ambient => "ambient",
      TotemSource::Voice => "voice",
      TotemSource::Ui => "ui",
    }
  }

  /// The source whose word is `name`, or `None`.
  pub fn from_name(name: &str) -> Option<TotemSource> {
    TotemSource::ALL.into_iter().find(|s| s.name() == name)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r580_the_words_of_the_sources_round_trip() {
    for source in TotemSource::ALL {
      assert_eq!(TotemSource::from_name(source.name()), Some(source));
    }
    assert_eq!(TotemSource::from_name("players"), None);
  }
}
