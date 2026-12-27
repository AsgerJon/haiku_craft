//! Quest: one question of a villager for a way (villager document, 16.11;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;

use crate::door_watch::DoorWatch;
use crate::goal::Goal;
use crate::purpose::Purpose;
use crate::stand::Stand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `Walk::reach_nearest` asks for, on all the turns that it takes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Quest<'a> {
  /// Who asks.
  pub(crate) id: EntityId,
  /// Where it is to go: to any of these.
  pub(crate) goals: &'a [Goal],
  /// What for.
  pub(crate) purpose: Purpose,
  /// Where it is.
  pub(crate) from: Stand,
  /// How high its body is, in blocks.
  pub(crate) height: f64,
  /// The doors that villagers have opened and that close again.
  pub(crate) doors: &'a [DoorWatch],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
