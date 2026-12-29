//! SweepArc: the arc that the sweep of a sword draws before the player (the
//! playtest of 28 December 2026, 19; R671).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::body::Body;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks for which the arc is seen (APPROX, R671): a fifth of a second.
const ARC_TICKS: u32 = 4;

/// How far before the middle of the body it is, in blocks (APPROX, R671).
const AHEAD: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The arc of one sweep. It stays where it was drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepArc {
  /// Its middle.
  pub at: Vec3,
  /// The ticks since the blow.
  age: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SweepArc {
  /// The arc of a blow that `body` strikes now.
  pub(crate) fn before(body: &Body) -> SweepArc {
    let middle = Vec3::new(0.0, 0.5 * body.params.height, 0.0);
    SweepArc {
      at: body.pos + middle + Vec3::from_angles(body.yaw, 0.0) * AHEAD,
      age: 0,
    }
  }

  /// The arc one tick later, or None when it is over.
  pub(crate) fn older(self) -> Option<SweepArc> {
    let age = self.age + 1;
    (age < ARC_TICKS).then_some(SweepArc { age, ..self })
  }

  /// Which of its `count` pictures is seen `partial` of the way to the next
  /// tick.
  pub fn picture(self, partial: f32, count: usize) -> usize {
    let age = self.age as f32 + partial.clamp(0.0, 1.0);
    let gone = age / ARC_TICKS as f32;
    ((gone * count as f32) as usize).min(count - 1)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::body_params::BodyParams;

  #[test]
  fn r671_the_arc_is_before_him_for_four_ticks_and_eight_pictures() {
    let feet = Vec3::new(1.0, 64.0, 2.0);
    let mut body = Body::new(feet, BodyParams::player());
    body.yaw = -90.0;
    let first = SweepArc::before(&body);
    let off = first.at - Vec3::new(2.0, 64.9, 2.0);
    assert!(off.length() < 1e-6, "{off:?}");
    let mut seen = Vec::new();
    let mut arc = Some(first);
    while let Some(now) = arc {
      seen.push(now.picture(0.0, 8));
      seen.push(now.picture(0.5, 8));
      arc = now.older();
    }
    assert_eq!(seen, (0..8).collect::<Vec<usize>>());
    assert_eq!(first.picture(1.0, 1), 0);
  }
}
