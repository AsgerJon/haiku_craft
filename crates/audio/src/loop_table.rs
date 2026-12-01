//! The recipe of every loop (architecture R384).
//!
//! Row comments cite the spec in brackets. APPROX marks a value the
//! spec does not state. The spec gives no sound files (L5960), so the
//! voices, gains, peaks, and swells below are our own. Each tone's
//! cycles are its hertz times the 4 second loop length, so the tone
//! repeats exactly when the loop does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::loop_recipe::LoopRecipe;
use crate::loop_voice::LoopVoice;
use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// [L6350, L6251] the rain bed under open sky. APPROX: the spec names a
// looping rain sound but gives no sound. Hiss is white noise averaged
// over 4 samples (a cutoff of about 5 kHz), with a slow swell.
const RAIN: LoopRecipe = LoopRecipe {
  peak: 0.5,
  swell_cycles: 5,
  swell_depth: 0.2,
  voices: &[LoopVoice::Noise {
    window: 4,
    gain: 1.0,
  }],
};

// [L6344, L6280] the desert wind on open sand. APPROX: the spec names
// desert wind as a block-triggered ambience (sand), not as a loop, so
// its looping is ours. Rumble is noise averaged over 64 samples (a
// cutoff of about 300 Hz), with gusts of 0.75 Hz.
const WIND: LoopRecipe = LoopRecipe {
  peak: 0.5,
  swell_cycles: 3,
  swell_depth: 0.4,
  voices: &[LoopVoice::Noise {
    window: 64,
    gain: 1.0,
  }],
};

// [L6256, L6291, L6341] the cave bed under the cave mood sound.
// APPROX: the spec names no cave loop, only the mood sound (CaveMood).
// The drone is three tones at 55, 82.5, and 110 Hz (a fifth and an
// octave) over a low rumble, with a 0.5 Hz swell.
const CAVE_DRONE: LoopRecipe = LoopRecipe {
  peak: 0.6,
  swell_cycles: 2,
  swell_depth: 0.3,
  voices: &[
    LoopVoice::Tone {
      cycles: 220,
      gain: 0.5,
    },
    LoopVoice::Tone {
      cycles: 330,
      gain: 0.3,
    },
    LoopVoice::Tone {
      cycles: 440,
      gain: 0.2,
    },
    LoopVoice::Noise {
      window: 512,
      gain: 0.3,
    },
  ],
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The recipe of the loop `sound`.
///
/// # Panics
///
/// When `sound` is not a loop. The loop tests check every loop, so this
/// guards a bug in the call, not a runtime condition.
pub(crate) fn loop_recipe(sound: Sound) -> &'static LoopRecipe {
  match sound {
    Sound::RainLoop => &RAIN,
    Sound::WindLoop => &WIND,
    Sound::CaveDrone => &CAVE_DRONE,
    _ => panic!("{sound:?} is not a loop"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r384_every_loop_has_a_peak_and_voices() {
    for sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
      let spec = loop_recipe(sound);
      assert!(spec.peak > 0.0 && spec.peak <= 1.0, "{sound:?}");
      assert!(!spec.voices.is_empty(), "{sound:?}");
    }
  }

  #[test]
  fn r384_every_tone_has_whole_cycles_and_every_noise_a_window() {
    for sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
      for voice in loop_recipe(sound).voices {
        match *voice {
          LoopVoice::Tone { cycles, gain } => {
            assert!(cycles > 0 && gain > 0.0, "{sound:?}");
          }
          LoopVoice::Noise { window, gain } => {
            assert!(window >= 1 && gain > 0.0, "{sound:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r384_the_cave_drone_is_a_fifth_and_an_octave_over_55_hz() {
    let tones: Vec<u32> = loop_recipe(Sound::CaveDrone)
      .voices
      .iter()
      .filter_map(|voice| match voice {
        LoopVoice::Tone { cycles, .. } => Some(*cycles),
        LoopVoice::Noise { .. } => None,
      })
      .collect();
    assert_eq!(tones, [220, 330, 440]);
  }

  #[test]
  #[should_panic(expected = "is not a loop")]
  fn r384_a_one_shot_has_no_loop_recipe() {
    loop_recipe(Sound::Click);
  }
}
