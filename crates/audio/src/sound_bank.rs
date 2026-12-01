//! The cache of every generated sound (architecture R378).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::sound::Sound;
use crate::synth::generate;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every sound of the bank, generated once and kept for reuse.
///
/// Building the bank renders each `Sound` exactly once. `get` lends the
/// stored buffer, so no sound is generated again while the game runs.
pub struct SoundBank {
  /// One buffer per sound, indexed by `Sound::index`.
  buffers: Vec<Vec<f32>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundBank {
  /// Renders every sound once. Needs no sound device.
  pub fn new() -> SoundBank {
    let buffers = Sound::ALL.iter().map(|sound| generate(*sound)).collect();
    SoundBank { buffers }
  }

  /// The mono samples of `sound`, at `SAMPLE_RATE_HZ`.
  pub fn get(&self, sound: Sound) -> &[f32] {
    &self.buffers[sound.index()]
  }
}

impl Default for SoundBank {
  fn default() -> SoundBank {
    SoundBank::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::mob_voice::MobVoice;
  use haiku_content::MobKind;

  /// Samples in the last millisecond of a sound at the bank rate.
  const TAIL_SAMPLES: usize = 44;

  /// Largest share of the body peak the final millisecond may reach.
  const TAIL_SHARE: f32 = 0.1;

  #[test]
  fn r378_the_bank_holds_one_buffer_per_sound() {
    let bank = SoundBank::new();
    assert_eq!(bank.buffers.len(), Sound::COUNT);
  }

  #[test]
  fn r378_every_sound_is_non_empty() {
    let bank = SoundBank::new();
    for sound in Sound::ALL {
      assert!(!bank.get(sound).is_empty(), "{sound:?}");
    }
  }

  #[test]
  fn r378_every_sample_is_within_minus_one_and_one() {
    let bank = SoundBank::new();
    for sound in Sound::ALL {
      for sample in bank.get(sound) {
        assert!((-1.0..=1.0).contains(sample), "{sound:?}: {sample}");
      }
    }
  }

  #[test]
  fn r378_the_same_sound_gives_the_same_samples_on_every_call() {
    for sound in Sound::ALL {
      assert_eq!(generate(sound), generate(sound), "{sound:?}");
    }
    let first = SoundBank::new();
    let second = SoundBank::new();
    for sound in Sound::ALL {
      assert_eq!(first.get(sound), second.get(sound), "{sound:?}");
    }
  }

  #[test]
  fn r378_each_sound_ends_in_silence() {
    // R384: a loop ends mid-wave by design, so only one-shots are here.
    let bank = SoundBank::new();
    for sound in Sound::ALL.into_iter().filter(|s| !s.is_loop()) {
      let buffer = bank.get(sound);
      assert_eq!(buffer.last(), Some(&0.0), "{sound:?}");
      let split = buffer.len() - TAIL_SAMPLES;
      let body = buffer[..split].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
      let tail = buffer[split..].iter().fold(0.0_f32, |m, x| m.max(x.abs()));
      assert!(tail <= TAIL_SHARE * body, "{sound:?}: {tail}");
    }
  }

  #[test]
  fn r383_every_mob_voice_is_bounded_and_ends_in_silence() {
    let bank = SoundBank::new();
    for kind in MobKind::ALL {
      for sound in MobVoice::of(kind).sounds() {
        let buffer = bank.get(sound);
        assert!(!buffer.is_empty(), "{kind:?}: {sound:?}");
        for sample in buffer {
          assert!((-1.0..=1.0).contains(sample), "{sound:?}: {sample}");
        }
        assert_eq!(buffer.last(), Some(&0.0), "{sound:?}");
        let largest = |s: &[f32]| {
          s.iter().fold(0.0_f32, |m, x| m.max(x.abs()))
        };
        let split = buffer.len() - TAIL_SAMPLES;
        let body = largest(&buffer[..split]);
        let tail = largest(&buffer[split..]);
        assert!(body > 0.0, "{sound:?} is silent");
        assert!(tail <= TAIL_SHARE * body, "{sound:?}: {tail}");
      }
    }
  }

  #[test]
  fn r378_the_bank_hands_out_the_same_buffer_every_time() {
    let bank = SoundBank::new();
    for sound in Sound::ALL {
      assert!(std::ptr::eq(bank.get(sound), bank.get(sound)), "{sound:?}");
      assert_eq!(bank.get(sound), generate(sound).as_slice(), "{sound:?}");
    }
  }

  #[test]
  fn r384_every_loop_is_in_the_bank_at_its_full_length() {
    let bank = SoundBank::new();
    for sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
      assert_eq!(bank.get(sound).len(), 176_400, "{sound:?}");
    }
  }
}
