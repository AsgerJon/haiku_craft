//! BowShot: one arrow leaving a bow, and the rule of the draw (Spec 6.6.1,
//! 10.6.2; R553).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks of a full draw (L2601).
pub const FULL_DRAW_TICKS: u32 = 20;

/// The power under which a release fires nothing (L2601).
const LEAST_POWER: f64 = 0.1;

/// The speed of an arrow at full power, in blocks per tick (L2601).
const FULL_SPEED: f64 = 3.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An arrow as it leaves the player's bow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BowShot {
  /// Where the middle of the arrow starts: the eye.
  pub pos: Vec3,
  /// The velocity along the look, before the aim uncertainty.
  pub velocity: Vec3,
  /// Whether the bow was fully drawn, which makes a critical arrow.
  pub critical: bool,
  /// The bow's Power level, 0 for none (L4854).
  pub power: u8,
  /// The bow's Punch level, 0 for none (L4855).
  pub punch: u8,
  /// Whether the bow has Flame, which sets what it hits alight (L4856).
  pub flame: bool,
  /// Whether the arrow can be picked up: an arrow that was not taken
  /// from the inventory, in Creative or with Infinity, cannot (APPROX:
  /// the spec gives no rule; else Infinity would make arrows).
  pub pickup: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BowShot {
  /// The power of a bow held drawn for `ticks`, from 0 to 1, or None when
  /// it is too weak to fire (L2601): with p the share of a full draw, the
  /// power is (p squared + 2p) / 3, at most 1.
  pub fn power_of(ticks: u32) -> Option<f64> {
    let p = f64::from(ticks) / f64::from(FULL_DRAW_TICKS);
    let power = ((p * p + 2.0 * p) / 3.0).min(1.0);
    (power >= LEAST_POWER).then_some(power)
  }

  /// The speed of an arrow shot at `power`, in blocks per tick (L2601).
  pub fn speed_of(power: f64) -> f64 {
    power * FULL_SPEED
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r553_the_power_follows_the_examples_of_the_spec() {
    // L2601 lists 0.33 at 5 ticks and 0.67 at 10, which its own formula
    // does not give (0.19 and 0.42). The formula is followed, since L4763
    // states it again (APPROX).
    assert_eq!(BowShot::power_of(0), None);
    assert_eq!(BowShot::power_of(2), None, "0.07 is too weak");
    let close = |ticks: u32, want: f64| {
      let power = BowShot::power_of(ticks).expect("fires");
      assert!((power - want).abs() < 0.005, "{ticks} ticks: {power}");
    };
    close(3, 0.1075);
    close(10, 0.4167);
    close(20, 1.0);
    close(500, 1.0);
    assert_eq!(BowShot::speed_of(1.0), 3.0);
  }
}
