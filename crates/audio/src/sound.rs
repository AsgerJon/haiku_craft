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
  /// An item breaks: a worn armour piece reaches its durability (Spec
  /// 13.7.3 (L6272); R560). APPROX: a tool, a shield and a bow that
  /// break play nothing yet, though L6272 names the sound for items in
  /// general and L2548 a break sound of the shield; the issue that
  /// R560 answers speaks of armour only.
  ItemBreak,
  /// The bottle of a thrown splash or lingering potion breaks (R548).
  PotionBreak,
  /// A bell rings (Spec 13.7.3 (L6276); R576).
  Bell,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sound {
  /// Number of sounds, the length of `Sound::ALL`.
  pub const COUNT: usize = 18;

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
    Sound::ItemBreak,
    Sound::PotionBreak,
    Sound::Bell,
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
      Sound::ItemBreak => "entity.item.break",
      Sound::PotionBreak => "entity.splash_potion.break",
      Sound::Bell => "block.bell.use",
    }
  }

  /// The volume this sound is played at (the sound volume spec): an
  /// item pickup 0.2, an explosion 4.0, which is no louder than 1 and
  /// carries 64 blocks, a lit rocket 3.0, a bell 2.0, whose clips carry it
  /// 384 blocks (R576), the burp 0.5, and the others 1.0. The table has
  /// no play site for eating, drinking and a breaking item, and the spec
  /// gives 1.0 as the working value for such events ("Gaps"; APPROX for
  /// the breaking item, R560).
  pub fn volume(self) -> f32 {
    match self {
      Sound::Pop => 0.2,
      Sound::Burp => 0.5,
      Sound::Explode => 4.0,
      Sound::Rocket => 3.0,
      Sound::Bell => 2.0,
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
      | Sound::Wind
      | Sound::ItemBreak
      | Sound::PotionBreak => 1.0,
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

  #[test]
  fn r560_a_breaking_item_is_the_item_break_event_at_volume_1() {
    assert_eq!(Sound::ItemBreak.event(), "entity.item.break");
    assert_eq!(Sound::ItemBreak.volume(), 1.0);
  }

  #[test]
  fn r548_the_breaking_bottle_keeps_its_place_at_volume_1() {
    // The table plays `entity.splash_potion.break` at 1.0, and the sound
    // is appended, so that the older indexes keep their places. R576
    // appends the bell after it, so it is no longer the last one.
    assert_eq!(Sound::ALL[16], Sound::PotionBreak);
    assert_eq!(Sound::PotionBreak.index(), 16);
    assert_eq!(Sound::PotionBreak.event(), "entity.splash_potion.break");
    assert_eq!(Sound::PotionBreak.volume(), 1.0);
    assert_eq!(Sound::ItemBreak.index(), 15);
    assert_eq!(Sound::Wind.index(), 14);
  }

  #[test]
  fn r576_the_bell_is_the_last_sound_at_volume_2() {
    assert_eq!(Sound::COUNT, 18);
    assert_eq!(Sound::ALL[17], Sound::Bell);
    assert_eq!(Sound::Bell.event(), "block.bell.use");
    assert_eq!(Sound::Bell.volume(), 2.0);
  }
}
