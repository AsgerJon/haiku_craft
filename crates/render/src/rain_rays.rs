//! RainRays: the falling rain far away and the rainbow in it as one eye sees
//! them, ray by ray (R710; docs/sky_design.md, 3.4, 4 and 8.7).
//!
//! This is the way of the processor for `shaders/rain.wgsl` and
//! `shaders/rain_pass.wgsl`, with the same names. Nothing falls yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::camera::Camera;
use crate::cloud_rays::CloudRays;
use crate::framebuffer::Framebuffer;
use crate::rain_climate::RainClimate;
use crate::sky_mood::SkyMood;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rain of one frame before one eye (R710).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainRays<'a> {
  /// The clouds out of which it falls, with the place of the eye under them.
  pub(crate) clouds: CloudRays<'a>,
  /// What the hour and the weather make of the frame.
  pub(crate) mood: &'a SkyMood,
  /// What falls where.
  pub(crate) climate: &'a RainClimate,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RainRays<'_> {
  /// Lays the rain and the bow over the frame `_fb` that `_cam` sees, whose
  /// depth stays as it is. `_land` is the depth of the land, 1 over the view
  /// depth of each pixel and 0 for the open sky, from before the clouds were
  /// drawn: the rays end there.
  ///
  /// # Panics
  ///
  /// When it rains: the rain is not built yet.
  pub(crate) fn draw(
    &self,
    _fb: &mut Framebuffer,
    _cam: &Camera,
    _land: &[f32],
  ) {
    assert!(!self.mood.has_rain(), "no rain can be drawn yet");
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
