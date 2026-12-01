//! The footstep sets: the families of step sound that the block groups
//! play (architecture R382).
//!
//! The spec gives a step rule for every block (L6293 to L6299) but no
//! step sound for any group, so the sets, their variants, and the
//! grouping of `BlockSound::step_set` are APPROX. Each set has
//! `StepSet::VARIANTS` generated sounds, and a step takes them in turn.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sound of every variant of every set, indexed by
/// `StepSet::index` and then by the variant.
const STEP_SOUNDS: [[Sound; StepSet::VARIANTS]; StepSet::COUNT] = [
  [Sound::StepStone1, Sound::StepStone2, Sound::StepStone3],
  [Sound::StepWood1, Sound::StepWood2, Sound::StepWood3],
  [Sound::StepGrass1, Sound::StepGrass2, Sound::StepGrass3],
  [Sound::StepGravel1, Sound::StepGravel2, Sound::StepGravel3],
  [Sound::StepSand1, Sound::StepSand2, Sound::StepSand3],
  [Sound::StepSnow1, Sound::StepSnow2, Sound::StepSnow3],
  [Sound::StepMetal1, Sound::StepMetal2, Sound::StepMetal3],
  [Sound::StepGlass1, Sound::StepGlass2, Sound::StepGlass3],
  [Sound::StepSoft1, Sound::StepSoft2, Sound::StepSoft3],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One family of footstep sounds, shared by the block groups that
/// sound alike.
///
/// APPROX: the families and their grouping are our own; the spec names
/// the block groups (L6295) but no step sound for any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepSet {
  /// Hard rock and stone-like blocks.
  Stone,
  /// Planks, logs, bamboo, shelves, and other wood.
  Wood,
  /// Plants, leaves, fungi, and soft earth.
  Grass,
  /// Loose gravel.
  Gravel,
  /// Loose sand, soul sand, and sulfur powder.
  Sand,
  /// Snow and powder snow.
  Snow,
  /// Metal blocks, copper, chains, and the spawner and vault blocks.
  Metal,
  /// Glass and amethyst crystal.
  Glass,
  /// Wool, sponge, slime, honey, and other soft blocks.
  Soft,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StepSet {
  /// Number of footstep sets, the length of `StepSet::ALL`.
  pub const COUNT: usize = 9;

  /// Footstep variants per set, taken in turn by successive steps.
  ///
  /// APPROX: the spec names no variants (L6295 gives only the sound
  /// types). Three is our own choice.
  pub const VARIANTS: usize = 3;

  /// Every footstep set, in declaration order.
  pub const ALL: [StepSet; StepSet::COUNT] = [
    StepSet::Stone,
    StepSet::Wood,
    StepSet::Grass,
    StepSet::Gravel,
    StepSet::Sand,
    StepSet::Snow,
    StepSet::Metal,
    StepSet::Glass,
    StepSet::Soft,
  ];

  /// Position of this set in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The sound of variant `variant` of this set.
  ///
  /// # Panics
  ///
  /// Panics if `variant` is not below `StepSet::VARIANTS`.
  pub fn sound(self, variant: usize) -> Sound {
    assert!(
      variant < StepSet::VARIANTS,
      "{self:?} has {} variants, not {variant}",
      StepSet::VARIANTS
    );
    STEP_SOUNDS[self.index()][variant]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::synth::generate;

  /// Samples in the last millisecond of a sound at the bank rate.
  const TAIL_SAMPLES: usize = 44;

  /// Largest share of the body peak the final millisecond may reach.
  const TAIL_SHARE: f32 = 0.1;

  #[test]
  fn r382_there_are_9_step_sets() {
    assert_eq!(StepSet::COUNT, 9);
    assert_eq!(StepSet::ALL.len(), StepSet::COUNT);
  }

  #[test]
  fn r382_the_index_follows_the_all_order() {
    for (position, set) in StepSet::ALL.iter().enumerate() {
      assert_eq!(set.index(), position);
    }
  }

  #[test]
  fn r382_three_variants_per_set() {
    assert_eq!(StepSet::VARIANTS, 3);
  }

  #[test]
  fn r382_every_set_variant_is_its_own_sound() {
    let mut sounds = Vec::new();
    for set in StepSet::ALL {
      for variant in 0..StepSet::VARIANTS {
        let sound = set.sound(variant);
        assert!(Sound::ALL.contains(&sound), "{sound:?}");
        assert!(!sounds.contains(&sound), "{sound:?} is shared");
        sounds.push(sound);
      }
    }
    assert_eq!(sounds.len(), StepSet::COUNT * StepSet::VARIANTS);
  }

  #[test]
  #[should_panic(expected = "variants")]
  fn r382_a_variant_past_the_last_is_refused() {
    StepSet::Stone.sound(StepSet::VARIANTS);
  }

  #[test]
  fn r382_every_step_sound_is_bounded_and_ends_in_silence() {
    for set in StepSet::ALL {
      for variant in 0..StepSet::VARIANTS {
        let sound = set.sound(variant);
        let buffer = generate(sound);
        for sample in &buffer {
          assert!((-1.0..=1.0).contains(sample), "{sound:?}: {sample}");
        }
        assert_eq!(buffer.last(), Some(&0.0), "{sound:?}");
        let split = buffer.len() - TAIL_SAMPLES;
        let peak = |part: &[f32]| {
          part.iter().fold(0.0_f32, |m, x| m.max(x.abs()))
        };
        let body = peak(&buffer[..split]);
        let tail = peak(&buffer[split..]);
        assert!(tail <= TAIL_SHARE * body, "{sound:?}: {tail}");
      }
    }
  }
}
