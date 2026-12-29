//! The numbers of the voices of the creatures (R608), in one place for the
//! owner to tune.
//!
//! APPROX: every number here is our own but the two plain volumes. The
//! documents name the sounds (L6269 to L6272) and say nothing about how
//! often a creature speaks, how long its steps are and how high a young one
//! sounds.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::VoicePlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The numbers of the voices of the creatures (APPROX, own values, R608).
///
/// What comes of them: one zombie near the player speaks every 5 to 15
/// seconds, and twice soon after it takes him for its target. Twenty of them
/// are heard about every two and a half seconds and never twice within two,
/// and twenty sheep about every five seconds.
pub const VOICE_PLAN: VoicePlan = VoicePlan {
  // A sound at volume 1 carries 16 blocks, and is at an eighth of its level
  // at 14.
  heard_within: 14.0,
  // The loudest sounds of a creature, at volume 2, carry 32.
  ready_within: 32.0,
  hostile_wait: (100, 300),
  other_wait: (200, 800),
  hostile_gap: 40,
  other_gap: 80,
  roused_wait: (5, 20),
  // One that comes from afar speaks first at 14 blocks, where it is hardly
  // heard, and strikes from 2. A zombie needs some 97 ticks for that, a
  // wither skeleton 71 and a young zombie 64, so each speaks again before
  // its blow: a zombie at 6.5 to 9 blocks, those two at 3 to 7.
  second_wait: (42, 60),
  calm_ticks: 100,
  ache_gap: 8,
  // A blast in a pen would else begin every death at the same moment.
  most_blows: 6,
  // 1.2 blocks for a zombie, 0.75 for a hen, 1.45 for an iron golem.
  stride: (0.5, 0.35),
  step_gap: 2,
  pitch_spread: 0.08,
  young_pitch: 1.4,
  pant_share: 0.4,
  purr_share: 0.4,
  work_share: 0.5,
  golem_parts: 4.0,
  // "Step volume is the sound type's volume times 0.15" (L6299).
  plain_step: 0.15,
  // The sound volume spec has 1.0 for an event without a number ("Gaps").
  plain_volume: 1.0,
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r608_the_plan_is_in_order() {
    let plan = VOICE_PLAN;
    let waits = [
      plan.hostile_wait,
      plan.other_wait,
      plan.roused_wait,
      plan.second_wait,
    ];
    for (least, most) in waits {
      assert!(0 < least && least < most, "{least} to {most}");
    }
    let gap = i32::try_from(plan.hostile_gap).expect("a short time");
    assert!(gap < plan.second_wait.0, "its own gap leaves the second time");
    assert!(plan.second_wait.1 < plan.hostile_wait.0, "and it comes sooner");
    assert!(plan.heard_within < 16.0, "nobody speaks out of hearing");
    assert!(plan.heard_within < plan.ready_within);
    assert!(plan.hostile_gap < plan.other_gap, "danger comes first");
    // A young one is higher than any grown one, and within the pitches that
    // are played, 0.5 to 2 (L6259).
    let (high, low) = (1.0 + plan.pitch_spread, 1.0 - plan.pitch_spread);
    assert!(plan.young_pitch * low > high);
    assert!(plan.young_pitch * high < 2.0);
  }
}
