//! Listener: where the player hears from, and the stereo levels of a
//! sound at a source (architecture R381).
//!
//! The pan follows the source's bearing from the listener's yaw: a
//! source on the listener's right plays in the right channel, and a
//! source straight ahead or behind plays centred. The level falls
//! linearly with distance to zero at the audible range. The spec gives
//! the fall-off and the stereo toggle but no numbers (L6263, L5753,
//! L6358), so the pan law and the range are APPROX.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_PI_4;

use haiku_core::Vec3;

use crate::gains::Gains;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance in blocks at which a world-positioned sound falls silent.
///
/// APPROX: L6263 says the level falls linearly to zero at the audible
/// range, and L6358 says the range formula was not confirmed. 16 blocks
/// is our value for every sound, since the bank has no per-sound volume
/// to scale it by (a gap, L6263).
pub(crate) const AUDIBLE_RANGE_BLOCKS: f64 = 16.0;

/// The up direction of the world, +Y.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the player hears from, and which way the player faces.
///
/// The yaw is in degrees, as the camera's: yaw 0 faces +Z, and yaw 90
/// faces -X (`Vec3::from_angles`). The listener's right is its forward
/// direction crossed with up, so at yaw 0 the right is -X.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
  /// The listener's position in blocks.
  position: Vec3,
  /// The yaw the listener faces, in degrees.
  yaw: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Listener {
  /// A listener at `position` that faces `yaw_degrees`.
  ///
  /// # Panics
  ///
  /// When a coordinate of `position` or `yaw_degrees` is not finite.
  pub fn new(position: Vec3, yaw_degrees: f32) -> Listener {
    assert!(
      position.x.is_finite()
        && position.y.is_finite()
        && position.z.is_finite(),
      "listener position {position:?} is not finite"
    );
    assert!(
      yaw_degrees.is_finite(),
      "listener yaw {yaw_degrees} is not finite"
    );
    Listener {
      position,
      yaw: yaw_degrees,
    }
  }

  /// The listener's position in blocks.
  pub fn position(&self) -> Vec3 {
    self.position
  }

  /// The yaw the listener faces, in degrees.
  pub fn yaw(&self) -> f32 {
    self.yaw
  }

  /// The stereo levels of a sound at `source`, or `None` when the source
  /// is at or beyond the audible range and the sound is silent.
  ///
  /// The pan is an equal-power law. The pan in -1 to +1 maps to an angle
  /// from 0 to a right angle; the left level is its cosine and the right
  /// level its sine, so a centred source plays at about 0.707 in each
  /// channel (APPROX; the spec gives no pan law). A source with no
  /// horizontal offset, above, below, or at the listener, is centred.
  pub(crate) fn gains_at(&self, source: Vec3) -> Option<Gains> {
    let offset = source - self.position;
    let level = attenuation(offset.length())?;
    let angle = (self.pan(offset) + 1.0) * FRAC_PI_4;
    Some(Gains {
      left: (angle.cos() * level) as f32,
      right: (angle.sin() * level) as f32,
    })
  }

  /// The mono samples `mono` mixed to stereo as heard from `source`, or
  /// `None` when the source is beyond the audible range.
  pub(crate) fn mix_at(
    &self,
    mono: &[f32],
    source: Vec3,
  ) -> Option<Vec<f32>> {
    let gains = self.gains_at(source)?;
    Some(gains.interleave(mono))
  }

  /// The pan of `offset`, the vector from the listener to a source:
  /// -1 fully left, 0 centred, and +1 fully right.
  ///
  /// Only the horizontal part of `offset` counts. Front and back are not
  /// told apart, so a source behind plays as centred as one ahead.
  fn pan(&self, offset: Vec3) -> f64 {
    let horizontal = offset.horizontal_length();
    if horizontal == 0.0 {
      return 0.0;
    }
    let right = Vec3::from_angles(self.yaw, 0.0).cross(UP);
    (offset.dot(right) / horizontal).clamp(-1.0, 1.0)
  }
}

