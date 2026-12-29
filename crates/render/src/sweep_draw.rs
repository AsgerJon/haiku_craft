//! Draws the arc that the sweep of a sword leaves before the player for a
//! moment (the playtest of 28 December 2026, 19; R671).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Vec3};

use crate::scene::Scene;
use crate::texture_atlas::{TextureAtlas, SWEEP_TILES};
use crate::textured_batch::TexturedBatch;
use crate::textured_items::light_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the side of the picture in the world, in blocks (APPROX, R671).
const HALF: f64 = 1.0;

/// The tint of a picture that is drawn as it is.
const PLAIN: [f32; 3] = [1.0; 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds the arc of the last sweep of the player of `scene`, if it is still
/// there, upright and turned to the viewer at `eye`. Nothing is added when
/// the pack has no picture of it.
pub(crate) fn push_sweep_arc(
  batch: &mut TexturedBatch,
  atlas: &TextureAtlas,
  scene: &Scene<'_>,
  eye: Vec3,
) {
  let Some(arc) = scene.player.sweep_arc else {
    return;
  };
  let step = arc.picture(scene.partial_tick, SWEEP_TILES);
  let Some(tile) = atlas.sweep_tile(step) else {
    return;
  };
  let to_eye = eye - arc.at;
  if to_eye.horizontal_length() < 1e-6 {
    return;
  }
  let side = Vec3::new(to_eye.z, 0.0, -to_eye.x).normalized() * HALF;
  let high = Vec3::new(0.0, HALF, 0.0);
  let quad = [
    arc.at - side - high,
    arc.at + side - high,
    arc.at + side + high,
    arc.at - side + high,
  ];
  let light = light_at(scene.world, BlockPos::containing(arc.at));
  let tile = tile.index() as u32;
  batch.push_quad(quad, tile, light, 1.0, PLAIN);
  // From behind, as another view of the player has it.
  let [a, b, c, d] = quad;
  batch.push_quad([b, a, d, c], tile, light, 1.0, PLAIN);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
