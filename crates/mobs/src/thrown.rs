//! Thrown: a thrown Snowball, Egg, Fire Charge, Wind Charge, or Experience
//! Bottle in flight (Spec 6.6.4, 8.10.6; R367).
//!
//! A thrown item flies on the shared projectile body (R366, `projectile`
//! module) under the rules of its kind. It is removed at its first hit, on
//! a block or an entity, and the store applies that hit (`entity_store`).
//! The player is its owner, since the player is the only thrower in the
//! game (dispenser throws are a gap, R307). The spec gives no time limit
//! for a thrown item in flight, so none is set (gap, R366).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ThrownKind;
use haiku_player::BodyParams;

use crate::projectile::Ballistics;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a thrown item's box in blocks (APPROX: the spec gives no
/// size for these items, so the ender pearl's size is used, own).
pub const THROWN_SIZE: f64 = 0.25;

/// The radius of a Wind Charge's burst in blocks (L3850, L2085).
pub const WIND_CHARGE_RADIUS: f64 = 1.2;

/// The gravity per tick of a Snowball (L3841).
const SNOWBALL_GRAVITY: f64 = 0.03;

/// The gravity per tick of an Egg (L3842).
const EGG_GRAVITY: f64 = 0.03;

/// The gravity per tick of an Experience Bottle (L3845).
const BOTTLE_GRAVITY: f64 = 0.07;

/// The gravity per tick of a Wind Charge (L3850). A Fire Charge has no
/// gravity row in the spec, so it is taken as none too (APPROX).
const NO_GRAVITY: f64 = 0.0;

/// The air drag per tick of a Snowball (L3841).
const SNOWBALL_DRAG: f64 = 0.99;

/// The air drag per tick of an Egg or an Experience Bottle (APPROX: the
/// spec gives no drag for either, so the Snowball's value is used, own).
const SHELL_DRAG: f64 = 0.99;

/// The air drag per tick of a Fire Charge or a Wind Charge (APPROX: the
/// spec gives no drag for either, so none is applied).
const CHARGE_DRAG: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A thrown item in flight, with the kind of item it is (L2610; R367).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thrown {
  /// The item the projectile was thrown from.
  pub kind: ThrownKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The flight rules of a thrown item of `kind` (L3841, L3842, L3845,
/// L3850; R367). None of them sticks in a block, since a hit removes the
/// item, so the pickup flag and the stuck life are unused.
pub(crate) fn rules_of(kind: ThrownKind) -> Ballistics {
  let (gravity, drag) = match kind {
    ThrownKind::Snowball => (SNOWBALL_GRAVITY, SNOWBALL_DRAG),
    ThrownKind::Egg => (EGG_GRAVITY, SHELL_DRAG),
    ThrownKind::FireCharge => (NO_GRAVITY, CHARGE_DRAG),
    ThrownKind::WindCharge => (NO_GRAVITY, CHARGE_DRAG),
    ThrownKind::ExperienceBottle => (BOTTLE_GRAVITY, SHELL_DRAG),
  };
  Ballistics {
    gravity,
    air_drag: drag,
    // APPROX: the spec gives no water drag for a thrown item, so the air
    // drag is used in water too.
    water_drag: drag,
    pickup_style: false,
    stuck_life: 0,
  }
}

impl Thrown {
  /// A thrown item of `kind` that has just been thrown.
  pub fn new(kind: ThrownKind) -> Thrown {
    Thrown { kind }
  }

  /// The flight rules of this item (R367).
  pub(crate) fn rules(&self) -> Ballistics {
    rules_of(self.kind)
  }

  /// The body of a thrown item of `kind`: a small box that falls under
  /// the gravity of its kind (R367).
  pub fn body_params(kind: ThrownKind) -> BodyParams {
    BodyParams {
      width: THROWN_SIZE,
      height: THROWN_SIZE,
      eye_height: 0.0,
      gravity: rules_of(kind).gravity,
      step_height: 0.0,
      fall_immune: true,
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
  fn r367_the_gravities_are_the_spec_values() {
    assert_eq!(rules_of(ThrownKind::Snowball).gravity, 0.03, "L3841");
    assert_eq!(rules_of(ThrownKind::Egg).gravity, 0.03, "L3842");
    let bottle = rules_of(ThrownKind::ExperienceBottle);
    assert_eq!(bottle.gravity, 0.07, "L3845");
    assert_eq!(rules_of(ThrownKind::WindCharge).gravity, 0.0, "L3850");
  }

  #[test]
  fn r367_the_snowball_drag_is_the_spec_value() {
    assert_eq!(rules_of(ThrownKind::Snowball).air_drag, 0.99, "L3841");
  }

  #[test]
  fn r367_a_thrown_item_never_sticks_or_picks_up() {
    for kind in ThrownKind::ALL {
      let rules = rules_of(kind);
      assert!(!rules.pickup_style, "{kind:?}");
      assert_eq!(rules.stuck_life, 0, "{kind:?}");
    }
  }

  #[test]
  fn r367_the_body_takes_the_gravity_of_its_kind() {
    let params = Thrown::body_params(ThrownKind::ExperienceBottle);
    assert_eq!(params.gravity, 0.07);
    assert_eq!(params.width, THROWN_SIZE);
  }
}
