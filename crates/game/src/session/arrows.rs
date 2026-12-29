//! The arrow of a creature as the player hears it strike (the owner's
//! document on the skeleton's bow, 11; R691). The string is heard with the
//! creature (`EntityStore::cry`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_core::{mix64, Vec3};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest and the highest pitch of the knock (bow document, 11).
const KNOCK_PITCH: (f32, f32) = (1.09, 1.33);

/// The salt of that pitch, so that it does not go by the same number as the
/// clip does (own value, R691).
const PITCH_SALT: u64 = 69_100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Plays the dull knock of an arrow that has struck a block or a body at
  /// `at`.
  pub(super) fn hear_arrow(&mut self, at: Vec3) {
    let pitch = knock_pitch(self.sound_count + 1);
    self.play_at_pitch(Sound::ArrowHit, pitch, at);
  }
}

/// The pitch of the `count`-th sound when it is that knock. It goes by the
/// count alone, as the clip does, so nothing is drawn from the random
/// numbers of the world.
fn knock_pitch(count: u64) -> f32 {
  let drawn = (mix64(count ^ PITCH_SALT) >> 40) as f32;
  let share = drawn / (1_u32 << 24) as f32;
  let (low, high) = KNOCK_PITCH;
  low + (high - low) * share
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_mobs::EntityEvent;

  use super::super::menu_tests::{scratch, session_in};
  use super::*;

  #[test]
  fn r691_the_knock_of_an_arrow_has_a_pitch_from_1_09_to_1_33() {
    let pitches: Vec<f32> = (1..=200).map(knock_pitch).collect();
    assert!(pitches.iter().all(|p| (1.09..=1.33).contains(p)));
    assert!(pitches.iter().any(|p| *p < 1.11), "some are low");
    assert!(pitches.iter().any(|p| *p > 1.31), "some are high");
  }

  #[test]
  fn r691_an_arrow_that_strikes_is_heard_once() {
    let mut session = session_in(&scratch("r691_knock"));
    let before = session.sound_count;
    let at = session.player.body.pos;
    let blasts =
      session.route_entity_events(vec![EntityEvent::ArrowStruck(at)]);
    assert!(blasts.is_empty());
    assert_eq!(session.sound_count, before + 1);
  }
}
