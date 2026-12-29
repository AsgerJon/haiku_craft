//! VoicePlan: how often, how near and at what pitch the creatures are heard
//! (R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How often, how near and at what pitch the creatures are heard. The
/// numbers are in `VOICE_PLAN`. Every time is in ticks and every length in
/// blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoicePlan {
  /// How far a creature may be from the player to speak of its own accord
  /// and for its steps to be heard.
  pub heard_within: f64,
  /// How far a creature may be for any sound of it to be asked for. The
  /// clips of its kind are decoded when it comes as near as that.
  pub ready_within: f64,
  /// The shortest and the longest wait of a hostile creature between two
  /// times that it speaks of its own accord.
  pub hostile_wait: (i32, i32),
  /// The same for every other creature.
  pub other_wait: (i32, i32),
  /// How long no hostile creature speaks of its own accord after another one
  /// has, however many there are. One whose time comes meanwhile stays
  /// silent and waits anew, but one that has just taken the player for its
  /// target keeps its turn.
  pub hostile_gap: u32,
  /// The same for all other creatures together.
  pub other_gap: u32,
  /// The wait of a creature that has just taken the player for its target.
  pub roused_wait: (i32, i32),
  /// The wait of that creature after it has spoken so, up to the second
  /// time.
  pub second_wait: (i32, i32),
  /// How long it must have left him alone to be roused by him again.
  pub calm_ticks: u32,
  /// How long no creature is heard to suffer from fire, poison and the like
  /// after another one was.
  pub ache_gap: u32,
  /// The most creatures near the player that are heard to be hurt or to die
  /// in one tick.
  pub most_blows: u32,
  /// The length of a step: this much, and so much more for each block of the
  /// height of the body.
  pub stride: (f64, f64),
  /// How long no step of a creature is heard after another one. Of those
  /// that fall into one tick the nearest is heard.
  pub step_gap: u32,
  /// How far the pitch of a creature may lie from 1, up or down.
  pub pitch_spread: f32,
  /// The pitch of a young creature that has no clips of its own.
  pub young_pitch: f32,
  /// How often a tamed wolf that speaks pants, from 0 to 1.
  pub pant_share: f64,
  /// How often a tamed cat that speaks purrs.
  pub purr_share: f64,
  /// How often a villager at its job site that speaks is heard at work.
  pub work_share: f64,
  /// Into how many parts the health of an iron golem falls: with each that
  /// it loses it cracks.
  pub golem_parts: f32,
  /// The volume of a step whose event the table lists without a number.
  pub plain_step: f32,
  /// The volume of any other such event.
  pub plain_volume: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
