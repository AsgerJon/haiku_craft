//! SkyRenderer: sky gradient, horizon glow, sun, moon, and stars (Spec
//! 1.8.1 and 13.1.5), and the evening over them (R712). The clouds are drawn
//! after the land, by `CloudRays` (R587).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Rng, Vec3, TICKS_PER_SECOND};
use haiku_mobs::EndMood;
use haiku_world::{Clock, MoonPhase};

use crate::camera::Camera;
use crate::cloud_map::{smooth_step, CloudMap};
use crate::cloud_rays::CloudRays;
use crate::cloud_sky::CloudSky;
use crate::dream_look::{dream_clock, dream_view};
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, pixel_ray, project, view_basis, Axes};
use crate::sky_art::SkyArt;
use crate::sky_bodies::{sun_disc, SkyBodies};
use crate::sky_constants::{
  RAIN_STARS_END, RAIN_STARS_START, STAR_GLOW, STAR_SLOPE,
};
use crate::sky_input::SkyInput;
use crate::sky_look::{fog_behind, sunward};
use crate::sky_mood::SkyMood;
use crate::sky_tones::SkyTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of stars on the sphere, 1500 (own art, R122).
const STAR_COUNT: usize = 1500;

/// The seed of the star layout (own art, R21).
const STAR_SEED: u64 = 0x4841_494B_5353_4B59;

/// The night fog and cloud colour, a very dark blue-grey (L6026,
/// L317; own palette, R21).
const NIGHT_BLUE_GREY: Rgb = Rgb::from_hex(0x0C_10_18);

/// Pure white, the star colour (own palette, R21).
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The sun disc colour, a warm white (own palette, R21).
pub(crate) const SUN_COLOUR: Rgb = Rgb::from_hex(0xFF_F4_D0);

/// The moon disc colour where lit (own palette, R21).
pub(crate) const MOON_COLOUR: Rgb = Rgb::from_hex(0xE6_E8_F2);

/// The sun disc radius in degrees (own art, R122).
pub(crate) const SUN_RADIUS_DEG: f64 = 5.0;

/// The moon disc radius in degrees (own art, R21).
pub(crate) const MOON_RADIUS_DEG: f64 = 4.0;

/// The height of the horizon band as a fraction of the view, 0.25
/// (own art, R21).
pub(crate) const HORIZON_BAND: f64 = 0.25;

/// The time of day of the title screen panorama, 6000 ticks (own art,
/// R21).
const PANORAMA_TICK: u64 = 6_000;

/// The panorama yaw speed in degrees per second (own art, R21).
const PANORAMA_DEG_PER_SECOND: f32 = 2.0;

/// The panorama eye height in blocks, below the clouds (own art, R21).
const PANORAMA_EYE_Y: f64 = 64.0;

/// The panorama field of view in degrees, 70 (architecture section 8).
const PANORAMA_FOV_DEG: f32 = 70.0;

/// The unit helper for the far plane of the panorama camera (own art,
/// R21).
const PANORAMA_FAR: f32 = 512.0;

/// The thresholds, in 16ths of a level, of a pattern of 4 by 4 pixels that
/// hides the steps of bytes in the dark hours of an evening (`evening_over`
/// in sky.wgsl; own art, R712).
const STEPS: [[f64; 4]; 4] = [
  [0.0, 8.0, 2.0, 10.0],
  [12.0, 4.0, 14.0, 6.0],
  [3.0, 11.0, 1.0, 9.0],
  [15.0, 7.0, 13.0, 5.0],
];

/// The End sky colour at the zenith, black (Spec 1.2.3 [L106], 13.1.5
/// [L6030]).
pub(crate) const END_SKY_COLOUR: Rgb = Rgb::from_hex(0x00_00_00);

/// The End fog colour at the horizon, a very dark purple-black (APPROX:
/// the spec names the hue, "very dark purple-black" [L106] and "near-
/// black with a purple tint" [L6030], but gives no value; R394).
///
/// The moods of the End have their own since R646, and that of every place
/// without the dragon is this one. It stays here for the tests, which hold
/// `EndMood::STILL` to it.
#[cfg(test)]
pub(crate) const END_FOG_COLOUR: Rgb = Rgb::from_hex(0x0C_06_14);

