//! Listener: where the player hears from, and how a sound at a source
//! reaches his two ears (architecture R381, R608).
//!
//! The pan follows the source's bearing from the listener's yaw: a
//! source on the listener's right plays in the right channel, and a
//! source straight ahead or behind plays centred. The level falls
//! linearly with distance to zero at the audible range. The spec gives
//! the fall-off and the stereo toggle but no numbers (L6263, L5753,
//! L6358), so the pan law and the range are APPROX.
//!
//! The levels alone tell left from right and near from far. Three small
//! things more tell the back from the front and keep headphones from
//! feeling one-sided (R608): what lies behind is duller, the ear on the
//! far side hears a little later, and it keeps a share of the sound. Their
//! three numbers are constants of this file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_PI_4;

use haiku_core::Vec3;

use crate::gains::Gains;
use crate::heard::Heard;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance in blocks at which a world-positioned sound falls silent.
///
/// APPROX: L6263 says the level falls linearly to zero at the audible
/// range, and L6358 says the range formula was not confirmed. 16 blocks
/// is our value for every footstep, since no sound has its own range (a
/// gap, L6263).
pub(crate) const AUDIBLE_RANGE_BLOCKS: f64 = 16.0;

/// The up direction of the world, +Y.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// The least share of the louder ear's level that the other ear hears, a
/// quarter, 12 dB below it, for a sound that comes straight from one side
/// (APPROX, own value, R608). Without it that ear would hear nothing, which
/// no sound in a room does.
const FAR_EAR_SHARE: f32 = 0.25;

/// How much later the far ear hears a sound from straight one side, in
/// seconds: the way round a head (APPROX, own value, R608).
const EAR_DELAY_SECONDS: f64 = 0.0006;

/// How clear a sound from straight behind is (`Heard::clear`): 0.35 puts
/// the corner of the low pass at some 3 kHz (APPROX, own value, R608).
const BACK_CLEAR: f64 = 0.35;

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

  /// How the two ears hear a sound at `source` that falls silent `range`
  /// blocks from it (R608), or `None` when the source is at or beyond that
  /// range: the levels of `gains_within`, of which the far ear keeps
  /// `FAR_EAR_SHARE`, that ear's delay, and the dullness of what is behind.
  pub(crate) fn hear(&self, source: Vec3, range: f64) -> Option<Heard> {
    let Gains { left, right } = self.gains_within(source, range)?;
    let least = left.max(right) * FAR_EAR_SHARE;
    let offset = source - self.position;
    let delay = EAR_DELAY_SECONDS * f64::from(SAMPLE_RATE_HZ);
    Some(Heard {
      gains: Gains {
        left: left.max(least),
        right: right.max(least),
      },
      left_lag: (self.pan(offset) * delay) as f32,
      clear: (1.0 - (1.0 - BACK_CLEAR) * self.behind(offset)) as f32,
    })
  }

  /// The stereo levels of a sound at `source` that falls silent `range`
  /// blocks from it, or `None` when the source is at or beyond that range.
  /// A sound played louder than 1 carries farther than
  /// `AUDIBLE_RANGE_BLOCKS` (R524).
  ///
  /// The pan is an equal-power law. The pan in -1 to +1 maps to an angle
  /// from 0 to a right angle; the left level is its cosine and the right
  /// level its sine, so a centred source plays at about 0.707 in each
  /// channel (APPROX; the spec gives no pan law). A source above, below, or
  /// at the listener is centred.
  fn gains_within(&self, source: Vec3, range: f64) -> Option<Gains> {
    let offset = source - self.position;
    let level = attenuation(offset.length(), range)?;
    let angle = (self.pan(offset) + 1.0) * FRAC_PI_4;
    Some(Gains {
      left: (angle.cos() * level) as f32,
      right: (angle.sin() * level) as f32,
    })
  }

  /// The pan of `offset`, the vector from the listener to a source:
  /// -1 fully left, 0 centred, and +1 fully right.
  ///
  /// It is the part of the whole way that goes to the right, so what flies
  /// over the head comes from no side, and passes from one ear to the other
  /// by degrees (R608: before, only the horizontal part of the way counted,
  /// and a sound right overhead sprang from ear to ear). A source behind
  /// plays as centred as one ahead; `behind` tells the two apart.
  fn pan(&self, offset: Vec3) -> f64 {
    let far = offset.length();
    if far == 0.0 {
      return 0.0;
    }
    let right = Vec3::from_angles(self.yaw, 0.0).cross(UP);
    (offset.dot(right) / far).clamp(-1.0, 1.0)
  }

  /// How much of the way `offset` to a source goes straight back: 0 for
  /// one ahead or at the side, and 1 for one right behind (R608). The pitch
  /// of the look does not count (APPROX).
  fn behind(&self, offset: Vec3) -> f64 {
    let far = offset.length();
    if far == 0.0 {
      return 0.0;
    }
    let ahead = Vec3::from_angles(self.yaw, 0.0);
    (-offset.dot(ahead) / far).clamp(0.0, 1.0)
  }
}

