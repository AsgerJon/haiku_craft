//! SoundEvent: the game events that play one sound each (architecture
//! R380, R386). The mapping needs no sound device, so it is tested on its
//! own.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{MobVoice, Sound};
use haiku_content::MobKind;
use haiku_mobs::EntityEvent;
use haiku_player::PlayerEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A game event that plays one sound of the bank (R380).
///
/// The spec gives these events a subtitle and no volume or pitch
/// (L5960), so each plays its bank sound at the bank's own peak (R378).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
  /// The player broke a block (L6281, L6295).
  BlockBroken,
  /// The player placed a block (L6281, L6295).
  BlockPlaced,
  /// A hit landed on the player (L6272, L3940).
  PlayerHurt,
  /// The player took an item stack from an item entity (L6272).
  ItemPickedUp,
  /// The player collected an experience orb (L6272).
  ExperiencePickedUp,
  /// A mob makes its ambient voice (L6269, R386).
  MobAmbient(MobKind),
  /// A mob is hit and lives (L6269, L3942, R386).
  MobHurt(MobKind),
  /// A mob dies (L6269, L3942, R386).
  MobDied(MobKind),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundEvent {
  /// The bank sound this event plays.
  pub fn sound(self) -> Sound {
    match self {
      SoundEvent::BlockBroken => Sound::BlockBreak,
      SoundEvent::BlockPlaced => Sound::BlockPlace,
      SoundEvent::PlayerHurt => Sound::Hurt,
      SoundEvent::ItemPickedUp => Sound::ItemPickup,
      SoundEvent::ExperiencePickedUp => Sound::ExperiencePickup,
      SoundEvent::MobAmbient(kind) => MobVoice::of(kind).ambient,
      SoundEvent::MobHurt(kind) => MobVoice::of(kind).hurt,
      SoundEvent::MobDied(kind) => MobVoice::of(kind).death,
    }
  }

  /// The sound event of a player event, or `None` when it plays none.
  pub fn from_player_event(event: &PlayerEvent) -> Option<SoundEvent> {
    match event {
      PlayerEvent::BlockBroken { .. } => Some(SoundEvent::BlockBroken),
      PlayerEvent::BlockPlaced { .. } => Some(SoundEvent::BlockPlaced),
      _ => None,
    }
  }

  /// The sound event of an entity event, or `None` when it plays none.
  pub fn from_entity_event(event: &EntityEvent) -> Option<SoundEvent> {
    match event {
      EntityEvent::ItemPickedUp => Some(SoundEvent::ItemPickedUp),
      EntityEvent::ExperiencePickedUp { .. } => {
        Some(SoundEvent::ExperiencePickedUp)
      }
      EntityEvent::MobAmbient { kind, .. } => {
        Some(SoundEvent::MobAmbient(*kind))
      }
      EntityEvent::MobHurt { kind, .. } => Some(SoundEvent::MobHurt(*kind)),
      EntityEvent::MobDied { kind, .. } => Some(SoundEvent::MobDied(*kind)),
      EntityEvent::Exploded(_) | EntityEvent::Message(_) => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::BlockStateId;
  use haiku_core::{BlockPos, Vec3};

  #[test]
  fn r380_a_block_break_plays_the_block_break_sound() {
    assert_eq!(SoundEvent::BlockBroken.sound(), Sound::BlockBreak);
  }

  #[test]
  fn r380_a_block_place_plays_the_block_place_sound() {
    assert_eq!(SoundEvent::BlockPlaced.sound(), Sound::BlockPlace);
  }

  #[test]
  fn r380_a_hurt_plays_the_hurt_sound() {
    assert_eq!(SoundEvent::PlayerHurt.sound(), Sound::Hurt);
  }

  #[test]
  fn r380_an_item_pickup_plays_the_item_pickup_sound() {
    assert_eq!(SoundEvent::ItemPickedUp.sound(), Sound::ItemPickup);
  }

  #[test]
  fn r380_an_orb_pickup_plays_the_experience_pickup_sound() {
    assert_eq!(
      SoundEvent::ExperiencePickedUp.sound(),
      Sound::ExperiencePickup
    );
  }

  #[test]
  fn r380_each_sound_event_has_its_own_sound() {
    let events = [
      SoundEvent::BlockBroken,
      SoundEvent::BlockPlaced,
      SoundEvent::PlayerHurt,
      SoundEvent::ItemPickedUp,
      SoundEvent::ExperiencePickedUp,
    ];
    for (i, a) in events.iter().enumerate() {
      for b in &events[i + 1..] {
        assert_ne!(a.sound(), b.sound());
      }
    }
  }

  #[test]
  fn r380_the_block_break_and_place_events_map_to_their_sounds() {
    let pos = BlockPos::new(0, 64, 0);
    let broken = PlayerEvent::BlockBroken {
      pos,
      drops: Vec::new(),
      xp: 0,
    };
    let placed = PlayerEvent::BlockPlaced {
      pos,
      state: BlockStateId(1),
    };
    assert_eq!(
      SoundEvent::from_player_event(&broken),
      Some(SoundEvent::BlockBroken)
    );
    assert_eq!(
      SoundEvent::from_player_event(&placed),
      Some(SoundEvent::BlockPlaced)
    );
  }

  #[test]
  fn r380_other_player_events_play_no_sound() {
    let message = PlayerEvent::Message("a line".to_owned());
    assert_eq!(SoundEvent::from_player_event(&message), None);
    let ignited = PlayerEvent::TntIgnited {
      pos: BlockPos::new(0, 64, 0),
    };
    assert_eq!(SoundEvent::from_player_event(&ignited), None);
  }

  #[test]
  fn r380_the_pickup_events_map_to_their_sounds() {
    assert_eq!(
      SoundEvent::from_entity_event(&EntityEvent::ItemPickedUp),
      Some(SoundEvent::ItemPickedUp)
    );
    let orb = EntityEvent::ExperiencePickedUp { points: 3 };
    assert_eq!(
      SoundEvent::from_entity_event(&orb),
      Some(SoundEvent::ExperiencePickedUp)
    );
  }

  #[test]
  fn r380_other_entity_events_play_no_sound() {
    let message = EntityEvent::Message("a line".to_owned());
    assert_eq!(SoundEvent::from_entity_event(&message), None);
  }

  #[test]
  fn r386_a_mob_hurt_event_plays_the_hurt_voice_of_its_kind() {
    for kind in MobKind::ALL {
      let event = EntityEvent::MobHurt {
        kind,
        pos: Vec3::ZERO,
      };
      let mapped = SoundEvent::from_entity_event(&event);
      let sound = mapped.map(SoundEvent::sound);
      assert_eq!(sound, Some(MobVoice::of(kind).hurt), "{kind:?}");
    }
  }

  #[test]
  fn r386_a_mob_death_event_plays_the_death_voice_of_its_kind() {
    for kind in MobKind::ALL {
      let event = EntityEvent::MobDied {
        kind,
        pos: Vec3::ZERO,
      };
      let mapped = SoundEvent::from_entity_event(&event);
      let sound = mapped.map(SoundEvent::sound);
      assert_eq!(sound, Some(MobVoice::of(kind).death), "{kind:?}");
    }
  }

  #[test]
  fn r386_a_mob_ambient_event_plays_the_ambient_voice_of_its_kind() {
    for kind in MobKind::ALL {
      let event = EntityEvent::MobAmbient {
        kind,
        pos: Vec3::ZERO,
      };
      let mapped = SoundEvent::from_entity_event(&event);
      let sound = mapped.map(SoundEvent::sound);
      assert_eq!(sound, Some(MobVoice::of(kind).ambient), "{kind:?}");
    }
  }

  #[test]
  fn r386_the_mob_events_of_every_kind_play_distinct_voices() {
    let mut voices = Vec::new();
    for kind in MobKind::ALL {
      let pos = Vec3::ZERO;
      let events = [
        EntityEvent::MobAmbient { kind, pos },
        EntityEvent::MobHurt { kind, pos },
        EntityEvent::MobDied { kind, pos },
      ];
      for event in &events {
        let mapped = SoundEvent::from_entity_event(event);
        voices.push(mapped.expect("a mob event plays a voice").sound());
      }
    }
    assert_eq!(voices.len(), 3 * MobKind::ALL.len());
    for (i, a) in voices.iter().enumerate() {
      for b in &voices[i + 1..] {
        assert_ne!(a, b);
      }
    }
  }
}
