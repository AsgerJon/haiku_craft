//! BodyParams: size and physics attributes of a body (Spec 9.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pose::Pose;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity of a player, in blocks per tick squared (L3918).
const PLAYER_GRAVITY: f64 = 0.08;

/// Step height of a player, in blocks (L3919).
const PLAYER_STEP_HEIGHT: f64 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The size and physics attributes of one body.
///
/// The size is the box the body fills now. A player whose pose changes
/// writes that pose's size into `width`, `height`, and `eye_height`.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyParams {
  /// Width of the box, in blocks.
  pub width: f64,
  /// Height of the box, in blocks.
  pub height: f64,
  /// Height of the eyes above the feet, in blocks.
  pub eye_height: f64,
  /// Gravity, in blocks per tick squared (Spec 5.3.1). It is the body's
  /// own figure in every dimension: `DimensionType::pull` takes the share
  /// that a dimension leaves of it, as the body moves (R626).
  pub gravity: f64,
  /// The ledge height walked up without jumping, in blocks (Spec 5.3.1).
  pub step_height: f64,
  /// Whether falls never hurt this body. The owner reads this flag.
  pub fall_immune: bool,
  /// Whether fire never hurts this body. The owner reads this flag.
  pub fire_immune: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BodyParams {
  /// The parameters of a player, standing (Spec 9.1.1, 9.1.2).
  pub(crate) fn player() -> BodyParams {
    let (width, height, eye_height) = Pose::Standing.size();
    BodyParams {
      width,
      height,
      eye_height,
      gravity: PLAYER_GRAVITY,
      step_height: PLAYER_STEP_HEIGHT,
      fall_immune: false,
      fire_immune: false,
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
  fn player_matches_the_attribute_table() {
    let p = BodyParams::player();
    assert_eq!(p.width, 0.6);
    assert_eq!(p.height, 1.8);
    assert_eq!(p.eye_height, 1.62);
    assert_eq!(p.gravity, 0.08);
    assert_eq!(p.step_height, 0.6);
  }

  #[test]
  fn player_is_neither_fall_nor_fire_immune() {
    let p = BodyParams::player();
    assert!(!p.fall_immune);
    assert!(!p.fire_immune);
  }
}
