//! Sound: the sound effects that are not tied to a block's material
//! (architecture R523).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sound effect that is not tied to a block's material (Spec 13.7.3,
/// the generic creature and player sounds and the entity sounds).
///
/// Each one names its sound event. The owner's sound table
/// (`textures/sounds/sound_volumes.json`) lists the clip files of every
/// event, and the sound volume spec beside it gives the volume each is
/// played at (R524).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
  /// A bite of food, while the player eats.
  Eat,
  /// The end of a meal.
  Burp,
  /// A gulp, while the player drinks.
  Drink,
  /// The player is hurt.
  Hurt,
  /// An item is picked up.
  Pop,
  /// An explosion.
  Explode,
  /// A primed TNT starts its fuse.
  Fuse,
  /// An arrow leaves the bow.
  Bow,
  /// A creeper's fuse starts and it hisses (four-creatures spec 7.2;
  /// R530).
  Hiss,
  /// The shrine of a stronghold's deep hall sinks and shows its portal
  /// (stronghold design 13.2; R538). The table's event for an End portal
  /// coming to life, the only one that fits.
  Reveal,
  /// A light fall or crash hurts the player (the elytra spec, "Wear and
  /// collision damage"; R558).
  SmallFall,
  /// A hard fall or crash hurts the player (R558).
  BigFall,
  /// A firework rocket is lit (R558).
  Rocket,
  /// Wings are put on (the elytra spec, "Item"; R558).
  EquipWings,
  /// The wind of a glide. It plays as a loop, through `Audio::set_wind`
  /// (R558).
  Wind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sound {
  /// Number of sounds, the length of `Sound::ALL`.
  pub const COUNT: usize = 15;

  /// Every sound, in declaration order.
  pub const ALL: [Sound; Sound::COUNT] = [
    Sound::Eat,
    Sound::Burp,
    Sound::Drink,
    Sound::Hurt,
    Sound::Pop,
    Sound::Explode,
    Sound::Fuse,
    Sound::Bow,
    Sound::Hiss,
    Sound::Reveal,
    Sound::SmallFall,
    Sound::BigFall,
    Sound::Rocket,
    Sound::EquipWings,
    Sound::Wind,
  ];

  /// Position of this sound in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The name of this sound's event in the owner's sound table.
  pub fn event(self) -> &'static str {
    match self {
      Sound::Eat => "entity.generic.eat",
      Sound::Burp => "entity.player.burp",
      Sound::Drink => "entity.generic.drink",
      Sound::Hurt => "entity.player.hurt",
      Sound::Pop => "entity.item.pickup",
      Sound::Explode => "entity.generic.explode",
      Sound::Fuse => "entity.tnt.primed",
      Sound::Bow => "entity.arrow.shoot",
      Sound::Hiss => "entity.creeper.primed",
      Sound::Reveal => "block.end_portal.spawn",
      Sound::SmallFall => "entity.player.small_fall",
      Sound::BigFall => "entity.player.big_fall",
      Sound::Rocket => "entity.firework_rocket.launch",
      Sound::EquipWings => "item.armor.equip_elytra",
      Sound::Wind => "item.elytra.flying",
    }
  }

  /// The volume this sound is played at (the sound volume spec): an
  /// item pickup 0.2, an explosion 4.0, which is no louder than 1 and
  /// carries 64 blocks, a lit rocket 3.0, the burp 0.5, and the others
  /// 1.0. The table has
  /// no play site for eating and drinking, and the spec gives 1.0 as the
  /// working value for such events ("Gaps").
  pub fn volume(self) -> f32 {
    match self {
      Sound::Pop => 0.2,
      Sound::Burp => 0.5,
      Sound::Explode => 4.0,
      Sound::Rocket => 3.0,
      Sound::Eat
      | Sound::Drink
      | Sound::Hurt
      | Sound::Fuse
      | Sound::Bow
      | Sound::Hiss
      | Sound::Reveal
      | Sound::SmallFall
      | Sound::BigFall
      | Sound::EquipWings
      | Sound::Wind => 1.0,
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
  fn the_index_follows_the_all_order() {
    assert_eq!(Sound::ALL.len(), Sound::COUNT);
    for (position, sound) in Sound::ALL.iter().enumerate() {
      assert_eq!(sound.index(), position);
    }
  }

  #[test]
  fn every_sound_names_an_event_and_a_volume() {
    for sound in Sound::ALL {
      // R538: the reveal is a block event of the table. R558: the wings
      // have item events.
      let known = ["entity.", "block.", "item."];
      let event = sound.event();
      assert!(known.iter().any(|k| event.starts_with(k)), "{sound:?}");
      assert!(sound.volume() > 0.0, "{sound:?}");
    }
    assert_eq!(Sound::Pop.volume(), 0.2);
    assert_eq!(Sound::Explode.volume(), 4.0);
  }

  #[test]
  fn r538_the_reveal_is_the_end_portal_spawn_event_at_volume_1() {
    assert_eq!(Sound::Reveal.event(), "block.end_portal.spawn");
    assert_eq!(Sound::Reveal.volume(), 1.0);
  }

  #[test]
  fn r530_the_hiss_is_the_creeper_primed_event_at_volume_1() {
    assert_eq!(Sound::Hiss.event(), "entity.creeper.primed");
    assert_eq!(Sound::Hiss.volume(), 1.0);
  }
}
