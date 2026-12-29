//! SoundVolumes: the levels that the volume sliders give (architecture
//! R609).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;

use crate::sound::Sound;
use crate::sound_group::SoundGroup;
use crate::volume_slider::VolumeSlider;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The level of every slider until it is moved, 100 percent (L5750).
const DEFAULT_LEVEL: f32 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place of each volume slider: one for each sound group (13.7.1), and
/// one for each creature, which is the owner's wish and in no document
/// (APPROX, R609). Every slider is at 1 by default.
///
/// The slider of a group runs from 0 to 1 (L6259). That of a creature runs
/// from 0 to `MOB_MOST`, so that a quiet one can be raised.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundVolumes {
  /// The slider of each group, by `SoundGroup::index`.
  groups: [f32; SoundGroup::COUNT],
  /// The slider of each creature, in the order of `MobKind::ALL`, which is
  /// that of its variants.
  mobs: [f32; MobKind::ALL.len()],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundVolumes {
  /// The most that the slider of a group gives (L6259).
  pub const GROUP_MOST: f32 = 1.0;

  /// The most that the slider of a creature gives, 200 percent (APPROX,
  /// R609).
  pub const MOB_MOST: f32 = 2.0;

  /// The place of the slider of `group`, without the master.
  pub fn group_slider(&self, group: SoundGroup) -> f32 {
    self.groups[group.index()]
  }

  /// The place of the slider of the creature `kind`, without its group and
  /// the master.
  pub fn mob_slider(&self, kind: MobKind) -> f32 {
    self.mobs[kind as usize]
  }

  /// Moves the slider of `group` to `level`, held to 0 to `GROUP_MOST`.
  ///
  /// # Panics
  ///
  /// When `level` is not finite.
  pub fn set_group(&mut self, group: SoundGroup, level: f32) {
    self.groups[group.index()] = held(level, SoundVolumes::GROUP_MOST);
  }

  /// Moves the slider of the creature `kind` to `level`, held to 0 to
  /// `MOB_MOST`.
  ///
  /// # Panics
  ///
  /// When `level` is not finite.
  pub fn set_mob(&mut self, kind: MobKind, level: f32) {
    self.mobs[kind as usize] = held(level, SoundVolumes::MOB_MOST);
  }

  /// Puts the slider of every creature back to its default. The groups keep
  /// theirs.
  pub fn reset_mobs(&mut self) {
    self.mobs = SoundVolumes::default().mobs;
  }

  /// The level of the sounds of `group`: its slider times the master
  /// (L6259). That of the master is the master alone.
  pub fn group(&self, group: SoundGroup) -> f32 {
    let master = self.group_slider(SoundGroup::Master);
    match group {
      SoundGroup::Master => master,
      _ => self.group_slider(group) * master,
    }
  }

  /// The level of the sounds of the creature `kind`: its slider times its
  /// group times the master. It can be more than 1; what is played in the
  /// end is not.
  pub fn mob(&self, kind: MobKind) -> f32 {
    self.mob_slider(kind) * self.group(SoundGroup::of_mob(kind))
  }

  /// The level of `sound`: that of the creature that makes it, or else that
  /// of its group.
  pub fn sound(&self, sound: Sound) -> f32 {
    self.level(VolumeSlider::of_sound(sound))
  }

  /// The level that `slider` gives to the sounds that go by it.
  pub(crate) fn level(&self, slider: VolumeSlider) -> f32 {
    match slider {
      VolumeSlider::Group(group) => self.group(group),
      VolumeSlider::Mob(kind) => self.mob(kind),
    }
  }
}

impl Default for SoundVolumes {
  fn default() -> SoundVolumes {
    SoundVolumes {
      groups: [DEFAULT_LEVEL; SoundGroup::COUNT],
      mobs: [DEFAULT_LEVEL; MobKind::ALL.len()],
    }
  }
}

/// `level`, held to 0 to `most`.
///
/// # Panics
///
/// When `level` is not finite.
fn held(level: f32, most: f32) -> f32 {
  assert!(level.is_finite(), "a volume of {level}");
  level.clamp(0.0, most)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r609_a_creature_has_the_place_of_its_kind() {
    for (at, kind) in MobKind::ALL.into_iter().enumerate() {
      assert_eq!(kind as usize, at, "{kind:?}");
    }
  }

  #[test]
  fn r609_every_sound_is_at_its_full_level_by_default() {
    let volumes = SoundVolumes::default();
    for group in SoundGroup::ALL {
      assert_eq!(volumes.group(group), 1.0, "{group:?}");
    }
    for kind in MobKind::ALL {
      assert_eq!(volumes.mob(kind), 1.0, "{kind:?}");
    }
    for sound in Sound::ALL {
      assert_eq!(volumes.sound(sound), 1.0, "{sound:?}");
    }
  }

  #[test]
  fn r609_a_level_is_the_product_of_its_sliders() {
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Master, 0.5);
    volumes.set_group(SoundGroup::Hostile, 0.5);
    volumes.set_mob(MobKind::Zombie, 2.0);
    volumes.set_mob(MobKind::Creeper, 0.5);
    volumes.set_mob(MobKind::Cow, 2.0);
    assert_eq!(volumes.group(SoundGroup::Master), 0.5, "taken once");
    assert_eq!(volumes.group(SoundGroup::Hostile), 0.25);
    assert_eq!(volumes.group(SoundGroup::Blocks), 0.5);
    assert_eq!(volumes.mob(MobKind::Zombie), 0.5);
    assert_eq!(volumes.mob(MobKind::Skeleton), 0.25);
    assert_eq!(volumes.mob(MobKind::Cow), 1.0, "a friendly one");
    // The hiss is the creeper's, and the bite of the player is not.
    assert_eq!(volumes.sound(Sound::Hiss), 0.125);
    assert_eq!(volumes.sound(Sound::Eat), 0.5);
    volumes.set_mob(MobKind::Mooshroom, 0.0);
    assert_eq!(volumes.sound(Sound::MooshroomMilk), 0.0);
    volumes.set_group(SoundGroup::Master, 0.0);
    for sound in Sound::ALL {
      assert_eq!(volumes.sound(sound), 0.0, "{sound:?}");
    }
  }

  #[test]
  fn r609_a_slider_is_held_to_its_range() {
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Blocks, 7.0);
    volumes.set_mob(MobKind::Vex, 7.0);
    assert_eq!(volumes.group_slider(SoundGroup::Blocks), 1.0);
    assert_eq!(volumes.mob_slider(MobKind::Vex), 2.0);
    volumes.set_group(SoundGroup::Blocks, -1.0);
    volumes.set_mob(MobKind::Vex, -1.0);
    assert_eq!(volumes.group_slider(SoundGroup::Blocks), 0.0);
    assert_eq!(volumes.mob_slider(MobKind::Vex), 0.0);
  }

  #[test]
  fn r609_a_reset_of_the_creatures_keeps_the_groups() {
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Hostile, 0.3);
    let groups_alone = volumes;
    volumes.set_mob(MobKind::Witch, 0.0);
    volumes.set_mob(MobKind::Rabbit, 1.5);
    assert_ne!(volumes, groups_alone);
    volumes.reset_mobs();
    assert_eq!(volumes, groups_alone);
  }
}
