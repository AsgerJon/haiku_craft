//! RainDrops: the drops, the flakes and the splashes about the eye of one
//! frame (R710; docs/sky_design.md, 3.5 and 8.7).
//!
//! `draw` is the way of the processor, and `GpuDrops` takes the same for
//! `shaders/drops.wgsl`. Nothing falls yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::overhead::Overhead;
use crate::rain_columns::RainColumns;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What falls about the eye in one frame, while it rains (R710).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainDrops<'a> {
  /// The clouds over the land, with what the hour and the weather make of
  /// the frame: `Overhead::depth_of_rain` says how hard it falls where.
  pub(crate) over: Overhead<'a>,
  /// How high the columns about the eye reach, and what falls there.
  pub(crate) columns: &'a RainColumns,
  /// The eye in the world.
  pub(crate) eye: Vec3,
  /// The way of the eye in blocks a second.
  pub(crate) speed: Vec3,
  /// The seconds by which the drops fall (`Scene::seconds`).
  pub(crate) seconds: f64,
  /// The colour of the fog at the horizon straight ahead.
  pub(crate) ahead: Rgb,
  /// The light at the eye, as `LightMap::sample` gives it: what a white
  /// surface there looks like.
  pub(crate) light: Rgb,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RainDrops<'_> {
  /// Draws what falls over the frame `_fb` that `_cam` sees, each drop where
  /// nothing stands before it. The depth of the frame stays as it is.
  ///
  /// # Panics
  ///
  /// Always: nothing falls yet.
  pub(crate) fn draw(&self, _fb: &mut Framebuffer, _cam: &Camera) {
    panic!("no drop can be drawn yet");
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
