//! SkyRenderer: sky gradient, horizon glow, sun, moon, stars, and clouds
//! (Spec 1.8.1 and 13.1.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, Rgb, Rng, Vec3};
use haiku_world::{Clock, MoonPhase};

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, pixel_ray, project, view_basis, Axes};
use crate::sky_art::SkyArt;
use crate::sky_bodies::SkyBodies;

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

/// Pure white, the day cloud colour and the star colour (L317).
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The sun disc colour, a warm white (own palette, R21).
pub(crate) const SUN_COLOUR: Rgb = Rgb::from_hex(0xFF_F4_D0);

/// The moon disc colour where lit (own palette, R21).
pub(crate) const MOON_COLOUR: Rgb = Rgb::from_hex(0xE6_E8_F2);

/// The sun disc radius in degrees (own art, R122).
pub(crate) const SUN_RADIUS_DEG: f64 = 5.0;

/// The moon disc radius in degrees (own art, R21).
pub(crate) const MOON_RADIUS_DEG: f64 = 4.0;

/// The height of the cloud layer in blocks, 192.33 (L317, L6032).
pub(crate) const CLOUD_HEIGHT: f64 = 192.33;

/// The thickness of fancy clouds in blocks, 4 (architecture section 8).
pub(crate) const CLOUD_THICKNESS: f64 = 4.0;

/// The cloud opacity by day, about 80 percent (L6032).
pub(crate) const CLOUD_ALPHA: f32 = 0.8;

/// The side face shade of clouds, the north and south factor (L6014).
pub(crate) const CLOUD_SIDE_SHADE: f32 = 0.8;

/// The width of one cloud cell in blocks, 12 (architecture section 8,
/// APPROX: the spec gives the layer, not its cells; own tunable).
pub(crate) const CLOUD_CELL: f64 = 12.0;

/// The share of cloud cells that hold cloud, 0.5 (architecture section
/// 8, APPROX; own tunable).
pub(crate) const CLOUD_COVER: f64 = 0.5;

/// The depth samples through a fancy cloud slab, 16 (architecture
/// section 8, APPROX; own tunable).
pub(crate) const CLOUD_SAMPLES: u32 = 16;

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

/// The hash multiplier of the cloud cell key (own value, R127).
pub(crate) const KEY_X: u64 = 0x9E37_79B9_7F4A_7C15;

/// The hash multiplier of the cloud cell key (own value, R127).
pub(crate) const KEY_Z: u64 = 0xC2B2_AE3D_27D4_EB4F;

/// Two to the power of 53, the divisor of a 53-bit fraction (structural,
/// R123).
const FRACTION_DIVISOR: f64 = 9_007_199_254_740_992.0;

/// The End sky colour at the zenith, black (Spec 1.2.3 [L106], 13.1.5
/// [L6030]).
pub(crate) const END_SKY_COLOUR: Rgb = Rgb::from_hex(0x00_00_00);

/// The End fog colour at the horizon, a very dark purple-black (APPROX:
/// the spec names the hue, "very dark purple-black" [L106] and "near-
/// black with a purple tint" [L6030], but gives no value; R394).
pub(crate) const END_FOG_COLOUR: Rgb = Rgb::from_hex(0x0C_06_14);

/// The star level of the End sky, full and fixed (APPROX: the spec gives
/// a fixed star-field sky texture [L324, L6030] but no brightness; R394).
pub(crate) const END_STAR_LEVEL: f32 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sky of the Overworld: gradient, celestial bodies, and clouds.
///
/// The sky is drawn per pixel into the framebuffer, and it writes depth
/// only for clouds, so terrain drawn later covers the sky and sits in
/// front of clouds where it is nearer.
#[derive(Debug)]
pub struct SkyRenderer {
  /// Unit directions of the stars on the celestial sphere.
  stars: Vec<Vec3>,
  /// Whether clouds have thickness (Fancy) or are flat (Fast).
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

  /// Switches between flat (Fast) and thick (Fancy) clouds.
  pub fn set_fancy_clouds(&mut self, on: bool) {
    self.fancy = on;
  }

  /// The unit directions of the stars, in the order of the layout.
  pub(crate) fn star_directions(&self) -> &[Vec3] {
    &self.stars
  }

