//! SkyBodies: the pictures of the sun and the moon that one frame
//! shows, how they lie in the sky (R570), and what an evening and shut
//! clouds make of them (R712).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_PI_2;

use haiku_core::{Rgb, Vec3};
use haiku_world::MoonPhase;

use crate::cloud_map::smooth_step;
use crate::cloud_veil::mixed;
use crate::fog::{channels_of, rgb_of};
use crate::sky_art::{SkyArt, SkyPlace};
use crate::sky_constants::{SUN_CORE_END, SUN_CORE_START, SUN_HOT, SUN_RIM};
use crate::sky_mood::SkyMood;
use crate::sky_renderer::{MOON_RADIUS_DEG, SUN_COLOUR, SUN_RADIUS_DEG};
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many radii of the built-in disc a picture reaches from its
/// centre to its edge, 4 (APPROX: the documents give the sun and the
/// moon no size; R570). The body in the pictures of the first pack of
/// the stack is the middle quarter of the picture, so at 4 that body is
/// as wide as the built-in disc, and its glow lies around it.
const PICTURE_SCALE: f64 = 4.0;

/// The axis the right edge of a picture points along: south, which is
/// on the right of a viewer who faces a body that rises in the east
/// (APPROX: the documents do not say how the pictures are turned;
/// R570).
pub(crate) const PICTURE_RIGHT: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The height of the sea, which the land ends with where one sees far
/// (R707).
const SEA_TOP: f64 = 62.0;

/// How far over the land an eye is at least, in blocks (APPROX, R707).
const LEAST_OVER: f64 = 3.0;

/// How far away the land ends at the nearest, in blocks: 8 chunks (APPROX,
/// R707). Where it goes on farther it hides more of a body than is cut off.
const LAND_REACH: f64 = 128.0;

/// What a body is seen lower than the end of the land, in degrees, so that
/// the land hides the cut (APPROX, R707).
const SPARE_DEG: f64 = 0.5;

/// How deep the middle of a body is under the horizon when what is seen of
/// it down there begins to fade, as a sine: 9 degrees (APPROX, R707). Its
/// face reaches 5 degrees, so nobody on the ground sees it any more.
pub(crate) const SINKS: f64 = 0.1564;

/// As `SINKS`, when nothing of it is left down there: 13 degrees (APPROX,
/// R707).
pub(crate) const GONE: f64 = 0.225;

/// No light: what a direction off every picture gives the sky.
const NO_LIGHT: Rgb = Rgb::from_hex(0x00_00_00);

/// The largest value of a colour channel, 255.
const BYTE_MAX: f32 = 255.0;

