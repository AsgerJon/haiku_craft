//! Footsteps: the steps of a walk, each played at the player's feet
//! (architecture R385, R452, L6298).
//!
//! `Session::play_footsteps` plans a tick's steps from the walked
//! distance that passed since the last plan. Each step plays at the feet
//! and is heard from the eye (R381), through `Audio::play_footstep_at`.
//! A sprint plans run steps, which play run clips where the family has
//! them (R452).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{
  footsteps_for_walk, BlockSound, Footstep, Gait, STRIDE_BLOCKS,
};
use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The footsteps of a walk from `from` to `to` blocks of walked distance,
/// each with the point it plays at, which is `feet` (R385).
///
/// The steps come from `footsteps_for_walk` with the one-block stride
/// (L6298). `gait` is the walker's gait, which picks the clip pool (R452).
/// `stepping` is false while sneaking, flying, or off the ground, and then
/// no step plays.
///
/// # Panics
///
/// When `from` or `to` is not a finite distance, or `to` is before `from`.
pub(crate) fn plan_footsteps(
  group: BlockSound,
  from: f64,
  to: f64,
  stepping: bool,
  gait: Gait,
  feet: Vec3,
) -> Vec<(Footstep, Vec3)> {
  footsteps_for_walk(group, from, to, STRIDE_BLOCKS, stepping, gait)
    .into_iter()
    .map(|step| (step, feet))
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, RockKind, WoodType};

  /// Where the player's feet stand in these tests.
  fn feet() -> Vec3 {
    Vec3::new(1.5, 64.0, -2.5)
  }

  #[test]
  fn r385_a_walk_over_one_stride_plays_one_step_at_the_feet() {
    let steps =
      plan_footsteps(BlockSound::Stone, 0.0, 1.0, true, Gait::Walk, feet());
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].1, feet());
  }

  #[test]
  fn r385_two_strides_play_two_steps_at_the_feet() {
    let steps =
      plan_footsteps(BlockSound::Stone, 0.5, 2.5, true, Gait::Walk, feet());
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|(_, at)| *at == feet()));
  }

  #[test]
  fn r385_standing_still_plays_no_step() {
    let steps =
      plan_footsteps(BlockSound::Stone, 3.5, 3.5, true, Gait::Walk, feet());
    assert!(steps.is_empty());
  }

  #[test]
  fn r385_the_step_uses_the_group_under_the_feet() {
    let wood = BlockSound::of_kind(BlockKind::Planks(WoodType::Oak));
    assert_eq!(wood, BlockSound::Wood);
    let steps = plan_footsteps(wood, 0.0, 1.0, true, Gait::Walk, feet());
    assert_stepped_from(&steps, BlockSound::Wood);
    let rock = BlockSound::of_kind(BlockKind::Rock(RockKind::Stone));
    assert_eq!(rock, BlockSound::Stone);
    let steps = plan_footsteps(rock, 0.0, 1.0, true, Gait::Walk, feet());
    assert_stepped_from(&steps, BlockSound::Stone);
  }

  #[test]
  fn r385_air_under_the_feet_plays_no_step() {
    let air = BlockSound::of_kind(BlockKind::Air);
    let steps = plan_footsteps(air, 0.0, 1.0, true, Gait::Walk, feet());
    assert!(steps.is_empty());
  }

  #[test]
  fn r452_a_sprint_plans_run_steps() {
    let steps =
      plan_footsteps(BlockSound::Stone, 0.0, 2.0, true, Gait::Run, feet());
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|(step, _)| step.gait == Gait::Run));
  }

  #[test]
  fn r385_sneaking_or_flying_plays_no_step() {
    let steps =
      plan_footsteps(BlockSound::Stone, 0.0, 5.0, false, Gait::Walk, feet());
    assert!(steps.is_empty());
  }

  /// Asserts that every step plays from the family of `group`.
  fn assert_stepped_from(steps: &[(Footstep, Vec3)], group: BlockSound) {
    let set = group.step_set().expect("a walked block has a step set");
    assert!(!steps.is_empty(), "no step was planned");
    for (step, _) in steps {
      assert_eq!(step.family, set);
    }
  }
}
