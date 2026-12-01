//! The fade of ambient loops when the choice changes (architecture R384).
//!
//! A loop fades in and out over 40 ticks (L6339). Each tick a loop's
//! gain moves toward its target by at most one fortieth, so a loop that
//! is left fades down to silence, and the one entered fades up to its
//! level, both in 2 seconds.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ambient_choice::AmbientChoice;
use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks of a full fade in or out of a loop (L6339, 40 ticks, 2 s).
pub const FADE_TICKS: u32 = 40;

/// Largest change of a loop's gain in one tick.
const FADE_STEP: f32 = 1.0 / FADE_TICKS as f32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The gain of every loop, moved toward the choice each tick.
///
/// Gains are kept per `Sound::index`, and only loops are ever set; every
/// other slot stays at 0. The fader is a value the game holds, so the
/// fade survives a change of choice.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopFader {
  /// The gain of each sound, from 0 to 1, indexed by `Sound::index`.
  gains: [f32; Sound::COUNT],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Moves `level` toward `target` by at most one tick of the fade.
///
/// The result lies between `level` and `target`, and it reaches
/// `target` once the gap is at most one step. A full fade from 0 to 1
/// takes `FADE_TICKS` ticks (L6339).
///
/// # Panics
///
/// When `level` or `target` is outside 0 to 1.
pub fn fade_toward(level: f32, target: f32) -> f32 {
  assert!((0.0..=1.0).contains(&level), "level {level} outside 0..=1");
  assert!(
    (0.0..=1.0).contains(&target),
    "target {target} outside 0..=1"
  );
  let delta = target - level;
  if delta.abs() <= FADE_STEP {
    target
  } else if delta > 0.0 {
    level + FADE_STEP
  } else {
    level - FADE_STEP
  }
}

impl LoopFader {
  /// A fader with every loop silent.
  pub fn new() -> LoopFader {
    LoopFader {
      gains: [0.0; Sound::COUNT],
    }
  }

  /// Moves every loop one tick toward the choice (R384).
  ///
  /// The chosen loop moves toward its level; every other loop moves
  /// toward 0. A silent choice fades all loops out.
  pub fn step(&mut self, choice: AmbientChoice) {
    for sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
      let target = if choice.sound == Some(sound) {
        choice.level
      } else {
        0.0
      };
      let slot = &mut self.gains[sound.index()];
      *slot = fade_toward(*slot, target);
    }
  }

  /// The current gain of `sound`, from 0 to 1. It is 0 for a sound that
  /// is not a loop.
  pub fn gain(&self, sound: Sound) -> f32 {
    self.gains[sound.index()]
  }
}

impl Default for LoopFader {
  fn default() -> LoopFader {
    LoopFader::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The levels the fade tests walk through, from 0 to 1 in tenths.
  fn grid() -> Vec<f32> {
    (0..=10).map(|k| k as f32 / 10.0).collect()
  }

  #[test]
  fn r384_a_full_fade_takes_forty_ticks() {
    let mut gain = 0.0_f32;
    for _ in 0..FADE_TICKS - 1 {
      gain = fade_toward(gain, 1.0);
    }
    assert!(gain < 0.99, "{gain}");
    gain = fade_toward(gain, 1.0);
    assert!((gain - 1.0).abs() < 1e-5, "{gain}");
  }

  #[test]
  fn r384_the_fade_is_bounded_by_one_step() {
    for level in grid() {
      for target in grid() {
        let next = fade_toward(level, target);
        assert!((next - level).abs() <= FADE_STEP + 1e-6);
        let (low, high) = (level.min(target), level.max(target));
        assert!((low..=high).contains(&next), "{level} to {target}");
      }
    }
  }

  #[test]
  fn r384_the_fade_is_monotonic_toward_its_target() {
    let mut up = 0.0_f32;
    let mut down = 1.0_f32;
    for _ in 0..(2 * FADE_TICKS) {
      let next_up = fade_toward(up, 1.0);
      let next_down = fade_toward(down, 0.0);
      assert!(next_up >= up && next_up <= 1.0);
      assert!(next_down <= down && next_down >= 0.0);
      up = next_up;
      down = next_down;
    }
    assert!((up - 1.0).abs() < 1e-5);
    assert!(down < 1e-5);
  }

  #[test]
  fn r384_the_fade_holds_at_its_target() {
    for level in grid() {
      assert_eq!(fade_toward(level, level), level);
    }
  }

  #[test]
  #[should_panic(expected = "outside 0..=1")]
  fn r384_a_target_above_one_is_refused() {
    fade_toward(0.5, 1.5);
  }

  #[test]
  fn r384_switching_loops_fades_the_old_one_out() {
    let cave = AmbientChoice {
      sound: Some(Sound::CaveDrone),
      level: 1.0,
    };
    let rain = AmbientChoice {
      sound: Some(Sound::RainLoop),
      level: 1.0,
    };
    let mut fader = LoopFader::new();
    for _ in 0..FADE_TICKS {
      fader.step(cave);
    }
    assert!((fader.gain(Sound::CaveDrone) - 1.0).abs() < 1e-5);
    let mut before = fader.gain(Sound::CaveDrone);
    for _ in 0..FADE_TICKS {
      fader.step(rain);
      let now = fader.gain(Sound::CaveDrone);
      assert!(now <= before, "{now} after {before}");
      before = now;
    }
    assert!(fader.gain(Sound::CaveDrone) < 1e-5);
    assert!((fader.gain(Sound::RainLoop) - 1.0).abs() < 1e-5);
  }

  #[test]
  fn r384_a_silent_choice_fades_every_loop_out() {
    let cave = AmbientChoice {
      sound: Some(Sound::CaveDrone),
      level: 1.0,
    };
    let silent = AmbientChoice {
      sound: None,
      level: 0.0,
    };
    let mut fader = LoopFader::new();
    for _ in 0..FADE_TICKS {
      fader.step(cave);
    }
    for _ in 0..FADE_TICKS {
      fader.step(silent);
    }
    for sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
      assert!(fader.gain(sound) < 1e-5, "{sound:?}");
    }
  }

  #[test]
  fn r384_the_gains_stay_within_zero_and_one() {
    let mut fader = LoopFader::default();
    let levels = [0.0, 0.3, 1.0];
    for (k, level) in levels.iter().cycle().take(90).enumerate() {
      let sound = if k % 2 == 0 {
        Some(Sound::WindLoop)
      } else {
        Some(Sound::RainLoop)
      };
      fader.step(AmbientChoice {
        sound,
        level: *level,
      });
      for loop_sound in Sound::ALL.into_iter().filter(|s| s.is_loop()) {
        let gain = fader.gain(loop_sound);
        assert!((0.0..=1.0).contains(&gain), "{loop_sound:?}: {gain}");
      }
    }
  }
}
