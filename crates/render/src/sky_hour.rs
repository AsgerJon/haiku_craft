//! SkyHour: what a frame tells `SkyMood::of` beside the levels of the
//! weather (R710).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;
use haiku_world::Clock;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The time, the place and the lightnings of one frame (R710).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SkyHour<'a> {
  /// The seed of the world, which decides what each evening is like.
  pub(crate) seed: i64,
  /// The clock of the Overworld.
  pub(crate) clock: &'a Clock,
  /// The part of a tick, from 0 to 1.
  pub(crate) partial: f32,
  /// The biome's sky colour and fog colour (L6026), before any weather.
  pub(crate) colours: (Rgb, Rgb),
  /// The height of the eye in the world.
  pub(crate) eye_y: f64,
  /// How open the sky is over the eye, from 0 in a cave to 1 (`openness`).
  pub(crate) open: f64,
  /// The render distance in blocks.
  pub(crate) render_blocks: f64,
  /// The seconds by which what falls moves (`Scene::seconds`).
  pub(crate) seconds: f64,
  /// The two strongest lightnings, as `flashes_of` gives them. All 0 for
  /// none.
  pub(crate) flashes: [[f32; 4]; 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

#[cfg(test)]
impl<'a> SkyHour<'a> {
  /// The hour of `check_final.py`, by which the drawing tool holds the
  /// shader texts against its own way: the seed 3, the colours of the
  /// plains, 24 chunks, an eye at y 90 under the open sky, the second 100,
  /// and no lightning. The reference values of the tests are worked out
  /// with it (R710).
  pub(crate) fn reference(clock: &'a Clock) -> SkyHour<'a> {
    SkyHour {
      seed: 3,
      clock,
      partial: 0.0,
      colours: (Rgb::from_hex(0xA6_CC_F2), Rgb::from_hex(0xDC_EA_FB)),
      eye_y: 90.0,
      open: 1.0,
      render_blocks: 384.0,
      seconds: 100.0,
      flashes: [[0.0; 4]; 2],
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
