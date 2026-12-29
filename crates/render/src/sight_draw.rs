//! Draws what the End shows of the story of the dragon beside its blocks and
//! its entities (docs/dragon_design.md, 6.2 and 14.5; R640, R641): the
//! crystals, the figures on the island and the fireballs.
//!
//! All of it goes into the batch of the world, which both ways of drawing
//! read. So the picture is the same with and without a GPU. She herself is
//! drawn in two ways since R649: by `gpu_dragon.rs`, and without a GPU by
//! `dragon_draw.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::EndSight;

use crate::crystal_draw::push_crystal;
use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::light_map::LightMap;
use crate::shade_draw::{push_ball, push_shade};
use crate::textured_batch::TexturedBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The light of the open sky, by which all of it is lit, and she too: she
/// takes the light of the End and never that of a cell (APPROX, R641).
pub(crate) const OPEN_SKY: f32 = 15.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the crystals, the figures and the fireballs of `sight` as an eye
/// at `eye` sees them, all in the coordinates of the land. The caller moves
/// what is recorded here to where the frame sees the land.
///
/// `light` is the light map of the frame, with the settings, Night Vision
/// and the mood of the End in it, and `near` the blocks from the eye beyond
/// which a thing is drawn nearer and smaller. Nothing here has a tile of the
/// blocks, so nothing goes into `_textured`.
pub(crate) fn push_sight(
  batch: &mut FlatBatch,
  _textured: &mut TexturedBatch,
  models: &EntityModel,
  light: &LightMap,
  sight: &EndSight,
  eye: Vec3,
  near: f64,
) {
  let lit = light.sample(0.0, OPEN_SKY);
  for crystal in &sight.crystals {
    push_crystal(batch, models, lit, crystal, eye, near);
  }
  for shade in &sight.shades {
    push_shade(batch, models, lit, shade, eye);
  }
  for ball in &sight.balls {
    push_ball(batch, models, lit, ball, eye);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::{Rgb, Turn};
  use haiku_mobs::{BallPose, CrystalPose, DragonPose, ShadePose};

  use super::*;
  use crate::skin_key::SkinKey;

  /// The batch of `sight` for an eye at the origin, in the light of a sky
  /// that gives `factor` of its white.
  fn drawn(sight: &EndSight, factor: f32) -> FlatBatch {
    let models = EntityModel::new(Content::get());
    let white = Rgb::from_hex(0xFF_FF_FF);
    let light = LightMap::build(factor, white, 0.0);
    let mut batch = FlatBatch::new();
    let mut textured = TexturedBatch::new();
    let eye = Vec3::ZERO;
    push_sight(&mut batch, &mut textured, &models, &light, sight, eye, 1e9);
    assert_eq!(textured.mark(), 0);
    batch
  }

  #[test]
  fn r641_all_that_belongs_to_her_story_is_drawn() {
    let nothing = drawn(&EndSight::default(), 1.0);
    assert_eq!(nothing.mark(), (0, 0));
    let mut sight = EndSight {
      crystals: vec![CrystalPose {
        at: Vec3::new(9.0, 2.0, 9.0),
        turn: 1.0,
        lean: 0.0,
        glow: 0.0,
      }],
      shades: vec![ShadePose {
        feet: Vec3::new(-6.0, -2.0, 9.0),
        yaw: 0.0,
        head: Turn::default(),
        step: 0.0,
        jaw: 0.0,
      }],
      balls: vec![BallPose {
        at: Vec3::new(3.0, 1.0, 9.0),
        velocity: Vec3::new(0.0, 0.0, -1.4),
        seed: 1,
      }],
      ..EndSight::default()
    };
    let batch = drawn(&sight, 1.0);
    let count = |key: SkinKey| {
      batch.faces().iter().filter(|face| face.key == key).count()
    };
    assert!(count(SkinKey::Crystal) > 40);
    assert!(count(SkinKey::Shade) > 10);
    assert_eq!(count(SkinKey::Ball), 1);
    // She herself is none of it, whichever way she is drawn (R649).
    sight.dragon = Some(DragonPose::GLIDE);
    assert_eq!(drawn(&sight, 1.0).mark(), batch.mark());
  }
}
