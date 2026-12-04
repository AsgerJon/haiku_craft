//! WorldFrame: everything one GPU frame of the world needs, gathered by
//! the renderer from the same CPU state the CPU path reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{SectionPos, Vec3};

use crate::flat_batch::FlatBatch;
use crate::gpu_frame::FrameUniform;
use crate::light_map::LightMap;
use crate::textured_batch::TexturedBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The inputs of one GPU world frame, borrowed from the renderer.
///
/// `sections` lists the visible sections front to back with their fade
/// amounts. The opaque and cutout layers draw in that order and the
/// translucent layer draws it reversed, as the CPU path does.
#[derive(Debug)]
pub(crate) struct WorldFrame<'a> {
  /// The camera, fog, and projection of the frame.
  pub(crate) frame: FrameUniform,
  /// The eye, which every position is made relative to.
  pub(crate) eye: Vec3,
  /// The frame size in pixels: width and height.
  pub(crate) size: (u32, u32),
  /// The light map for the frame.
  pub(crate) light: &'a LightMap,
  /// The visible sections, front to back, with their fade amounts.
  pub(crate) sections: &'a [(SectionPos, f32)],
  /// Entities and the player, drawn with the fog.
  pub(crate) world: &'a FlatBatch,
  /// The first-person hand, drawn without the fog in a pass of its own,
  /// with a cleared depth, so that no block hides it (R171).
  pub(crate) hand: &'a FlatBatch,
  /// The hitboxes, chunk borders, and block outline, drawn last.
  pub(crate) lines: &'a FlatBatch,
  /// The textured geometry of the world: dropped items, lids, and the
  /// destroy overlay, drawn over the sections (R156).
  pub(crate) textured: &'a TexturedBatch,
  /// The textured geometry of the first-person hand: the held item,
  /// drawn in the hand pass without the fog (R171, lag stage 27).
  pub(crate) hand_textured: &'a TexturedBatch,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