/// The star level of the End sky, full and fixed (APPROX: the spec gives
/// a fixed star-field sky texture [L324, L6030] but no brightness; R394).
pub(crate) const END_STAR_LEVEL: f32 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sky of the Overworld: gradient and celestial bodies.
///
/// The sky is drawn per pixel into the framebuffer, and it writes no
/// depth, so that everything drawn later covers it. The clouds come last,
/// after the land (`CloudRays`, R587).
#[derive(Debug)]
pub struct SkyRenderer {
  /// Unit directions of the stars on the celestial sphere.
  stars: Vec<Vec3>,
  /// Whether the clouds of the title screen have a body (Fancy) or are
  /// flat (Fast).
  fancy: bool,
  /// The pictures of the sky that the resource pack gives (R570). The
  /// art of no pack has none, and the sky is the built-in one.
  art: SkyArt,
  /// How often the art was set, so that the GPU sky knows when to take
  /// it again (R570).
  art_revision: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyRenderer {
  /// A sky with the star layout of the seed and the given cloud style.
  pub fn new(fancy_clouds: bool) -> SkyRenderer {
    let mut rng = Rng::new(STAR_SEED);
    let mut stars = Vec::with_capacity(STAR_COUNT);
    while stars.len() < STAR_COUNT {
      let x = rng.next_f64() * 2.0 - 1.0;
      let y = rng.next_f64() * 2.0 - 1.0;
      let z = rng.next_f64() * 2.0 - 1.0;
      let len2 = x * x + y * y + z * z;
      if len2 > 1e-6 && len2 <= 1.0 {
        let len = len2.sqrt();
        stars.push(Vec3::new(x / len, y / len, z / len));
      }
    }
    SkyRenderer {
      stars,
      fancy: fancy_clouds,
      art: SkyArt::default(),
      art_revision: 0,
    }
  }

  /// Sets the pictures of the sky that the resource pack gives: the
  /// sun, the moon of each phase, and the End sky (R570). A part the
  /// art has no picture for keeps its built-in look.
  pub(crate) fn set_art(&mut self, art: SkyArt) {
    self.art = art;
    self.art_revision += 1;
  }

  /// The pictures of the sky in use (R570).
  pub(crate) fn art(&self) -> &SkyArt {
    &self.art
  }

  /// A number that changes whenever the pictures of the sky change
  /// (R570).
  pub(crate) fn art_revision(&self) -> u64 {
    self.art_revision
  }

  /// Switches the clouds of the title screen between flat (Fast) and
  /// thick (Fancy).
  pub fn set_fancy_clouds(&mut self, on: bool) {
    self.fancy = on;
  }

  /// Takes every star out of the sky, for a test that compares its colours
  /// (R617).
  #[cfg(test)]
  pub(crate) fn hide_stars(&mut self) {
    self.stars.clear();
  }

  /// The unit directions of the stars, in the order of the layout.
  pub(crate) fn star_directions(&self) -> &[Vec3] {
    &self.stars
  }

  /// Draws the whole sky of one frame into `fb`, without its clouds.
  ///
  /// `colours` is the biome's sky colour and fog colour (L6026). `rain`
  /// is the rain level from 0 to 1. It hides the stars and the glow of
  /// sunrise and sunset (L246; that full rain hides all of the glow is
  /// APPROX, R587, as on the clouds). `partial` is the partial tick for
  /// the sun position.
  ///
  /// The sun and the moon are the pictures of the art where it has
  /// them (R570): a picture covers the open sky down to where the land
  /// ends (`SkyBodies::seen_from`, R707) by its brightest channel and adds
  /// its own light, a star fades by the
  /// glare of the picture over it, and the built-in disc of that body
  /// is not drawn. The moon's picture is the one of the phase of the
  /// day (Spec 1.8.2 [L321]).
  pub(crate) fn draw(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    clock: &Clock,
    rain: f32,
    colours: (Rgb, Rgb),
    partial: f32,
  ) {
    let tones = SkyTones::of(clock, rain, colours);
    let bodies = self.bodies(clock, partial).seen_from(cam.eye.y);
    let look = (&tones, &SkyMood::PLAIN);
    self.paint(fb, cam, (clock, partial), look, &bodies);
  }

  /// Draws the whole sky of the frame `input` into `fb`, without its clouds:
  /// what `draw` does, in the hour and the weather of `SkyInput::hour`
  /// (R710). The dream, the End and a sky that is all fog have their own
  /// ways, and none of them comes here.
  ///
  /// An evening lies over the sky of the day by its level (`evening_over`),
  /// the low sun has a hot body and sinks behind the land, and the stars
  /// come out opposite of it first (`star_left`). Clouds that have shut the
  /// sky hide sun, moon and stars (docs/sky_design.md, 2.4 and 3.3; R712).
  /// In a plain hour the sky is that of `draw`, byte by byte.
  pub(crate) fn draw_hour(
    &self,
    fb: &mut Framebuffer,
    input: &SkyInput<'_>,
  ) {
    let (cam, hour) = (input.cam, input.hour);
    let tones = SkyTones::of(input.clock, input.rain, input.colours);
    let bodies = self
      .bodies(input.clock, input.partial)
      .seen_from(cam.eye.y)
      .in_mood(hour);
    let time = (input.clock, input.partial);
    self.paint(fb, cam, time, (&tones, hour), &bodies);
  }

  /// Draws the sky of the dream over the clouds into `fb`, without its
  /// clouds: its own colours, and a sun and a moon that stand still. No
  /// clock of a world and no weather is taken (R617).
  pub(crate) fn draw_dream(&self, fb: &mut Framebuffer, cam: &Camera) {
    let clock = dream_clock();
    let bodies = self.bodies(&clock, 0.0);
    let look = (&SkyTones::dream(), &SkyMood::PLAIN);
    self.paint(fb, cam, (&clock, 0.0), look, &bodies);
  }

  /// The pictures of the sun and the moon at the time `clock`, `partial` of
  /// a tick later, cut by the horizon.
  fn bodies(&self, clock: &Clock, partial: f32) -> SkyBodies {
    let sun = sun_direction(clock.sun_angle(partial));
    SkyBodies::of(&self.art, sun, clock.moon_phase())
  }

  /// Draws the gradient, the glow, the stars and the bodies of the sky into
  /// `fb`, as `draw` and `draw_hour` say. `time` is the clock that the sun
  /// and the moon go by, with the part of a tick. `look` is the colours of
  /// the sky and what the hour and the weather make of them, and `bodies`
  /// are the pictures of the sun and the moon, in the same mood.
  fn paint(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    time: (&Clock, f32),
    look: (&SkyTones, &SkyMood),
    bodies: &SkyBodies,
  ) {
    let (clock, partial) = time;
    let (tones, mood) = look;
    let basis = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let sun = sun_direction(clock.sun_angle(partial));
    let phase = clock.moon_phase();
    let width = fb.width as usize;
    let height = fb.height as usize;
    // Where a pixel looks, and the empty sky there.
    let open_sky = |px: usize, py: usize| -> (Vec3, Rgb) {
      let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
      let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
      let dir = pixel_ray(basis, tangents, nx, ny).normalized();
      let colour = tones.along(dir, sun);
      (dir, evening_over(mood, colour, dir, (px, py)))
    };
    for py in 0..height {
      for px in 0..width {
        let idx = py * width + px;
        let (dir, colour) = open_sky(px, py);
        fb.color[idx] = bodies.over(&self.art, dir, colour).to_u32();
        fb.depth[idx] = 0.0;
      }
    }
    let view = (basis, tangents);
    if tones.stars > 0.0 {
      self.draw_stars(fb, cam, view, (tones.stars, mood), bodies);
    }
    // A built-in body at a pixel, as far as the clouds leave it. Only where
    // they have shut the sky is the empty sky there worked out once more.
    let shown = |body: Rgb, (px, py): (usize, usize)| -> Rgb {
      if mood.closed <= 0.0 {
        return body;
      }
      bodies.veiled(body, open_sky(px, py).1)
    };
    if sun.y > 0.0 && self.art.sun().is_none() {
      let disc = sun_disc(mood);
      draw_disc(fb, cam, view, sun, SUN_RADIUS_DEG, |_, _, pixel| {
        Some(shown(disc, pixel))
      });
    }
    let moon = Vec3::new(-sun.x, -sun.y, -sun.z);
    if moon.y > 0.0 && self.art.moon(phase).is_none() {
      let (illum, side) = moon_shape(phase);
      draw_disc(fb, cam, view, moon, MOON_RADIUS_DEG, |u, v, pixel| {
        moon_lit(u, v, illum, side).then(|| shown(MOON_COLOUR, pixel))
      });
    }
  }

  /// Draws the title screen panorama, a slowly turning sky with the
  /// clouds of clear weather (own art, R21, R587), on the processor. A
  /// renderer on the GPU draws it there (`Renderer::draw_panorama`, R592).
  ///
  /// `seconds` is the time since the screen opened, by which the wind
  /// moves the clouds. `colours` is the same pair as `draw` takes.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub(crate) fn panorama(
    &self,
    fb: &mut Framebuffer,
    seconds: f32,
    colours: (Rgb, Rgb),
  ) {
    let (cam, clock, clouds) = panorama_view(seconds);
    self.draw(fb, &cam, &clock, 0.0, colours, 0.0);
    let map = CloudMap::title();
    CloudRays::new(map, &clouds, cam.eye, self.fancy).draw(fb, &cam);
  }

