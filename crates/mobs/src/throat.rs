//! Throat: what one creature near the player remembers of its voice and its
//! steps (R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::VOICE_PLAN;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one creature near the player remembers of its voice and its steps.
/// It has one while it is near, and none is saved.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Throat {
  /// Ticks until it may speak of its own accord.
  pub(crate) wait: i32,
  /// Ticks since it last went for the player.
  pub(crate) calm: u32,
  /// Whether it has taken him for its target and has not spoken since.
  pub(crate) roused: bool,
  /// Whether it was near in this tick.
  pub(crate) near: bool,
  /// The way since its last step, in blocks.
  walked: f64,
  /// Whether it was in the water and has not shaken it off.
  wet: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Throat {
  /// The throat of a creature that comes near and may speak in `wait` ticks.
  /// It has left the player alone for long.
  pub(crate) fn new(wait: i32) -> Throat {
    Throat {
      wait,
      calm: VOICE_PLAN.calm_ticks,
      roused: false,
      near: true,
      walked: 0.0,
      wet: false,
    }
  }

  /// Walks on by `way` blocks. Returns whether that completes a step of the
  /// length `stride`.
  pub(crate) fn walk(&mut self, way: f64, stride: f64) -> bool {
    self.walked += way;
    if self.walked < stride {
      return false;
    }
    self.walked %= stride;
    true
  }

  /// Whether the creature shakes the water off in this tick: it was in it
  /// and has now dry ground under its feet, `ground`.
  pub(crate) fn shakes(&mut self, in_water: bool, ground: bool) -> bool {
    let shakes = self.wet && ground;
    self.wet = in_water || (self.wet && !ground);
    shakes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r608_a_step_falls_due_with_each_stride_of_the_way() {
    let mut throat = Throat::new(1);
    let steps = (0..40).filter(|_| throat.walk(0.1, 1.2)).count();
    assert_eq!(steps, 3, "4 blocks in strides of 1.2");
    assert!(!throat.walk(0.0, 1.2), "who stands takes none");
  }

  #[test]
  fn r608_the_water_is_shaken_off_once_and_on_dry_ground() {
    let mut throat = Throat::new(1);
    assert!(!throat.shakes(false, true), "it was never wet");
    assert!(!throat.shakes(true, false));
    assert!(!throat.shakes(false, false), "it still jumps out");
    assert!(throat.shakes(false, true));
    assert!(!throat.shakes(false, true), "it is dry");
  }
}
