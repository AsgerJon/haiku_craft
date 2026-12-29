//! Drift: what is added to a dock place to get the place in the land where
//! it is seen, at the last tick and at this one.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockPos, Vec3, DOCKS_SHIFT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The drift of a space of the End.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drift {
  /// The drift at the last tick.
  pub prev: Vec3,
  /// The drift at this tick.
  pub now: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Drift {
  /// The drift of the land itself.
  pub const NONE: Drift = Drift {
    prev: Vec3::ZERO,
    now: Vec3::ZERO,
  };

  /// The drift of a ship at her own pier.
  pub const MOORED: Drift = Drift {
    prev: Vec3::new(-(DOCKS_SHIFT as f64), 0.0, 0.0),
    now: Vec3::new(-(DOCKS_SHIFT as f64), 0.0, 0.0),
  };

  /// The drift of a ship that rests `away` blocks from her own pier.
  pub fn resting(away: BlockPos) -> Drift {
    let away = Vec3::new(
      f64::from(away.x),
      f64::from(away.y),
      f64::from(away.z),
    );
    let now = Drift::MOORED.now + away;
    Drift { prev: now, now }
  }

  /// This drift one tick later, when it is `now`.
  pub fn step(self, now: Vec3) -> Drift {
    Drift {
      prev: self.now,
      now,
    }
  }

  /// The drift `partial` of the way from the last tick to this one.
  pub fn at(&self, partial: f32) -> Vec3 {
    self.prev.lerp(self.now, f64::from(partial))
  }

  /// The way of the last tick, in blocks.
  pub fn speed(&self) -> Vec3 {
    self.now - self.prev
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r602_a_ship_at_her_pier_drifts_by_whole_blocks_and_stands_still() {
    let shift = f64::from(DOCKS_SHIFT);
    assert_eq!(Drift::MOORED.now, Vec3::new(-shift, 0.0, 0.0));
    assert_eq!(Drift::MOORED.speed(), Vec3::ZERO);
    assert_eq!(Drift::MOORED.at(0.37), Drift::MOORED.now);
    assert_eq!(Drift::NONE.at(0.37), Vec3::ZERO);
  }

  #[test]
  fn r602_a_resting_drift_is_the_way_from_the_pier() {
    let away = Drift::resting(BlockPos::new(-3000, 12, 450));
    let shift = f64::from(DOCKS_SHIFT);
    assert_eq!(away.now, Vec3::new(-shift - 3000.0, 12.0, 450.0));
    assert_eq!(away.prev, away.now);
    assert_eq!(Drift::resting(BlockPos::new(0, 0, 0)), Drift::MOORED);
  }

  #[test]
  fn r602_a_step_keeps_the_drift_of_the_last_tick() {
    let next = Drift::MOORED.now + Vec3::new(1.5, 0.25, 0.0);
    let drift = Drift::MOORED.step(next);
    assert_eq!((drift.prev, drift.now), (Drift::MOORED.now, next));
    assert_eq!(drift.speed(), Vec3::new(1.5, 0.25, 0.0));
    assert_eq!(drift.at(0.0), Drift::MOORED.now);
    assert_eq!(drift.at(1.0), next);
    let half = Drift::MOORED.now + Vec3::new(0.75, 0.125, 0.0);
    assert_eq!(drift.at(0.5), half);
  }
}
