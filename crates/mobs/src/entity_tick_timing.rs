//! EntityTickTiming: the wall time of the parts of one entity tick (stage
//! 10b).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The wall time of each part of the last `EntityStore::tick` (stage 10b).
///
/// Every part is timed on the calling thread and is zero when it did not
/// run. The parts do not overlap, so the step of an entity that is neither
/// a mob nor an item or orb is in none of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityTickTiming {
  /// The steps of the mobs, each with the follow-up of the mob, but
  /// without `routes`.
  pub mob_ticks: Duration,
  /// The steps of the item drops and the experience orbs.
  pub item_ticks: Duration,
  /// The removal checks of the frozen and the distant mobs.
  pub sweep: Duration,
  /// The breeding of the pairs of animals that met, and what the villagers
  /// do together or pick up (R575), without `routes`.
  pub breeding: Duration,
  /// The searches of the villagers for a way (R577).
  pub routes: Duration,
}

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
  fn the_default_timing_is_all_zero() {
    let timing = EntityTickTiming::default();
    assert_eq!(timing.mob_ticks, Duration::ZERO);
    assert_eq!(timing.item_ticks, Duration::ZERO);
    assert_eq!(timing.sweep, Duration::ZERO);
    assert_eq!(timing.breeding, Duration::ZERO);
    assert_eq!(timing.routes, Duration::ZERO);
  }
}
