//! Scene: borrowed simulation state for one frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::BlockEntities;
use haiku_mobs::EntityStore;
use haiku_player::Player;
use haiku_world::{BlockHit, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Everything one frame reads from the simulation (architecture 3.9).
///
/// The game builds a scene per frame from borrows, so the renderer
/// never owns or mutates game state.
#[derive(Debug)]
pub struct Scene<'a> {
  /// The world: clock, weather, blocks, biomes, and loaded chunks.
  pub world: &'a World,
  /// The player: camera, hand, vitals, effects, and inventory.
  pub player: &'a Player,
  /// The entities, drawn in id order.
  pub entities: &'a EntityStore,
  /// The block entities, whose chest lids are drawn open by their lid
  /// state (R223).
  pub block_entities: &'a BlockEntities,
  /// The partial tick from 0 to 1, for interpolated positions.
  pub partial_tick: f32,
  /// The block under the crosshair. The outline of it (13.4.4) is a
  /// SHOULD row and is not drawn; the HUD reads it for the spectator
  /// crosshair (12.5.5).
  pub target: Option<BlockHit>,
  /// Whether entity hitboxes are outlined (12.10.2, F3+B).
  pub show_hitboxes: bool,
  /// Whether the borders of loaded chunks are drawn (12.10.2, F3+G).
  pub show_chunk_borders: bool,
  /// Whether the first-person hand is hidden by the game.
  pub hide_hand: bool,
  /// Monotonic seconds since the game started, for timed effects.
  pub seconds: f64,
  /// How far the player has gone toward a portal trip, from 0 to 1. The
  /// overlay and warp grow with it (R254).
  pub portal: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
