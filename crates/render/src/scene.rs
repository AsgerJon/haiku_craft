//! Scene: borrowed simulation state for one frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  ChunkRect, Drift, GateSight, Rgb, ShipSight, TallySight, Vec3,
};
use haiku_items::BlockEntities;
use haiku_mobs::{EndSight, EntityStore};
use haiku_player::Player;
use haiku_world::{BlockHit, World};

use crate::camera::lerp_angle;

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
  /// The yaw and the pitch that this very frame looks along, in degrees,
  /// with the mouse motion that has reached no tick yet (R586). None draws
  /// the look between the last two ticks, for a picture with no mouse.
  pub look: Option<(f32, f32)>,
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
  /// The End ships in view.
  pub ships: &'a [ShipSight],
  /// The wing gates whose leaves or light are on their way, each with its
  /// place where its blocks lie. A gate that is not among them rests, as its
  /// blocks say (R632).
  pub gates: &'a [GateSight],
  /// The gates before the challenge rooms: all that this frame draws, also
  /// those that rest, and no others. Their blocks alone are seen by nobody
  /// (R696).
  pub tallies: &'a [TallySight],
  /// The drift of the space that the player's coordinates lie in.
  pub eye_drift: Drift,
  /// The colour over the picture and how much of it (the sleep aboard, the
  /// bath).
  pub veil: Option<(Rgb, f32)>,
  /// What the End shows of the story of the dragon, in the coordinates of
  /// the land (R640). None outside of the End, and where nobody tells it.
  pub sight: Option<&'a EndSight>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Scene<'_> {
  /// The yaw and the pitch of the view, in degrees (R586).
  pub(crate) fn seen_look(&self) -> (f32, f32) {
    seen_look(self.player, self.look, self.partial_tick)
  }

  /// What is added to the places of a space with the drift `drift` to get
  /// where this frame sees them, in the coordinates of the eye (R603). It
  /// is zero for the space of the eye itself.
  pub(crate) fn shift_of(&self, drift: Drift) -> Vec3 {
    drift.at(self.partial_tick) - self.eye_drift.at(self.partial_tick)
  }

  /// The layers of this frame, first the land and then each ship in view,
  /// with the shift of the layer (`shift_of`) and the chunks whose entities
  /// belong to it (R603). The land has no chunks to name: what lies in the
  /// docks is too far from its camera to be drawn with it.
  ///
  /// The docks of a second ship lie as far from those of the first as her
  /// pier does, so the distance alone would have what lies on her deck fly
  /// along with the first ship. The ring round the docks is for what hangs
  /// over the rail.
  pub(crate) fn layers(
    &self,
  ) -> impl Iterator<Item = (Vec3, Option<ChunkRect>)> + '_ {
    let land = (self.shift_of(Drift::NONE), None);
    let docks = self.ships.iter().map(move |ship| {
      (self.shift_of(ship.drift), Some(ship.chunks.grown(1)))
    });
    std::iter::once(land).chain(docks)
  }
}

/// The yaw and the pitch that `player` is seen with: `look`, or without
/// one the look at `partial` of the way between the last two ticks (R586).
/// The camera, the model from outside and the needle of a held compass all
/// take it, so that none of them turns against another.
pub(crate) fn seen_look(
  player: &Player,
  look: Option<(f32, f32)>,
  partial: f32,
) -> (f32, f32) {
  let body = &player.body;
  look.unwrap_or_else(|| {
    let turn = body.pitch - body.prev_pitch;
    (
      lerp_angle(body.prev_yaw, body.yaw, partial),
      body.prev_pitch + turn * partial,
    )
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
