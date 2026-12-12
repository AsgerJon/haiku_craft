//! Pose: standing, sneaking, swimming, sleeping, dying (Spec 9.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Standing body: width, height, and eye height (L3932).
const STANDING: (f64, f64, f64) = (0.6, 1.8, 1.62);

/// Sneaking body: width, height, and eye height (L3933).
const SNEAKING: (f64, f64, f64) = (0.6, 1.5, 1.27);

/// Swimming body: width, height, and eye height (L3934).
const SWIMMING: (f64, f64, f64) = (0.6, 0.6, 0.4);

/// Sleeping body, about 0.2 tall (L3935). The width and eye height are
/// APPROX: the spec gives only the height, and that as an inference.
const SLEEPING: (f64, f64, f64) = (0.2, 0.2, 0.2);

/// Dying body, 0.2 by 0.2 (L3936). The eye height is APPROX: the spec
/// gives none.
const DYING: (f64, f64, f64) = (0.2, 0.2, 0.2);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pose of a body, which sets its box (Spec 9.1.2).
///
/// The spec's riptide box equals the swimming box, and it is no pose here:
/// no v1 item uses it (section 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
  /// Upright, the normal pose.
  Standing,
  /// Crouching, which also keeps a walker from stepping off ledges.
  Sneaking,
  /// Flat in water (Spec 5.3.2).
  Swimming,
  /// Lying in a bed (Spec 9.8).
  Sleeping,
  /// Dying, over the 20 ticks before the body is removed (Spec 9.1.3).
  Dying,
  /// Flat in the air on wings, as large as a swimmer (L3934; R558).
  Gliding,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Pose {
  /// The (width, height, eye height) of this pose, in blocks.
  pub fn size(self) -> (f64, f64, f64) {
    match self {
      Pose::Standing => STANDING,
      Pose::Sneaking => SNEAKING,
      Pose::Swimming | Pose::Gliding => SWIMMING,
      Pose::Sleeping => SLEEPING,
      Pose::Dying => DYING,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn standing_matches_the_spec() {
    assert_eq!(Pose::Standing.size(), (0.6, 1.8, 1.62));
  }

  #[test]
  fn sneaking_matches_the_spec() {
    assert_eq!(Pose::Sneaking.size(), (0.6, 1.5, 1.27));
  }

  #[test]
  fn swimming_matches_the_spec() {
    assert_eq!(Pose::Swimming.size(), (0.6, 0.6, 0.4));
  }

  #[test]
  fn sneaking_is_lower_than_standing() {
    assert!(Pose::Sneaking.size().1 < Pose::Standing.size().1);
  }

  #[test]
  fn sleeping_and_dying_are_small_boxes() {
    assert_eq!(Pose::Sleeping.size().1, 0.2);
    assert_eq!(Pose::Dying.size().0, 0.2);
    assert_eq!(Pose::Dying.size().1, 0.2);
  }
}
