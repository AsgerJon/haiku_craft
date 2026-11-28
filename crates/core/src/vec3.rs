//! Vec3: a double precision vector in block units.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::{Add, Mul, Neg, Sub};

use crate::{BinReader, BinWriter, Codec, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The `what` of a decoded component that is not finite.
/// Codec error label; see architecture section 3.1.
const NON_FINITE_COMPONENT: &str = "Vec3 component (not finite)";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A vector or point in blocks (positions) or blocks per tick.
///
/// Entities have fractional positions inside the block grid (Spec
/// 1.1.1); simulation values are `f64` (architecture section 4.7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
  /// East-west component (+X is east).
  pub x: f64,
  /// Vertical component (+Y is up).
  pub y: f64,
  /// North-south component (+Z is south).
  pub z: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Vec3 {
  /// The zero vector.
  /// Structural unit helper, exempt under R85.
  pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

  /// Build a vector from its three components.
  pub const fn new(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
  }

  /// The dot product with `o`.
  pub fn dot(self, o: Vec3) -> f64 {
    self.x * o.x + self.y * o.y + self.z * o.z
  }

  /// The right-handed cross product with `o`.
  pub fn cross(self, o: Vec3) -> Vec3 {
    Vec3::new(
      self.y * o.z - self.z * o.y,
      self.z * o.x - self.x * o.z,
      self.x * o.y - self.y * o.x,
    )
  }

  /// The Euclidean length.
  pub fn length(self) -> f64 {
    self.length_sq().sqrt()
  }

  /// The squared Euclidean length.
  pub fn length_sq(self) -> f64 {
    self.dot(self)
  }

  /// The length of the X and Z part, ignoring Y.
  pub fn horizontal_length(self) -> f64 {
    (self.x * self.x + self.z * self.z).sqrt()
  }

  /// The point a fraction `t` of the way from `self` to `o`.
  ///
  /// `t` 0 gives `self`, 1 gives `o`; other values extrapolate.
  pub fn lerp(self, o: Vec3, t: f64) -> Vec3 {
    self + (o - self) * t
  }

  /// This vector scaled to length 1.
  ///
  /// # Panics
  ///
  /// When the vector has zero length or a component that is not
  /// finite.
  pub fn normalized(self) -> Vec3 {
    let len = self.length();
    assert!(
      len > 0.0 && len.is_finite(),
      "cannot normalize {self:?} (length {len})"
    );
    Vec3::new(self.x / len, self.y / len, self.z / len)
  }

  /// The unit look vector for a yaw and pitch in degrees.
  ///
  /// Architecture section 4.4: yaw 0 faces +Z, yaw 90 faces -X, pitch
  /// +90 looks straight down; the vector is
  /// `(-sin(yaw) cos(pitch), -sin(pitch), cos(yaw) cos(pitch))`.
  pub fn from_angles(yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let yaw = f64::from(yaw_deg).to_radians();
    let pitch = f64::from(pitch_deg).to_radians();
    Vec3::new(
      -yaw.sin() * pitch.cos(),
      -pitch.sin(),
      yaw.cos() * pitch.cos(),
    )
  }
}

impl Add for Vec3 {
  type Output = Vec3;

  fn add(self, o: Vec3) -> Vec3 {
    Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
  }
}

impl Sub for Vec3 {
  type Output = Vec3;

  fn sub(self, o: Vec3) -> Vec3 {
    Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
  }
}

impl Neg for Vec3 {
  type Output = Vec3;

  fn neg(self) -> Vec3 {
    Vec3::new(-self.x, -self.y, -self.z)
  }
}

impl Mul<f64> for Vec3 {
  type Output = Vec3;

  fn mul(self, f: f64) -> Vec3 {
    Vec3::new(self.x * f, self.y * f, self.z * f)
  }
}

impl Codec for Vec3 {
  fn encode(&self, w: &mut BinWriter) {
    w.f64(self.x);
    w.f64(self.y);
    w.f64(self.z);
  }

  /// Read three `f64` values; NaN and infinities are rejected.
  fn decode(r: &mut BinReader<'_>) -> Result<Vec3, CodecError> {
    let x = finite(r.f64()?)?;
    let y = finite(r.f64()?)?;
    let z = finite(r.f64()?)?;
    Ok(Vec3::new(x, y, z))
  }
}

/// Pass a decoded component through, or reject it when not finite.
fn finite(v: f64) -> Result<f64, CodecError> {
  if v.is_finite() {
    Ok(v)
  } else {
    Err(CodecError::InvalidValue {
      what: NON_FINITE_COMPONENT,
      value: v.to_bits(),
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Tolerance for trigonometric results.
  const EPS: f64 = 1.0e-12;

  fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < EPS
  }

  #[test]
  fn operators_work_per_component() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(0.5, -1.0, 4.0);
    assert_eq!(a + b, Vec3::new(1.5, 1.0, 7.0));
    assert_eq!(a - b, Vec3::new(0.5, 3.0, -1.0));
    assert_eq!(-a, Vec3::new(-1.0, -2.0, -3.0));
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(Vec3::ZERO, Vec3::new(0.0, 0.0, 0.0));
  }

  #[test]
  fn dot_and_cross_follow_the_right_hand_rule() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let y = Vec3::new(0.0, 1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    assert_eq!(x.cross(y), z);
    assert_eq!(y.cross(z), x);
    assert_eq!(x.dot(y), 0.0);
    assert_eq!(Vec3::new(1.0, 2.0, 3.0).dot(Vec3::new(4.0, 5.0, 6.0)), 32.0);
  }

  #[test]
  fn lengths() {
    let v = Vec3::new(3.0, 12.0, 4.0);
    assert_eq!(v.length_sq(), 169.0);
    assert_eq!(v.length(), 13.0);
    assert_eq!(v.horizontal_length(), 5.0);
  }

  #[test]
  fn lerp_hits_both_ends_and_the_middle() {
    let a = Vec3::new(0.0, 10.0, -4.0);
    let b = Vec3::new(2.0, 20.0, 4.0);
    assert_eq!(a.lerp(b, 0.0), a);
    assert_eq!(a.lerp(b, 1.0), b);
    assert_eq!(a.lerp(b, 0.5), Vec3::new(1.0, 15.0, 0.0));
  }

  #[test]
  fn normalized_has_unit_length() {
    let n = Vec3::new(3.0, 0.0, 4.0).normalized();
    assert!((n.length() - 1.0).abs() < EPS);
    assert_eq!(n, Vec3::new(0.6, 0.0, 0.8));
  }

  #[test]
  #[should_panic(expected = "cannot normalize")]
  fn normalized_panics_on_zero() {
    Vec3::ZERO.normalized();
  }

  #[test]
  fn from_angles_follows_section_4_4() {
    let south = Vec3::new(0.0, 0.0, 1.0);
    let west = Vec3::new(-1.0, 0.0, 0.0);
    let north = Vec3::new(0.0, 0.0, -1.0);
    let down = Vec3::new(0.0, -1.0, 0.0);
    assert!(close(Vec3::from_angles(0.0, 0.0), south));
    assert!(close(Vec3::from_angles(90.0, 0.0), west));
    assert!(close(Vec3::from_angles(180.0, 0.0), north));
    assert!(close(Vec3::from_angles(0.0, 90.0), down));
    assert!(close(Vec3::from_angles(0.0, -90.0), -down));
  }

  #[test]
  fn from_angles_is_a_unit_vector() {
    for yaw in [-170.0_f32, -45.0, 10.0, 123.0, 300.0] {
      for pitch in [-80.0_f32, -10.0, 0.0, 33.0, 89.0] {
        let v = Vec3::from_angles(yaw, pitch);
        assert!((v.length() - 1.0).abs() < EPS);
      }
    }
  }

  #[test]
  fn codec_round_trip() {
    let v = Vec3::new(-12.25, 64.0, 1.0e-9);
    let mut w = BinWriter::new();
    v.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), 24);
    let mut r = BinReader::new(&bytes);
    assert_eq!(Vec3::decode(&mut r), Ok(v));
    assert_eq!(r.finish(), Ok(()));
  }

  #[test]
  fn codec_rejects_nan() {
    let mut w = BinWriter::new();
    w.f64(1.0);
    w.f64(f64::NAN);
    w.f64(1.0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(
      Vec3::decode(&mut r),
      Err(CodecError::InvalidValue {
        what: NON_FINITE_COMPONENT,
        value: f64::NAN.to_bits(),
      })
    );
  }
}
