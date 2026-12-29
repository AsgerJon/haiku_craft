//! EndPlans: the three great plans of the End, which are worked out once in
//! a run of the game and then kept (R720).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::great_ship_plan::ShipPlan;
use crate::stage_book::StageBook;
use crate::town_plan::TownPlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stage of the dragon, the town at the harbour and the great End ship,
/// block by block.
///
/// Whoever asks for one of them first works it out, and everybody else who
/// asks waits for him. That was the tick in which the first land of the End
/// was finished, and by the logs of the owner it took 145 to 330 ms.
pub struct EndPlans;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndPlans {
  /// Works out those that are not there yet, for a thread that nobody waits
  /// for.
  pub fn draw() {
    StageBook::get();
    TownPlan::get();
    ShipPlan::get();
  }

  /// Whether all three are there, so that asking for them costs nothing.
  pub fn are_drawn() -> bool {
    StageBook::is_there() && TownPlan::is_there() && ShipPlan::is_there()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r720_the_plans_are_there_once_they_are_drawn() {
    EndPlans::draw();
    assert!(EndPlans::are_drawn());
    let book = StageBook::get();
    EndPlans::draw();
    assert!(std::ptr::eq(book, StageBook::get()), "they are drawn once");
  }
}