  /// Draws the whole sky of one frame into `fb`.
  ///
  /// `colours` is the biome's sky colour and fog colour (L6026). `rain`
  /// is the rain level from 0 to 1 and hides the stars. `partial` is
  /// the partial tick for the sun position.
  ///
  /// The sun and the moon are the pictures of the art where it has
  /// them (R570): a picture covers the open sky above the horizon by
  /// its brightest channel and adds its own light, a star fades by the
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
    let (sky_base, fog_base) = colours;
    let factor = clock.sky_color_factor();
    let zenith = sky_base.scale(factor);
    let horizon = fog_colour(fog_base, factor);
    let cloud = cloud_colour(factor);
    let basis = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let sun = sun_direction(clock.sun_angle(partial));
    let phase = clock.moon_phase();
    let bodies = SkyBodies::of(&self.art, sun, phase);
    let glow = clock.horizon_glow();
    let width = fb.width as usize;
    let height = fb.height as usize;
    for py in 0..height {
      for px in 0..width {
        let idx = py * width + px;
        let nx = (px as f64 + 0.5) / width as f64 * 2.0 - 1.0;
        let ny = 1.0 - (py as f64 + 0.5) / height as f64 * 2.0;
        let dir = pixel_ray(basis, tangents, nx, ny).normalized();
        let t = dir.y.max(0.0).sqrt() as f32;
        let mut colour = horizon.lerp(zenith, t);
        if let Some((glow_colour, alpha)) = glow {
          let weight = glow_weight(dir, sun, alpha);
          colour = colour.lerp(glow_colour, weight);
        }
        let mut depth = 0.0_f32;
        if let Some((dist, bright)) = cloud_hit(cam.eye, dir, self.fancy) {
          let shade = if bright { 1.0 } else { CLOUD_SIDE_SHADE };
          colour = colour.lerp(cloud.scale(shade), CLOUD_ALPHA);
          let view_depth = dist * dir.dot(basis.0);
          depth = (1.0 / view_depth) as f32;
        } else {
          // The pictures of the sun and the moon lie behind the clouds,
          // as the built-in discs do (R570).
          colour = bodies.over(&self.art, dir, colour);
        }
        fb.color[idx] = colour.to_u32();
        fb.depth[idx] = depth;
      }
    }
    let visible = (1.0 - f64::from(rain)).clamp(0.0, 1.0) as f32;
    let star_level = clock.star_brightness() * visible;
    if star_level > 0.0 {
      self.draw_stars(fb, cam, (basis, tangents), star_level, &bodies);
    }
    if sun.y > 0.0 && self.art.sun().is_none() {
      draw_disc(fb, cam, basis, tangents, sun, SUN_RADIUS_DEG, |_, _| {
        Some(SUN_COLOUR)
      });
    }
    let moon = Vec3::new(-sun.x, -sun.y, -sun.z);
    if moon.y > 0.0 && self.art.moon(phase).is_none() {
      let (illum, side) = moon_shape(phase);
      draw_disc(fb, cam, basis, tangents, moon, MOON_RADIUS_DEG, |u, v| {
        moon_lit(u, v, illum, side).then_some(MOON_COLOUR)
      });
    }
  }

  /// Draws the title screen panorama, a slowly turning sky (own art,
  /// R21).
  ///
  /// `seconds` is the time since the screen opened. `colours` is the
  /// same pair as `draw` takes.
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
    self.draw(fb, &cam, &clock, 0.0, colours, 0.0);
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
  pub(crate) fn draw_end(&self, fb: &mut Framebuffer, cam: &Camera) {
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
          Some(place) => self.art.end_colour(place, dir),
          None => {
            let t = dir.y.max(0.0).sqrt() as f32;
            END_FOG_COLOUR.lerp(END_SKY_COLOUR, t)
          }
        };
        fb.color[idx] = colour.to_u32();
        fb.depth[idx] = 0.0;
      }
    }
    if picture.is_none() {
      let view = (basis, tangents);
      self.draw_stars(fb, cam, view, END_STAR_LEVEL, &SkyBodies::none());
    }
  }

  /// Splats every star that is in view and not behind a cloud.
  ///
  /// `view` is the view basis and the half tangents of the camera. A
  /// star fades by the glare of the pictures of `bodies` over its
  /// pixel (R570).
  fn draw_stars(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    view: (Axes, (f64, f64)),
    level: f32,
    bodies: &SkyBodies,
  ) {
    let (basis, tangents) = view;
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
      if fb.depth[idx] > 0.0 {
        continue;
      }
      // The glare is read along the ray of the pixel's centre, the ray
      // the sky of that pixel was drawn along.
      let nx = (ix + 0.5) / f64::from(size.0) * 2.0 - 1.0;
      let ny = 1.0 - (iy + 0.5) / f64::from(size.1) * 2.0;
      let dir = pixel_ray(basis, tangents, nx, ny).normalized();
      let shown = level * (1.0 - bodies.glare(&self.art, dir));
      let under = Rgb::from_hex(fb.color[idx] & 0x00FF_FFFF);
      fb.color[idx] = under.lerp(WHITE, shown).to_u32();
    }
  }
}