/// The same in double precision (structural, R123).
const BYTE_FULL: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pictures of the sun and the moon of one frame (R570).
///
/// A picture is a square in the sky around its body, held by the turn
/// of the sky: its top edge points the way the body travels, so it
/// stands upright at the rising in the east and has turned over at the
/// setting in the west. It covers the sky by its brightest channel and
/// adds its own light (APPROX: the documents name no blend; the pictures
/// of the stack are bright bodies on black, so the body keeps its
/// colours by day, the glow mixes with the sky, and the black ground
/// leaves the sky as it is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkyBodies {
  /// The unit direction of the sun. The moon lies opposite.
  pub(crate) sun: Vec3,
  /// The axis the top edge of the sun's picture points along: the way
  /// the sun travels. The moon's is the opposite.
  pub(crate) up: Vec3,
  /// Where the sun's picture lies in the sheet, when the pack gives one
  /// and a part of it is above the horizon.
  pub(crate) sun_place: Option<SkyPlace>,
  /// Where the picture of the moon in the phase of the day lies in the
  /// sheet, when the pack gives one and a part of it is above the
  /// horizon.
  pub(crate) moon_place: Option<SkyPlace>,
  /// The height of the lowest direction in which a picture is seen, 0 for
  /// the horizon itself and below 0 under it (`seen_from`; R707).
  pub(crate) low: f64,
  /// The twilight that colours the sun, or None by day and at night
  /// (`in_mood`; R712).
  twilight: Option<TwilightTones>,
  /// How far the clouds have shut the sky before them, from 0 to 1
  /// (`in_mood`; R712).
  closed: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyBodies {
  /// The bodies of a frame of the Overworld whose sun stands in the
  /// unit direction `sun`, on its way from the east over the zenith to
  /// the west (`sun_direction`), with the moon in `phase` (Spec 1.4.3
  /// [L207], 1.8.2 [L321]).
  ///
  /// A picture shows while any part of its square is above the
  /// horizon, so it sinks behind the horizon (`light`) and does not
  /// vanish when its centre gets there, as the built-in disc does. The
  /// horizon cuts it, unless `seen_from` says from where one looks.
  pub(crate) fn of(art: &SkyArt, sun: Vec3, phase: MoonPhase) -> SkyBodies {
    let up = Vec3::new(-sun.y, sun.x, 0.0);
    // The top and the bottom edge lie `reach` along the way of travel,
    // whose height is `up.y`, so the highest point of a square is that
    // much above its centre.
    let lift = up.y.abs();
    let sun_up = sun.y + sun_reach() * lift > 0.0;
    let moon_up = -sun.y + moon_reach() * lift > 0.0;
    SkyBodies {
      sun,
      up,
      sun_place: art.sun().filter(|_| sun_up),
      moon_place: art.moon(phase).filter(|_| moon_up),
      low: 0.0,
      twilight: None,
      closed: 0.0,
    }
  }

  /// The same bodies for an eye at the height `eye` of a world with a sea.
  ///
  /// The land and the sea end lower than the horizon, the lower the higher
  /// one stands. The owner (28 December 2026) saw a strip of sky between
  /// the sun and the water: "the sun seems to be getting cut off in a wrong
  /// weird way". So the pictures are seen down to where the land ends, and
  /// it is the land that hides them (R707).
  pub(crate) fn seen_from(self, eye: f64) -> SkyBodies {
    let over = (eye - SEA_TOP).max(LEAST_OVER);
    let dip = (over / LAND_REACH).atan() + SPARE_DEG.to_radians();
    SkyBodies {
      low: -dip.min(FRAC_PI_2).sin(),
      ..self
    }
  }

  /// The same bodies in the hour and the weather of `mood`: the low sun of
  /// an evening has a hot body in a warm rim (`low_sun`), and clouds that
  /// have shut the sky hide the sun and the moon (R712). A plain mood
  /// changes nothing.
  pub(crate) fn in_mood(self, mood: &SkyMood) -> SkyBodies {
    SkyBodies {
      twilight: mood.twilight,
      closed: mood.closed,
      ..self
    }
  }

  /// The bodies of a frame that shows no picture: the Nether, the End,
  /// and the built-in star field.
  pub(crate) fn none() -> SkyBodies {
    SkyBodies {
      sun: Vec3::new(1.0, 0.0, 0.0),
      up: Vec3::new(0.0, 1.0, 0.0),
      sun_place: None,
      moon_place: None,
      low: 0.0,
      twilight: None,
      closed: 0.0,
    }
  }

  /// The light the pictures give the sky along the unit view direction
  /// `dir`, each texel multiplied by its alpha: none where no picture
  /// shows, and none below `low`. Between the horizon and `low` it fades
  /// as the body sinks, so that a flyer, who sees far down past the land,
  /// has no sun under him at night (Spec 1.8.1 [L315]: the sun is visible
  /// during the day, the moon at night; R707). The moon does so in an
  /// evening too, and the sun as `setting` has it (R712).
  pub(crate) fn light(&self, art: &SkyArt, dir: Vec3) -> Rgb {
    let mut light = NO_LIGHT;
    if dir.y <= self.low {
      return light;
    }
    let under = dir.y <= 0.0;
    if let Some(place) = self.sun_place {
      let frame = (self.sun, self.up);
      let own = picture_light(art, place, dir, frame, sun_reach());
      light = add_light(light, self.setting(own, under));
    }
    if let Some(place) = self.moon_place {
      let frame = (-self.sun, -self.up);
      let own = picture_light(art, place, dir, frame, moon_reach());
      light = add_light(light, sunk(own, -self.sun.y, under));
    }
    light
  }

  /// The share of a star's light that the pictures drown along `dir`,
  /// from 0 to 1: the brightest channel of their light there. So a star
  /// fades behind the face of the sun or of the lit moon, as it is
  /// hidden behind the built-in discs, and shows beside them (APPROX,
  /// R570).
  pub(crate) fn glare(&self, art: &SkyArt, dir: Vec3) -> f32 {
    cover_of(self.light(art, dir))
  }

  /// The colour of the open sky `under` along `dir` with the pictures
  /// over it. A picture covers the sky by the share it covers a star by
  /// and adds its own light, so a texel with a full channel shows its
  /// own colour and a black one shows the sky (APPROX, R570). Of all that
  /// shut clouds leave as much as `veiled` says.
  pub(crate) fn over(&self, art: &SkyArt, dir: Vec3, under: Rgb) -> Rgb {
    let light = self.light(art, dir);
    let shown = add_light(under.scale(1.0 - cover_of(light)), light);
    self.veiled(shown, under)
  }

  /// What the clouds leave of a body in the colour `body` before the sky
  /// `open`, as far as they have shut it (`veiled` in sky.wgsl; R712).
  pub(crate) fn veiled(&self, body: Rgb, open: Rgb) -> Rgb {
    if self.closed <= 0.0 {
      return body;
    }
    body.lerp(open, self.closed)
  }

  /// The light `own` of a texel of the picture of the sun, as it sinks
  /// behind the land, in a direction `under` the horizon or over it
  /// (`setting` in sky.wgsl).
  ///
  /// By day, `sunk` says it. In an evening the picture has the colours of
  /// `low_sun`, and once its middle is as deep as `SINKS` says as much of it
  /// goes over the horizon as under it, or a square of faint glow would
  /// stand in the last red (R712).
  fn setting(&self, own: Rgb, under: bool) -> Rgb {
    let Some(tones) = &self.twilight else {
      return sunk(own, self.sun.y, under);
    };
    let seen = still_seen(self.sun.y);
    let share = if under {
      seen
    } else {
      1.0 + (seen - 1.0) * tones.level as f32
    };
    low_sun(tones, own).scale(share)
  }
}

