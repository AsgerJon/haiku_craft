//! Mark: whom a creature shoots at (R689).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};
use haiku_player::Body;

use crate::bow_rules::AIM_SHARE;
use crate::seen::eye_of;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The target of an archer in one tick, the player or a creature that it has
/// turned on: where it stands and how large it is. Not saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mark {
  /// Its id, `EntityId::PLAYER` for the player.
  pub(crate) id: EntityId,
  /// Where its feet are.
  pub(crate) feet: Vec3,
  /// Where its eyes are.
  pub(crate) eye: Vec3,
  /// How high its body is, in blocks.
  pub(crate) height: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mark {
  /// The one with the id `id` and the body `body`.
  pub(crate) fn of(id: EntityId, body: &Body) -> Mark {
    Mark {
      id,
      feet: body.pos,
      eye: eye_of(body),
      height: body.params.height,
    }
  }

  /// The point that a shot is aimed at: the middle of the body, a third of
  /// the way up (bow document, 6.1).
  pub(crate) fn aim_point(&self) -> Vec3 {
    self.feet + Vec3::new(0.0, AIM_SHARE * self.height, 0.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
