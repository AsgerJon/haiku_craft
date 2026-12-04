//! EatMotion: how a held item moves in first person while it is eaten
//! or drunk.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Where the item sits while it is eaten, as an offset from its place at
/// rest in the hand frame (x toward the hand's side, y up, z toward the
/// viewer), in blocks: toward the middle of the view, up, and nearer
/// (own art, APPROX, R504).
const EAT_MOVE: Vec3 = Vec3::new(-0.42, 0.14, 0.08);

/// The ticks the item takes to reach `EAT_MOVE` (own art, APPROX, R504).
const RAISE_TICKS: f64 = 4.0;

/// How far the item bobs up and down while it is eaten, in blocks (own
/// art, APPROX, R504).
const BOB_HEIGHT: f64 = 0.045;

/// The ticks of one bob, four ticks, so five bobs a second (own art,
/// APPROX, R504).
const BOB_TICKS: f64 = 4.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The offset of a held item from its place at rest, in the hand frame,
/// after `ticks` ticks of eating or drinking (R504).
///
/// The item moves to the mouth over `RAISE_TICKS` with an eased start and
/// stop, then bobs up and down there for as long as the use runs. The
/// offset at 0 ticks is zero, so the motion starts from rest. The spec
/// names no eating animation, so the whole motion is our own (APPROX).
///
/// # Panics
///
/// When `ticks` is negative or not finite.
pub(crate) fn eat_shift(ticks: f64) -> Vec3 {
  assert!(
    ticks.is_finite() && ticks >= 0.0,
    "the eating time must be a finite count from zero, got {ticks}"
  );
  let raised = (ticks / RAISE_TICKS).min(1.0);
  // Smoothstep: no jump in speed at the start or at the mouth.
  let eased = raised * raised * (3.0 - 2.0 * raised);
  let turn = std::f64::consts::TAU * ticks / BOB_TICKS;
  let bob = BOB_HEIGHT * turn.sin() * eased;
  EAT_MOVE * eased + Vec3::new(0.0, bob, 0.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_motion_starts_from_rest() {
    assert_eq!(eat_shift(0.0), Vec3::ZERO);
  }

  #[test]
  fn the_item_reaches_the_mouth_after_the_raise() {
    // At a whole number of bobs the bob is zero, so the item is at the
    // mouth itself.
    let at = eat_shift(RAISE_TICKS);
    assert!((at - EAT_MOVE).length() < 1e-9, "{at:?}");
    let later = eat_shift(RAISE_TICKS + 3.0 * BOB_TICKS);
    assert!((later - EAT_MOVE).length() < 1e-9, "{later:?}");
  }

  #[test]
  fn the_item_bobs_about_the_mouth() {
    let up = eat_shift(RAISE_TICKS + BOB_TICKS / 4.0);
    let down = eat_shift(RAISE_TICKS + 3.0 * BOB_TICKS / 4.0);
    assert!((up.y - (EAT_MOVE.y + BOB_HEIGHT)).abs() < 1e-9, "{up:?}");
    assert!((down.y - (EAT_MOVE.y - BOB_HEIGHT)).abs() < 1e-9, "{down:?}");
    // Only the height bobs.
    assert!((up.x - EAT_MOVE.x).abs() < 1e-9);
    assert!((up.z - EAT_MOVE.z).abs() < 1e-9);
  }

  #[test]
  fn the_raise_moves_toward_the_mouth_without_passing_it() {
    let mut last = 0.0;
    for step in 0..=40 {
      let ticks = RAISE_TICKS * f64::from(step) / 40.0;
      let x = eat_shift(ticks).x;
      assert!(x <= last + 1e-12, "the item moved back at {ticks}");
      assert!(x >= EAT_MOVE.x - 1e-12, "the item passed the mouth");
      last = x;
    }
  }

  #[test]
  fn the_item_stays_near_the_mouth_for_a_long_meal() {
    for tick in 0..200 {
      let at = eat_shift(RAISE_TICKS + f64::from(tick) * 0.37);
      assert!((at - EAT_MOVE).length() <= BOB_HEIGHT + 1e-9, "{at:?}");
    }
  }

  #[test]
  #[should_panic(expected = "finite count from zero")]
  fn a_negative_time_is_refused() {
    eat_shift(-1.0);
  }
}