/// The colour of the built-in disc of the sun in the mood `mood`. It has no
/// body and no rim, so in an evening it takes the warm tint of the picture
/// alone (R712).
pub(crate) fn sun_disc(mood: &SkyMood) -> Rgb {
  let Some(tones) = &mood.twilight else {
    return SUN_COLOUR;
  };
  let own = channels_of(SUN_COLOUR);
  rgb_of(std::array::from_fn(|k| own[k] * tones.sun_tint[k]))
}

/// The light of the texel `texel` of the picture of the sun in the twilight
/// `tones`: a hot body where the picture is bright in blue, and a rim that
/// goes toward the glow about the sun, or on a pale evening one would see an
/// empty orange frame (`low_sun` in twilight.wgsl; R712).
fn low_sun(tones: &TwilightTones, texel: Rgb) -> Rgb {
  let own = channels_of(texel);
  let ramp = (SUN_CORE_START * BYTE_FULL, SUN_CORE_END * BYTE_FULL);
  let body = smooth_step(ramp, own[2]) * tones.level;
  let bright = f64::from(cover_of(texel));
  let tinted = std::array::from_fn(|k| own[k] * tones.sun_tint[k]);
  let glow = tones.colour(TwilightColour::Halo).map(|c| c * bright);
  let rim = mixed(tinted, glow, SUN_RIM * tones.level);
  let hot = SUN_HOT.map(|c| c * BYTE_FULL * bright);
  rgb_of(mixed(rim, hot, body))
}

/// How far the picture of the sun reaches from its centre to an edge,
/// as the tangent of the angle.
pub(crate) fn sun_reach() -> f64 {
  PICTURE_SCALE * SUN_RADIUS_DEG.to_radians().tan()
}

/// How far the picture of the moon reaches from its centre to an edge,
/// as the tangent of the angle.
pub(crate) fn moon_reach() -> f64 {
  PICTURE_SCALE * MOON_RADIUS_DEG.to_radians().tan()
}

