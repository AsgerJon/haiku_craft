//! How the dream over the clouds looks: its sky, its light, its two layers
//! of cloud and the sky behind its maps (docs/aether_design.md, 4; R617).
//!
//! An evening that stands still. Neither the day clock of the world nor its
//! weather reaches the picture: the sun and the moon have a clock of their
//! own (`dream_clock`), and the colours are written here. All values are our
//! own (APPROX, R617), and all of them are here, so that the whole look is
//! tuned in one place. Section 14 of the design says what to raise first
//! when it is too pale: `DREAM_CLOUD_GLOW`, to 0.55.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3, TICKS_PER_SECOND};
use haiku_world::Clock;

use crate::camera::Camera;
use crate::cloud_sky::CloudSky;
use crate::sky_renderer::sun_direction;
use crate::sky_tones::SkyTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick at which the sky of the dream stands: the sun is 8.7 degrees
/// under the horizon in the west, and the full moon of the first day as far
/// over it in the east (APPROX, R617).
const DREAM_TICK: u64 = 12_800;

/// The colour of the sky straight up: a blue that is almost violet (APPROX,
/// R617).
pub(crate) const DREAM_ZENITH: Rgb = Rgb::from_hex(0x5C_66_AC);

/// The colour of the sky at the horizon, and of the haze there: a pale rose,
/// near to the colour of the clouds, so that the sea of clouds has no edge
/// (APPROX, R617). Over the horizon the haze has the colour of the sky
/// behind it (`dream_haze`).
pub(crate) const DREAM_HORIZON: Rgb = Rgb::from_hex(0xE4_D6_E4);

/// The glow over the horizon on the side of the sun, and how strong it is: a
/// peach, softer than the orange of a sunset in the Overworld (APPROX,
/// R617).
pub(crate) const DREAM_GLOW: (Rgb, f32) = (Rgb::from_hex(0xFF_CB_96), 0.55);

/// The level of the stars: under that of a night, since it is not dark
/// (APPROX, R617).
pub(crate) const DREAM_STARS: f32 = 0.35;

/// The light of a cell that neither the sky nor a lamp reaches: more than in
/// the Overworld, for nothing hides in the dark here (APPROX, R617).
pub(crate) const DREAM_AMBIENT: [f32; 3] = [0.16, 0.15, 0.19];

/// The factor of the light of the sky: that of an evening, so that the lamps
/// of the house are seen (APPROX, R617).
pub(crate) const DREAM_SKY_FACTOR: f32 = 0.55;

/// The colour of the light of the sky, a warm white (APPROX, R617).
pub(crate) const DREAM_SKY_RGB: Rgb = Rgb::from_hex(0xF4_E8_F2);

/// The strength over which there is cloud in the sea under the island. It is
/// under `STRENGTH_FLOOR`, the least that a map holds, so every cell has a
/// cloud, of 3 blocks at least, and the sea has no hole (APPROX, R617).
pub(crate) const SEA_SHORE: f64 = -0.72;

/// How much of what lies under it the haze of the sea hides where it is
/// thinnest (APPROX, R617).
pub(crate) const SEA_SHEET: f64 = 0.50;

/// Whether there are heaps of cloud over the island as well. This is the one
/// switch for them: they go first when a frame at the pier takes longer than
/// 16.6 ms (the design, 4 and 14; APPROX, R617).
pub(crate) const HAS_HEAPS: bool = true;

/// The strength over which there is cloud in the heaps over the island: that
/// of clear weather, with open sky between them (APPROX, R617).
pub(crate) const HEAPS_SHORE: f64 = 0.0;

/// How much of the sky the haze of the heaps hides where it is thinnest:
/// nothing, as in clear weather (APPROX, R617).
pub(crate) const HEAPS_SHEET: f64 = 0.0;

/// How far the underside of the heaps lies over that of the sea, in blocks:
/// at 256, right over the last layer of the world (APPROX, R617).
pub(crate) const HEAPS_RISE: f64 = 64.0;

/// How far the map of the heaps lies east and south of that of the sea, in
/// blocks: half of the map and a quarter of it. Both are read from one map,
/// and without this each heap would hang over its own likeness (APPROX,
/// R617).
pub(crate) const HEAPS_SHIFT: (f64, f64) = (2_048.0, 1_024.0);

/// The colour of the clouds of the dream in full light (APPROX, R617).
pub(crate) const DREAM_CLOUD: Rgb = Rgb::from_hex(0xF6_F0_FA);

/// The glow of the sun under the horizon on the clouds, and how strong it is
/// (APPROX, R617).
pub(crate) const DREAM_CLOUD_GLOW: (Rgb, f32) =
  (Rgb::from_hex(0xFF_CB_96), 0.40);

