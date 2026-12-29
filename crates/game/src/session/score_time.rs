//! ScoreTime: where the story of the dragon stands, as far as the score goes
//! by it (docs/dragon_design.md, 10.6; R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{DragonAct, DragonRecord, Tower};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The part of the record of the story that light and sound go by: without
/// the stones and the town, so it is taken anew in every tick and frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScoreTime {
  /// The act that goes on.
  pub(super) act: DragonAct,
  /// The ticks of this act so far.
  pub(super) clock: u32,
  /// The parts of her heart that are left, 6 to 0.
  pub(super) hearts: u8,
  /// The four towers.
  pub(super) towers: [Tower; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreTime {
  /// What the score reads of `record`.
  pub(super) fn of(record: &DragonRecord) -> ScoreTime {
    ScoreTime {
      act: record.act,
      clock: record.clock,
      hearts: record.hearts,
      towers: record.towers,
    }
  }

  /// Whether a crystal lies on its floor and its time runs down.
  pub(super) fn is_ticking(&self) -> bool {
    self.towers.iter().any(|tower| tower.left().is_some())
  }

  /// Whether one of her two ends goes on, before the explosion.
  pub(super) fn is_her_end(&self) -> bool {
    matches!(self.act, DragonAct::ByArrows | DragonAct::ByHand)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
