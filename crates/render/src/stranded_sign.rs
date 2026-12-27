//! The sign over the head of a villager that is stranded (villager document,
//! 16.5; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Rgb, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour of the sign, a bright yellow (APPROX: the villager document
/// asks for a visible sign and says no more; own art).
const SIGN_RGB: Rgb = Rgb::from_hex(0xFF_D8_28);

/// Ticks from one showing of the sign to the next: "it shows a visible sign
/// above its head every 100 ticks" (16.5).
const SIGN_PACE: u32 = 100;

/// Ticks for which it stands there each time (APPROX).
const SIGN_SHOWN: u32 = 40;

/// Half the width of the two boxes of the sign, in blocks (own art).
const HALF_WIDTH: f64 = 0.07;

/// The lower and the upper edge of the point of the exclamation mark, over
/// the head, in blocks (own art).
const POINT: (f64, f64) = (0.3, 0.42);

/// The same of its stroke (own art).
const STROKE: (f64, f64) = (0.5, 0.86);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One box of a model as the flat renderer draws it: its extent, its
/// colour, and the point and the angle of its turn.
type Part = (Aabb, Rgb, Vec3, f64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the sign of a villager of the age `age`, in ticks, is to be seen
/// now, when it is `stranded`.
pub(crate) fn shows_sign(stranded: bool, age: u32) -> bool {
  stranded && age % SIGN_PACE < SIGN_SHOWN
}

/// The sign over a creature `height` blocks high, measured from its feet: an
/// exclamation mark of two boxes.
pub(crate) fn sign_parts(height: f64) -> [Part; 2] {
  [POINT, STROKE].map(|(low, high)| {
    let min = Vec3::new(-HALF_WIDTH, height + low, -HALF_WIDTH);
    let max = Vec3::new(HALF_WIDTH, height + high, HALF_WIDTH);
    (Aabb::new(min, max), SIGN_RGB, Vec3::ZERO, 0.0)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r577_the_sign_shows_every_100_ticks_for_a_stranded_villager() {
    // Villager document 16.5.
    let shown = (0..300).filter(|&age| shows_sign(true, age)).count();
    assert_eq!(shown, 3 * SIGN_SHOWN as usize);
    assert!(shows_sign(true, 100) && shows_sign(true, 139));
    assert!(!shows_sign(true, 99) && !shows_sign(true, 140));
    assert!((0..300).all(|age| !shows_sign(false, age)));
  }

  #[test]
  fn r577_the_sign_is_two_boxes_over_the_head() {
    let [point, stroke] = sign_parts(1.95).map(|(area, ..)| area);
    assert!(point.min.y > 1.95, "clear of the head");
    assert!(stroke.min.y > point.max.y, "with a gap between them");
    let tall = |area: Aabb| area.max.y - area.min.y;
    assert!(tall(stroke) > 2.0 * tall(point));
    // A child has it over its own head.
    let [low, _] = sign_parts(0.98).map(|(area, ..)| area);
    assert!((point.min.y - low.min.y - 0.97).abs() < 1e-9);
  }
}