/// The level of a sound `distance` blocks away: 1 at the source, falling
/// linearly to 0 at `range` blocks, and `None` at or beyond it (the
/// sound volume spec, "Distance").
fn attenuation(distance: f64, range: f64) -> Option<f64> {
  if distance < range {
    Some(1.0 - distance / range)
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

  impl Listener {
    /// The stereo levels of a sound with the range of a footstep.
    fn gains_at(&self, source: Vec3) -> Option<Gains> {
      self.gains_within(source, AUDIBLE_RANGE_BLOCKS)
    }
  }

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
  fn r549_a_source_at_the_listener_is_centred_at_the_full_level() {
    // The session plays the sinking of a shrine at the ear of a player
    // inside the stronghold, and leans on this: no fall-off, no pan.
    let l = Listener::new(Vec3::new(10.0, -20.0, 30.0), 135.0);
    let (left, right) = levels(&l, l.position());
    assert!((left - CENTRE_LEVEL).abs() < EPS, "left {left}");
    assert!((right - CENTRE_LEVEL).abs() < EPS, "right {right}");
  }

  #[test]
  fn r381_the_pan_keeps_the_power_of_the_level() {
    let source = Vec3::new(-3.0, 0.0, 4.0);
    let level = (1.0 - 5.0 / AUDIBLE_RANGE_BLOCKS) as f32;
    let (left, right) = levels(&listener(), source);
    let power = left * left + right * right;
    assert!((power - level * level).abs() < EPS, "power {power}");
  }

  /// How a listener at the origin with the yaw `yaw` hears `source`.
  fn heard(yaw: f32, source: Vec3) -> Heard {
    let listener = Listener::new(Vec3::ZERO, yaw);
    listener.hear(source, 16.0).expect("source is audible")
  }

  #[test]
  fn r608_a_source_at_each_side_is_heard_from_that_side() {
    // At yaw 0 the listener faces +Z and his right hand is -X.
    let delay = 0.0006 * 44_100.0;
    let sides = [
      ("ahead", Vec3::new(0.0, 0.0, 4.0), 0.0, 1.0),
      ("right", Vec3::new(-4.0, 0.0, 0.0), delay, 1.0),
      ("behind", Vec3::new(0.0, 0.0, -4.0), 0.0, 0.35),
      ("left", Vec3::new(4.0, 0.0, 0.0), -delay, 1.0),
    ];
    for (name, source, left_lag, clear) in sides {
      let ears = heard(0.0, source);
      assert!((ears.left_lag - left_lag).abs() < 1e-3, "{name}: {ears:?}");
      assert!((ears.clear - clear).abs() < 1e-3, "{name}: {ears:?}");
      let Gains { left, right } = ears.gains;
      match name {
        "right" => assert!((left - 0.25 * right).abs() < EPS, "{ears:?}"),
        "left" => assert!((right - 0.25 * left).abs() < EPS, "{ears:?}"),
        _ => assert!((left - right).abs() < EPS, "{ears:?}"),
      }
      // A quarter of the range away the louder ear loses a quarter.
      let loud = if name == "ahead" || name == "behind" {
        CENTRE_LEVEL
      } else {
        1.0
      };
      assert!((left.max(right) - 0.75 * loud).abs() < EPS, "{ears:?}");
    }
  }

  #[test]
  fn r608_a_turn_of_the_listener_takes_the_source_round_him() {
    // A creeper stands at +Z. He faces it, and turns to his right by
    // quarters: it is ahead, at his left, behind him, and at his right.
    let creeper = Vec3::new(0.0, 0.0, 4.0);
    let side = |yaw: f32| {
      let ears = heard(yaw, creeper);
      (ears.left_lag.round() as i32, ears.clear < 0.9)
    };
    assert_eq!(side(0.0), (0, false));
    assert_eq!(side(90.0), (-26, false), "the right ear hears it later");
    assert_eq!(side(180.0), (0, true), "it is duller behind him");
    assert_eq!(side(270.0), (26, false), "the left ear hears it later");
  }

  #[test]
  fn r608_a_source_that_passes_overhead_goes_from_ear_to_ear_by_degrees() {
    let mut last = heard(0.0, Vec3::new(4.0, 2.0, 0.0)).left_lag;
    for step in 1..=80 {
      let x = 4.0 - 0.1 * f64::from(step);
      let now = heard(0.0, Vec3::new(x, 2.0, 0.0)).left_lag;
      assert!(now > last && now - last < 1.5, "at {x}: {last} to {now}");
      last = now;
    }
  }

  #[test]
  fn r608_a_source_out_of_range_is_not_heard() {
    let l = listener();
    assert!(l.hear(Vec3::new(0.0, 0.0, 16.0), 16.0).is_none());
    assert!(l.hear(Vec3::new(0.0, 0.0, 16.0), 48.0).is_some());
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
