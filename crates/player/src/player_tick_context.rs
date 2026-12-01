//! PlayerTickContext: world access per tick.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Rng};
use haiku_items::BlockEntities;
use haiku_world::World;

use crate::entity_target::EntityTarget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one player tick may read and change besides the player
/// (architecture 3.6).
#[derive(Debug)]
pub struct PlayerTickContext<'a> {
  /// The world the player stands in.
  pub world: &'a mut World,
  /// The block entities, for containers the player breaks or opens.
  pub block_entities: &'a mut BlockEntities,
  /// The entity under the crosshair within reach, found by the game.
  pub target: Option<EntityTarget>,
  /// The boxes of the entities near the player, for collision checks.
  pub entity_boxes: &'a [Aabb],
  /// The world's random stream for this tick.
  pub rng: &'a mut Rng,
  /// The per-player enchantment seed (Spec 7.9.2), which an Enchanting
  /// Table opened this tick takes. The session keeps it (R334).
  pub enchant_seed: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
