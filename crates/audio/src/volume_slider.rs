//! VolumeSlider: the volume slider that a sound goes by (architecture
//! R609).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

use crate::sound::Sound;
use crate::sound_group::SoundGroup;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The volume slider that a sound goes by, for as long as it plays: a
/// slider that is moved is heard at once (R608, R609).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VolumeSlider {
  /// The slider of a group of sounds.
  Group(SoundGroup),
  /// The slider of the creature that makes the sound.
  Mob(MobKind),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VolumeSlider {
  /// The slider of `sound`: that of the creature that makes it, or else
  /// that of its group.
  pub(crate) fn of_sound(sound: Sound) -> VolumeSlider {
    match sound {
      Sound::Hiss => VolumeSlider::Mob(MobKind::Creeper),
      Sound::MooshroomEat | Sound::MooshroomMilk | Sound::MooshroomStew => {
        VolumeSlider::Mob(MobKind::Mooshroom)
      }
      _ => VolumeSlider::Group(SoundGroup::of_sound(sound)),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
