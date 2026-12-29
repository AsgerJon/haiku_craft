//! Hearing: what the ears of the player need to know of one frame
//! (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};

use crate::heard::Heard;
use crate::listener::Listener;
use crate::voice_place::VoicePlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the player hears from in one frame, and the two questions that the
/// game answers about the places of his sounds.
pub struct Hearing<'a> {
  /// The ear of the player and the way he looks in this very frame.
  pub listener: Listener,
  /// Where the entity with an id is in this frame, in the coordinates of
  /// its own space, or `None` once it is gone.
  pub entity: &'a dyn Fn(EntityId) -> Option<Vec3>,
  /// Where a place of any space is in the coordinates of the listener.
  pub seen: &'a dyn Fn(Vec3) -> Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Hearing<'_> {
  /// How a sound from `place` that carries `range` blocks is heard now, or
  /// `None` when it is out of range. The place of an entity is brought up to
  /// date, and that of one that is gone becomes a fixed place.
  pub(crate) fn hear(
    &self,
    place: &mut VoicePlace,
    range: f64,
  ) -> Option<Heard> {
    if let VoicePlace::Entity(id, last) = *place {
      *place = match (self.entity)(id) {
        Some(now) => VoicePlace::Entity(id, now),
        None => VoicePlace::At(last),
      };
    }
    let ear = self.listener.position();
    let from = match *place {
      VoicePlace::Own(below) => ear - Vec3::new(0.0, below, 0.0),
      VoicePlace::At(at) | VoicePlace::Entity(_, at) => (self.seen)(at),
      VoicePlace::Toward(at, reach) => nearer(ear, (self.seen)(at), reach),
    };
    self.listener.hear(from, range)
  }
}

/// The point `reach` blocks from `ear` toward `at`, or `at` itself when it
/// is nearer.
fn nearer(ear: Vec3, at: Vec3, reach: f64) -> Vec3 {
  let way = at - ear;
  let far = way.length();
  if far <= reach {
    at
  } else {
    ear + way * (reach / far)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The creature of the tests.
  const CREEPER: EntityId = EntityId(7);

  /// The place `place` as somebody at the origin who faces +Z hears it, and
  /// whether he does. `creeper` is where the creature is, and the space of
  /// the sounds lies 100 blocks east of his own.
  fn hear(place: &mut VoicePlace, creeper: Option<Vec3>) -> Option<Heard> {
    let hearing = Hearing {
      listener: Listener::new(Vec3::ZERO, 0.0),
      entity: &|id: EntityId| creeper.filter(|_| id == CREEPER),
      seen: &|at: Vec3| at - Vec3::new(100.0, 0.0, 0.0),
    };
    hearing.hear(place, 16.0)
  }

  #[test]
  fn r603_the_voice_of_the_ship_comes_from_the_side_of_the_heart() {
    let heart = Vec3::new(40.0, 10.0, 0.0);
    let far = nearer(Vec3::new(10.0, 10.0, 0.0), heart, 6.0);
    assert_eq!(far, Vec3::new(16.0, 10.0, 0.0), "6 blocks toward it");
    let near = nearer(Vec3::new(40.0, 14.0, 0.0), heart, 6.0);
    assert_eq!(near, heart, "not beyond it");
    assert_eq!(nearer(heart, heart, 6.0), heart);
  }

  #[test]
  fn r608_a_creature_is_heard_where_it_is_and_then_where_it_was() {
    let left = Vec3::new(104.0, 0.0, 0.0);
    let right = Vec3::new(96.0, 0.0, 0.0);
    let mut place = VoicePlace::Entity(CREEPER, left);
    let heard = hear(&mut place, Some(right)).expect("4 blocks away");
    assert!(heard.gains.right > heard.gains.left, "{heard:?}");
    assert_eq!(place, VoicePlace::Entity(CREEPER, right), "it has moved");
    // It is gone, and its sound stays where it was last.
    let after = hear(&mut place, None).expect("4 blocks away");
    assert_eq!(after, heard);
    assert_eq!(place, VoicePlace::At(right));
    // Nobody else takes its place, whatever id he has.
    assert_eq!(hear(&mut place, Some(left)), Some(heard));
  }

  #[test]
  fn r608_the_sounds_of_the_player_go_along_with_him() {
    let mut place = VoicePlace::Own(1.6);
    let heard = hear(&mut place, None).expect("his feet are near");
    assert_eq!(heard.left_lag, 0.0);
    assert!((heard.gains.left - heard.gains.right).abs() < 1e-6);
    // A tenth of the range below the ear, a tenth of the level is gone.
    assert!((heard.loudness() - 0.9 * Heard::OWN.loudness()).abs() < 1e-6);
  }

  #[test]
  fn r608_a_voice_that_comes_from_far_is_heard_from_its_side() {
    let mut place = VoicePlace::At(Vec3::new(160.0, 0.0, 0.0));
    assert_eq!(hear(&mut place, None), None, "60 blocks are too far");
    let mut place = VoicePlace::Toward(Vec3::new(160.0, 0.0, 0.0), 6.0);
    let heard = hear(&mut place, None).expect("6 blocks away");
    assert!(heard.gains.left > heard.gains.right, "{heard:?}");
    assert!((heard.gains.left - 0.625).abs() < 1e-6, "{heard:?}");
  }
}
