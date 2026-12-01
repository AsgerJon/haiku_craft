//! The ambient, hurt, and death voices of the v1 creatures (architecture
//! R383, played by the game from R386).
//!
//! The spec gives every creature an ambient, a hurt, and a death sound
//! (L6269), so each `MobKind` maps to three `Sound`s. The map is a pure
//! table. The game plays these voices at each creature's position (R386).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The three voices of one creature kind (L6269, R383).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MobVoice {
  /// The sound the creature makes on its own (L6269). Its interval is
  /// not in the spec, so the mob keeps an APPROX timer for it (R386).
  pub ambient: Sound,
  /// The sound of the creature when it is hit (L6269).
  pub hurt: Sound,
  /// The sound of the creature when it dies (L6269).
  pub death: Sound,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobVoice {
  /// The voices of `kind`. Every v1 creature has all three (L6269).
  pub fn of(kind: MobKind) -> MobVoice {
    match kind {
      MobKind::Pig => MobVoice {
        ambient: Sound::PigAmbient,
        hurt: Sound::PigHurt,
        death: Sound::PigDeath,
      },
      MobKind::Cow => MobVoice {
        ambient: Sound::CowAmbient,
        hurt: Sound::CowHurt,
        death: Sound::CowDeath,
      },
      MobKind::Sheep => MobVoice {
        ambient: Sound::SheepAmbient,
        hurt: Sound::SheepHurt,
        death: Sound::SheepDeath,
      },
      MobKind::Chicken => MobVoice {
        ambient: Sound::ChickenAmbient,
        hurt: Sound::ChickenHurt,
        death: Sound::ChickenDeath,
      },
      MobKind::Zombie => MobVoice {
        ambient: Sound::ZombieAmbient,
        hurt: Sound::ZombieHurt,
        death: Sound::ZombieDeath,
      },
      MobKind::Skeleton => MobVoice {
        ambient: Sound::SkeletonAmbient,
        hurt: Sound::SkeletonHurt,
        death: Sound::SkeletonDeath,
      },
      MobKind::Creeper => MobVoice {
        ambient: Sound::CreeperAmbient,
        hurt: Sound::CreeperHurt,
        death: Sound::CreeperDeath,
      },
      MobKind::Spider => MobVoice {
        ambient: Sound::SpiderAmbient,
        hurt: Sound::SpiderHurt,
        death: Sound::SpiderDeath,
      },
      MobKind::Villager => MobVoice {
        ambient: Sound::VillagerAmbient,
        hurt: Sound::VillagerHurt,
        death: Sound::VillagerDeath,
      },
      MobKind::Wolf => MobVoice {
        ambient: Sound::WolfAmbient,
        hurt: Sound::WolfHurt,
        death: Sound::WolfDeath,
      },
      MobKind::Cat => MobVoice {
        ambient: Sound::CatAmbient,
        hurt: Sound::CatHurt,
        death: Sound::CatDeath,
      },
      MobKind::Horse => MobVoice {
        ambient: Sound::HorseAmbient,
        hurt: Sound::HorseHurt,
        death: Sound::HorseDeath,
      },
    }
  }

  /// The three sounds of this voice: ambient, hurt, then death.
  pub fn sounds(self) -> [Sound; 3] {
    [self.ambient, self.hurt, self.death]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;

  #[test]
  fn r383_every_roster_mob_maps_to_three_bank_sounds() {
    let content = Content::get();
    for kind in MobKind::ALL {
      assert_eq!(content.mob(kind).kind, kind, "{kind:?}");
      for sound in MobVoice::of(kind).sounds() {
        assert!(Sound::ALL.contains(&sound), "{kind:?}: {sound:?}");
      }
    }
  }

  #[test]
  fn r383_each_kind_maps_to_its_own_three_sounds() {
    let table = [
      (MobKind::Pig, Sound::PigAmbient, Sound::PigHurt, Sound::PigDeath),
      (MobKind::Cow, Sound::CowAmbient, Sound::CowHurt, Sound::CowDeath),
      (
        MobKind::Sheep,
        Sound::SheepAmbient,
        Sound::SheepHurt,
        Sound::SheepDeath,
      ),
      (
        MobKind::Chicken,
        Sound::ChickenAmbient,
        Sound::ChickenHurt,
        Sound::ChickenDeath,
      ),
      (
        MobKind::Zombie,
        Sound::ZombieAmbient,
        Sound::ZombieHurt,
        Sound::ZombieDeath,
      ),
      (
        MobKind::Skeleton,
        Sound::SkeletonAmbient,
        Sound::SkeletonHurt,
        Sound::SkeletonDeath,
      ),
      (
        MobKind::Creeper,
        Sound::CreeperAmbient,
        Sound::CreeperHurt,
        Sound::CreeperDeath,
      ),
      (
        MobKind::Spider,
        Sound::SpiderAmbient,
        Sound::SpiderHurt,
        Sound::SpiderDeath,
      ),
      (
        MobKind::Villager,
        Sound::VillagerAmbient,
        Sound::VillagerHurt,
        Sound::VillagerDeath,
      ),
      (
        MobKind::Wolf,
        Sound::WolfAmbient,
        Sound::WolfHurt,
        Sound::WolfDeath,
      ),
      (
        MobKind::Cat,
        Sound::CatAmbient,
        Sound::CatHurt,
        Sound::CatDeath,
      ),
      (
        MobKind::Horse,
        Sound::HorseAmbient,
        Sound::HorseHurt,
        Sound::HorseDeath,
      ),
    ];
    for (kind, ambient, hurt, death) in table {
      let voice = MobVoice::of(kind);
      assert_eq!(voice.ambient, ambient, "{kind:?}");
      assert_eq!(voice.hurt, hurt, "{kind:?}");
      assert_eq!(voice.death, death, "{kind:?}");
    }
  }

  #[test]
  fn r383_no_two_mob_voices_share_a_sound() {
    let mut seen: Vec<Sound> = Vec::new();
    for kind in MobKind::ALL {
      for sound in MobVoice::of(kind).sounds() {
        assert!(!seen.contains(&sound), "{kind:?}: {sound:?}");
        seen.push(sound);
      }
    }
    assert_eq!(seen.len(), 3 * MobKind::ALL.len());
  }

  #[test]
  fn r383_the_mob_voices_are_the_last_36_bank_sounds_in_order() {
    let voices: Vec<Sound> = MobKind::ALL
      .iter()
      .flat_map(|kind| MobVoice::of(*kind).sounds())
      .collect();
    assert_eq!(voices.len(), 36);
    assert_eq!(&Sound::ALL[Sound::COUNT - 36..], voices.as_slice());
  }
}