  /// Draws the sky behind the maps of the dream at `seconds`, with its sea
  /// of clouds, on the processor. A renderer on the GPU draws it there
  /// (`Renderer::draw_dream_sky`, R617).
  ///
  /// The sea has a body with every setting of the clouds, as in the dream
  /// itself.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub(crate) fn dream_panorama(&self, fb: &mut Framebuffer, seconds: f32) {
    let (cam, sea) = dream_view(seconds);
    self.draw_dream(fb, &cam);
    CloudRays::new(CloudMap::title(), &sea, cam.eye, true).draw(fb, &cam);
  }

  /// Draws the End sky of one frame into `fb`: a black sky over purple
  /// fog, with the star field and nothing else (Spec 1.8.3 [L324],
  /// 13.1.5 [L6030], R394).
  ///
  /// The clock and the rain are not taken, since the End has a fixed
  /// time and no weather (Spec 1.2.3 [L105]). Every pixel is written,
  /// and its depth is 0 as the open sky has none.
  ///
  /// When the art has the End sky's picture, the sky is that picture
  /// on a box around the eye, in every direction, and the built-in
  /// star field is not drawn (Spec 13.1.5 [L6030]: "a fixed star-field
  /// sky texture"; R570).
  ///
  /// `mood` gives the strength and the tint of the picture. Where there is
  /// none it gives the colour of the horizon, and by its strength how bright
  /// the stars are (`end_stars`, R646).
  pub(crate) fn draw_end(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    mood: &EndMood,
  ) {
    let basis = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let picture = self.art.end_sky();
    let width = fb.width as usize;
    let height = fb.height as usize;
    for py in 0..height {
      for px in 0..width {
        let idx = py * width + px;
        let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
        let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
        let dir = pixel_ray(basis, tangents, nx, ny).normalized();
        let colour = match picture {
          Some(place) => self.art.end_colour(place, dir, mood),
          None => {
            let t = dir.y.max(0.0).sqrt() as f32;
            mood.fog.lerp(END_SKY_COLOUR, t)
          }
        };
        fb.color[idx] = colour.to_u32();
        fb.depth[idx] = 0.0;
      }
    }
    if picture.is_none() {
      let view = (basis, tangents);
      let stars = (end_stars(mood), &SkyMood::PLAIN);
      self.draw_stars(fb, cam, view, stars, &SkyBodies::none());
    }
  }

  /// Splats every star that is in view over the open sky.
  ///
  /// `view` is the view basis and the half tangents of the camera, and
  /// `stars` their level with what the hour and the weather make of the sky.
  /// A star fades by the glare of the pictures of `bodies` over its
  /// pixel (R570), and by `star_left` (R712).
  fn draw_stars(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    view: (Axes, (f64, f64)),
    stars: (f32, &SkyMood),
    bodies: &SkyBodies,
  ) {
    let (basis, tangents) = view;
    let (level, mood) = stars;
    let size = (fb.width, fb.height);
    for &star in &self.stars {
      // Directions are unit vectors from the eye, so the point is one
      // block along the direction. project subtracts the eye (R138).
      let projected = project(cam, basis, tangents, size, cam.eye + star);
      let Some((sx, sy, _)) = projected else {
        continue;
      };
      let (ix, iy) = (sx.floor(), sy.floor());
      if ix < 0.0 || iy < 0.0 || ix >= f64::from(size.0) {
        continue;
      }
      if iy >= f64::from(size.1) {
        continue;
      }
      let idx = iy as usize * size.0 as usize + ix as usize;
      // The glare is read along the ray of the pixel's centre, the ray
      // the sky of that pixel was drawn along.
      let nx = (ix + 0.5) / f64::from(size.0) * 2.0 - 1.0;
      let ny = 1.0 - (iy + 0.5) / f64::from(size.1) * 2.0;
      let dir = pixel_ray(basis, tangents, nx, ny).normalized();
      let left = star_left(mood, dir) as f32;
      let shown = level * (1.0 - bodies.glare(&self.art, dir)) * left;
      let under = Rgb::from_hex(fb.color[idx] & 0x00FF_FFFF);
      fb.color[idx] = under.lerp(WHITE, shown).to_u32();
    }
  }
}

/// What the title screen panorama shows at `seconds`: its camera, its
/// clock, which stands at noon, and its clouds in clear weather. Both ways
/// of drawing it start from here (R592).
///
/// # Panics
///
/// When `seconds` is not finite.
pub(crate) fn panorama_view(seconds: f32) -> (Camera, Clock, CloudSky) {
  assert!(seconds.is_finite(), "panorama time must be finite");
  let cam = Camera {
    eye: Vec3::new(0.0, PANORAMA_EYE_Y, 0.0),
    yaw: seconds * PANORAMA_DEG_PER_SECOND,
    pitch: 0.0,
    roll: 0.0,
    fov_y_degrees: PANORAMA_FOV_DEG,
    near: 0.05,
    far: PANORAMA_FAR,
  };
  let mut clock = Clock::new();
  clock.set(PANORAMA_TICK);
  let ticks = f64::from(seconds) * f64::from(TICKS_PER_SECOND);
  let clouds = CloudSky::of(ticks, (0.0, 0.0), &clock, 0.0);
  (cam, clock, clouds)
}

/// How bright the built-in stars of the End are in `mood`, from 0 to 1: as
/// much darker than in the still End as the picture of a pack would be, and
/// never brighter, since they are white already (APPROX, R646).
pub(crate) fn end_stars(mood: &EndMood) -> f32 {
  END_STAR_LEVEL * (mood.sky / EndMood::STILL.sky).min(1.0)
}

/// The colour of the empty sky along the unit direction `dir` in the mood
/// `mood`, where that of the day is `own`: the evening lies over it by its
/// level, and a pattern of 4 by 4 pixels hides the steps of bytes in the
/// dark hours. `pixel` is the column and the row of the pixel
/// (`evening_over` in sky.wgsl; R712). Without a twilight it is `own`.
fn evening_over(
  mood: &SkyMood,
  own: Rgb,
  dir: Vec3,
  pixel: (usize, usize),
) -> Rgb {
  if mood.twilight.is_none() {
    return own;
  }
  let more = (STEPS[pixel.1 % 4][pixel.0 % 4] + 0.5) / 16.0;
  let [r, g, b] = fog_behind(mood, own, dir)
    .map(|channel| (channel + more).floor().min(255.0) as u8);
  Rgb { r, g, b }
}

/// The share of its light that a star keeps along the unit direction `dir`
/// in the mood `mood`, from 0 to 1: little beside the sunset, so that they
/// come out opposite of it first, and none low over the horizon while it
/// rains, where the curtains hang (`star_left` in twilight.wgsl; R712).
fn star_left(mood: &SkyMood, dir: Vec3) -> f64 {
  let ramp = (RAIN_STARS_START, RAIN_STARS_END);
  let low = 1.0 - smooth_step(ramp, dir.y);
  let dry = 1.0 - f64::from(mood.rain) * low;
  let Some(tones) = &mood.twilight else {
    return dry;
  };
  let bright = sunward(tones, dir) * (-dir.y.max(0.0) * STAR_SLOPE).exp2();
  (1.0 - STAR_GLOW * tones.level * bright) * dry
}

/// The fog colour of the open sky: the night colour blended toward the
/// biome fog colour by the day factor (L6026).
pub(crate) fn fog_colour(base: Rgb, factor: f32) -> Rgb {
  NIGHT_BLUE_GREY.lerp(base, factor)
}

/// The sun's unit direction for an angle in degrees (Spec 1.4.3).
///
/// The angle comes from `Clock::sun_angle`: 0 at the eastern horizon,
/// 90 overhead, 180 in the west. The moon lies opposite.
pub(crate) fn sun_direction(angle_deg: f32) -> Vec3 {
  let a = f64::from(angle_deg).to_radians();
  Vec3::new(a.cos(), a.sin(), 0.0)
}

