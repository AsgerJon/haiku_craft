//! The uniform block of the GPU sky, flattened to bytes (Spec 1.8.1).
//!
//! Every field is one vec4 of f32, so the WGSL struct SkyUniform in
//! shaders/sky.wgsl has no alignment gaps. The fields must stay in the
//! order `rows` lists them, which is the order of that WGSL struct.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::dream_look::dream_clock;
use crate::renderer::{half_tangents, view_basis};
use crate::sky_art::{SkyArt, SkyPlace, END_SKY_TILES};
use crate::sky_bodies::{
  moon_reach, sun_disc, sun_reach, SkyBodies, PICTURE_RIGHT,
};
use crate::sky_input::SkyInput;
use crate::sky_renderer::{
  end_stars, moon_shape, sun_direction, END_SKY_COLOUR, HORIZON_BAND,
  MOON_COLOUR, MOON_RADIUS_DEG, SUN_RADIUS_DEG,
};
use crate::sky_tones::SkyTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of vec4 rows in the uniform block (structural, R123): 14
/// of the built-in sky, 6 of the pictures of a pack (R570), and the tint of
/// the End (R646).
const ROW_COUNT: usize = 21;

/// The lanes of one vec4 (structural, R123).
const LANES: usize = 4;

/// The bytes of one f32 lane (structural, R123).
const F32_BYTES: usize = 4;

