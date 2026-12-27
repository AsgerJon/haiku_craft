//! SkyBodies: the pictures of the sun and the moon that one frame
//! shows, and how they lie in the sky (R570).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_world::MoonPhase;

use crate::sky_art::{SkyArt, SkyPlace};
use crate::sky_renderer::{MOON_RADIUS_DEG, SUN_RADIUS_DEG};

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

/// No light: what a direction off every picture gives the sky.
const NO_LIGHT: Rgb = Rgb::from_hex(0x00_00_00);

/// The largest value of a colour channel, 255.
const BYTE_MAX: f32 = 255.0;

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
  /// vanish when its centre gets there, as the built-in disc does.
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
    }
  }

  /// The light the pictures give the sky along the unit view direction
  /// `dir`, each texel multiplied by its alpha: none where no picture
  /// shows, and none below the horizon, which hides the part of a
  /// picture that has set also where no land does (Spec 1.8.1 [L315]:
  /// the sun is visible during the day, the moon at night).
  pub(crate) fn light(&self, art: &SkyArt, dir: Vec3) -> Rgb {
    let mut light = NO_LIGHT;
    if dir.y <= 0.0 {
      return light;
    }
    if let Some(place) = self.sun_place {
      let frame = (self.sun, self.up);
      let own = picture_light(art, place, dir, frame, sun_reach());
      light = add_light(light, own);
    }
    if let Some(place) = self.moon_place {
      let frame = (-self.sun, -self.up);
      let own = picture_light(art, place, dir, frame, moon_reach());
      light = add_light(light, own);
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
  /// own colour and a black one shows the sky (APPROX, R570).
  pub(crate) fn over(&self, art: &SkyArt, dir: Vec3, under: Rgb) -> Rgb {
    let light = self.light(art, dir);
    add_light(under.scale(1.0 - cover_of(light)), light)
  }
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

  #[test]
  fn r570_lights_add_and_stop_at_white() {
    let a = Rgb::from_hex(0x10_80_F0);
    let b = Rgb::from_hex(0x01_80_20);
    assert_eq!(add_light(a, b), Rgb::from_hex(0x11_FF_FF));
    assert_eq!(add_light(a, NO_LIGHT), a);
  }
}