/// The level of a sound `distance` blocks away: 1 at the source, falling
/// linearly to 0 at `AUDIBLE_RANGE_BLOCKS`, and `None` at or beyond it.
fn attenuation(distance: f64) -> Option<f64> {
  if distance < AUDIBLE_RANGE_BLOCKS {
    Some(1.0 - distance / AUDIBLE_RANGE_BLOCKS)
  } else {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::f32::consts::FRAC_1_SQRT_2;

  /// Tolerance of the level comparisons.
  const EPS: f32 = 1e-5;

  /// The level of a centred source at zero distance, from the equal-power
  /// law: the cosine and the sine of an eighth turn, 1 over root 2.
  const CENTRE_LEVEL: f32 = FRAC_1_SQRT_2;

  fn listener() -> Listener {
    Listener::new(Vec3::ZERO, 0.0)
  }

  fn levels(listener: &Listener, source: Vec3) -> (f32, f32) {
    let g = listener.gains_at(source).expect("source is audible");
    (g.left, g.right)
  }

  #[test]
  fn r381_a_source_to_the_right_pans_right() {
    // At yaw 0 the listener faces +Z, so its right hand is -X.
    let (left, right) = levels(&listener(), Vec3::new(-4.0, 0.0, 0.0));
    assert!(right > left, "left {left}, right {right}");
    assert!(left.abs() < EPS, "left {left}");
  }

  #[test]
  fn r381_a_source_to_the_left_pans_left() {
    let (left, right) = levels(&listener(), Vec3::new(4.0, 0.0, 0.0));
    assert!(left > right, "left {left}, right {right}");
    assert!(right.abs() < EPS, "right {right}");
  }

  #[test]
  fn r381_a_source_straight_ahead_is_centred() {
    let (left, right) = levels(&listener(), Vec3::new(0.0, 0.0, 4.0));
    assert!((left - right).abs() < EPS, "left {left}, right {right}");
    let expected = CENTRE_LEVEL * (1.0 - 4.0 / AUDIBLE_RANGE_BLOCKS as f32);
    assert!((left - expected).abs() < EPS, "left {left}");
  }

  #[test]
  fn r381_a_source_behind_is_centred() {
    let (left, right) = levels(&listener(), Vec3::new(0.0, 0.0, -4.0));
    assert!((left - right).abs() < EPS, "left {left}, right {right}");
  }

  #[test]
  fn r381_the_level_falls_with_distance() {
    let near = levels(&listener(), Vec3::new(0.0, 0.0, 2.0));
    let far = levels(&listener(), Vec3::new(0.0, 0.0, 8.0));
    assert!(near.0 > far.0, "near {near:?}, far {far:?}");
    assert!(near.1 > far.1, "near {near:?}, far {far:?}");
    let expected = CENTRE_LEVEL * (1.0 - 8.0 / AUDIBLE_RANGE_BLOCKS as f32);
    assert!((far.0 - expected).abs() < EPS, "far {far:?}");
  }

  #[test]
  fn r381_a_source_beyond_the_range_is_silent() {
    let l = listener();
    assert!(l.gains_at(Vec3::new(0.0, 0.0, 16.0)).is_none());
    assert!(l.gains_at(Vec3::new(0.0, 0.0, 20.0)).is_none());
    assert!(l.gains_at(Vec3::new(0.0, 0.0, 15.9)).is_some());
  }

  #[test]
  fn r381_a_beyond_range_mix_is_none() {
    let mono = [0.5_f32; 4];
    let far = listener().mix_at(&mono, Vec3::new(30.0, 0.0, 0.0));
    assert!(far.is_none());
  }

  #[test]
  fn r381_a_right_source_fills_the_right_channel_of_the_mix() {
    let mono = [0.5_f32; 4];
    let stereo = listener()
      .mix_at(&mono, Vec3::new(-4.0, 0.0, 0.0))
      .expect("source is audible");
    assert_eq!(stereo.len(), 8);
    let left: f32 = stereo.iter().step_by(2).map(|s| s.abs()).sum();
    let right: f32 = stereo.iter().skip(1).step_by(2).map(|s| s.abs()).sum();
    assert!(right > left, "left {left}, right {right}");
  }

  #[test]
  fn r381_the_pan_follows_the_yaw() {
    // At yaw 90 the listener faces -X, so its right hand is -Z.
    let l = Listener::new(Vec3::ZERO, 90.0);
    let (left, right) = levels(&l, Vec3::new(0.0, 0.0, -4.0));
    assert!(right > left, "left {left}, right {right}");
  }

  #[test]
  fn r381_the_pan_is_measured_from_the_listener() {
    let l = Listener::new(Vec3::new(10.0, 0.0, 10.0), 0.0);
    let (left, right) = levels(&l, Vec3::new(6.0, 0.0, 10.0));
    assert!(right > left, "left {left}, right {right}");
  }

  #[test]
  fn r381_height_alone_does_not_pan() {
    let (left, right) = levels(&listener(), Vec3::new(0.0, 4.0, 0.0));
    assert!((left - right).abs() < EPS, "left {left}, right {right}");
  }

  #[test]
  fn r381_the_pan_keeps_the_power_of_the_level() {
    let source = Vec3::new(-3.0, 0.0, 4.0);
    let level = (1.0 - 5.0 / AUDIBLE_RANGE_BLOCKS) as f32;
    let (left, right) = levels(&listener(), source);
    let power = left * left + right * right;
    assert!((power - level * level).abs() < EPS, "power {power}");
  }

  #[test]
  fn r381_a_listener_rejects_a_non_finite_yaw() {
    // The panic message is printed; the test checks only that it panics.
    let result = std::panic::catch_unwind(|| {
      Listener::new(Vec3::ZERO, f32::NAN);
    });
    assert!(result.is_err());
  }

  #[test]
  fn r381_a_listener_rejects_a_non_finite_position() {
    let result = std::panic::catch_unwind(|| {
      Listener::new(Vec3::new(f64::INFINITY, 0.0, 0.0), 0.0);
    });
    assert!(result.is_err());
  }
}
