//! EntityEvent: effects an entity tick reports to the session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::Explosion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect that leaves the entity store (architecture section 5).
///
/// `Session::tick` routes each event: explosions to step 12 and chat lines
/// to the chat (step 11). An item pickup is reported too, and it is silent
/// for now (R380, R461).
#[derive(Clone, Debug, PartialEq)]
pub enum EntityEvent {
  /// An explosion to resolve in spec order (L2093-L2100).
  Exploded(Explosion),
  /// A chat line, such as a death message.
  Message(String),
  /// The player took an item stack from an item entity, in whole or in
  /// part (L3816, R380). Arrows and hoppers do not report this.
  ItemPickedUp,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
