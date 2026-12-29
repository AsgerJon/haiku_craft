//! SkyTones: the colours and the lights of the open sky of one frame, for
//! both ways of drawing it (Spec 1.8.1, L6026; R617).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_world::Clock;

use crate::dream_look::{
  DREAM_GLOW, DREAM_HORIZON, DREAM_STARS, DREAM_ZENITH,
};
use crate::sky_renderer::{fog_colour, glow_weight};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the time of day and the weather, or the dream, make of the open sky.
///
/// The sky of the processor and that of the GPU take it from here, so they
/// cannot drift apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkyTones {
  /// The colour straight up.
  pub(crate) zenith: Rgb,
  /// The colour at the horizon and under it.
  pub(crate) horizon: Rgb,
  /// The glow over the horizon on the side of the sun, with its strength
  /// from 0 to 1, or None when there is none.
  pub(crate) glow: Option<(Rgb, f32)>,
  /// The level of the stars, from 0 to 1.
  pub(crate) stars: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyTones {
  /// The sky of the Overworld at the time of `clock` and the rain level
  /// `rain`, from 0 to 1, which hides the glow and the stars (L246, R587).
  /// `colours` is the biome's sky colour and fog colour (L6026).
  pub(crate) fn of(
    clock: &Clock,
    rain: f32,
    colours: (Rgb, Rgb),
  ) -> SkyTones {
    let (sky_base, fog_base) = colours;
    let factor = clock.sky_color_factor();
    let visible = (1.0 - f64::from(rain)).clamp(0.0, 1.0) as f32;
    SkyTones {
      zenith: sky_base.scale(factor),
      horizon: fog_colour(fog_base, factor),
      glow: clock
        .horizon_glow()
        .map(|(colour, alpha)| (colour, alpha * visible)),
      stars: clock.star_brightness() * visible,
    }
  }

  /// The sky of the dream over the clouds. It asks for no clock, no weather
  /// and no biome, so none of them can change it (R617).
  pub(crate) fn dream() -> SkyTones {
    SkyTones {
      zenith: DREAM_ZENITH,
      horizon: DREAM_HORIZON,
      glow: Some(DREAM_GLOW),
      stars: DREAM_STARS,
    }
  }

  /// The colour of the open sky along the unit direction `dir`, under the
  /// sun in the direction `sun`, with no star and no body in it.
  ///
  /// The haze of the dream takes it as well, so that what melts into the
  /// haze melts into the sky behind it (`Fog::into_sky`, R617).
  pub(crate) fn along(&self, dir: Vec3, sun: Vec3) -> Rgb {
    let t = dir.y.max(0.0).sqrt() as f32;
    let colour = self.horizon.lerp(self.zenith, t);
    match self.glow {
      Some((glow, alpha)) => {
        colour.lerp(glow, glow_weight(dir, sun, alpha))
      }
      None => colour,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