/// The bytes of the uniform block (structural, R123).
pub(crate) const UNIFORM_BYTES: usize = ROW_COUNT * LANES * F32_BYTES;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sky uniform of one frame, one vec4 per field (Spec 1.8.1).
///
/// Colours are byte values from 0 to 255 stored as f32. Directions are
/// unit vectors. A flag lane is 1 when the feature is on and 0 when off.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GpuSkyUniform {
  /// The eye in blocks, then the near plane.
  pub(crate) eye_near: [f32; LANES],
  /// The forward view axis, the last lane unused.
  pub(crate) forward: [f32; LANES],
  /// The right view axis, the last lane unused.
  pub(crate) right: [f32; LANES],
  /// The up view axis, the last lane unused.
  pub(crate) up: [f32; LANES],
  /// Half the horizontal and vertical tangents, then the frame size.
  pub(crate) view: [f32; LANES],
  /// The sun direction, then the sun-on flag.
  pub(crate) sun: [f32; LANES],
  /// The moon direction, then the moon-on flag.
  pub(crate) moon: [f32; LANES],
  /// The lit fraction and the lit side of the moon, then two unused.
  pub(crate) moon_shape: [f32; LANES],
  /// The zenith colour of the sky.
  pub(crate) zenith: [f32; LANES],
  /// The horizon colour, the fog colour by the day factor. In the End it is
  /// that of the fog of its mood (R646).
  pub(crate) horizon: [f32; LANES],
  /// The sun disc colour, in an evening with its tint (`sun_disc`, R712),
  /// then the tangent of its radius.
  pub(crate) sun_disc: [f32; LANES],
  /// The moon disc colour, then the tangent of its radius.
  pub(crate) moon_disc: [f32; LANES],
  /// The horizon glow colour, then its alpha (0 when there is none).
  pub(crate) glow: [f32; LANES],
  /// The pixels on a side of a star (`with_star_side`, R706), an unused
  /// lane, the horizon band, and the star level.
  pub(crate) params: [f32; LANES],
  /// Where the sun's picture lies in the sky sheet: the column and row
  /// of its top left texel, its width, and its height. All zero when no
  /// picture of the sun is shown (R570).
  pub(crate) sun_art: [f32; LANES],
  /// Where the picture of the moon in the phase of the day lies in the
  /// sky sheet, as `sun_art`. All zero when none is shown (R570).
  pub(crate) moon_art: [f32; LANES],
  /// Where the picture of the End sky lies in the sky sheet, as
  /// `sun_art`. All zero outside the End and without a picture (R570).
  pub(crate) end_art: [f32; LANES],
  /// The axis the right edge of a picture of the sun or the moon points
  /// along (R570), then the height of the lowest direction in which such a
  /// picture is seen (`SkyBodies::low`, R707).
  pub(crate) art_right: [f32; LANES],
  /// The axis the top edge of the sun's picture points along, the last
  /// lane unused. The moon's is the opposite (R570).
  pub(crate) art_up: [f32; LANES],
  /// The reach of the sun's picture and of the moon's from the centre
  /// to an edge, as tangents, then how often the End sky picture lies
  /// along a side of a face of its box, and its strength (R570), which is
  /// that of the mood of the End (R646).
  pub(crate) art_params: [f32; LANES],
  /// What the red, green and blue of the End sky picture are multiplied by
  /// beside its strength, the last lane unused. All 1 but in a mood of the
  /// End (R646).
  pub(crate) end_tint: [f32; LANES],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuSkyUniform {
  /// The uniform of one frame, from the frame's input.
  ///
  /// The palette is the one `SkyRenderer` uses, in the Overworld and in the
  /// dream (`SkyTones`): the zenith and the horizon are the rounded bytes it
  /// lerps, so the shader mixes the same values.
  ///
  /// # Panics
  ///
  /// When the input breaks a precondition of the CPU sky: a partial
  /// tick outside 0 to 1, a zero frame height, or a negative colour
  /// factor. Also when the sky of the dream is given another clock than its
  /// own, or a part of a tick (R617), and when the End, the dream or a sky
  /// that is all fog is given an evening or showers: the shader has them
  /// from another uniform and would lay them over that sky (R712).
  pub(crate) fn of(input: &SkyInput<'_>) -> GpuSkyUniform {
    let cam = input.cam;
    let clock = input.clock;
    let still = input.partial == 0.0 && *clock == dream_clock();
    assert!(
      still || !input.dream,
      "the sun and the moon of the dream go by their own clock"
    );
    let open_air = !(input.plain || input.end_sky || input.dream);
    assert!(
      open_air || input.hour.is_plain(),
      "an evening and showers are for the open sky of the Overworld alone"
    );
    let fog_base = input.colours.1;
    let (width, height) = input.size;
    // Rain hides the glow and the stars (L246, R587).
    let tones = if input.dream {
      SkyTones::dream()
    } else {
      SkyTones::of(clock, input.rain, input.colours)
    };
    let (forward, right, up) = view_basis(cam);
    let (tan_x, tan_y) = half_tangents(cam, width, height);
    let sun = sun_direction(clock.sun_angle(input.partial));
    let moon = Vec3::new(-sun.x, -sun.y, -sun.z);
    let (illum, side) = moon_shape(clock.moon_phase());
    // No glow at this time of day is an alpha of 0, which adds nothing,
    // as the CPU sky draws no glow when there is None.
    let (glow, glow_alpha) = match tones.glow {
      Some((colour, alpha)) => (colour, alpha),
      None => (Rgb::from_hex(0), 0.0),
    };
    // A plain sky (the Nether) is its fog colour alone: no factor of the
    // day, no glow, sun, moon, or stars (R249). The End sky is a fixed
    // black sky over purple fog with the star field only (R394); its clock
    // values above are not used, so it has no day cycle. The dream has a
    // sun and a moon as the Overworld has (R617).
    let overworld_sky = !input.plain && !input.end_sky;
    let (zenith, horizon) = if input.plain {
      (fog_base, fog_base)
    } else if input.end_sky {
      (END_SKY_COLOUR, input.mood.fog)
    } else {
      (tones.zenith, tones.horizon)
    };
    let shown = if overworld_sky { 1.0 } else { 0.0 };
    let star_level = if input.end_sky {
      end_stars(&input.mood)
    } else {
      tones.stars * shown
    };
    let glow_alpha = glow_alpha * shown;
    let [red, green, blue] = input.mood.tint;
    GpuSkyUniform {
      eye_near: [
        cam.eye.x as f32,
        cam.eye.y as f32,
        cam.eye.z as f32,
        cam.near,
      ],
      forward: vec_row(forward, 0.0),
      right: vec_row(right, 0.0),
      up: vec_row(up, 0.0),
      view: [tan_x as f32, tan_y as f32, width as f32, height as f32],
      sun: vec_row(sun, flag(sun.y > 0.0 && overworld_sky)),
      moon: vec_row(moon, flag(moon.y > 0.0 && overworld_sky)),
      moon_shape: [illum as f32, side as f32, 0.0, 0.0],
      zenith: rgb_row(zenith, 0.0),
      horizon: rgb_row(horizon, 0.0),
      sun_disc: rgb_row(sun_disc(input.hour), reach(SUN_RADIUS_DEG)),
      moon_disc: rgb_row(MOON_COLOUR, reach(MOON_RADIUS_DEG)),
      glow: rgb_row(glow, glow_alpha),
      params: [1.0, 0.0, HORIZON_BAND as f32, star_level],
      sun_art: [0.0; LANES],
      moon_art: [0.0; LANES],
      end_art: [0.0; LANES],
      art_right: [0.0; LANES],
      art_up: [0.0; LANES],
      art_params: [0.0; LANES],
      end_tint: [red, green, blue, 0.0],
    }
  }

  /// The same uniform with the pictures of `art` in place of the
  /// built-in art they replace, for the frame of `input` (R570).
  ///
  /// The decisions are those of the CPU sky. A body the art has a
  /// picture for loses its built-in disc, and the picture shows while
  /// `SkyBodies::of` says so, in the Overworld only. In the End the
  /// picture of the End sky takes the place of the gradient and of the
  /// star field. With the art of no pack the uniform draws what `of`
  /// alone draws.
  ///
  /// # Panics
  ///
  /// As `of`, for a partial tick outside 0 to 1.
  pub(crate) fn with_pictures(
    mut self,
    art: &SkyArt,
    input: &SkyInput<'_>,
  ) -> GpuSkyUniform {
    let clock = input.clock;
    let phase = clock.moon_phase();
    let sun = sun_direction(clock.sun_angle(input.partial));
    let mut bodies = SkyBodies::of(art, sun, phase);
    if !input.dream {
      bodies = bodies.seen_from(input.cam.eye.y);
    }
    if art.sun().is_some() {
      self.sun[3] = 0.0;
    }
    if art.moon(phase).is_some() {
      self.moon[3] = 0.0;
    }
    if !input.plain && !input.end_sky {
      self.sun_art = place_row(bodies.sun_place);
      self.moon_art = place_row(bodies.moon_place);
    }
    self.art_right = vec_row(PICTURE_RIGHT, bodies.low as f32);
    self.art_up = vec_row(bodies.up, 0.0);
    self.art_params = [
      sun_reach() as f32,
      moon_reach() as f32,
      END_SKY_TILES as f32,
      input.mood.sky,
    ];
    if input.end_sky && art.end_sky().is_some() {
      self.end_art = place_row(art.end_sky());
      // The picture is the End's star field, so the built-in stars are
      // not drawn over it.
      self.params[3] = 0.0;
    }
    self
  }

  /// The same uniform with stars of `side` by `side` pixels (R706). `of`
  /// gives them one pixel, as the CPU sky draws them.
  ///
  /// # Panics
  ///
  /// When `side` is 0.
  pub(crate) fn with_star_side(mut self, side: u32) -> GpuSkyUniform {
    assert!(side > 0, "a star is at least one pixel wide");
    self.params[0] = side as f32;
    self
  }

  /// Whether any star is drawn this frame, which is the star level
  /// being above zero.
  pub(crate) fn stars_on(&self) -> bool {
    self.params[3] > 0.0
  }

  /// The rows in the order of the WGSL struct SkyUniform.
  pub(crate) fn rows(&self) -> [[f32; LANES]; ROW_COUNT] {
    [
      self.eye_near,
      self.forward,
      self.right,
      self.up,
      self.view,
      self.sun,
      self.moon,
      self.moon_shape,
      self.zenith,
      self.horizon,
      self.sun_disc,
      self.moon_disc,
      self.glow,
      self.params,
      self.sun_art,
      self.moon_art,
      self.end_art,
      self.art_right,
      self.art_up,
      self.art_params,
      self.end_tint,
    ]
  }

  /// The uniform block as little-endian bytes, row by row.
  pub(crate) fn to_bytes(&self) -> Vec<u8> {
    let mut out = Vec::with_capacity(UNIFORM_BYTES);
    for row in self.rows() {
      for lane in row {
        out.extend_from_slice(&lane.to_le_bytes());
      }
    }
    out
  }
}

