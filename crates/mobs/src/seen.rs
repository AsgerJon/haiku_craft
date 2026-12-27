//! Seen: one creature as the others see it in a tick (R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MobKind;
use haiku_core::{EntityId, Vec3};
use haiku_player::Body;
use haiku_world::{FluidMode, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A living creature as it stood at the start of the tick, an entry of the
/// `Census`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seen {
  /// Its id.
  pub(crate) id: EntityId,
  /// Its kind.
  pub(crate) kind: MobKind,
  /// Where its feet were.
  pub(crate) feet: Vec3,
  /// Where its eyes were.
  pub(crate) eye: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Where the eyes of `body` are. A child has them lower than an adult.
pub(crate) fn eye_of(body: &Body) -> Vec3 {
  body.pos + Vec3::new(0.0, body.params.eye_height, 0.0)
}

/// Whether nothing stands between the eyes `a` and `b` (villager document,
/// 13.1). Any block outline hides them, and fluids do not, as when a
/// creature looks for the player.
pub(crate) fn in_sight(w: &World, a: Vec3, b: Vec3) -> bool {
  w.raycast(a, b, FluidMode::Ignore).is_none()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
