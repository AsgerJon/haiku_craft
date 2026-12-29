//! WorldFrame: everything one GPU frame of the world needs, gathered by
//! the renderer from the same CPU state the CPU path reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::cloud_rays::CloudRays;
use crate::dragon_look::DragonLook;
use crate::flat_batch::FlatBatch;
use crate::gpu_frame::FrameUniform;
use crate::light_pair::LightPair;
use crate::rain_climate::RainClimate;
use crate::rain_drops::RainDrops;
use crate::textured_batch::TexturedBatch;
use crate::visible_terrain::VisibleTerrain;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The inputs of one GPU world frame, borrowed from the renderer.
///
/// `terrain` lists the visible sections front to back with their fade
/// amounts, for the opaque and the cutout layer, and the order of the
/// translucent layer, back to front, as the CPU path draws them (R583).
#[derive(Debug)]
pub(crate) struct WorldFrame<'a> {
  /// The camera, fog, and projection of the frame.
  pub(crate) frame: FrameUniform,
  /// The eye, which every position is made relative to.
  pub(crate) eye: Vec3,
  /// The frame size in pixels: width and height.
  pub(crate) size: (u32, u32),
  /// The lights of the frame (R710).
  pub(crate) lights: &'a LightPair,
  /// The visible sections in the orders of the layers.
  pub(crate) terrain: &'a VisibleTerrain,
  /// The clouds and the haze, laid over the land, or None where there are
  /// none: in the Nether, the End, and in a fluid (R587).
  pub(crate) clouds: Option<CloudRays<'a>>,
  /// A second layer of clouds high over the first, which the dream alone
  /// has, or None (R617).
  pub(crate) high_clouds: Option<CloudRays<'a>>,
  /// What falls where, while rain or a bow is in the air, or None. The pass
  /// of the rain falls out of `clouds` (R710).
  pub(crate) rain: Option<&'a RainClimate>,
  /// What falls about the eye, while it rains, or None (R710).
  pub(crate) drops: Option<RainDrops<'a>>,
  /// Entities and the player, drawn with the fog.
  pub(crate) world: &'a FlatBatch,
  /// The first-person hand, drawn without the fog in a pass of its own,
  /// with a cleared depth, so that no block hides it (R171).
  pub(crate) hand: &'a FlatBatch,
  /// The dragon as the frame shows her, or None where she is not (R649).
  pub(crate) dragon: Option<DragonLook>,
  /// The lights of the story of the dragon as flat vertices, their fog in
  /// them already (`GlowBatch::bytes`). They are added to the picture after
  /// the translucent sections and before the lines, and there are none where
  /// she has no part (R646).
  pub(crate) glow: Vec<u8>,
  /// The hitboxes, chunk borders, and block outline, drawn last.
  pub(crate) lines: &'a FlatBatch,
  /// The textured geometry of the world: dropped items, lids, and the
  /// destroy overlay, drawn over the sections (R156).
  pub(crate) textured: &'a TexturedBatch,
  /// The textured geometry of the first-person hand: the held item,
  /// drawn in the hand pass without the fog (R171, lag stage 27).
  pub(crate) hand_textured: &'a TexturedBatch,
  /// Whether the picture is copied for the CPU before the hand is drawn
  /// (R606).
  pub(crate) keep: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
