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
  /// Whether there is no sky, only fog: the sky is the fog colour with
  /// no sun, moon, stars, glow, or clouds (the Nether, Spec 13.1.5
  /// (L6029), R249; an eye in a fluid or powder snow, L6034, R572).
  pub(crate) plain: bool,
  /// Whether the dimension is the End: a fixed black sky over purple
  /// fog with the star field only. The clock and the rain are not read
  /// (Spec 1.8.3 [L324], 13.1.5 [L6030], R394).
  pub(crate) end_sky: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
