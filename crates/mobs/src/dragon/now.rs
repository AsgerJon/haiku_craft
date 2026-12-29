//! Now: what the fight with the dragon goes by in one tick
//! (docs/dragon_design.md, 14.4; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::DragonRecord;

use super::foe::Foe;
use super::land::Land;
use super::skyline::Skyline;
use super::ways::chase::{pass_speed, Chase};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The story, the player and the land, as they are given to
/// `DragonFight::tick`, and what follows from them.
#[derive(Clone, Copy)]
pub(crate) struct Now<'a> {
  /// The record, whose clocks have moved already.
  pub(crate) story: &'a DragonRecord,
  /// The player, if there is anybody to fight.
  pub(crate) foe: Option<&'a Foe>,
  /// The land.
  pub(crate) land: &'a Land<'a>,
  /// The stage with what stands on it.
  pub(crate) sky: Skyline,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Now<'_> {
  /// How many parts of her heart are gone.
  pub(crate) fn lost(&self) -> u8 {
    DragonRecord::HEARTS.saturating_sub(self.story.hearts)
  }

  /// The hunt for him, whose line goes by `aside` blocks beside him.
  pub(crate) fn chase(&self, aside: f64) -> Chase<'_> {
    Chase {
      sky: &self.sky,
      land: self.land,
      speed: pass_speed(self.lost()),
      aside,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