/// The share of the horizon glow for one direction, from 0 to 1.
///
/// The glow is strongest near the horizon and on the side of the sun.
pub(crate) fn glow_weight(dir: Vec3, sun: Vec3, alpha: f32) -> f32 {
  let band = (1.0 - dir.y.abs() / HORIZON_BAND).clamp(0.0, 1.0);
  let dir_len = dir.x.hypot(dir.z);
  let sun_len = sun.x.hypot(sun.z);
  let side = if dir_len < 1e-9 || sun_len < 1e-9 {
    0.5
  } else {
    let along = (dir.x * sun.x + dir.z * sun.z) / (dir_len * sun_len);
    along.clamp(0.0, 1.0)
  };
  let weight = f64::from(alpha) * band * (0.3 + 0.7 * side);
  weight.clamp(0.0, 1.0) as f32
}

/// The illuminated fraction and the side of the lit limb for a phase.
///
/// The fraction runs 0 (new) to 1 (full). The side is +1 for a waxing
/// moon, lit on the right, and -1 for a waning moon, lit on the left.
pub(crate) fn moon_shape(phase: MoonPhase) -> (f64, f64) {
  match phase {
    MoonPhase::FullMoon => (1.0, 1.0),
    MoonPhase::WaningGibbous => (0.75, -1.0),
    MoonPhase::ThirdQuarter => (0.5, -1.0),
    MoonPhase::WaningCrescent => (0.25, -1.0),
    MoonPhase::NewMoon => (0.0, 1.0),
    MoonPhase::WaxingCrescent => (0.25, 1.0),
    MoonPhase::FirstQuarter => (0.5, 1.0),
    MoonPhase::WaxingGibbous => (0.75, 1.0),
  }
}

/// Whether the point (`u`, `v`) of the moon disc lies in the lit part.
///
/// `u` runs left to right and `v` bottom to top, both from -1 to 1
/// across the disc.
fn moon_lit(u: f64, v: f64, illum: f64, side: f64) -> bool {
  let edge = (1.0 - v * v).max(0.0).sqrt();
  let limit = (1.0 - 2.0 * illum) * edge;
  side * u >= limit
}

