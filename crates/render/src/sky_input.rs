//! SkyInput: what one frame of the GPU sky is drawn from.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;
use haiku_mobs::EndMood;
use haiku_world::Clock;

use crate::camera::Camera;
use crate::sky_mood::SkyMood;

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
  /// The rain level from 0 to 1, which hides the stars and the glow of
  /// sunrise and sunset. Under clouds that gather it is how far they have
  /// shut the sky (`SkyMood::closed`), and `colours` are the greys of it, so
  /// that the sky is open between two showers (R712).
  pub(crate) rain: f32,
  /// The biome sky colour and fog colour (L6026), as the weather leaves
  /// them (`rain_sky`, R587).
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
  /// The mood of the End: how strong the picture of its sky is and in which
  /// tint, and the colour of its horizon where the pack has no picture. It
  /// is read in the End alone, and `EndMood::STILL` is the End as it always
  /// was (docs/dragon_design.md, 10.5; R646).
  pub(crate) mood: EndMood,
  /// Whether it is the dream over the clouds, whose colours stand still
  /// (`SkyTones::dream`). The rain and the colours are not read then, and
  /// `clock` is `dream_clock` with a `partial` of 0, for the sun and the
  /// moon stand still too (R617).
  pub(crate) dream: bool,
  /// What the hour and the weather make of the frame: the twilight, and how
  /// far the clouds have shut the sky (R710). It is plain where there is
  /// neither: in the End, the dream and the Nether, in a fluid, and behind
  /// the menus. `mood` above is another matter, that of the End. The sky of
  /// the GPU has it from `GpuMood`, which has to be written with the same.
  pub(crate) hour: &'a SkyMood,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
