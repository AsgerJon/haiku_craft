//! Blow: a strike of one creature at another (R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A strike that a creature made in its `Mob::tick`. It cannot reach its
/// victim there, so the store deals it out afterwards
/// (`EntityStore::deal_blow`). Not saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Blow {
  /// Whom it hits.
  pub(crate) victim: EntityId,
  /// The damage in points on Normal. The difficulty changes it for a player
  /// as the victim only (Spec 10.2.1, L4656).
  pub(crate) points: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
