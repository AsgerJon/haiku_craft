//! SkyInput: what one frame of the GPU sky is drawn from.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;
use haiku_world::Clock;

use crate::camera::Camera;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The inputs of one sky frame, borrowed from the caller.
///
/// They are the same as `SkyRenderer::draw` takes, bundled so that the
/// GPU sky can be written with a short argument list.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SkyInput<'a> {
  /// The camera of the frame.
  pub(crate) cam: &'a Camera,
  /// The clock, for the sun, moon, stars, and horizon glow.
  pub(crate) clock: &'a Clock,
  /// The rain level from 0 to 1, which hides the stars.
  pub(crate) rain: f32,
  /// The biome sky colour and fog colour (L6026).
  pub(crate) colours: (Rgb, Rgb),
  /// The partial tick for the sun position, from 0 to 1.
  pub(crate) partial: f32,
  /// The frame width and height in pixels.
  pub(crate) size: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