/// Draws a disc whose pixels take the colour `shade` returns for their
/// position in the disc. `view` is the view basis and the half tangents of
/// the camera.
///
/// `shade` gets `u` and `v` in -1 to 1 across the disc, and the column and
/// the row of the pixel. It returns `None` to leave a pixel alone.
fn draw_disc<F>(
  fb: &mut Framebuffer,
  cam: &Camera,
  view: (Axes, (f64, f64)),
  centre: Vec3,
  radius_deg: f64,
  shade: F,
) where
  F: Fn(f64, f64, (usize, usize)) -> Option<Rgb>,
{
  let (basis, tangents) = view;
  let size = (fb.width, fb.height);
  // The centre is a unit direction from the eye (see draw_stars).
  let Some((cx, cy, _)) =
    project(cam, basis, tangents, size, cam.eye + centre)
  else {
    return;
  };
  let (w, h) = (f64::from(size.0), f64::from(size.1));
  let reach = radius_deg.to_radians().tan();
  let rx = reach / tangents.0 * w * 0.5;
  let ry = reach / tangents.1 * h * 0.5;
  let x0 = (cx - rx).floor().max(0.0) as usize;
  let x1 = ((cx + rx).ceil().min(w - 1.0)).max(0.0) as usize;
  let y0 = (cy - ry).floor().max(0.0) as usize;
  let y1 = ((cy + ry).ceil().min(h - 1.0)).max(0.0) as usize;
  let stride = size.0 as usize;
  for py in y0..=y1 {
    for px in x0..=x1 {
      let u = (px as f64 + 0.5 - cx) / rx;
      let v = (cy - (py as f64 + 0.5)) / ry;
      if u * u + v * v > 1.0 {
        continue;
      }
      let idx = py * stride + px;
      if let Some(colour) = shade(u, v, (px, py)) {
        fb.color[idx] = colour.to_u32();
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sun_is_overhead_at_noon_and_on_the_east_at_dawn() {
    let noon = sun_direction(90.0);
    assert!((noon.y - 1.0).abs() < 1e-6);
    let dawn = sun_direction(0.0);
    assert!((dawn.x - 1.0).abs() < 1e-6);
  }

  #[test]
  fn star_layout_is_unit_length_and_fixed() {
    let a = SkyRenderer::new(false);
    let b = SkyRenderer::new(true);
    assert_eq!(a.stars.len(), STAR_COUNT);
    assert_eq!(a.stars, b.stars);
    for s in &a.stars {
      assert!((s.length() - 1.0).abs() < 1e-9);
    }
  }

  #[test]
  fn full_moon_is_lit_everywhere_and_new_moon_nowhere() {
    let (full, side) = moon_shape(MoonPhase::FullMoon);
    assert!(moon_lit(0.9, 0.2, full, side));
    assert!(moon_lit(-0.9, 0.2, full, side));
    let (new, side) = moon_shape(MoonPhase::NewMoon);
    assert!(!moon_lit(0.5, 0.0, new, side));
  }

  /// A camera at the origin looking along +z, for the End sky tests.
  fn end_camera() -> Camera {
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
  fn r587_the_title_sky_has_clouds_over_the_horizon_only() {
    let colours = (Rgb::from_hex(0x78_A7_FF), Rgb::from_hex(0xC0_D8_FF));
    let sky = SkyRenderer::new(true);
    let mut fb = Framebuffer::new(64, 36);
    sky.panorama(&mut fb, 0.0, colours);
    // Only a cloud has a depth. The eye is under the clouds and looks
    // level, so they are all in the upper half of the frame.
    let (upper, lower) = fb.depth.split_at(18 * 64);
    let cloudy = upper.iter().filter(|&&depth| depth > 0.0).count();
    assert!((100..600).contains(&cloudy), "{cloudy} pixels of cloud");
    assert!(lower.iter().all(|&depth| depth == 0.0));
  }

  #[test]
  fn r617_the_sky_of_the_dream_glows_in_the_west_under_a_violet_blue() {
    use crate::dream_look::{DREAM_HORIZON, DREAM_ZENITH};
    let mut sky = SkyRenderer::new(true);
    sky.stars.clear();
    // The middle pixel of a frame that looks along `yaw` and `pitch`.
    let middle = |yaw: f32, pitch: f32| -> Rgb {
      let cam = Camera {
        yaw,
        pitch,
        ..zenith_camera()
      };
      let mut fb = Framebuffer::new(ZENITH_SIDE, ZENITH_SIDE);
      sky.draw_dream(&mut fb, &cam);
      assert!(fb.depth.iter().all(|&depth| depth == 0.0));
      Rgb::from_hex(fb.color[ZENITH_MIDDLE])
    };
    assert_eq!(middle(0.0, -90.0), DREAM_ZENITH);
    assert_eq!(middle(0.0, 90.0), DREAM_HORIZON, "under the horizon");
    // The glow at the horizon is the whole of its strength in the west and
    // three tenths of it in the east.
    let (west, east) = (middle(90.0, 0.0), middle(-90.0, 0.0));
    let glow = Rgb::from_hex(0xFF_CB_96);
    assert_eq!(west, DREAM_HORIZON.lerp(glow, 0.55));
    assert_eq!(east, DREAM_HORIZON.lerp(glow, 0.55 * 0.3));
    // The full moon stands 8.7 degrees over the horizon in the east.
    assert_eq!(middle(-90.0, -8.66), MOON_COLOUR);
  }

  #[test]
  fn r617_the_haze_has_the_colour_of_the_sky_behind_each_place() {
    use crate::dream_look::{dream_haze, DREAM_HORIZON};
    use crate::fog::Fog;
    let content = haiku_content::Content::get();
    let world = haiku_world::World::new(1, Rng::new(1), content);
    let biome = content.biome(haiku_content::Biome::Plains);
    let mut sky = SkyRenderer::new(true);
    sky.hide_stars();
    // The most levels between two colours in a channel.
    let apart = |a: Rgb, b: Rgb| -> u8 {
      let red = a.r.abs_diff(b.r);
      red.max(a.g.abs_diff(b.g)).max(a.b.abs_diff(b.b))
    };
    // From the pier to where the ship comes, into the glow where she goes,
    // to the south, up, and down.
    let views =
      [(-70.0, -8.0), (90.0, -8.0), (0.0, 0.0), (120.0, -60.0), (0.0, 80.0)];
    for (yaw, pitch) in views {
      let cam = Camera {
        yaw,
        pitch,
        ..end_camera()
      };
      let mut open = Framebuffer::new(64, 36);
      sky.draw_dream(&mut open, &cam);
      // A white wall, so far away that the haze has taken all of it.
      let mut wall = Framebuffer::new(64, 36);
      wall.clear(WHITE);
      wall.depth.fill(1.0 / 500.0);
      Fog::for_view(&world, cam.eye, biome, DREAM_HORIZON)
        .into_sky(Some(dream_haze()))
        .apply(&mut wall, &cam, 192.0);
      for (index, &want) in open.color.iter().enumerate() {
        let want = Rgb::from_hex(want);
        let got = Rgb::from_hex(wall.color[index]);
        // The haze knows nothing of the moon.
        let alike = want == MOON_COLOUR || apart(got, want) <= 1;
        assert!(alike, "{got:?} for {want:?} at {index}, yaw {yaw}");
      }
      if pitch == -8.0 {
        // One colour for all would stand out by 20 levels and more, 8
        // degrees over the horizon.
        let middle = Rgb::from_hex(open.color[18 * 64 + 32]);
        let gap = apart(middle, DREAM_HORIZON);
        assert!(gap > 20, "{middle:?} at yaw {yaw}");
      }
    }
  }

  #[test]
  fn r617_the_sky_behind_the_maps_has_a_sea_of_clouds_and_no_hole() {
    let sky = SkyRenderer::new(false);
    let mut fb = Framebuffer::new(64, 36);
    sky.dream_panorama(&mut fb, 0.0);
    // The horizon lies over the middle of the frame, since the eye looks
    // down by 9 degrees. From the middle on all is cloud, which has a depth.
    let (upper, lower) = fb.depth.split_at(18 * 64);
    assert!(lower.iter().all(|&depth| depth > 0.0), "a hole in the sea");
    assert!(upper[..64].iter().all(|&depth| depth == 0.0), "open sky");
    let first = fb.color.clone();
    sky.dream_panorama(&mut fb, 20.0);
    assert_ne!(fb.color, first, "it turns");
  }

  #[test]
  fn r394_the_end_sky_is_black_over_purple_black_fog() {
    // Spec 1.2.3 [L106] and 13.1.5 [L6030]: the sky is black and the
    // fog is a very dark purple-black (the value is APPROX).
    assert_eq!(END_SKY_COLOUR, Rgb::from_hex(0x00_00_00));
    let fog = END_FOG_COLOUR;
    assert!(fog.r > fog.g && fog.b > fog.g, "the End fog is not purple");
    assert!(fog.r.max(fog.g).max(fog.b) <= 0x1F, "the End fog is bright");
  }

  #[test]
  fn r394_the_end_sky_pixels_are_fog_to_black_or_star_white() {
    // No sun, moon, glow, cloud, or daylight blue can show: every
    // pixel is a star or no brighter than the fog.
    let mut fb = Framebuffer::new(64, 36);
    let sky = SkyRenderer::new(false);
    sky.draw_end(&mut fb, &end_camera(), &EndMood::STILL);
    let fog = END_FOG_COLOUR;
    let mut stars = 0;
    for &px in &fb.color {
      let c = Rgb::from_hex(px & 0x00_FF_FF_FF);
      if c == WHITE {
        stars += 1;
      } else {
        assert!(
          c.r <= fog.r && c.g <= fog.g && c.b <= fog.b,
          "pixel {:06X} is brighter than the End fog",
          px & 0x00_FF_FF_FF
        );
      }
    }
    assert!(stars > 0, "the End sky shows no stars");
  }

  #[test]
  fn r394_the_end_sky_writes_no_depth() {
    // The open sky has no depth, so terrain drawn later covers it.
    let mut fb = Framebuffer::new(32, 18);
    let sky = SkyRenderer::new(true);
    sky.draw_end(&mut fb, &end_camera(), &EndMood::STILL);
    assert!(fb.depth.iter().all(|&d| d == 0.0));
  }

  use crate::pack_image::PackImage;
  use crate::sky_art::{END_SKY_STRENGTH, MOON_PHASES};

  /// The side of the frames of the zenith tests in pixels: odd, so that
  /// the middle pixel looks along the camera's own direction (R570).
  const ZENITH_SIDE: u32 = 33;

  /// The index of the middle pixel of a zenith frame (R570).
  const ZENITH_MIDDLE: usize = 16 * 33 + 16;

  /// The first pixel of the middle row of a zenith frame (R570).
  const ZENITH_ROW: usize = 16 * 33;

  /// A camera high over the land that looks straight up, to where
  /// the sun stands at noon and the moon at midnight (R570).
  fn zenith_camera() -> Camera {
    Camera {
      eye: Vec3::new(0.0, 300.0, 0.0),
      yaw: 0.0,
      pitch: -90.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    }
  }

  /// A picture of 4 by 4 texels, every one `argb` (R570).
  fn solid(argb: u32) -> PackImage {
    PackImage::new(4, 4, vec![argb; 16])
  }

  /// An art with the picture of `moons` for each phase, in the order of
  /// the cycle, and no other picture (R570).
  fn moon_art(moons: &[PackImage]) -> SkyArt {
    let mut moon = [None; MOON_PHASES];
    for (slot, picture) in moon.iter_mut().zip(moons) {
      *slot = Some(picture);
    }
    SkyArt::new(None, moon, None)
  }

  /// The frame that `sky` draws at `ticks` on the clock through
  /// `zenith_camera`, with black for the biome's sky and fog and the
  /// rain at `rain` (R570).
  fn zenith_frame(sky: &SkyRenderer, ticks: u64, rain: f32) -> Framebuffer {
    let mut clock = Clock::new();
    clock.set(ticks);
    let mut fb = Framebuffer::new(ZENITH_SIDE, ZENITH_SIDE);
    let black = Rgb::from_hex(0x00_0000);
    let cam = zenith_camera();
    sky.draw(&mut fb, &cam, &clock, rain, (black, black), 0.0);
    fb
  }

  /// A sky whose only picture is a sun of the one colour `argb` (R570).
  fn sun_sky(argb: u32) -> SkyRenderer {
    let picture = solid(argb);
    let mut sky = SkyRenderer::new(false);
    sky.set_art(SkyArt::new(Some(&picture), [None; MOON_PHASES], None));
    sky
  }

  /// The frame that `sky` draws at `ticks` on the clock through `cam`
  /// in clear weather, with the sky and fog colours of a light biome,
  /// at the size of a zenith frame (R570).
  fn clear_frame(
    sky: &SkyRenderer,
    cam: &Camera,
    ticks: u64,
  ) -> Framebuffer {
    let mut clock = Clock::new();
    clock.set(ticks);
    let mut fb = Framebuffer::new(ZENITH_SIDE, ZENITH_SIDE);
    let colours = (Rgb::from_hex(0x78_A7FF), Rgb::from_hex(0xC0_D8FF));
    sky.draw(&mut fb, cam, &clock, 0.0, colours, 0.0);
    fb
  }

  #[test]
  fn r570_a_bright_sun_picture_keeps_its_colour_over_the_day_sky() {
    let cam = zenith_camera();
    let bright = clear_frame(&sun_sky(0xFFFF_D54A), &cam, 6_000);
    assert_eq!(bright.color[ZENITH_MIDDLE], 0xFF_D54A);
    // Beside the picture, and under a black one, the sky is the sky.
    let open = clear_frame(&SkyRenderer::new(false), &cam, 6_000);
    assert_eq!(bright.color[ZENITH_ROW + 8], 0xFF_D54A);
    assert_eq!(bright.color[ZENITH_ROW + 7], open.color[ZENITH_ROW + 7]);
    let black = clear_frame(&sun_sky(0xFF00_0000), &cam, 6_000);
    assert_eq!(black.color[ZENITH_MIDDLE], 0x78_A7FF);
    assert_eq!(black.color[ZENITH_ROW + 8], open.color[ZENITH_ROW + 8]);
  }

  #[test]
  fn r707_a_sun_picture_sinks_under_the_horizon_and_fades_there() {
    // At tick 13,000 the middle of the sun is 11 degrees under the
    // western horizon, where this camera looks from a great height, so
    // that no land would hide it. Its picture reaches 8 degrees above
    // the horizon, which lies between the rows 11 and 12.
    let cam = Camera {
      yaw: 90.0,
      pitch: 11.0,
      ..zenith_camera()
    };
    let lit = clear_frame(&sun_sky(0xFFFF_FFFF), &cam, 13_000);
    let open = clear_frame(&SkyRenderer::new(false), &cam, 13_000);
    assert_eq!(lit.color[11 * 33 + 16], 0xFF_FFFF);
    assert_ne!(open.color[11 * 33 + 16], 0xFF_FFFF);
    // Below the horizon it is seen too, and paler already.
    let below = 12 * 33;
    let pale = lit.color[below + 16];
    assert_ne!(pale, open.color[below + 16]);
    assert_ne!(pale, 0xFF_FFFF);
    // By tick 13,500 it is more than 13 degrees under it, and the frame
    // is the one without a picture there, the stars included.
    let lit = clear_frame(&sun_sky(0xFFFF_FFFF), &cam, 13_500);
    let open = clear_frame(&SkyRenderer::new(false), &cam, 13_500);
    assert!(
      lit.color[below..] == open.color[below..],
      "the sun is seen under the land at night"
    );
  }

  #[test]
  fn r570_a_sun_picture_shows_its_colour_where_the_sun_stands_at_noon() {
    let picture = solid(0xFF20_4060);
    let mut sky = SkyRenderer::new(false);
    sky.set_art(SkyArt::new(Some(&picture), [None; MOON_PHASES], None));
    let fb = zenith_frame(&sky, 6_000, 0.0);
    // The sky is black here, so the pixel is the picture's own colour,
    // not the disc's, though no channel of the picture is full.
    assert_eq!(fb.color[ZENITH_MIDDLE], 0x20_4060);
    // The picture reaches four radii of the disc from its middle, which
    // is 0.4998 of the half frame at this field of view: the pixels 8
    // to 24 of the middle row lie in it, and 7 and 25 do not.
    assert_eq!(fb.color[ZENITH_ROW + 8], 0x20_4060);
    assert_eq!(fb.color[ZENITH_ROW + 24], 0x20_4060);
    assert_eq!(fb.color[ZENITH_ROW + 7], 0x00_0000);
    assert_eq!(fb.color[ZENITH_ROW + 25], 0x00_0000);
    assert_eq!(fb.color[8 * 33 + 16], 0x20_4060);
    assert_eq!(fb.color[7 * 33 + 16], 0x00_0000);
    assert_eq!(fb.color[0], 0x00_0000);
    assert!(fb.depth.iter().all(|&d| d == 0.0), "a picture has no depth");
  }

  #[test]
  fn r570_without_a_picture_the_sun_is_the_built_in_disc() {
    let sky = SkyRenderer::new(false);
    let fb = zenith_frame(&sky, 6_000, 0.0);
    assert_eq!(fb.color[ZENITH_MIDDLE], SUN_COLOUR.to_u32());
    // The disc is a quarter as wide as a picture: pixel 8 is open sky.
    assert_eq!(fb.color[ZENITH_ROW + 8], 0x00_0000);
  }

  #[test]
  fn r570_the_moon_shows_the_picture_of_the_phase_of_the_day() {
    // One colour for each phase. Full rain hides the stars, so that
    // none lies on the pixel that is read.
    let moons: Vec<PackImage> = (0..8_u32)
      .map(|phase| solid(0xFF10_1010 + phase * 0x0010_2000))
      .collect();
    let mut sky = SkyRenderer::new(false);
    sky.set_art(moon_art(&moons));
    for day in [0_u32, 1, 3, 4, 7, 8, 13] {
      let midnight = u64::from(day) * 24_000 + 18_000;
      let fb = zenith_frame(&sky, midnight, 1.0);
      let want = 0x10_1010 + (day % 8) * 0x10_2000;
      assert_eq!(fb.color[ZENITH_MIDDLE], want, "day {day}");
    }
  }

  #[test]
  fn r570_a_phase_without_a_picture_keeps_the_built_in_moon() {
    // Only the full moon has a picture. The second night's moon is a
    // waning gibbous one, whose built-in disc is lit in its middle.
    let mut sky = SkyRenderer::new(false);
    sky.set_art(moon_art(&[solid(0xFF30_3030)]));
    let first = zenith_frame(&sky, 18_000, 1.0);
    assert_eq!(first.color[ZENITH_MIDDLE], 0x30_3030);
    let second = zenith_frame(&sky, 24_000 + 18_000, 1.0);
    assert_eq!(second.color[ZENITH_MIDDLE], MOON_COLOUR.to_u32());
  }

  #[test]
  fn r587_rain_hides_the_glow_of_sunset() {
    // The sun has just set in the west, where the middle pixel looks level.
    // Under the closed sheet of rain the glow would be a bright ring.
    let cam = Camera {
      yaw: 90.0,
      pitch: 0.0,
      ..zenith_camera()
    };
    let mut clock = Clock::new();
    clock.set(12_600);
    let black = Rgb::from_hex(0x00_0000);
    let sky = SkyRenderer::new(false);
    let red = |rain: f32| -> u8 {
      let mut fb = Framebuffer::new(ZENITH_SIDE, ZENITH_SIDE);
      sky.draw(&mut fb, &cam, &clock, rain, (black, black), 0.0);
      Rgb::from_hex(fb.color[ZENITH_MIDDLE]).r
    };
    let (clear, half, full) = (red(0.0), red(0.5), red(1.0));
    assert!(clear > half + 30, "{clear} and {half}");
    assert!(half > full + 30, "{half} and {full}");
    assert!(full < 0x10, "{full}");
  }

  #[test]
  fn r570_a_star_fades_by_the_glare_of_the_picture_over_it() {
    // One star at the zenith, where the moon stands at midnight. Over a
    // black picture it shows at the night's star level of 0.5. Over a
    // picture whose brightest channel is 0.6 of white it shows at 0.2.
    let lone = vec![Vec3::new(0.0, 1.0, 0.0)];
    let mut dark = SkyRenderer::new(false);
    dark.stars = lone.clone();
    dark.set_art(moon_art(&[solid(0xFF00_0000)]));
    let fb = zenith_frame(&dark, 18_000, 0.0);
    assert_eq!(fb.color[ZENITH_MIDDLE], 0x80_8080);
    let mut bright = SkyRenderer::new(false);
    bright.stars = lone;
    bright.set_art(moon_art(&[solid(0xFF33_6699)]));
    let fb = zenith_frame(&bright, 18_000, 0.0);
    assert_eq!(fb.color[ZENITH_MIDDLE], 0x5C_85AD);
  }

  #[test]
  fn r570_the_end_sky_is_its_picture_everywhere_with_no_star_field() {
    let picture = solid(0xFFC8_6432);
    let mut sky = SkyRenderer::new(false);
    sky.set_art(SkyArt::new(None, [None; MOON_PHASES], Some(&picture)));
    let want = Rgb::from_hex(0xC8_6432).scale(END_SKY_STRENGTH).to_u32();
    for pitch in [0.0_f32, -80.0, 80.0] {
      let cam = Camera {
        pitch,
        ..end_camera()
      };
      let mut fb = Framebuffer::new(32, 18);
      sky.draw_end(&mut fb, &cam, &EndMood::STILL);
      assert!(fb.color.iter().all(|&px| px == want), "pitch {pitch}");
      assert!(fb.depth.iter().all(|&d| d == 0.0), "pitch {pitch}");
    }
  }

  #[test]
  fn r570_a_new_art_raises_the_revision() {
    let mut sky = SkyRenderer::new(false);
    let start = sky.art_revision();
    assert_eq!(sky.art(), &SkyArt::default());
    sky.set_art(SkyArt::default());
    assert!(sky.art_revision() > start);
  }

  #[test]
  fn r646_the_still_end_has_the_figures_it_always_had() {
    use crate::light_map::{END_SKY_FACTOR, END_SKY_RGB};
    let still = EndMood::STILL;
    assert_eq!((still.sky, still.light), (END_SKY_STRENGTH, END_SKY_FACTOR));
    assert_eq!((still.fog, still.light_rgb), (END_FOG_COLOUR, END_SKY_RGB));
    assert_eq!(still.tint, [1.0; 3]);
    assert_eq!(end_stars(&still), END_STAR_LEVEL);
  }

  #[test]
  fn r646_a_mood_colours_the_sky_with_and_without_a_picture() {
    let hush = EndMood::HUSH;
    let mut sky = SkyRenderer::new(false);
    sky.hide_stars();
    // Straight down there is the colour of the horizon.
    let cam = Camera {
      pitch: 90.0,
      ..end_camera()
    };
    let mut fb = Framebuffer::new(9, 9);
    sky.draw_end(&mut fb, &cam, &hush);
    assert_eq!(fb.color[4 * 9 + 4], hush.fog.to_u32());
    let picture = solid(0xFFC8_783C);
    sky.set_art(SkyArt::new(None, [None; MOON_PHASES], Some(&picture)));
    sky.draw_end(&mut fb, &cam, &hush);
    // 200 * 0.05, 120 * 0.05 * 0.9 and 60 * 0.05.
    let want = Rgb::from_hex(0x0A_0503).to_u32();
    assert!(fb.color.iter().all(|&px| px == want), "{:06x}", fb.color[0]);
  }

  use crate::cloud_sky::rain_sky;
  use crate::sky_hour::SkyHour;
  use crate::sky_look::twilight_sky;
  use haiku_world::SkyLevels;

  /// The size of the frames of the evening in pixels (R712).
  const EVENING_SIZE: (u32, u32) = (32, 18);

  /// The clock at the tick `time` of the day 4, that of the drawing tool.
  fn day_four(time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    clock
  }

  /// The mood at `levels` at the tick `time` of that day (R712).
  fn mood_at(levels: SkyLevels, time: u64) -> SkyMood {
    let clock = day_four(time);
    SkyMood::of(levels, &SkyHour::reference(&clock))
  }

  /// The clouds of the case "half shut" of the drawing tool (R712).
  const HALF: SkyLevels = SkyLevels {
    rain: 0.5,
    thunder: 0.25,
    gather: 0.75,
    tower: 0.5,
    cover: 0.8,
    trace: 0.25,
  };

  /// Showers with an open sky between them (R712).
  const SHOWERS: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 0.0,
    gather: 1.0,
    tower: 0.0,
    cover: 0.4,
    trace: 0.0,
  };

  /// The camera of the drawing tool that looks along `yaw` and a little up
  /// (R712).
  fn evening_camera(yaw: f32) -> Camera {
    Camera {
      eye: Vec3::new(40.0, 90.0, -30.0),
      yaw,
      pitch: -10.0,
      ..zenith_camera()
    }
  }

  /// What `sky` draws at `levels` at the tick `time` of the day 4 through
  /// `cam`, with the greys of the sky as far as it is shut (R712).
  fn hour_frame(
    sky: &SkyRenderer,
    cam: &Camera,
    levels: SkyLevels,
    time: u64,
  ) -> Framebuffer {
    let clock = day_four(time);
    let mood = mood_at(levels, time);
    let (open, haze) = SkyHour::reference(&clock).colours;
    let grey = |own: Rgb| rain_sky(own, mood.closed, mood.storm);
    let input = SkyInput {
      cam,
      clock: &clock,
      rain: mood.closed,
      colours: (grey(open), grey(haze)),
      partial: 0.0,
      size: EVENING_SIZE,
      plain: false,
      end_sky: false,
      mood: EndMood::STILL,
      dream: false,
      hour: &mood,
    };
    let mut fb = Framebuffer::new(EVENING_SIZE.0, EVENING_SIZE.1);
    sky.draw_hour(&mut fb, &input);
    fb
  }

  /// A sky with a white sun and a grey moon of every phase (R712).
  fn bright_sky() -> SkyRenderer {
    let (sun, moon) = (solid(0xFFFF_FFD9), solid(0xFF80_8080));
    let mut sky = SkyRenderer::new(true);
    sky.set_art(SkyArt::new(Some(&sun), [Some(&moon); MOON_PHASES], None));
    sky
  }

  #[test]
  fn r712_by_day_and_at_night_no_pixel_of_the_sky_is_another_one() {
    for sky in [SkyRenderer::new(true), bright_sky()] {
      for time in [730, 6_000, 11_270, 14_192, 18_000, 21_808] {
        for yaw in [90.0, 270.0] {
          let cam = evening_camera(yaw);
          let clock = day_four(time);
          let colours = SkyHour::reference(&clock).colours;
          let mut want = Framebuffer::new(EVENING_SIZE.0, EVENING_SIZE.1);
          sky.draw(&mut want, &cam, &clock, 0.0, colours, 0.0);
          let got = hour_frame(&sky, &cam, SkyLevels::CLEAR, time);
          assert!(got.color == want.color, "tick {time} along {yaw}");
        }
      }
    }
  }

  #[test]
  fn r712_the_evening_sky_is_that_of_the_drawing_tool_pixel_by_pixel() {
    // Column, row and colour. The sun has set but for the last case, in
    // which clouds have shut half of the sky.
    let clear = SkyLevels::CLEAR;
    let cases = [
      (
        (clear, 12_300, 90.0),
        [
          (1, 1, 0x8E_45B3),
          (16, 4, 0x97_4EAC),
          (30, 7, 0xC3_509B),
          (3, 9, 0xDC_5D83),
          (17, 16, 0xC6_6F77),
          (31, 17, 0xA1_4192),
          (10, 12, 0xDF_7263),
        ],
      ),
      (
        (clear, 13_500, 90.0),
        [
          (1, 1, 0x27_0D39),
          (16, 4, 0x26_0D38),
          (30, 7, 0x4B_143E),
          (3, 9, 0x67_1C3C),
          (17, 16, 0x78_282B),
          (31, 17, 0x39_1134),
          (10, 12, 0x75_2133),
        ],
      ),
      (
        (clear, 23_800, 270.0),
        [
          (1, 1, 0x89_93DA),
          (16, 4, 0x94_98D2),
          (30, 7, 0xBF_9CC3),
          (3, 9, 0xDA_A4AA),
          (17, 16, 0xC9_A1A3),
          (31, 17, 0xAF_87BD),
          (10, 12, 0xE2_AB8B),
        ],
      ),
      (
        (HALF, 11_950, 90.0),
        [
          (1, 1, 0xA2_9DD0),
          (16, 4, 0xA7_A0CB),
          (30, 7, 0xBF_A4C1),
          (3, 9, 0xCF_A7AE),
          (17, 16, 0xC2_A7BA),
          (31, 17, 0xBB_9EC2),
          (10, 12, 0xD5_AA9F),
        ],
      ),
    ];
    let mut sky = SkyRenderer::new(true);
    sky.hide_stars();
    for ((levels, time, yaw), pixels) in cases {
      let fb = hour_frame(&sky, &evening_camera(yaw), levels, time);
      for (x, y, want) in pixels {
        let got = Rgb::from_hex(fb.color[y * 32 + x]);
        let want = Rgb::from_hex(want);
        let apart = got.r.abs_diff(want.r).max(got.g.abs_diff(want.g));
        let apart = apart.max(got.b.abs_diff(want.b));
        // The pattern makes a step of one where the last bits differ.
        assert!(apart <= 1, "{got:?} for {want:?} at {x}, {y}, {time}");
      }
    }
  }

  #[test]
  fn r712_the_evening_has_no_step_at_the_horizon() {
    for time in [11_700, 12_300, 13_000, 23_600] {
      let mood = mood_at(SkyLevels::CLEAR, time);
      let tones = mood.twilight.expect("the look is there");
      for turn in 0..12 {
        let (z, x) = (f64::from(turn) * 0.5236).sin_cos();
        let at = |y: f64| {
          let dir = Vec3::new(x, y, z).normalized();
          twilight_sky(&tones, mood.sun, dir)
        };
        for (over, under) in at(1e-7).into_iter().zip(at(-1e-7)) {
          assert!((over - under).abs() < 0.01, "{over} and {under}");
        }
      }
    }
  }

  #[test]
  fn r712_stars_come_out_opposite_the_sunset_first() {
    // The shares of the drawing tool: high in the west and in the east, low
    // in the west, low in the south, and under the horizon.
    let dirs = [
      Vec3::new(-0.8, 0.6, 0.0),
      Vec3::new(0.8, 0.6, 0.0),
      Vec3::new(-0.995, 0.1, 0.0),
      Vec3::new(0.0, 0.05, 1.0),
      Vec3::new(0.6, -0.8, 0.0),
    ]
    .map(Vec3::normalized);
    let cases = [
      (SkyLevels::CLEAR, 12_700, [0.749, 0.993, 0.269, 0.594, 0.906]),
      (HALF, 12_400, [0.881, 0.997, 0.326, 0.404, 0.478]),
      (SHOWERS, 17_000, [1.0, 1.0, 0.0, 0.0, 0.0]),
    ];
    for (levels, time, want) in cases {
      let mood = mood_at(levels, time);
      for (dir, want) in dirs.into_iter().zip(want) {
        let got = star_left(&mood, dir);
        assert!((got - want).abs() < 0.001, "{got} at {time}: {want}");
      }
    }
    let evening = mood_at(SkyLevels::CLEAR, 12_700);
    let [west, east] =
      [-0.995, 0.995].map(|x| Vec3::new(x, 0.1, 0.0).normalized());
    let (low, high) = (star_left(&evening, west), star_left(&evening, east));
    assert!(low < 0.3 * high, "{low} and {high}");
    // No star is under 6 degrees while it rains, and by a clear night each
    // keeps all of its light.
    let six = 6.0_f64.to_radians();
    let dir = Vec3::new(0.0, six.sin(), six.cos());
    assert_eq!(star_left(&mood_at(SHOWERS, 17_000), dir), 0.0);
    assert_eq!(star_left(&mood_at(SkyLevels::CLEAR, 17_000), dir), 1.0);
  }

  #[test]
  fn r712_the_built_in_disc_takes_the_tint_and_goes_behind_the_clouds() {
    // The disc lies over the pixel 16, 11. A black picture in its place
    // leaves the empty sky.
    let mut disc = SkyRenderer::new(true);
    disc.hide_stars();
    let mut none = sun_sky(0xFF00_0000);
    none.hide_stars();
    let middle = |sky: &SkyRenderer, levels: SkyLevels| -> Rgb {
      let fb = hour_frame(sky, &evening_camera(90.0), levels, 11_950);
      Rgb::from_hex(fb.color[11 * 32 + 16])
    };
    let clear = middle(&disc, SkyLevels::CLEAR);
    assert_eq!(clear, sun_disc(&mood_at(SkyLevels::CLEAR, 11_950)));
    assert!(clear.r == 0xFF && clear.b < SUN_COLOUR.b - 40, "{clear:?}");
    // About half of the sky is shut, and the disc goes as far toward it.
    let mood = mood_at(HALF, 11_950);
    let want = sun_disc(&mood).lerp(middle(&none, HALF), mood.closed);
    assert_eq!(middle(&disc, HALF), want);
    let shut = SkyLevels {
      cover: 1.1,
      ..SHOWERS
    };
    assert_eq!(middle(&disc, shut), middle(&none, shut), "it is gone");
  }
}
