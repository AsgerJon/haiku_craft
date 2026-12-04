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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sound {
  /// Number of sounds, the length of `Sound::ALL`.
  pub const COUNT: usize = 8;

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
    }
  }

  /// The volume this sound is played at (the sound volume spec): an
  /// item pickup 0.2, an explosion 4.0, which is no louder than 1 and
  /// carries 64 blocks, the burp 0.5, and the others 1.0. The table has
  /// no play site for eating and drinking, and the spec gives 1.0 as the
  /// working value for such events ("Gaps").
  pub fn volume(self) -> f32 {
    match self {
      Sound::Pop => 0.2,
      Sound::Burp => 0.5,
      Sound::Explode => 4.0,
      Sound::Eat
      | Sound::Drink
      | Sound::Hurt
      | Sound::Fuse
      | Sound::Bow => 1.0,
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
      assert!(sound.event().starts_with("entity."), "{sound:?}");
      assert!(sound.volume() > 0.0, "{sound:?}");
    }
    assert_eq!(Sound::Pop.volume(), 0.2);
    assert_eq!(Sound::Explode.volume(), 4.0);
  }
}