/// The light `own` of a body whose middle has the height `height`, in a
/// direction that lies `under` the horizon or over it, where it is whole.
fn sunk(own: Rgb, height: f64, under: bool) -> Rgb {
  if under {
    own.scale(still_seen(height))
  } else {
    own
  }
}

/// How much is seen under the horizon of a body whose middle has the height
/// `height`, from 0 to 1 (`SINKS`, `GONE`).
fn still_seen(height: f64) -> f32 {
  ((height + GONE) / (GONE - SINKS)).clamp(0.0, 1.0) as f32
}

/// The share of what lies behind it that a light covers, from 0 to 1:
/// its brightest channel (APPROX, R570).
fn cover_of(light: Rgb) -> f32 {
  f32::from(light.r.max(light.g).max(light.b)) / BYTE_MAX
}

/// The sum of two lights, each channel stopping at 255.
fn add_light(a: Rgb, b: Rgb) -> Rgb {
  Rgb {
    r: a.r.saturating_add(b.r),
    g: a.g.saturating_add(b.g),
    b: a.b.saturating_add(b.b),
  }
}

/// The light of the picture at `place` along the unit view direction
/// `dir`, for a body in the unit direction `frame.0` whose picture has
/// its top edge along `frame.1` and reaches `reach` from its centre.
///
/// The view ray is cut by the plane that stands one block out on the
/// body's direction, where the picture is a square of twice `reach` a
/// side. A ray that misses the square, or points away from the body,
/// gets no light.
fn picture_light(
  art: &SkyArt,
  place: SkyPlace,
  dir: Vec3,
  frame: (Vec3, Vec3),
  reach: f64,
) -> Rgb {
  let (centre, up) = frame;
  let along = dir.dot(centre);
  if along <= 0.0 {
    return NO_LIGHT;
  }
  let u = dir.dot(PICTURE_RIGHT) / (along * reach);
  let v = dir.dot(up) / (along * reach);
  if u.abs() > 1.0 || v.abs() > 1.0 {
    return NO_LIGHT;
  }
  art.picture_texel(place, u, v)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::pack_image::PackImage;
  use crate::sky_art::MOON_PHASES;
  use crate::sky_renderer::sun_direction;

  /// An art whose sun is `sun` and whose moon is `moon` in every phase.
  fn art_of(sun: &PackImage, moon: &PackImage) -> SkyArt {
    SkyArt::new(Some(sun), [Some(moon); MOON_PHASES], None)
  }

  /// A picture of 2 by 2 texels, every one `argb`.
  fn solid(argb: u32) -> PackImage {
    PackImage::new(2, 2, vec![argb; 4])
  }

  #[test]
  fn r570_the_middle_quarter_of_a_picture_is_as_wide_as_the_disc() {
    let disc = SUN_RADIUS_DEG.to_radians().tan();
    assert!((sun_reach() / 4.0 - disc).abs() < 1e-12);
    let disc = MOON_RADIUS_DEG.to_radians().tan();
    assert!((moon_reach() / 4.0 - disc).abs() < 1e-12);
  }

  #[test]
  fn r570_a_picture_lights_its_square_and_nothing_else() {
    let art = art_of(&solid(0xFFC8_6432), &solid(0xFF0A_141E));
    let noon = sun_direction(90.0);
    let bodies = SkyBodies::of(&art, noon, MoonPhase::FullMoon);
    let lit = Rgb::from_hex(0xC8_6432);
    assert_eq!(bodies.light(&art, noon), lit);
    // Inside the square: less than the reach off the centre, both ways.
    let near = sun_reach() * 0.9;
    for (x, z) in [(near, 0.0), (-near, 0.0), (0.0, near), (near, -near)] {
      let dir = Vec3::new(x, 1.0, z).normalized();
      assert_eq!(bodies.light(&art, dir), lit, "({x}, {z})");
    }
    // Outside it: more than the reach off the centre, either way.
    let far = sun_reach() * 1.1;
    for (x, z) in [(far, 0.0), (0.0, -far), (-far, far)] {
      let dir = Vec3::new(x, 1.0, z).normalized();
      assert_eq!(bodies.light(&art, dir), NO_LIGHT, "({x}, {z})");
    }
    // Behind the viewer, where the same square would lie mirrored.
    assert_eq!(bodies.light(&art, -noon), NO_LIGHT);
  }

  #[test]
  fn r570_the_moon_lies_opposite_the_sun_with_its_own_picture() {
    let art = art_of(&solid(0xFFC8_6432), &solid(0xFF0A_141E));
    let midnight = sun_direction(270.0);
    let bodies = SkyBodies::of(&art, midnight, MoonPhase::NewMoon);
    assert!(bodies.sun_place.is_none(), "the sun is far below");
    let overhead = Vec3::new(0.0, 1.0, 0.0);
    assert_eq!(bodies.light(&art, overhead), Rgb::from_hex(0x0A_141E));
    assert_eq!(bodies.light(&art, -overhead), NO_LIGHT);
  }

  #[test]
  fn r570_a_rising_picture_stands_upright_and_a_setting_one_is_turned() {
    // Four texels: red at the top left, green at the top right, blue at
    // the bottom left, and white at the bottom right.
    let texels = vec![0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF, 0xFFFF_FFFF];
    let picture = PackImage::new(2, 2, texels);
    let art = art_of(&picture, &solid(0xFF00_0000));
    let step = sun_reach() * 0.5;
    // The sun stands half way up the sky on the side `x`, where all of
    // its square is above the horizon. `y` runs toward the zenith and
    // `z` toward the south.
    let half = 0.5_f64.sqrt();
    let toward = |x: f64, y: f64, z: f64| {
      let centre = Vec3::new(x * half, half, 0.0);
      let higher = Vec3::new(-x * half, half, 0.0);
      (centre + higher * y + PICTURE_RIGHT * z).normalized()
    };
    // At the rising the viewer faces east: up is up and south is right.
    let phase = MoonPhase::FullMoon;
    let east = SkyBodies::of(&art, sun_direction(45.0), phase);
    let at = |y: f64, z: f64| east.light(&art, toward(1.0, y, z));
    assert_eq!(at(step, -step), Rgb::from_hex(0xFF_0000));
    assert_eq!(at(step, step), Rgb::from_hex(0x00_FF00));
    assert_eq!(at(-step, -step), Rgb::from_hex(0x00_00FF));
    assert_eq!(at(-step, step), Rgb::from_hex(0xFF_FFFF));
    // At the setting the top of the picture points down, and south is
    // still its right.
    let west = SkyBodies::of(&art, sun_direction(135.0), phase);
    let at = |y: f64, z: f64| west.light(&art, toward(-1.0, y, z));
    assert_eq!(at(-step, -step), Rgb::from_hex(0xFF_0000));
    assert_eq!(at(step, step), Rgb::from_hex(0xFF_FFFF));
  }

  #[test]
  fn r570_a_picture_shows_until_its_last_edge_is_under_the_horizon() {
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF80_8080));
    let phase = MoonPhase::FullMoon;
    // Five degrees under the horizon the centre is down and the upper
    // part of the square is still up, since the square reaches further.
    let low = SkyBodies::of(&art, sun_direction(185.0), phase);
    assert!(low.sun_place.is_some(), "the sun has not set whole");
    assert!(low.moon_place.is_some(), "the moon has risen in part");
    // Far under it nothing of the square is left.
    let down = SkyBodies::of(&art, sun_direction(230.0), phase);
    assert!(down.sun_place.is_none(), "the sun is down");
    assert!(down.moon_place.is_some(), "the moon is up");
    let high = SkyBodies::of(&art, sun_direction(50.0), phase);
    assert!(high.sun_place.is_some(), "the sun is up");
    assert!(high.moon_place.is_none(), "the moon is down");
  }

  #[test]
  fn r570_the_part_of_a_picture_that_has_set_gives_no_light() {
    // The middle of the sun stands on the western horizon: the upper
    // half of its picture is lit, and the lower half is neither lit nor
    // drowns a star.
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF00_0000));
    let phase = MoonPhase::FullMoon;
    let bodies = SkyBodies::of(&art, sun_direction(180.0), phase);
    let step = sun_reach() * 0.5;
    let above = Vec3::new(-1.0, step, 0.0).normalized();
    let below = Vec3::new(-1.0, -step, 0.0).normalized();
    assert_eq!(bodies.light(&art, above), Rgb::from_hex(0xFF_FFFF));
    assert_eq!(bodies.light(&art, below), NO_LIGHT);
    assert_eq!(bodies.glare(&art, above), 1.0);
    assert_eq!(bodies.glare(&art, below), 0.0);
    let sky = Rgb::from_hex(0x78_A7FF);
    assert_eq!(bodies.over(&art, below, sky), sky);
  }

  /// The unit direction to the west, `degrees` over the horizon.
  fn west(degrees: f64) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(-cos, sin, 0.0)
  }

  #[test]
  fn r707_the_sun_sinks_behind_the_sea_and_not_behind_the_horizon() {
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF00_0000));
    let phase = MoonPhase::FullMoon;
    let white = Rgb::from_hex(0xFF_FFFF);
    let set = SkyBodies::of(&art, sun_direction(180.0), phase);
    // On a hill of 12 blocks at the sea, with a view of 18 chunks: the
    // water ends 2.4 degrees under the horizon, and the sun is there.
    let hill = set.seen_from(74.0);
    for degrees in [3.0, 0.0, -1.0, -2.4, -4.0] {
      assert_eq!(hill.light(&art, west(degrees)), white, "{degrees}");
    }
    assert_eq!(hill.light(&art, west(-7.0)), NO_LIGHT);
    // Without a place it is cut by the horizon, as in the dream.
    assert_eq!(set.light(&art, west(-1.0)), NO_LIGHT);
    // The higher one stands, the lower the land ends.
    let mut last = 0.0;
    for eye in [-60.0, 80.0, 120.0, 200.0, 5_000.0] {
      let low = set.seen_from(eye).low;
      assert!(low < last && low >= -1.0, "{eye}: {low}");
      last = low;
    }
  }

  #[test]
  fn r707_a_flyer_has_no_sun_under_him_at_night() {
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF00_0000));
    let phase = MoonPhase::FullMoon;
    let seen = |angle: f32, degrees: f64| {
      let bodies = SkyBodies::of(&art, sun_direction(angle), phase);
      bodies.seen_from(250.0).light(&art, west(degrees)).r
    };
    assert_eq!(seen(188.0, -8.0), 255, "it goes down in the haze");
    let half = seen(191.0, -11.0);
    assert!((110..145).contains(&half), "{half}");
    assert_eq!(seen(194.0, -14.0), 0, "it is gone");
    // Over the horizon its glow is what it always was.
    assert_eq!(seen(194.0, 2.0), 255);
  }

  #[test]
  fn r707_the_shader_fades_the_bodies_by_the_same_figures() {
    let shader = include_str!("shaders/sky.wgsl");
    for line in [
      format!("const SINKS: f32 = {SINKS};"),
      format!("const GONE: f32 = {GONE};"),
    ] {
      assert!(shader.contains(&line), "{line}");
    }
  }

  #[test]
  fn r570_a_picture_covers_the_sky_by_its_brightest_channel() {
    let sky = Rgb::from_hex(0x78_A7FF);
    let noon = sun_direction(90.0);
    let over = |argb: u32| {
      let art = art_of(&solid(argb), &solid(0xFF00_0000));
      let bodies = SkyBodies::of(&art, noon, MoonPhase::FullMoon);
      bodies.over(&art, noon, sky)
    };
    // A full channel covers the sky whole, and black leaves it.
    assert_eq!(over(0xFFFF_D54A), Rgb::from_hex(0xFF_D54A));
    assert_eq!(over(0xFF00_0000), sky);
    // 0x66 is 0.4 of 255, so 0.6 of the sky, which is 0x486499, is left
    // under the light.
    assert_eq!(over(0xFF66_3300), Rgb::from_hex(0xAE_9799));
  }

  #[test]
  fn r570_without_pictures_no_body_shows_and_no_star_fades() {
    let art = SkyArt::default();
    let noon = sun_direction(90.0);
    let bodies = SkyBodies::of(&art, noon, MoonPhase::FullMoon);
    assert_eq!(bodies.sun_place, None);
    assert_eq!(bodies.moon_place, None);
    assert_eq!(bodies.light(&art, noon), NO_LIGHT);
    assert_eq!(bodies.glare(&art, noon), 0.0);
    assert_eq!(SkyBodies::none().glare(&art, noon), 0.0);
  }

  #[test]
  fn r570_a_star_fades_by_the_brightest_channel_of_the_picture() {
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF33_6699));
    let noon = sun_direction(90.0);
    let day = SkyBodies::of(&art, noon, MoonPhase::FullMoon);
    assert_eq!(day.glare(&art, noon), 1.0);
    let night =
      SkyBodies::of(&art, sun_direction(270.0), MoonPhase::FullMoon);
    assert_eq!(night.glare(&art, noon), 0.6);
    let beside = Vec3::new(1.0, 0.1, 0.0).normalized();
    assert_eq!(night.glare(&art, beside), 0.0);
  }

  use crate::sky_hour::SkyHour;
  use crate::sky_look::twilight_sky;
  use haiku_world::{Clock, SkyLevels};

  /// The mood of a clear sky at the tick `time` of the day 4, that of the
  /// drawing tool (R712).
  fn clear_mood(time: u64) -> SkyMood {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    SkyMood::of(SkyLevels::CLEAR, &SkyHour::reference(&clock))
  }

  #[test]
  fn r712_the_low_sun_has_the_colours_of_the_drawing_tool() {
    // Its body, its edge and its glow, as the first pack has them.
    let texels = [0xFF_FFD9, 0xFF_D54A, 0x28_2810].map(Rgb::from_hex);
    let cases = [
      (
        11_600,
        [
          [255.0, 248.159, 222.244],
          [255.0, 207.029, 93.151],
          [40.0, 35.658, 16.575],
        ],
      ),
      (
        12_000,
        [
          [255.0, 250.0, 228.0],
          [255.0, 187.616, 53.465],
          [40.0, 32.131, 9.827],
        ],
      ),
      (
        12_300,
        [
          [255.0, 250.0, 228.0],
          [255.0, 176.087, 39.223],
          [40.0, 30.296, 7.548],
        ],
      ),
      (
        23_900,
        [
          [255.0, 250.0, 228.0],
          [255.0, 204.513, 70.465],
          [40.0, 34.755, 12.448],
        ],
      ),
    ];
    for (time, want) in cases {
      let tones = clear_mood(time).twilight.expect("the look is there");
      for (texel, want) in texels.into_iter().zip(want) {
        let got = channels_of(low_sun(&tones, texel));
        for (got, want) in got.into_iter().zip(want) {
          assert!((got - want).abs() < 0.51, "{got} for {want} at {time}");
        }
      }
    }
  }

  #[test]
  fn r712_the_body_of_the_sun_outshines_every_evening_sky() {
    // Evenings that are fiery, pastel and amber, and a morning. The
    // brightest channel alone says nothing: red is full beside the sun too.
    let shine = |c: [f64; 3]| 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    for (day, time) in [(1, 12_000), (0, 12_000), (4, 12_000), (3, 23_900)] {
      let mut clock = Clock::new();
      clock.set(day * 24_000 + time);
      let tones = TwilightTones::of(2_026, &clock, 0.0, 0.0);
      let tones = tones.expect("the look is there");
      let sun = sun_direction(clock.sun_angle(0.0));
      let body = low_sun(&tones, Rgb::from_hex(0xFF_FFD9));
      let beside = Vec3::new(sun.x.signum(), 0.02, 0.12).normalized();
      let sky = twilight_sky(&tones, sun, beside);
      let gap = shine(channels_of(body)) - shine(sky);
      assert!(gap > 30.0, "{gap} on day {day} at {time}");
    }
  }

  #[test]
  fn r712_the_evening_sun_sinks_behind_the_land_and_goes_as_a_whole() {
    let art = art_of(&solid(0xFFFF_FFFF), &solid(0xFF00_0000));
    let phase = MoonPhase::FullMoon;
    let mood = clear_mood(12_300);
    let seen = |angle: f32, eye: f64, degrees: f64| {
      let bodies = SkyBodies::of(&art, sun_direction(angle), phase);
      let own = bodies.seen_from(eye).in_mood(&mood);
      own.light(&art, west(degrees))
    };
    // R707 holds: from a hill at the sea nothing cuts it over the water.
    let hot = Rgb::from_hex(0xFF_FAE4);
    for degrees in [3.0, 0.0, -1.0, -2.4, -4.0] {
      assert_eq!(seen(180.0, 74.0, degrees), hot, "{degrees}");
    }
    assert_eq!(seen(180.0, 74.0, -7.0), NO_LIGHT);
    // For a flyer it fades over the horizon and under it alike.
    assert_eq!(seen(188.0, 250.0, -8.0), hot);
    let half = seen(191.0, 250.0, -11.0);
    assert!((110..145).contains(&half.r), "{half:?}");
    assert_eq!(seen(191.0, 250.0, 2.0), half);
    assert_eq!(seen(194.0, 250.0, -14.0), NO_LIGHT);
    assert_eq!(seen(194.0, 250.0, 2.0), NO_LIGHT, "no square of glow");
  }

  #[test]
  fn r712_clouds_that_shut_the_sky_hide_what_is_behind_them() {
    let art = art_of(&solid(0xFFFF_D54A), &solid(0xFF33_6699));
    let sky = Rgb::from_hex(0x78_A7FF);
    let noon = sun_direction(90.0);
    let bodies = SkyBodies::of(&art, noon, MoonPhase::FullMoon);
    let over = |closed: f32| {
      let mood = SkyMood {
        closed,
        ..SkyMood::PLAIN
      };
      bodies.in_mood(&mood).over(&art, noon, sky)
    };
    assert_eq!(over(0.0), Rgb::from_hex(0xFF_D54A));
    assert_eq!(over(0.5), Rgb::from_hex(0xFF_D54A).lerp(sky, 0.5));
    assert_eq!(over(1.0), sky);
    assert_eq!(sun_disc(&SkyMood::PLAIN), SUN_COLOUR);
  }

  #[test]
  fn r712_the_shader_draws_the_evening_sun_by_the_same_steps() {
    let shader = include_str!("shaders/sky.wgsl");
    let steps = [
      "fn still_seen(height: f32) -> f32 {",
      "return clamp((height + GONE) / (GONE - SINKS), 0.0, 1.0);",
      "fn setting(own: vec3<f32>, under: bool) -> vec3<f32> {",
      "share = mix(1.0, seen, twilight.zenith.w);",
      "floor(low_sun(own / 255.0) * 255.0 + vec3<f32>(0.5));",
      "if (twilight.zenith.w > 0.0) {",
      "left = setting(own, under);",
      "left = sunk(own, sky.sun.y, under);",
      "colour = evening_over(colour, dir, frag.xy);",
      "veiled(sky.sun_disc.xyz, colour);",
      "veiled(sky.moon_disc.xyz, colour);",
      "veiled(shown, colour) / 255.0",
      "shown = shown * star_left(dir);",
    ];
    let places: Vec<usize> = steps
      .iter()
      .map(|step| {
        shader
          .find(step)
          .unwrap_or_else(|| panic!("the shader holds: {step}"))
      })
      .collect();
    assert!(places.is_sorted(), "the order of the steps: {places:?}");
    // The horizon has no say in the colours of the sun any more (R707).
    let shared = include_str!("shaders/twilight.wgsl");
    assert!(shared.contains("fn low_sun(texel: vec3<f32>) -> vec3<f32> {"));
    assert!(!shared.contains("SUN_SINK"));
  }

  #[test]
  fn r570_lights_add_and_stop_at_white() {
    let a = Rgb::from_hex(0x10_80_F0);
    let b = Rgb::from_hex(0x01_80_20);
    assert_eq!(add_light(a, b), Rgb::from_hex(0x11_FF_FF));
    assert_eq!(add_light(a, NO_LIGHT), a);
  }
}
