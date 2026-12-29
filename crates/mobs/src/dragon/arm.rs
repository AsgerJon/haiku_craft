//! Arm: his arm as the dragon knows it (docs/dragon_design.md, 6.6; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks for which an arm must have been at rest for its blow to end the
/// fight. Without it hammering would always win (APPROX, R645).
const RESTS: u32 = 10;

/// The ticks for which a blow lives after its own: the knob if it is too
/// hard, 50 ms each (APPROX, R645).
const LIVES: u32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// When he has struck, and how. Nothing of it goes by the weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arm {
  /// The ticks since his last swing, `RESTS` at most.
  rested: u32,
  /// The swing that still counts: for how many ticks more, and whether the
  /// arm was at rest before it.
  blow: Option<(u32, bool)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Arm {
  /// An arm at rest.
  pub(crate) fn new() -> Arm {
    Arm {
      rested: RESTS,
      blow: None,
    }
  }

  /// One tick, in which he strikes or not.
  pub(crate) fn tick(&mut self, swings: bool) {
    self.rested = (self.rested + 1).min(RESTS);
    self.blow = match self.blow {
      _ if swings => Some((LIVES, self.rested >= RESTS)),
      Some((left, fresh)) if left > 0 => Some((left - 1, fresh)),
      _ => None,
    };
    if swings {
      self.rested = 0;
    }
  }

  /// The blow that counts in this tick, if there is one: whether the arm was
  /// at rest before it.
  pub(crate) fn blow(&self) -> Option<bool> {
    self.blow.map(|(_, fresh)| fresh)
  }

  /// The blow has met something and counts no more.
  pub(crate) fn spend(&mut self) {
    self.blow = None;
  }

  /// How far it has rested, 0 to 1.
  pub(crate) fn rest(&self) -> f32 {
    self.rested as f32 / RESTS as f32
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r645_an_arm_needs_half_a_second_and_a_blow_lives_two_ticks() {
    let mut arm = Arm::new();
    assert_eq!((arm.rest(), arm.blow()), (1.0, None));
    arm.tick(true);
    assert_eq!((arm.rest(), arm.blow()), (0.0, Some(true)));
    arm.tick(false);
    assert_eq!(arm.blow(), Some(true), "the tick after it");
    arm.tick(false);
    assert_eq!(arm.blow(), None);
    // The 9th tick after a swing is too early, the 10th is not.
    for _ in 0..6 {
      arm.tick(false);
    }
    arm.tick(true);
    assert_eq!(arm.blow(), Some(false));
    for _ in 0..9 {
      arm.tick(false);
    }
    assert!((arm.rest() - 0.9).abs() < 1e-6);
    arm.tick(true);
    assert_eq!(arm.blow(), Some(true));
    arm.spend();
    assert_eq!(arm.blow(), None);
  }

  #[test]
  fn r645_who_hammers_is_always_tired() {
    let mut arm = Arm::new();
    arm.tick(true);
    for _ in 0..40 {
      arm.tick(true);
      assert_eq!(arm.blow(), Some(false));
    }
  }
}
