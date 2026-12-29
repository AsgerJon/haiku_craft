//! ShowerSky: what of the frame goes into its `Shower` beside the levels of
//! the weather (R710).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::sky_tones::SkyTones;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The hour, the eye and the lightnings of one frame, for `Shower::of`
/// (R710). `SkyMood::of` fills it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShowerSky {
  /// The height of the eye over the underside of the clouds, in blocks.
  pub(crate) height: f64,
  /// The unit direction of the sun.
  pub(crate) sun: Vec3,
  /// The tones of the open sky of the day, grey as far as the sky is shut.
  pub(crate) tones: SkyTones,
  /// How much of a day it is, 1 by day and 0 at night
  /// (`Clock::sky_color_factor`).
  pub(crate) day: f32,
  /// The colour of a side of a cloud that looks at the sun, by day, 0 to
  /// 255.
  pub(crate) side: [f64; 3],
  /// The twilight, if there is one.
  pub(crate) twilight: Option<TwilightTones>,
  /// The render distance in blocks.
  pub(crate) render_blocks: f64,
  /// The seconds by which the curtains of the rain move.
  pub(crate) seconds: f64,
  /// The two strongest lightnings (`flashes_of`): from the eye east and
  /// south, the height over the underside of the clouds, all in blocks, and
  /// the strength from 0 to 1.
  pub(crate) flashes: [[f32; 4]; 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