/// The fog colour of the open sky: the night colour blended toward the
/// biome fog colour by the day factor (L6026).
pub(crate) fn fog_colour(base: Rgb, factor: f32) -> Rgb {
  NIGHT_BLUE_GREY.lerp(base, factor)
}

/// The cloud colour: dark blue-grey at night, white by day (L317).
pub(crate) fn cloud_colour(factor: f32) -> Rgb {
  NIGHT_BLUE_GREY.lerp(WHITE, factor)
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
fn glow_weight(dir: Vec3, sun: Vec3, alpha: f32) -> f32 {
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

/// The first cloud a view ray meets, as its distance and whether the
/// bottom face (true) or a side face (false) was hit.
///
/// Clouds are seen from below only; an eye above the layer sees none.
fn cloud_hit(eye: Vec3, dir: Vec3, fancy: bool) -> Option<(f64, bool)> {
  if dir.y <= 0.0 {
    return None;
  }
  let bottom = CLOUD_HEIGHT;
  let top = if fancy {
    bottom + CLOUD_THICKNESS
  } else {
    bottom
  };
  if eye.y >= top {
    return None;
  }
  let t_bottom = ((bottom - eye.y) / dir.y).max(0.0);
  if !fancy {
    let at = eye + dir * t_bottom;
    return cloud_cell_present(at).then_some((t_bottom, true));
  }
  let t_top = (top - eye.y) / dir.y;
  for step in 0..=CLOUD_SAMPLES {
    let frac = f64::from(step) / f64::from(CLOUD_SAMPLES);
    let t = t_bottom + (t_top - t_bottom) * frac;
    let at = eye + dir * t;
    if cloud_cell_present(at) {
      let bright = at.y - bottom < 1e-6;
      return Some((t, bright));
    }
  }
  None
}

/// Whether the cloud cell under the point `at` holds cloud.
pub(crate) fn cloud_cell_present(at: Vec3) -> bool {
  let ix = (at.x / CLOUD_CELL).floor() as i64;
  let iz = (at.z / CLOUD_CELL).floor() as i64;
  let kx = (ix as u64).wrapping_mul(KEY_X);
  let kz = (iz as u64).wrapping_mul(KEY_Z);
  let key = kx ^ kz;
  let fraction = (mix64(key) >> 11) as f64 / FRACTION_DIVISOR;
  fraction < CLOUD_COVER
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

/// Draws a disc whose pixels over open sky take the colour `shade`
/// returns for their position in the disc.
///
/// `shade` gets `u` and `v` in -1 to 1 across the disc, and returns
/// `None` to leave a pixel alone.
fn draw_disc<F>(
  fb: &mut Framebuffer,
  cam: &Camera,
  basis: Axes,
  tangents: (f64, f64),
  centre: Vec3,
  radius_deg: f64,
  shade: F,
) where
  F: Fn(f64, f64) -> Option<Rgb>,
{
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
      if fb.depth[idx] > 0.0 {
        continue;
      }
      if let Some(colour) = shade(u, v) {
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

  #[test]
  fn cloud_hit_needs_a_view_upward_from_below_the_layer() {
    let below = Vec3::new(0.0, 64.0, 0.0);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let above = Vec3::new(0.0, 300.0, 0.0);
    assert!(cloud_hit(above, up, false).is_none());
    let down = Vec3::new(0.0, -1.0, 0.0);
    assert!(cloud_hit(below, down, false).is_none());
  }

  #[test]
  fn cloud_cells_are_stable_for_a_point() {
    let p = Vec3::new(13.0, CLOUD_HEIGHT, -7.0);
    assert_eq!(cloud_cell_present(p), cloud_cell_present(p));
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
    SkyRenderer::new(false).draw_end(&mut fb, &end_camera());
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
    SkyRenderer::new(true).draw_end(&mut fb, &end_camera());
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

  /// A camera above the cloud layer that looks straight up, to where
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
  fn r570_a_sun_picture_sets_behind_the_horizon() {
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
    // Below the horizon the frame is the one without a picture, the
    // stars included.
    let below = 12 * 33;
    assert!(
      lit.color[below..] == open.color[below..],
      "the sun is seen under the horizon"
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
      sky.draw_end(&mut fb, &cam);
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
}
