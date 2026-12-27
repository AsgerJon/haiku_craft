//! MobTickContext: the world, player, and random stream a tick reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{ChunkPos, Rng};
use haiku_player::Player;
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one entity tick reads and changes (R57, architecture section 5).
///
/// `Session::tick` lends the world, the player, the ticking set, the live
/// set, and the session stream for the length of one `EntityStore::tick`.
#[derive(Debug)]
pub struct MobTickContext<'a> {
  /// The world the mobs stand in.
  pub world: &'a mut World,
  /// The player. The other creatures that a mob hunts are found by the
  /// store (`EntityStore::prey_of`, R576).
  pub player: &'a mut Player,
  /// The loaded `Full` chunks whose entities tick this tick (R57).
  pub ticking: &'a [ChunkPos],
  /// The loaded chunks within simulation distance of the player, full or
  /// not. A superset of `ticking`. A hostile mob outside this set is
  /// removed (owner, 2026-12-03; L5969).
  pub live: &'a [ChunkPos],
  /// The session random stream (architecture 4.9, salt 2).
  pub rng: &'a mut Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
