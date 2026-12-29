//! The shield of the player as he hears it (Spec 6.4; R650).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_core::mix64;
use haiku_player::GuardCue;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest and the highest pitch of a hit that a shield stops (L2547).
const BLOCK_PITCH: (f32, f32) = (0.8, 1.2);

/// The salt of that pitch, so that it does not go by the same number as the
/// clip does (own value, R650).
const PITCH_SALT: u64 = 65_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Plays what has happened to the shield of the player since the last
  /// call: a hit that it stopped, at a pitch from 0.8 to 1.2 (L2547), or its
  /// end, by wear or by an axe (L2546, L2548; R650). It is held at him, so
  /// it is heard in the middle, as his other sounds are.
  pub(super) fn hear_shield(&mut self) {
    let Some(cue) = self.player.take_guard_cue() else {
      return;
    };
    self.sound_count += 1;
    let count = self.sound_count;
    let (sound, pitch) = match cue {
      GuardCue::Stopped => (Sound::ShieldBlock, block_pitch(count)),
      GuardCue::Broke => (Sound::ShieldBreak, 1.0),
    };
    let place = VoicePlace::Own(0.0);
    self.audio.play_sound_at(sound, count, pitch, place);
  }
}

/// The pitch of the `count`-th sound when it is a hit on the shield (L2547).
/// It goes by the count alone, as the clip does, so nothing is drawn from
/// the random numbers of the world.
fn block_pitch(count: u64) -> f32 {
  let drawn = (mix64(count ^ PITCH_SALT) >> 40) as f32;
  let share = drawn / (1_u32 << 24) as f32;
  let (low, high) = BLOCK_PITCH;
  low + (high - low) * share
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    Content, DamageSource, DamageType, ItemKind, ItemUse,
  };
  use haiku_core::{Rng, Vec3};
  use haiku_items::{Hand, ItemStack};
  use haiku_player::ItemUseState;

  use super::super::menu_tests::{scratch, session_in};
  use super::*;

  #[test]
  fn r650_the_pitch_of_a_stopped_hit_lies_between_0_8_and_1_2() {
    let pitches: Vec<f32> = (1..=200).map(block_pitch).collect();
    assert!(pitches.iter().all(|p| (0.8..=1.2).contains(p)));
    assert!(pitches.iter().any(|p| *p < 0.85), "some are low");
    assert!(pitches.iter().any(|p| *p > 1.15), "some are high");
  }

  #[test]
  fn r650_a_hit_on_the_shield_is_heard_once() {
    let c = Content::get();
    let mut session = session_in(&scratch("r650_heard"));
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    let player = &mut session.player;
    player.using = Some(ItemUseState {
      hand: Hand::Off,
      item: shield.item,
      ticks: 5,
      kind: ItemUse::Block,
    });
    *player.inventory.hand_mut(Hand::Off) = Some(shield);
    let ahead = Vec3::from_angles(player.body.yaw, 0.0);
    let src =
      DamageSource::new(DamageType::MobAttack).at(player.body.pos + ahead);
    let mut rng = Rng::new(0);
    let out = player.hurt(&src, 4.0, &mut session.world, &mut rng);
    assert!(out.blocked);
    let before = session.sound_count;
    session.hear_shield();
    session.hear_shield();
    assert_eq!(session.sound_count, before + 1);
  }
}
