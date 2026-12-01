//! Footsteps: the steps a walk plays, and the stride that spaces them
//! (architecture R382).
//!
//! The spec plays a footstep each time the walked distance passes the
//! next threshold, and the threshold then advances (L6298). A walk that
//! crosses thresholds plays one step for each. The spec gives no
//! shorter stride while sprinting, so none is built. Walking that is
//! sneaking, flying, or off the ground plays no steps (L6298), and the
//! caller passes `stepping` as false then.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_sound::BlockSound;
use crate::sound::Sound;
use crate::step_set::StepSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Distance walked per footstep, in blocks.
///
/// APPROX: the spec infers one whole block of travel and says the exact
/// distance is unverified (L6298, L6358).
pub const STRIDE_BLOCKS: f64 = 1.0;

/// Gain of a footstep before the group's volume multiplier.
///
/// The spec gives the step volume as the sound type's volume times 0.15
/// (L6299), so a footstep of a group plays at `STEP_GAIN` times
/// `BlockSound::volume`.
pub const STEP_GAIN: f32 = 0.15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One footstep to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footstep {
  /// The sound: one variant of the group's footstep set.
  pub sound: Sound,
  /// The gain to play it at: `STEP_GAIN` times the group's volume.
  pub gain: f32,
  /// The group's pitch multiplier (L6295).
  ///
  /// GAP: playback does not resample the buffer, so this is recorded
  /// but not yet applied to the sound.
  pub pitch: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The footsteps that a walk over `group` plays, in order.
///
/// `from` and `to` are the walked distance in blocks before and after
/// the walk, with `to` at least `from`. Each threshold `k * stride`
/// that lies in `(from, to]` plays one step, and step `k` takes variant
/// `k` modulo the set's variant count. A walk of zero distance plays
/// nothing. `stepping` is false while sneaking, flying, or off the
/// ground, and then no step plays. A group with no step set (the silent
/// group) plays nothing.
///
/// # Panics
///
/// Panics if `from` is negative or not finite, if `to` is before `from`
/// or not finite, or if `stride` is not a finite number above 0.
pub fn footsteps_for_walk(
  group: BlockSound,
  from: f64,
  to: f64,
  stride: f64,
  stepping: bool,
) -> Vec<Footstep> {
  assert!(from.is_finite() && from >= 0.0, "walk starts at {from}");
  assert!(to.is_finite() && to >= from, "walk ends at {to}, before {from}");
  assert!(stride.is_finite() && stride > 0.0, "stride is {stride}");
  let set = match group.step_set() {
    Some(set) if stepping => set,
    _ => return Vec::new(),
  };
  let first = (from / stride).floor() as u64 + 1;
  let last = (to / stride).floor() as u64;
  let variants = StepSet::VARIANTS as u64;
  (first..=last)
    .map(|k| Footstep {
      sound: set.sound((k % variants) as usize),
      gain: STEP_GAIN * group.volume(),
      pitch: group.pitch(),
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The steps of a walk of `to` blocks from the start, on stone.
  fn steps_to(to: f64, stride: f64) -> Vec<Footstep> {
    footsteps_for_walk(BlockSound::Stone, 0.0, to, stride, true)
  }

  #[test]
  fn r382_the_stride_is_one_block() {
    assert_eq!(STRIDE_BLOCKS, 1.0);
  }

  #[test]
  fn r382_a_step_fires_for_each_stride_of_distance() {
    assert_eq!(steps_to(3.0, 1.0).len(), 3);
    assert_eq!(steps_to(2.5, 1.0).len(), 2);
    assert_eq!(steps_to(10.0, 0.5).len(), 20);
  }

  #[test]
  fn r382_no_step_fires_for_zero_distance() {
    assert!(steps_to(0.0, STRIDE_BLOCKS).is_empty());
    let walk = footsteps_for_walk(BlockSound::Stone, 2.0, 2.0, 1.0, true);
    assert!(walk.is_empty());
    let short = footsteps_for_walk(BlockSound::Stone, 0.0, 0.9, 1.0, true);
    assert!(short.is_empty());
  }

  #[test]
  fn r382_split_walks_give_the_steps_of_the_whole() {
    // Quarter-block pieces are exact in binary, so no rounding enters.
    let mut count = 0;
    for piece in 0..29 {
      let from = f64::from(piece) * 0.25;
      let to = from + 0.25;
      count += footsteps_for_walk(
        BlockSound::Stone,
        from,
        to,
        STRIDE_BLOCKS,
        true,
      )
      .len();
    }
    assert_eq!(count, steps_to(7.25, STRIDE_BLOCKS).len());
    assert_eq!(count, 7);
  }

  #[test]
  fn r382_the_steps_take_the_variants_in_turn() {
    let sounds: Vec<Sound> =
      steps_to(3.0, 1.0).iter().map(|step| step.sound).collect();
    let stone = StepSet::Stone;
    assert_eq!(
      sounds,
      [stone.sound(1), stone.sound(2), stone.sound(0)].to_vec()
    );
  }

  #[test]
  fn r382_a_group_plays_only_its_own_set() {
    let steps = footsteps_for_walk(BlockSound::Wood, 0.0, 6.0, 1.0, true);
    assert_eq!(steps.len(), 6);
    let variants: Vec<Sound> = (0..StepSet::VARIANTS)
      .map(|v| StepSet::Wood.sound(v))
      .collect();
    for step in steps {
      assert!(variants.contains(&step.sound), "{:?}", step.sound);
    }
  }

  #[test]
  fn r382_the_silent_group_plays_no_steps() {
    let steps = footsteps_for_walk(BlockSound::Empty, 0.0, 5.0, 1.0, true);
    assert!(steps.is_empty());
  }

  #[test]
  fn r382_sneaking_or_flying_plays_no_steps() {
    let steps = footsteps_for_walk(BlockSound::Stone, 0.0, 5.0, 1.0, false);
    assert!(steps.is_empty());
  }

  #[test]
  fn r382_the_anvil_step_plays_at_0_045() {
    let steps = footsteps_for_walk(BlockSound::Anvil, 0.0, 1.0, 1.0, true);
    assert_eq!(steps.len(), 1);
    assert!((steps[0].gain - 0.045).abs() < 1e-6, "{}", steps[0].gain);
  }

  #[test]
  fn r382_a_plain_step_plays_at_0_15() {
    let steps = steps_to(1.0, STRIDE_BLOCKS);
    assert!((steps[0].gain - STEP_GAIN).abs() < 1e-6);
    assert_eq!(STEP_GAIN, 0.15);
  }

  #[test]
  fn r382_the_metal_step_carries_pitch_1_5() {
    let steps = footsteps_for_walk(BlockSound::Metal, 0.0, 1.0, 1.0, true);
    assert_eq!(steps[0].pitch, 1.5);
  }

  #[test]
  #[should_panic(expected = "before")]
  fn r382_a_walk_cannot_run_backwards() {
    footsteps_for_walk(BlockSound::Stone, 2.0, 1.0, 1.0, true);
  }

  #[test]
  #[should_panic(expected = "stride")]
  fn r382_a_zero_stride_is_refused() {
    footsteps_for_walk(BlockSound::Stone, 0.0, 1.0, 0.0, true);
  }
}
