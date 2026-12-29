//! Embers: what a fireball of the dragon leaves on the ground
//! (docs/dragon_design.md, 6.4; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How long they glow, in ticks (APPROX, docs/dragon_design.md, 6.4).
const GLOW: u32 = 100;

/// How far they lie round the place, in blocks (APPROX, the same).
const REACH: f64 = 3.0;

/// How far below and above them his feet still burn (APPROX, R645).
const NEAR: (f64, f64) = (0.6, 0.6);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A disc of embers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Embers {
  /// Its middle, on the ground.
  at: Vec3,
  /// The ticks for which it still glows.
  left: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Embers {
  /// Embers that have just come to lie at `at`.
  pub(crate) fn new(at: Vec3) -> Embers {
    Embers { at, left: GLOW }
  }

  /// One tick. False when they have gone out.
  pub(crate) fn tick(&mut self) -> bool {
    self.left = self.left.saturating_sub(1);
    self.left > 0
  }

  /// Where they lie, when one whose feet are at `feet` stands in them.
  pub(crate) fn burn(&self, feet: Vec3) -> Option<Vec3> {
    let off = feet - self.at;
    let (below, above) = NEAR;
    let near = off.horizontal_length() <= REACH
      && (-below..=above).contains(&off.y);
    near.then_some(self.at)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r645_embers_burn_who_stands_in_them_for_five_seconds() {
    let at = Vec3::new(10.0, 200.0, 10.0);
    let mut embers = Embers::new(at);
    let beside = |x: f64, y: f64| Vec3::new(10.0 + x, 200.0 + y, 10.0);
    assert_eq!(embers.burn(beside(2.9, 0.0)), Some(at));
    assert_eq!(embers.burn(beside(3.1, 0.0)), None);
    assert_eq!(embers.burn(beside(0.0, 1.0)), None, "he leaps over them");
    let ticks = (0..200).take_while(|_| embers.tick()).count();
    assert_eq!(ticks, 99, "the 100th puts them out");
  }
}
