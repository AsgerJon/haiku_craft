//! Prey: what a creature is after besides the player (R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The creature that another one goes for and strikes: a villager or an
/// iron golem for a zombie (four-creatures spec 5.3), and a hostile creature
/// or a hated player for an iron golem (villager document, 9.3). The store
/// finds it (`EntityStore::prey_of`) and hands it over before each
/// `Mob::tick`. Not saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Prey {
  /// Whom it goes for. `EntityId::PLAYER` only for an iron golem.
  pub(crate) id: EntityId,
  /// Where the feet of that one are.
  pub(crate) feet: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