/// The height of the eye behind the maps, in blocks: 14 over the highest
/// cloud of the sea (APPROX, R617).
const MAPS_EYE_Y: f64 = 226.0;

/// How far that eye looks down, in degrees (APPROX, R617).
const MAPS_PITCH: f32 = 9.0;

/// The field of view of that eye in degrees, top to bottom (APPROX, R617).
const MAPS_FOV_DEG: f32 = 70.0;

/// The yaw with which that eye begins: it looks into the glow in the west,
/// as he does who wakes in the house (APPROX, R617: the design gives none).
const MAPS_YAW: f32 = 90.0;

/// How far that eye turns in a second, in degrees (APPROX, R617).
const MAPS_DEG_PER_SECOND: f32 = 0.5;

/// The near and the far plane of that eye, in blocks: those of the title
/// screen (R592).
const MAPS_PLANES: (f32, f32) = (0.05, 512.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The clock that the sun, the moon and its phase go by in the dream. It
/// stands still, and it is not the clock of the world: whoever asks it for
/// the sun does so without a part of a tick (R617).
pub(crate) fn dream_clock() -> Clock {
  let mut clock = Clock::new();
  clock.set(DREAM_TICK);
  clock
}

/// The sky that the land of the dream melts into, and the direction of its
/// sun: the haze takes the colour of the sky behind each place, and not one
/// for all (`Fog::into_sky`, R617).
///
/// The sails of the ship far out stand some 10 degrees over the horizon,
/// where the sky is about 50 levels darker than at it. In a haze of one
/// colour she would come as a pale shape, one chunk after the other.
pub(crate) fn dream_haze() -> (SkyTones, Vec3) {
  let sun = sun_direction(dream_clock().sun_angle(0.0));
  (SkyTones::dream(), sun)
}

/// What the sky behind the maps shows at `seconds`: its camera and its sea
/// of clouds, which the wind moves on. Both ways of drawing it start from
/// here (R617).
///
/// # Panics
///
/// When `seconds` is not finite.
pub(crate) fn dream_view(seconds: f32) -> (Camera, CloudSky) {
  assert!(seconds.is_finite(), "the time of the dream must be finite");
  let cam = Camera {
    eye: Vec3::new(0.0, MAPS_EYE_Y, 0.0),
    yaw: MAPS_YAW + seconds * MAPS_DEG_PER_SECOND,
    pitch: MAPS_PITCH,
    roll: 0.0,
    fov_y_degrees: MAPS_FOV_DEG,
    near: MAPS_PLANES.0,
    far: MAPS_PLANES.1,
  };
  let ticks = f64::from(seconds) * f64::from(TICKS_PER_SECOND);
  (cam, CloudSky::dream(ticks, false))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::light_map::LightMap;
  use haiku_world::MoonPhase;

  #[test]
  fn r617_the_sun_has_just_set_and_the_full_moon_has_risen() {
    let clock = dream_clock();
    let sun = sun_direction(clock.sun_angle(0.0));
    // 8.7 degrees under the horizon, in the west. The moon is opposite.
    let under = (-sun.y).asin().to_degrees();
    assert!((under - 8.66).abs() < 0.05, "{under} degrees");
    assert!(sun.x < -0.9);
    assert_eq!(clock.moon_phase(), MoonPhase::FullMoon);
  }

  #[test]
  fn r617_the_light_is_that_of_an_evening_and_no_corner_is_black() {
    let (factor, colour) = (DREAM_SKY_FACTOR, DREAM_SKY_RGB);
    let light = LightMap::build_in(factor, colour, 0.0, DREAM_AMBIENT);
    let open = light.sample(0.0, 15.0);
    let (roof, lamp) = (light.sample(0.0, 0.0), light.sample(15.0, 0.0));
    // 0.16 and 0.55 of 0.957 of the light of a day, and 0.16 without a sky.
    assert!((170..180).contains(&open.r), "{open:?}");
    assert!((38..44).contains(&roof.r), "{roof:?}");
    assert_eq!(lamp.r, 255, "a lamp is brighter than the evening");
    assert!(roof.b > roof.r && roof.r > roof.g, "a violet dark");
  }

  #[test]
  fn r617_the_sky_behind_the_maps_turns_half_a_degree_a_second() {
    let (first, sea) = dream_view(0.0);
    let (later, moved) = dream_view(60.0);
    assert_eq!((first.yaw, later.yaw), (90.0, 120.0));
    assert_eq!((first.pitch, later.pitch), (9.0, 9.0));
    assert_eq!(first.eye, later.eye);
    // The wind has moved the sea by a block a second.
    let (east, south) = moved.drift();
    assert_eq!(sea.drift(), (0.0, 0.0));
    assert!((east.hypot(south) - 60.0).abs() < 1e-9);
  }
}
