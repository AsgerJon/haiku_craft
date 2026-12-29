//! What the player hears in a frame: where his ears are, where each sound
//! that plays comes from, and which clips he may need next (R608). And what
//! the creatures of a tick are heard with.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{BlockSound, Hearing, Listener, VoicePlace};
use haiku_content::MobCue;
use haiku_core::{EntityId, Vec3};
use haiku_items::Hand;
use haiku_mobs::MobCry;
use haiku_player::Perspective;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The degrees between the look of the player and that of a camera before
/// him.
const HALF_TURN: f32 = 180.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Lets every sound that plays be heard from where its source is for the
  /// player in the frame `partial` of the way to the next tick, in which he
  /// looks along `yaw`, and starts the sounds of the ticks before it (R608).
  /// The game calls it once in a frame, with the look of the view, which the
  /// mouse turns between two ticks (R586).
  pub(crate) fn hear(&self, yaw: f32, partial: f32) {
    let listener = self.listener(yaw, partial);
    let ear = listener.position();
    self.audio.follow(&Hearing {
      listener,
      entity: &|id: EntityId| self.voice_of(id, partial),
      seen: &|at: Vec3| self.fleet.between(at, ear, partial),
    });
  }

  /// The ear of the player in that frame: his eye, and the way that he sees.
  ///
  /// APPROX, own choice (R608): the ear stays at his eye when the camera is
  /// behind or before him, so that his own sounds stay in the middle. A
  /// camera before him looks back, and what the picture shows at its right
  /// is at his left. The ear turns with it, so that a sound comes from the
  /// side at which its source is seen.
  fn listener(&self, yaw: f32, partial: f32) -> Listener {
    let player = &self.player;
    let feet = player.body.lerp_pos(partial);
    let eye = feet + (player.eye_pos() - player.body.pos);
    let yaw = match player.perspective {
      Perspective::FirstPerson | Perspective::ThirdPersonBack => yaw,
      Perspective::ThirdPersonFront => yaw + HALF_TURN,
    };
    Listener::new(eye, yaw)
  }

  /// Where the entity `id` sounds from in that frame: its eyes, where the
  /// frame shows them. `None` once it is gone. The dragon is no creature of
  /// the store, and sounds from her head (R640).
  fn voice_of(&self, id: EntityId, partial: f32) -> Option<Vec3> {
    if id == EntityId::DRAGON {
      return self.dragon_head(partial);
    }
    let body = &self.entities.get(id)?.body;
    let eyes = Vec3::new(0.0, body.params.eye_height, 0.0);
    Some(body.lerp_pos(partial) + eyes)
  }

  /// Asks for what the creatures were heard with in this tick (R608). Each
  /// sound goes along with its creature, and a step is one on the block
  /// under it (`Audio::play_mob_step_at`); over a chunk that is not loaded
  /// there is none. The clips of the kinds that came near for the first time
  /// are decoded ahead.
  pub(super) fn play_cries(&mut self) {
    for (kind, young) in self.entities.take_met() {
      self.audio.ready_mob(kind, young);
    }
    for MobCry { id, at, sound } in self.entities.take_cries() {
      let place = VoicePlace::Entity(id, at);
      if sound.cue != MobCue::Step {
        self.audio.play_mob_at(sound, place);
        continue;
      }
      let under = self
        .entities
        .get(id)
        .and_then(|entity| entity.body.ground_kind(&self.world));
      if let Some(kind) = under {
        let group = BlockSound::of_kind(kind);
        self.audio.play_mob_step_at(sound, group, place);
      }
    }
  }

  /// Has the sounds of the blocks that the player may soon work on decoded
  /// ahead (R608): of the one under the crosshair, and of the ones that his
  /// hands can place. The clips of a block group last some 6 seconds, which
  /// the thread decodes within a tick or two.
  pub(super) fn ready_block_sounds(&self) {
    let c = self.world.content();
    let aimed = self
      .target
      .and_then(|hit| self.world.block(hit.pos))
      .map(|state| c.blocks.kind_of(state));
    let held = [Hand::Main, Hand::Off].into_iter().filter_map(|hand| {
      let stack = self.player.inventory.hand(hand)?;
      stack.def(c).places
    });
    for kind in aimed.into_iter().chain(held) {
      self.audio.ready_block(BlockSound::of_kind(kind));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;
  use haiku_content::MobKind;
  use haiku_core::Rng;
  use haiku_mobs::{EntityKind, Mob, SpawnReason};
  use haiku_player::Body;

  #[test]
  fn r608_the_ear_is_the_eye_of_the_frame_and_looks_as_the_picture_does() {
    let dir = scratch("r608_ear");
    let mut session = open(&dir);
    stand(&mut session, Vec3::new(2.0, 70.0, 4.0));
    session.player.body.prev_pos = Vec3::new(1.0, 70.0, 4.0);
    // The yaw of the last tick, which the mouse has turned on since.
    session.player.body.yaw = 10.0;
    let height = session.player.body.params.eye_height;
    let eye = Vec3::new(1.5, 70.0 + height, 4.0);
    for (perspective, yaw) in [
      (Perspective::FirstPerson, 90.0),
      (Perspective::ThirdPersonBack, 90.0),
      (Perspective::ThirdPersonFront, 270.0),
    ] {
      session.player.perspective = perspective;
      let ear = session.listener(90.0, 0.5);
      assert!((ear.position() - eye).length() < 1e-9, "{perspective:?}");
      assert_eq!(ear.yaw(), yaw, "{perspective:?}");
      // The silent handle takes a frame like any other.
      session.hear(90.0, 0.5);
    }
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r608_the_session_takes_what_the_creatures_are_heard_with() {
    let dir = scratch("r608_cries");
    let mut session = open(&dir);
    let here = Vec3::new(2.0, 70.0, 4.0);
    stand(&mut session, here);
    let c = session.world.content();
    let zombie = Mob::new(MobKind::Zombie, c, &mut Rng::new(5));
    let params = Mob::body_params(c.mob(MobKind::Zombie), false);
    let body = Body::new(here, params);
    let why = SpawnReason::Command;
    let id = session.entities.spawn(EntityKind::Mob(zombie), body, why);
    // The ground of a step may be in a chunk that is not loaded.
    for cue in [MobCue::Hurt, MobCue::Step] {
      session.entities.cry(id, cue, &session.player);
    }
    session.play_cries();
    assert!(session.entities.take_cries().is_empty(), "all are played");
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r608_an_entity_is_heard_where_the_frame_shows_it_until_it_is_gone() {
    let dir = scratch("r608_voice");
    let mut session = open(&dir);
    let at = Vec3::new(8.0, 70.0, 8.0);
    let id = session.entities.shoot_pearl(at, Vec3::ZERO);
    let pearl = session.entities.get_mut(id).expect("the pearl flies");
    pearl.body.prev_pos = Vec3::new(6.0, 70.0, 8.0);
    pearl.body.pos = at;
    let up = Vec3::new(0.0, pearl.body.params.eye_height, 0.0);
    let half_way = Vec3::new(7.0, 70.0, 8.0) + up;
    let heard = session.voice_of(id, 0.5).expect("it is there");
    assert!((heard - half_way).length() < 1e-9, "{heard:?}");
    session.entities.remove(id).expect("the pearl flies");
    assert_eq!(session.voice_of(id, 0.5), None);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
