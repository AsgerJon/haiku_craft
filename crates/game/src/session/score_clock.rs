//! ScoreClock: the clocks by which the score of the dragon goes
//! (docs/dragon_design.md, 10.6; R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::DragonAct;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A clock of the story, each of which has a table of its own
/// (`score_rows.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScoreClock {
  /// She comes: the ticks of `DragonAct::Coming`.
  Coming,
  /// A crystal: the ticks since its glass broke, which run on when it has
  /// blown up.
  Crystal,
  /// Nothing is left of a tower: the ticks since then.
  Ruin,
  /// The lock breaks: the ticks of `DragonAct::LockBreaks`.
  Lock,
  /// Her end by arrows.
  ByArrows,
  /// Her end by hand.
  ByHand,
  /// The island breaks: the ticks of `DragonAct::Falling`.
  Wreck,
  /// The fall: the ticks that are left until he lands.
  Fall,
  /// The ticks since he has landed.
  Landing,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreClock {
  /// The one that runs through the act `act`, or `None` for an act that has
  /// no table.
  pub(super) fn of(act: DragonAct) -> Option<ScoreClock> {
    match act {
      DragonAct::Coming => Some(ScoreClock::Coming),
      DragonAct::LockBreaks => Some(ScoreClock::Lock),
      DragonAct::ByArrows => Some(ScoreClock::ByArrows),
      DragonAct::ByHand => Some(ScoreClock::ByHand),
      DragonAct::Falling => Some(ScoreClock::Wreck),
      DragonAct::Unmet
      | DragonAct::Circling
      | DragonAct::Angry
      | DragonAct::Gone => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
