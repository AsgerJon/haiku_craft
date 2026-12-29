//! EndSight: what the End shows beside its blocks and its entities
//! (docs/dragon_design.md, 14.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ball_pose::BallPose;
use crate::burst::Burst;
use crate::crystal_pose::CrystalPose;
use crate::dragon_pose::DragonPose;
use crate::end_mood::EndMood;
use crate::halo::Halo;
use crate::light_ray::LightRay;
use crate::light_ring::LightRing;
use crate::shade_pose::ShadePose;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// All that a frame of the End draws of the story of the dragon. The default
/// is the End as it is without her.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EndSight {
  /// The sky and the light.
  pub mood: EndMood,
  /// How hard the picture shakes, 0 to 1.
  pub shake: f32,
  /// The light of the motes in the air, by which he sees that he falls: 0
  /// for none, 1 at the most.
  pub motes: f32,
  /// The beams.
  pub rays: Vec<LightRay>,
  /// The round lights.
  pub halos: Vec<Halo>,
  /// The rings of light that run outward.
  pub rings: Vec<LightRing>,
  /// The bursts of stones, dust, embers and splinters.
  pub bursts: Vec<Burst>,
  /// The dragon.
  pub dragon: Option<DragonPose>,
  /// The crystals on the towers.
  pub crystals: Vec<CrystalPose>,
  /// The Endermen of the scene.
  pub shades: Vec<ShadePose>,
  /// Her fireballs.
  pub balls: Vec<BallPose>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::EndSight;
  use crate::end_mood::EndMood;

  #[test]
  fn r640_without_a_story_there_is_nothing_to_see() {
    let sight = EndSight::default();
    assert_eq!(sight.mood, EndMood::STILL);
    assert_eq!((sight.shake, sight.motes), (0.0, 0.0));
    assert!(sight.dragon.is_none() && sight.crystals.is_empty());
  }
}