/// A direction as a vec4 row with the given last lane.
fn vec_row(v: Vec3, last: f32) -> [f32; LANES] {
  [v.x as f32, v.y as f32, v.z as f32, last]
}

/// A colour in bytes as a vec4 row with the given last lane.
fn rgb_row(c: Rgb, last: f32) -> [f32; LANES] {
  [f32::from(c.r), f32::from(c.g), f32::from(c.b), last]
}

/// The place of a picture in the sky sheet as a vec4 row, or the zero
/// row, whose width of 0 says that no picture is shown (R570).
fn place_row(place: Option<SkyPlace>) -> [f32; LANES] {
  match place {
    Some(texels) => texels.map(|texel| texel as f32),
    None => [0.0; LANES],
  }
}

/// One for a flag that is on and zero for one that is off.
fn flag(on: bool) -> f32 {
  if on {
    1.0
  } else {
    0.0
  }
}

/// The tangent of a disc radius in degrees, as the CPU disc uses it.
fn reach(radius_deg: f64) -> f32 {
  radius_deg.to_radians().tan() as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::camera::Camera;
  use crate::sky_art::END_SKY_STRENGTH;
  use crate::sky_mood::SkyMood;
  use crate::sky_renderer::{END_FOG_COLOUR, END_STAR_LEVEL};
  use haiku_mobs::EndMood;
  use haiku_world::Clock;

  /// The camera and clock of a plain frame at noon.
  fn plain_input<'a>(cam: &'a Camera, clock: &'a Clock) -> SkyInput<'a> {
    SkyInput {
      cam,
      clock,
      rain: 0.0,
      colours: (Rgb::from_hex(0x78_A7_FF), Rgb::from_hex(0xC0_D8_FF)),
      partial: 0.0,
      size: (64, 36),
      plain: false,
      end_sky: false,
      mood: EndMood::STILL,
      dream: false,
      hour: &SkyMood::PLAIN,
    }
  }

  /// The input of an End frame: the plain frame's camera and colours
  /// with the End sky on (R394).
  fn end_input<'a>(cam: &'a Camera, clock: &'a Clock) -> SkyInput<'a> {
    SkyInput {
      end_sky: true,
      ..plain_input(cam, clock)
    }
  }

  /// A camera at the origin looking along +z, for the sky tests.
  fn sky_camera() -> Camera {
    Camera {
      eye: Vec3::new(0.0, 0.0, 0.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    }
  }

  #[test]
  fn r394_the_end_sky_is_black_over_purple_fog_with_no_bodies() {
    let cam = sky_camera();
    let mut clock = Clock::new();
    clock.set(6_000);
    let u = GpuSkyUniform::of(&end_input(&cam, &clock));
    assert_eq!(u.zenith, rgb_row(END_SKY_COLOUR, 0.0));
    assert_eq!(u.horizon, rgb_row(END_FOG_COLOUR, 0.0));
    assert_eq!(u.sun[3], 0.0);
    assert_eq!(u.moon[3], 0.0);
    assert_eq!(u.glow[3], 0.0);
  }

  #[test]
  fn r394_the_end_sky_picture_reads_no_day_cycle_and_no_rain() {
    // The End has a fixed time and no weather (Spec 1.2.3 [L105]), so
    // the fields that draw the frame are the same at day, at night, and
    // in rain. The sun and moon directions still follow the clock, but
    // their flags are off, so the shader draws neither (R394).
    let cam = sky_camera();
    let mut day = Clock::new();
    day.set(6_000);
    let mut night = Clock::new();
    night.set(18_000);
    let by_day = GpuSkyUniform::of(&end_input(&cam, &day));
    let by_night = GpuSkyUniform::of(&end_input(&cam, &night));
    let rained = SkyInput {
      rain: 1.0,
      ..end_input(&cam, &night)
    };
    let in_rain = GpuSkyUniform::of(&rained);
    for other in [&by_night, &in_rain] {
      assert_eq!(by_day.zenith, other.zenith);
      assert_eq!(by_day.horizon, other.horizon);
      assert_eq!(by_day.glow, other.glow);
      assert_eq!(by_day.params, other.params);
      assert_eq!(by_day.sun[3], other.sun[3]);
      assert_eq!(by_day.moon[3], other.moon[3]);
    }
  }

  #[test]
  fn r394_the_overworld_sky_still_changes_with_the_clock() {
    let cam = sky_camera();
    let mut day = Clock::new();
    day.set(6_000);
    let mut night = Clock::new();
    night.set(18_000);
    let by_day = GpuSkyUniform::of(&plain_input(&cam, &day));
    let by_night = GpuSkyUniform::of(&plain_input(&cam, &night));
    assert_ne!(by_day.zenith, by_night.zenith);
    assert_eq!(by_night.zenith, rgb_row(Rgb::from_hex(0), 0.0));
  }

  #[test]
  fn r394_the_end_stars_are_full_by_day_and_in_rain() {
    let cam = sky_camera();
    let mut clock = Clock::new();
    clock.set(6_000);
    let rained = SkyInput {
      rain: 1.0,
      ..end_input(&cam, &clock)
    };
    let u = GpuSkyUniform::of(&rained);
    assert!(u.stars_on());
    assert_eq!(u.params[3], END_STAR_LEVEL);
  }

  #[test]
  fn r249_a_plain_sky_is_the_fog_colour_with_nothing_in_it() {
    let cam = Camera {
      eye: Vec3::new(0.0, 64.0, 0.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let mut clock = Clock::new();
    clock.set(18_000);
    let input = SkyInput {
      plain: true,
      ..plain_input(&cam, &clock)
    };
    let u = GpuSkyUniform::of(&input);
    assert_eq!(u.zenith, u.horizon);
    assert!(!u.stars_on());
    assert_eq!(u.sun[3], 0.0);
    assert_eq!(u.moon[3], 0.0);
  }

  /// The input of a frame of the dream, whose `clock` is `dream_clock`, in
  /// the rain `rain` and over a biome with the colours `colours` (R617).
  fn dream_input<'a>(
    cam: &'a Camera,
    clock: &'a Clock,
    rain: f32,
    colours: (Rgb, Rgb),
  ) -> SkyInput<'a> {
    SkyInput {
      dream: true,
      rain,
      colours,
      ..plain_input(cam, clock)
    }
  }

  #[test]
  fn r617_the_uniform_of_the_dream_is_its_own_evening() {
    use crate::dream_look::{DREAM_HORIZON, DREAM_ZENITH};
    let (cam, clock) = (sky_camera(), dream_clock());
    let pale = (Rgb::from_hex(0xFF_FF_FF), Rgb::from_hex(0xFF_FF_FF));
    let input = dream_input(&cam, &clock, 0.0, pale);
    let u = GpuSkyUniform::of(&input);
    assert_eq!(u.zenith, rgb_row(DREAM_ZENITH, 0.0));
    assert_eq!(u.horizon, rgb_row(DREAM_HORIZON, 0.0));
    assert_eq!(u.glow, [255.0, 203.0, 150.0, 0.55]);
    assert_eq!(u.params[3], 0.35, "the stars");
    // The sun has set, and the full moon stands in the east.
    assert_eq!((u.sun[3], u.moon[3]), (0.0, 1.0));
    assert!(u.moon[0] > 0.9 && u.moon[1] > 0.1, "{:?}", u.moon);
    assert_eq!(u.moon_shape[..2], [1.0, 1.0]);
    // Neither rain nor another biome changes it.
    let dark = (Rgb::from_hex(0), Rgb::from_hex(0));
    let wet = dream_input(&cam, &clock, 1.0, dark);
    assert_eq!(GpuSkyUniform::of(&wet), u);
    // An eye in the water of the pool sees the fog of the water alone.
    let under = SkyInput {
      plain: true,
      ..input
    };
    let u = GpuSkyUniform::of(&under);
    assert_eq!(u.zenith, rgb_row(pale.1, 0.0));
    assert_eq!((u.glow[3], u.params[3], u.moon[3]), (0.0, 0.0, 0.0));
  }

  #[test]
  #[should_panic(expected = "go by their own clock")]
  fn r617_the_sky_of_the_dream_refuses_the_clock_of_a_world() {
    let (cam, mut clock) = (sky_camera(), dream_clock());
    clock.advance(true);
    let black = (Rgb::from_hex(0), Rgb::from_hex(0));
    GpuSkyUniform::of(&dream_input(&cam, &clock, 0.0, black));
  }

  #[test]
  fn r617_a_pack_gives_the_dream_its_sun_and_its_moon() {
    let (cam, clock) = (sky_camera(), dream_clock());
    let black = (Rgb::from_hex(0), Rgb::from_hex(0));
    let input = dream_input(&cam, &clock, 0.0, black);
    let art = full_art();
    let u = pictured(&input, &art);
    assert_eq!(u.moon_art, place_row(art.moon(MoonPhase::FullMoon)));
    assert_eq!(u.moon[3], 0.0, "the picture takes the place of the disc");
    // The upper edge of the picture of the sun is over the horizon still.
    assert_eq!(u.sun_art, place_row(art.sun()));
    assert_eq!(u.end_art, NO_PLACE);
  }

  #[test]
  fn bytes_are_the_rows_in_little_endian_order() {
    let cam = Camera {
      eye: Vec3::new(1.5, 64.0, -2.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let mut clock = Clock::new();
    clock.set(6_000);
    let uniform = GpuSkyUniform::of(&plain_input(&cam, &clock));
    let bytes = uniform.to_bytes();
    assert_eq!(bytes.len(), UNIFORM_BYTES);
    let words: Vec<f32> = bytes
      .as_chunks::<F32_BYTES>()
      .0
      .iter()
      .map(|c| f32::from_le_bytes(*c))
      .collect();
    let flat: Vec<f32> = uniform.rows().iter().flatten().copied().collect();
    assert_eq!(words, flat);
    assert_eq!(words[0], 1.5);
    assert_eq!(words[1], 64.0);
  }

  #[test]
  fn r706_a_star_has_one_pixel_until_it_is_told_otherwise() {
    let cam = sky_camera();
    let clock = clock_at(18_000);
    let plain = GpuSkyUniform::of(&plain_input(&cam, &clock));
    assert_eq!(plain.params[0], 1.0);
    let wide = plain.clone().with_star_side(2);
    assert_eq!(wide.params[0], 2.0);
    assert_eq!(wide.params[1..], plain.params[1..], "nothing else");
    assert!(wide.stars_on());
  }

  #[test]
  fn stars_are_off_by_day_and_hidden_by_rain() {
    let cam = Camera {
      eye: Vec3::new(0.0, 0.0, 0.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    };
    let mut clock = Clock::new();
    clock.set(6_000);
    let day = GpuSkyUniform::of(&plain_input(&cam, &clock));
    assert!(!day.stars_on());
    clock.set(18_000);
    let night = SkyInput {
      rain: 1.0,
      ..plain_input(&cam, &clock)
    };
    let rained = GpuSkyUniform::of(&night);
    assert!(!rained.stars_on());
    let clear = GpuSkyUniform::of(&plain_input(&cam, &clock));
    assert!(clear.stars_on());
  }

  use crate::pack_image::PackImage;
  use crate::sky_art::MOON_PHASES;
  use haiku_world::MoonPhase;

  /// The number of rows of the built-in sky, before the rows of the
  /// pictures (R570).
  const BUILT_IN_ROWS: usize = 14;

  /// The zero row: no picture is shown (R570).
  const NO_PLACE: [f32; LANES] = [0.0; LANES];

  /// An art with a sun of 4 by 4 texels, a moon of 2 by 2 texels for
  /// every phase, and an End sky of 8 by 8 texels (R570).
  fn full_art() -> SkyArt {
    let sun = PackImage::new(4, 4, vec![0xFFFF_FFFF; 16]);
    let phase = PackImage::new(2, 2, vec![0xFF80_8080; 4]);
    let end = PackImage::new(8, 8, vec![0xFF40_2060; 64]);
    SkyArt::new(Some(&sun), [Some(&phase); MOON_PHASES], Some(&end))
  }

  /// The uniform of `input` with the pictures of `art` (R570).
  fn pictured(input: &SkyInput<'_>, art: &SkyArt) -> GpuSkyUniform {
    GpuSkyUniform::of(input).with_pictures(art, input)
  }

  /// A clock at `ticks`.
  fn clock_at(ticks: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(ticks);
    clock
  }

  #[test]
  fn r587_rain_hides_the_glow_of_sunset() {
    let cam = sky_camera();
    let clock = clock_at(12_600);
    for (rain, want) in [(0.0, 0.4), (0.5, 0.2), (1.0, 0.0)] {
      let input = SkyInput {
        rain,
        ..plain_input(&cam, &clock)
      };
      let alpha = GpuSkyUniform::of(&input).glow[3];
      assert!((alpha - want).abs() < 1e-6, "{alpha} in rain {rain}");
    }
  }

  #[test]
  fn r646_the_uniform_is_21_rows_of_16_bytes() {
    assert_eq!(UNIFORM_BYTES, 336);
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let u = pictured(&plain_input(&cam, &clock), &full_art());
    assert_eq!(u.rows().len(), 21);
    assert_eq!(u.to_bytes().len(), UNIFORM_BYTES);
  }

  #[test]
  fn r570_the_picture_rows_follow_the_built_in_rows_in_order() {
    // The order the WGSL struct lists them in (gpu_sky.rs checks the
    // names): sun_art, moon_art, end_art, art_right, art_up, art_params.
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let mut u = GpuSkyUniform::of(&plain_input(&cam, &clock));
    u.sun_art = [1.0; LANES];
    u.moon_art = [2.0; LANES];
    u.end_art = [3.0; LANES];
    u.art_right = [4.0; LANES];
    u.art_up = [5.0; LANES];
    u.art_params = [6.0; LANES];
    let rows = u.rows();
    assert_eq!(rows[BUILT_IN_ROWS - 1], u.params);
    let marks = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0];
    for (offset, mark) in marks.iter().enumerate() {
      assert_eq!(rows[BUILT_IN_ROWS + offset], [*mark; LANES]);
    }
  }

  #[test]
  fn r570_the_art_of_no_pack_leaves_the_built_in_sky() {
    // Without a picture the rows of the built-in sky are untouched and
    // every place is the zero row, so the shader adds nothing.
    let cam = sky_camera();
    let none = SkyArt::default();
    for ticks in [6_000_u64, 12_100, 18_000] {
      let clock = clock_at(ticks);
      let inputs = [
        plain_input(&cam, &clock),
        end_input(&cam, &clock),
        SkyInput {
          plain: true,
          ..plain_input(&cam, &clock)
        },
      ];
      for input in &inputs {
        let built_in = GpuSkyUniform::of(input);
        let u = pictured(input, &none);
        assert_eq!(
          u.rows()[..BUILT_IN_ROWS],
          built_in.rows()[..BUILT_IN_ROWS]
        );
        assert_eq!(u.sun_art, NO_PLACE);
        assert_eq!(u.moon_art, NO_PLACE);
        assert_eq!(u.end_art, NO_PLACE);
      }
    }
  }

  #[test]
  fn r570_a_sun_picture_takes_the_place_of_the_disc() {
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let art = full_art();
    let input = plain_input(&cam, &clock);
    assert_eq!(GpuSkyUniform::of(&input).sun[3], 1.0);
    let u = pictured(&input, &art);
    assert_eq!(u.sun[3], 0.0, "the disc is off");
    assert_eq!(u.sun_art, place_row(art.sun()));
    assert_eq!(u.sun_art[2..], [4.0, 4.0]);
    // At noon the moon is far under the horizon.
    assert_eq!(u.moon_art, NO_PLACE);
    assert_eq!(u.end_art, NO_PLACE);
    assert_eq!(u.art_right[..3], [0.0, 0.0, 1.0]);
    // R707: seen down to where the land ends, and in the dream, where the
    // sun stands still, to the horizon.
    assert!(u.art_right[3] < 0.0, "{:?}", u.art_right);
    let dream = SkyInput {
      dream: true,
      ..plain_input(&cam, &clock)
    };
    assert_eq!(pictured(&dream, &art).art_right[3], 0.0);
    // The sun travels west at noon, and the top of its picture with it.
    assert!((u.art_up[0] + 1.0).abs() < 1e-4, "{:?}", u.art_up);
    assert!(u.art_up[1].abs() < 1e-4, "{:?}", u.art_up);
    assert_eq!(u.art_params[0], sun_reach() as f32);
    assert_eq!(u.art_params[1], moon_reach() as f32);
    assert_eq!(u.art_params[2], 4.0);
    assert_eq!(u.art_params[3], END_SKY_STRENGTH);
  }

  #[test]
  fn r570_the_moon_picture_is_the_one_of_the_phase_of_the_day() {
    let cam = sky_camera();
    let art = full_art();
    for day in 0..10_u64 {
      let clock = clock_at(day * 24_000 + 18_000);
      let u = pictured(&plain_input(&cam, &clock), &art);
      let place = art.moon(MoonPhase::from_day(day));
      assert!(place.is_some(), "day {day}");
      assert_eq!(u.moon_art, place_row(place), "day {day}");
      assert_eq!(u.moon[3], 0.0, "the built-in moon is off on day {day}");
      assert_eq!(u.sun_art, NO_PLACE, "day {day}");
    }
    // Each phase has a place of its own in the sheet.
    let first = art.moon(MoonPhase::FullMoon);
    assert_ne!(first, art.moon(MoonPhase::NewMoon));
    assert_ne!(first, art.moon(MoonPhase::WaxingGibbous));
  }

  #[test]
  fn r570_a_phase_without_a_picture_keeps_the_flag_of_its_disc() {
    let cam = sky_camera();
    let full = PackImage::new(2, 2, vec![0xFF80_8080; 4]);
    let mut moon = [None; MOON_PHASES];
    moon[0] = Some(&full);
    let art = SkyArt::new(None, moon, None);
    let first = clock_at(18_000);
    let u = pictured(&plain_input(&cam, &first), &art);
    assert_eq!(u.moon[3], 0.0);
    assert_eq!(u.moon_art, place_row(art.moon(MoonPhase::FullMoon)));
    let second = clock_at(24_000 + 18_000);
    let u = pictured(&plain_input(&cam, &second), &art);
    assert_eq!(u.moon[3], 1.0, "the built-in moon is drawn");
    assert_eq!(u.moon_art, NO_PLACE);
    // The art has no sun, so the disc is drawn by day.
    let noon = clock_at(6_000);
    let u = pictured(&plain_input(&cam, &noon), &art);
    assert_eq!(u.sun[3], 1.0);
    assert_eq!(u.sun_art, NO_PLACE);
  }

  #[test]
  fn r570_both_pictures_show_while_the_sun_sets_and_the_moon_rises() {
    // Just after sunset the sun's middle is under the horizon, where
    // the built-in disc is gone, and the upper part of its picture is
    // not. The moon's picture has begun to rise opposite.
    let cam = sky_camera();
    let clock = clock_at(12_100);
    let art = full_art();
    let input = plain_input(&cam, &clock);
    assert_eq!(GpuSkyUniform::of(&input).sun[3], 0.0);
    let u = pictured(&input, &art);
    assert_eq!(u.sun_art, place_row(art.sun()));
    assert_eq!(u.moon_art, place_row(art.moon(MoonPhase::FullMoon)));
  }

  #[test]
  fn r570_the_end_picture_takes_the_place_of_the_stars_in_the_end() {
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let art = full_art();
    let u = pictured(&end_input(&cam, &clock), &art);
    assert_eq!(u.end_art, place_row(art.end_sky()));
    assert_eq!(u.end_art[2..], [8.0, 8.0]);
    assert!(!u.stars_on(), "the picture is the star field");
    // The End has no sun and no moon, picture or not.
    assert_eq!(u.sun_art, NO_PLACE);
    assert_eq!(u.moon_art, NO_PLACE);
    assert_eq!(u.sun[3], 0.0);
    assert_eq!(u.moon[3], 0.0);
    // Outside the End its picture is not shown.
    let overworld = pictured(&plain_input(&cam, &clock), &art);
    assert_eq!(overworld.end_art, NO_PLACE);
    // A pack without the picture keeps the built-in star field.
    let sun = PackImage::new(4, 4, vec![0xFFFF_FFFF; 16]);
    let partial = SkyArt::new(Some(&sun), [None; MOON_PHASES], None);
    let built_in = pictured(&end_input(&cam, &clock), &partial);
    assert_eq!(built_in.end_art, NO_PLACE);
    assert!(built_in.stars_on());
    assert_eq!(built_in.params[3], END_STAR_LEVEL);
  }

  #[test]
  fn r570_a_plain_sky_shows_no_picture() {
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let input = SkyInput {
      plain: true,
      ..plain_input(&cam, &clock)
    };
    let u = pictured(&input, &full_art());
    assert_eq!(u.sun_art, NO_PLACE);
    assert_eq!(u.moon_art, NO_PLACE);
    assert_eq!(u.end_art, NO_PLACE);
    assert_eq!(u.sun[3], 0.0);
    assert_eq!(u.moon[3], 0.0);
  }

  /// The bytes that the uniform of an End frame had before there were moods,
  /// for the camera and the clock of `input` and the pictures of `art`: the
  /// 20 rows of R570, with the figures of R394 and R570 in them (R646).
  fn old_end_bytes(input: &SkyInput<'_>, art: &SkyArt) -> Vec<u8> {
    let u = pictured(input, art);
    let mut rows = u.rows();
    let pictured = art.end_sky().is_some();
    rows[8] = rgb_row(END_SKY_COLOUR, 0.0);
    rows[9] = rgb_row(END_FOG_COLOUR, 0.0);
    let stars = if pictured { 0.0 } else { END_STAR_LEVEL };
    // The first lane was not used before the stars had a size (R706).
    rows[13] = [1.0, 0.0, HORIZON_BAND as f32, stars];
    rows[16] = place_row(art.end_sky());
    rows[19] = [
      sun_reach() as f32,
      moon_reach() as f32,
      END_SKY_TILES as f32,
      END_SKY_STRENGTH,
    ];
    rows[..20]
      .iter()
      .flatten()
      .flat_map(|lane| lane.to_le_bytes())
      .collect()
  }

  #[test]
  fn r646_the_still_end_changes_no_byte_of_the_uniform() {
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let input = end_input(&cam, &clock);
    for art in [SkyArt::default(), full_art()] {
      let bytes = pictured(&input, &art).to_bytes();
      assert_eq!(bytes[..320], old_end_bytes(&input, &art));
      let one = 1.0_f32.to_le_bytes();
      assert_eq!(bytes[320..], [one, one, one, [0; 4]].concat());
    }
    // Every other sky has the row too, and it says nothing there.
    let day = pictured(&plain_input(&cam, &clock), &full_art());
    assert_eq!(day.end_tint, [1.0, 1.0, 1.0, 0.0]);
  }

  #[test]
  fn r646_a_mood_is_in_the_uniform_of_the_end() {
    let cam = sky_camera();
    let clock = clock_at(6_000);
    let mood = EndMood::HUSH;
    let input = SkyInput {
      mood,
      ..end_input(&cam, &clock)
    };
    let u = pictured(&input, &full_art());
    assert_eq!(u.end_tint, [1.0, 0.9, 1.0, 0.0]);
    assert_eq!(u.art_params[3], 0.05);
    assert_eq!(u.horizon, rgb_row(mood.fog, 0.0));
    // Without a picture the stars go out by as much as it would.
    let bare = pictured(&input, &SkyArt::default());
    assert!((bare.params[3] - 0.05 / 0.16).abs() < 1e-6);
    let bright = SkyInput {
      mood: EndMood::WHITE,
      ..input
    };
    let bright = pictured(&bright, &SkyArt::default());
    assert_eq!(bright.params[3], END_STAR_LEVEL, "and shine no brighter");
  }

  use crate::sky_hour::SkyHour;
  use crate::sky_renderer::SUN_COLOUR;
  use haiku_world::SkyLevels;

  #[test]
  fn r712_the_uniform_has_the_disc_in_the_tint_of_the_evening() {
    let cam = sky_camera();
    let clock = clock_at(11_900);
    let mood = SkyMood::of(SkyLevels::CLEAR, &SkyHour::reference(&clock));
    let input = SkyInput {
      hour: &mood,
      ..plain_input(&cam, &clock)
    };
    let u = GpuSkyUniform::of(&input);
    assert_eq!(u.sun_disc, rgb_row(sun_disc(&mood), reach(SUN_RADIUS_DEG)));
    let plain = GpuSkyUniform::of(&plain_input(&cam, &clock));
    let own = rgb_row(SUN_COLOUR, reach(SUN_RADIUS_DEG));
    assert_eq!(plain.sun_disc, own);
    assert!(u.sun_disc[2] < own[2] - 20.0, "{:?}", u.sun_disc);
    // The shader has all else of an evening from another uniform.
    let same = GpuSkyUniform {
      sun_disc: own,
      ..u
    };
    assert_eq!(same, plain);
  }

  #[test]
  #[should_panic(expected = "for the open sky of the Overworld alone")]
  fn r712_the_end_refuses_an_evening() {
    let cam = sky_camera();
    let clock = clock_at(12_300);
    let mood = SkyMood::of(SkyLevels::CLEAR, &SkyHour::reference(&clock));
    let input = SkyInput {
      hour: &mood,
      ..end_input(&cam, &clock)
    };
    GpuSkyUniform::of(&input);
  }
}
