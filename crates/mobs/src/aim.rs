//! Aim: the point a walker heads for in one tick (R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_player::Body;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the feet may be above or below the floor of a step that is done,
/// in blocks.
const LEVEL: f64 = 0.6;

/// How far they may be from the height at which a body holds on to a rung,
/// in blocks (R577). A climb makes 0.2 in a tick, so none is passed by.
const RUNG: f64 = 0.15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The end of the present step of a `Route`, and how near counts as there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aim {
  /// Where the feet go.
  pub(crate) at: Vec3,
  /// How far off they may be along x and along z.
  pub(crate) slack: (f64, f64),
  /// Whether the body hangs on a ladder there, with no floor (R577).
  pub(crate) clings: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Aim {
  /// Whether `body` is there, with a footing: a body in the air may still
  /// fall short of a step up. On a rung the ladder is its footing.
  pub(crate) fn met_by(self, body: &Body) -> bool {
    let off = self.at - body.pos;
    let height = if self.clings { RUNG } else { LEVEL };
    off.x.abs() <= self.slack.0
      && off.z.abs() <= self.slack.1
      && off.y.abs() < height
      && (self.clings || body.on_ground || body.in_water)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
