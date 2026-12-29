//! CloudLight: `shaders/cloud_light.wgsl` on the processor, with the same
//! names (R710, R714; docs/sky_design.md, 2.5, 2.6, 3.2 and 8.6): the light
//! of the low sun and the shade of the rain on the clouds, and the shafts of
//! light between them.
//!
//! Colours go from 0 to 255 here and from 0 to 1 in the shader. In a plain
//! mood every colour stays as it is, and nothing of the map is read.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Direction, Vec3};

use crate::cloud_map::{smooth_step, strength_of};
use crate::cloud_puff::MOST_RISE;
use crate::cloud_rays::CloudRays;
use crate::cloud_touch::CloudTouch;
use crate::cloud_veil::mixed;
use crate::shower::Shower;
use crate::sky_constants::{
  ACROSS_SIDE, AHEAD_1, AHEAD_2, AHEAD_3, COOL, DISC_END, DISC_START,
  FLASH_BLOCKS, FLASH_TONE, LEE_SIDE, MIST_GLOW, MIST_LIGHT, MIST_RAIN,
  MIST_STORM, RIM_POWER, RIM_SHARE, SHADE_LEAST, SHAFT_DENSE, SHAFT_FOOT,
  SHAFT_FULL, SHAFT_LEAST, SHAFT_POWER, SHAFT_REACH, SHAFT_SHARE,
  SHAFT_STEPS, SHAFT_SUN, SHAFT_UNDER, SIDE_BLOCKS, SLOPE_END, SLOPE_GAIN,
  SLOPE_LEAST, SLOPE_SIDE, SLOPE_START, SLOPE_TOP, SUNWARD_SIDE, TAKES,
  THICK_SHADE, THIN_SHADE, TWILIGHT_RIM, UNDER_END, UNDER_START,
  UNDER_STORM, UNDER_THICK, UNDER_THIN,
};
use crate::sky_look::{light_mix, still_lit, sunward};
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

/// The height over the underside, in blocks, under which the side of a rain
/// cloud is as dark as it gets. The text has it as a number, as it has the
/// five after it (APPROX, R714; docs/sky_design.md, 3.2).
const SIDE_FOOT: f64 = -4.0;

/// How much lighter the foot of a side is than the underside, as a factor
/// (APPROX, R714).
const SIDE_LIGHTER: f64 = 1.15;

/// The light that a rain cloud leaves its lowest top (APPROX, R714).
const TOP_LEFT: f64 = 0.93;

/// How far the clouds over a place have to have swollen for the haze to
/// darken, and for all of that (APPROX, R714).
const MIST_SWELL: (f64, f64) = (0.3, 1.0);

/// The light of the haze under gathered clouds for an eye over them
/// (APPROX, R714).
const MIST_OVER: f64 = 0.9;

/// How much of the light of a lightning goes on through the clouds beyond
/// its reach (APPROX, R714).
const FLASH_TAIL: f64 = 0.4;

/// The mean of the weights of the places that a shaft asks, 1 at its pixel
/// and a half at the sun.
const SHAFT_MEAN: f64 = 0.75;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The colour of the face of a cloud at `touch`, 0 to 255. `own` is that of
/// clear weather for a cloud of no more than `MOST_RISE` blocks.
///
/// Rain clouds are darker the lower the place, and a low sun lights what is
/// turned to it and has no cloud before it. Then come the lightnings.
pub(crate) fn cloud_tone(
  rays: &CloudRays<'_>,
  own: [f64; 3],
  touch: &CloudTouch,
) -> [f64; 3] {
  let mood = rays.mood;
  if mood.is_plain() {
    return own;
  }
  let at = (rays.height + touch.dir.y * touch.entry).clamp(0.0, touch.rise);
  let mut tone = own;
  // The share of the light that the rain leaves.
  let mut left = 1.0;
  if let Some(shower) = &mood.shower {
    let bytes = rays.map.bytes(touch.cell.0, touch.cell.1);
    let (light, dense) = under_rain(shower, touch.face, bytes, at);
    left = part_way(1.0, light, dense);
    let cool = mixed([1.0; 3], COOL, dense * (1.0 - light));
    tone = std::array::from_fn(|k| tone[k] * left * cool[k]);
  }
  if let Some(twilight) = &mood.twilight {
    let y = match touch.face {
      Direction::Up => touch.rise,
      Direction::Down => 0.0,
      _ => at,
    };
    let mut dusk = dusk_face(rays, twilight, touch, y);
    if left < 1.0 {
      // As light, toward the violet of its shade and not toward black.
      let shade = dusk_shade(twilight, touch.dir, touch.rise);
      dusk = darkened(shade, dusk, left);
    }
    tone = mixed(tone, dusk, twilight.level);
  }
  if let Some(shower) = &mood.shower {
    let place = Vec3::new(0.0, rays.height, 0.0) + touch.dir * touch.entry;
    let flash = shower.flash_at(place, FLASH_BLOCKS, FLASH_TAIL);
    if flash > 0.0 {
      let light = FLASH_TONE.map(|channel| channel * CHANNEL_MOST);
      tone = mixed(tone, light, flash);
    }
  }
  tone
}

/// The colour of the haze and of the inside of a cloud along the unit
/// direction `dir`, 0 to 255. `own` is that of clear weather, and `ready`
/// how ready the cell is to rain where the ray meets y 192.
pub(crate) fn cloud_mist(
  rays: &CloudRays<'_>,
  own: [f64; 3],
  dir: Vec3,
  ready: u8,
) -> [f64; 3] {
  let mood = rays.mood;
  let left = mood.shower.as_ref().map_or(1.0, |shower| {
    let swell = smooth_step(MIST_SWELL, shower.swell(shower.depth(ready)));
    let under = part_way(MIST_RAIN, MIST_STORM, shower.lane(0, 2));
    let seen = part_way(under, MIST_OVER, shower.lane(2, 2));
    part_way(1.0, seen, swell)
  });
  let day = own.map(|channel| channel * left);
  let Some(twilight) = &mood.twilight else {
    return day;
  };
  let w = sunward(twilight, dir);
  let still = still_lit(twilight, dir);
  let shine =
    along(twilight, TwilightColour::FarMid, TwilightColour::SunMid, w);
  let shade = shade_along(twilight, dir);
  let near = dir.dot(mood.sun).max(0.0).powf(RIM_POWER);
  let lit = mixed(shade, shine, MIST_LIGHT * still);
  let glow = twilight.colour(TwilightColour::Halo);
  let mut dusk = mixed(lit, glow, MIST_GLOW * near * still);
  if left < 1.0 {
    dusk = darkened(shade, dusk, left);
  }
  mixed(day, dusk, twilight.level)
}

/// The shafts of light over the open sky along the unit direction `dir`:
/// their colour, 0 to 255, and their share. From the place of the pixel to
/// the sun some places of the sky are asked whether cloud is there, and none
/// where the share is 0: by day and at night, for an eye over the clouds,
/// far from the sun and before its picture.
pub(crate) fn shafts(rays: &CloudRays<'_>, dir: Vec3) -> ([f64; 3], f64) {
  let none = ([0.0; 3], 0.0);
  let Some(twilight) = &rays.mood.twilight else {
    return none;
  };
  let own = rays.mood.sun;
  let sun = Vec3::new(own.x, own.y.max(SHAFT_SUN), 0.0);
  let near = dir.dot(sun).max(0.0);
  let disc = smooth_step((DISC_START, DISC_END), dir.dot(own));
  let share = SHAFT_SHARE
    * twilight.shafts
    * twilight.level
    * near.powf(SHAFT_POWER)
    * smooth_step((0.0, SHAFT_FOOT), dir.y)
    * smooth_step((0.0, SHAFT_UNDER), -rays.height)
    * (1.0 - disc)
    - SHAFT_LEAST;
  if share <= 0.0 {
    return none;
  }
  let steps = f64::from(SHAFT_STEPS);
  let mut shut = 0.0;
  for step in 0..SHAFT_STEPS {
    let part = (f64::from(step) + 0.5) / steps;
    let to = dir.lerp(sun, part * SHAFT_REACH);
    let rise = rise_at(rays, rays.cell_at(to, -rays.height / to.y));
    shut += (1.0 - 0.5 * part) * (rise / SHAFT_FULL).min(1.0);
  }
  let open = (-SHAFT_DENSE * shut / (SHAFT_MEAN * steps)).exp2();
  let dark =
    along(twilight, TwilightColour::SunHigh, TwilightColour::ShadeNear, 0.5);
  let glow = twilight.colour(TwilightColour::Halo);
  (mixed(dark, glow, open), share)
}

/// What a rain cloud leaves the face `face` of the light, as a factor, and
/// how much of a rain cloud it is, from 0 to 1. `bytes` are the strength and
/// the readiness of its cell, and `y` is the height of the place over the
/// underside.
pub(crate) fn under_rain(
  shower: &Shower,
  face: Direction,
  bytes: (u8, u8),
  y: f64,
) -> (f64, f64) {
  let (value, ready) = bytes;
  let swell = shower.swell(shower.depth(ready));
  let thick = smooth_step((UNDER_START, UNDER_END), strength_of(value));
  let storm = part_way(1.0, UNDER_STORM, shower.lane(0, 2) * swell);
  let under = part_way(UNDER_THIN, UNDER_THICK, thick) * storm;
  let way = smooth_step((SIDE_FOOT, SIDE_BLOCKS), y);
  let left = match face {
    Direction::Down => under,
    Direction::Up => part_way(TOP_LEFT, 1.0, way),
    _ => part_way(under * SIDE_LIGHTER, 1.0, way),
  };
  (left, swell * shower.lane(2, 0))
}

/// The face of a cloud at `touch` in the light of the low sun. `y` is the
/// height over 192 of the place whose light is asked for. Three reads of the
/// map.
fn dusk_face(
  rays: &CloudRays<'_>,
  twilight: &TwilightTones,
  touch: &CloudTouch,
  y: f64,
) -> [f64; 3] {
  let side = if twilight.side > 0.0 { 1 } else { -1 };
  let ahead = [AHEAD_1, AHEAD_2, AHEAD_3].map(|cells| {
    let east = touch.cell.0 + i64::from(cells) * side;
    rise_at(rays, (east, touch.cell.1))
  });
  let taken: f64 = ahead
    .iter()
    .zip(TAKES)
    .map(|(high, takes)| (high - y).max(0.0) * takes)
    .sum();
  let through = (-taken * twilight.graze).exp2();
  // Steps far away are not told apart: each has the light of its slope.
  let mut reach = face_reach(twilight, touch.face);
  if touch.face != Direction::Down {
    let lean = twilight.top + SLOPE_GAIN * (touch.rise - ahead[0]);
    let own = if touch.face == Direction::Up {
      SLOPE_TOP
    } else {
      SLOPE_SIDE
    };
    let far = smooth_step((SLOPE_START, SLOPE_END), touch.entry);
    let soft = lean.clamp(SLOPE_LEAST, 1.0);
    reach = part_way(reach, soft, part_way(own, 1.0, far));
  }
  let still = still_lit(twilight, touch.dir);
  let lit = through * reach * still;
  let w = sunward(twilight, touch.dir);
  let shade = dusk_shade(twilight, touch.dir, touch.rise);
  let ember =
    along(twilight, TwilightColour::EmberFar, TwilightColour::EmberNear, w);
  let full =
    along(twilight, TwilightColour::LitFar, TwilightColour::LitNear, w);
  let tone = mixed(mixed(shade, ember, lit), mixed(ember, full, lit), lit);
  // Thin cloud before the sun glows.
  let near = touch.dir.dot(rays.mood.sun).max(0.0);
  let rim = near.powf(RIM_POWER) * (-touch.rise / TWILIGHT_RIM).exp2();
  let glow = twilight.colour(TwilightColour::Halo);
  mixed(tone, glow, RIM_SHARE * rim * still)
}

/// How much of the low sun a face gets by the way it looks, before a slope.
fn face_reach(twilight: &TwilightTones, face: Direction) -> f64 {
  let sunny = if twilight.side > 0.0 {
    Direction::East
  } else {
    Direction::West
  };
  match face {
    Direction::Up => twilight.top,
    Direction::Down => twilight.under,
    Direction::North | Direction::South => ACROSS_SIDE,
    Direction::West | Direction::East if face == sunny => SUNWARD_SIDE,
    Direction::West | Direction::East => LEE_SIDE,
  }
}

/// The shade of a cloud `rise` blocks high along `dir`, at dusk: the thicker
/// the cloud, the darker.
fn dusk_shade(twilight: &TwilightTones, dir: Vec3, rise: f64) -> [f64; 3] {
  let high = (rise / MOST_RISE).min(1.0);
  let light = THIN_SHADE - THICK_SHADE * high;
  shade_along(twilight, dir).map(|channel| channel * light)
}

/// The shade of the clouds along `dir`, before their thickness counts.
fn shade_along(twilight: &TwilightTones, dir: Vec3) -> [f64; 3] {
  let (far, near) = (TwilightColour::ShadeFar, TwilightColour::ShadeNear);
  along(twilight, far, near, sunward(twilight, dir))
}

/// The colour `t` of the way from the colour `far` of the twilight to the
/// colour `near`.
fn along(
  twilight: &TwilightTones,
  far: TwilightColour,
  near: TwilightColour,
  t: f64,
) -> [f64; 3] {
  mixed(twilight.colour(far), twilight.colour(near), t)
}

/// The colour `dusk` of the evening where the rain leaves `left` of the
/// light, from 0 to 1. It goes toward `shade`, of which `SHADE_LEAST` stays
/// in the dark, and is mixed as light.
fn darkened(shade: [f64; 3], dusk: [f64; 3], left: f64) -> [f64; 3] {
  let stays = part_way(SHADE_LEAST, 1.0, left);
  light_mix(shade.map(|channel| channel * stays), dusk, left * left)
}

/// The height in blocks of the cloud over the cell `cell`. One read of the
/// map.
fn rise_at(rays: &CloudRays<'_>, cell: (i64, i64)) -> f64 {
  rays.rise(rays.map.bytes(cell.0, cell.1))
}

/// The value `t` of the way from `a` to `b`.
fn part_way(a: f64, b: f64, t: f64) -> f64 {
  a + (b - a) * t
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::cloud_map::CloudMap;
  use crate::cloud_sky::CloudSky;
  use crate::sky_hour::SkyHour;
  use crate::sky_mood::SkyMood;
  use haiku_world::{Clock, SkyLevels};

  /// Rain out of clouds that have gathered over two fifths of the land.
  const SHOWERS: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 0.0,
    gather: 1.0,
    tower: 0.0,
    cover: 0.4,
    trace: 0.0,
  };

  /// Half a storm out of clouds that have not all gathered.
  const HALF: SkyLevels = SkyLevels {
    rain: 0.5,
    thunder: 0.25,
    gather: 0.75,
    tower: 0.5,
    cover: 0.8,
    trace: 0.25,
  };

  /// No lightning.
  const DARK: [f32; 4] = [0.0; 4];

  /// The clock at the tick `time` of the day 4.
  fn clock_at(time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    clock
  }

  /// The mood at `levels` of the weather in the hour of the drawing tool,
  /// with the seed of the title map: at the tick `at.0` of the day 4, for an
  /// eye at the height `at.1`, with the lightning `flash`.
  fn mood_of(
    levels: SkyLevels,
    at: (u64, f64),
    flash: [f32; 4],
  ) -> SkyMood {
    let clock = clock_at(at.0);
    let hour = SkyHour {
      seed: CloudMap::title().seed(),
      eye_y: at.1,
      flashes: [flash, DARK],
      ..SkyHour::reference(&clock)
    };
    SkyMood::of(levels, &hour)
  }

  /// The clear layer under the mood `mood` at the tick `time` of the day 4.
  fn layer_of(mood: &SkyMood, time: u64) -> CloudSky {
    let ticks = (4 * 24_000 + time) as f64;
    CloudSky::under(ticks, mood.closed, &clock_at(time), 0.0)
  }

  /// The clouds of the title map before the eye of the drawing tool at the
  /// height `y`.
  fn rays_of<'a>(
    sky: &'a CloudSky,
    mood: &'a SkyMood,
    y: f64,
  ) -> CloudRays<'a> {
    let eye = Vec3::new(40.0, y, -30.0);
    CloudRays::new(CloudMap::title(), sky, eye, true).in_mood(mood)
  }

  /// A ray along `way` that comes into the cloud on the cell `cell` through
  /// `face`, `entry` blocks away.
  fn touch_of(
    rays: &CloudRays<'_>,
    face: Direction,
    cell: (i64, i64),
    way: Vec3,
    entry: f64,
  ) -> CloudTouch {
    CloudTouch {
      face,
      cell,
      dir: way.normalized(),
      rise: rise_at(rays, cell),
      entry,
    }
  }

  /// Whether no channel of the two colours is a hundredth of a level apart.
  fn alike(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01)
  }

  /// The sum of the channels of `tone`.
  fn sum(tone: [f64; 3]) -> f64 {
    tone.iter().sum()
  }

  #[test]
  fn r714_a_plain_sky_leaves_every_colour_as_it_is() {
    let own = [90.0, 120.0, 150.0];
    for time in [730, 6_000, 11_270, 14_192, 18_000] {
      let mood = mood_of(SkyLevels::CLEAR, (time, 90.0), DARK);
      assert!(mood.is_plain(), "tick {time}");
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, 90.0);
      let way = Vec3::new(-0.7, 0.4, 0.2);
      for face in [Direction::Up, Direction::Down, Direction::West] {
        let touch = touch_of(&rays, face, (755, 153), way, 60.0);
        assert_eq!(cloud_tone(&rays, own, &touch), own, "{face:?}");
      }
      let dir = way.normalized();
      assert_eq!(cloud_mist(&rays, own, dir, 255), own, "tick {time}");
      assert_eq!(shafts(&rays, dir).1, 0.0, "tick {time}");
    }
  }

  #[test]
  fn r714_the_text_has_the_numbers_of_the_processor() {
    // The finished text has these as plain numbers, and not by a name of
    // `sky_constants.rs`, so nothing else holds the two together.
    let text = include_str!("shaders/cloud_light.wgsl");
    let (start, end) = MIST_SWELL;
    for part in [
      format!("smoothstep({SIDE_FOOT:?}, SIDE_BLOCKS, y)"),
      format!("mix(under * {SIDE_LIGHTER:?}, 1.0, way)"),
      format!("mix({TOP_LEFT:?}, 1.0, way)"),
      format!("smoothstep({start:?}, {end:?}, swell_of("),
      format!("mix(left, {MIST_OVER:?}, shower.view.z)"),
      format!("flash_at(place, FLASH_BLOCKS, {FLASH_TAIL:?})"),
      format!("shut / ({SHAFT_MEAN:?} * f32(SHAFT_STEPS))"),
    ] {
      assert_eq!(text.matches(&part).count(), 1, "{part}");
    }
  }

  #[test]
  fn r714_the_faces_have_the_light_of_the_drawing_tool() {
    let touches = [
      (Direction::Up, (755, 153), Vec3::new(-0.6, -0.4, 0.5), 60.0),
      (Direction::Down, (505, 394), Vec3::new(-0.8, 0.5, 0.2), 150.0),
      (Direction::West, (214, 913), Vec3::new(0.7, -0.3, 0.4), 90.0),
      (Direction::East, (663, 848), Vec3::new(-0.9, -0.2, -0.1), 40.0),
      (Direction::South, (63, 864), Vec3::new(0.1, -0.1, -0.9), 300.0),
    ];
    // The heights of the five clouds, and then their colours: on a clear
    // evening and a clear morning, in showers at dusk, in half a storm with
    // a lightning, and in showers in the forenoon.
    let cases = [
      (
        (SkyLevels::CLEAR, 12_300, DARK),
        [14.0, 9.0, 14.0, 13.0, 9.0],
        [
          [200.259, 93.233, 143.2],
          [193.118, 90.785, 151.793],
          [197.506, 89.519, 174.271],
          [224.643, 112.699, 125.568],
          [188.98, 90.112, 167.758],
        ],
      ),
      (
        (SkyLevels::CLEAR, 23_700, DARK),
        [14.0, 9.0, 14.0, 13.0, 9.0],
        [
          [195.235, 119.732, 192.093],
          [221.825, 127.396, 189.698],
          [176.451, 110.039, 169.151],
          [209.33, 122.897, 192.156],
          [149.69, 110.314, 203.034],
        ],
      ),
      (
        (SHOWERS, 12_150, DARK),
        [14.0, 9.0, 51.0, 13.0, 28.0],
        [
          [231.982, 129.511, 134.019],
          [190.887, 103.187, 163.997],
          [91.505, 72.276, 149.365],
          [235.897, 136.513, 127.81],
          [106.007, 71.893, 146.718],
        ],
      ),
      (
        (HALF, 12_400, [80.0, -30.0, 34.0, 1.0]),
        [23.0, 12.0, 88.0, 13.0, 80.0],
        [
          [191.299, 185.628, 217.138],
          [152.81, 135.299, 177.907],
          [226.0, 232.0, 255.0],
          [208.644, 204.296, 228.125],
          [103.04, 99.551, 141.997],
        ],
      ),
      (
        (SHOWERS, 7_000, DARK),
        [14.0, 9.0, 51.0, 13.0, 28.0],
        [
          [90.0, 120.0, 150.0],
          [90.0, 120.0, 150.0],
          [46.062, 62.912, 82.005],
          [90.0, 120.0, 150.0],
          [49.011, 66.827, 86.862],
        ],
      ),
    ];
    for ((levels, time, flash), rises, tones) in cases {
      let mood = mood_of(levels, (time, 230.0), flash);
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, 230.0);
      let wanted = rises.into_iter().zip(tones);
      for ((face, cell, way, entry), (rise, tone)) in
        touches.into_iter().zip(wanted)
      {
        let touch = touch_of(&rays, face, cell, way, entry);
        assert_eq!(touch.rise, rise, "{face:?} at {time}");
        let got = cloud_tone(&rays, [90.0, 120.0, 150.0], &touch);
        assert!(alike(got, tone), "{face:?} at {time}: {got:?}");
      }
    }
  }

  #[test]
  fn r714_the_haze_has_the_light_of_the_drawing_tool() {
    let looks = [
      (Vec3::new(-0.8, 0.5, 0.1), 255),
      (Vec3::new(0.7, 0.4, -0.5), 180),
      (Vec3::new(-1.0, -0.2, 0.3), 145),
    ];
    let cases = [
      (
        (SkyLevels::CLEAR, 12_300, 90.0),
        [
          [226.381, 117.854, 145.474],
          [207.71, 111.727, 192.318],
          [233.694, 134.759, 128.856],
        ],
      ),
      (
        (SHOWERS, 12_150, 90.0),
        [
          [172.094, 100.253, 145.338],
          [153.072, 100.501, 175.276],
          [194.482, 119.867, 145.624],
        ],
      ),
      (
        (HALF, 12_400, 230.0),
        [
          [193.547, 147.296, 173.156],
          [176.382, 144.462, 192.665],
          [197.21, 154.691, 166.578],
        ],
      ),
      (
        (SHOWERS, 7_000, 90.0),
        [
          [124.0, 130.2, 136.4],
          [124.0, 130.2, 136.4],
          [145.128, 152.384, 159.641],
        ],
      ),
    ];
    for ((levels, time, y), mists) in cases {
      let mood = mood_of(levels, (time, y), DARK);
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, y);
      for ((way, ready), want) in looks.into_iter().zip(mists) {
        let own = [200.0, 210.0, 220.0];
        let got = cloud_mist(&rays, own, way.normalized(), ready);
        assert!(alike(got, want), "{ready} at {time}: {got:?}");
      }
    }
  }

  #[test]
  fn r714_the_shafts_are_those_of_the_drawing_tool() {
    let ways = [
      Vec3::new(-1.0, 0.15, 0.1),
      Vec3::new(-1.0, 0.3, -0.2),
      Vec3::new(-1.0, 0.12, 0.35),
      Vec3::new(-0.8, 0.5, 0.4),
      Vec3::new(-1.0, 0.05, -0.3),
    ];
    let cases = [
      (
        (SkyLevels::CLEAR, 12_300, 90.0),
        [
          ([233.639, 149.542, 118.918], 0.323_02),
          ([237.654, 156.283, 111.775], 0.383_83),
          ([255.0, 185.411, 80.913], 0.357_53),
          ([255.0, 185.411, 80.913], 0.078_16),
          ([242.998, 165.257, 102.266], 0.415_37),
        ],
      ),
      (
        (SHOWERS, 12_150, 180.0),
        [
          ([242.122, 172.169, 116.999], 0.060_81),
          ([219.968, 135.369, 159.171], 0.183_69),
          ([230.753, 153.285, 138.64], 0.170_43),
          ([208.793, 116.806, 180.444], 0.029_51),
          ([255.0, 193.562, 92.483], 0.199_61),
        ],
      ),
    ];
    for ((levels, time, y), wanted) in cases {
      let mood = mood_of(levels, (time, y), DARK);
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, y);
      for (way, (tone, share)) in ways.into_iter().zip(wanted) {
        let (colour, part) = shafts(&rays, way.normalized());
        assert!(alike(colour, tone), "{way:?} at {time}: {colour:?}");
        assert!((part - share).abs() < 1e-4, "{way:?} at {time}: {part}");
      }
    }
  }

  #[test]
  fn r714_the_shafts_stand_about_a_low_sun_and_nowhere_else() {
    let share = |time: u64, y: f64, way: Vec3| -> f64 {
      let mood = mood_of(SkyLevels::CLEAR, (time, y), DARK);
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, y);
      shafts(&rays, way.normalized()).1
    };
    let beside = Vec3::new(-1.0, 0.2, 0.4);
    assert!(share(11_800, 90.0, beside) > 0.2);
    assert_eq!(share(6_000, 90.0, beside), 0.0, "no low sun");
    assert_eq!(share(11_800, 192.0, beside), 0.0, "in the clouds");
    assert_eq!(share(11_800, 230.0, beside), 0.0, "over the clouds");
    let away = Vec3::new(1.0, 0.2, 0.4);
    assert_eq!(share(11_800, 90.0, away), 0.0, "opposite the sun");
    let down = Vec3::new(-1.0, -0.1, 0.1);
    assert_eq!(share(11_800, 90.0, down), 0.0, "under the horizon");
    // The picture of the sun stands clear.
    let mood = mood_of(SkyLevels::CLEAR, (11_800, 90.0), DARK);
    assert!(mood.sun.y > 0.0);
    assert_eq!(share(11_800, 90.0, mood.sun), 0.0);
  }

  #[test]
  fn r714_the_head_of_a_tower_is_in_the_sun() {
    // A storm at sunset, and an eye higher than its towers. What is in the
    // way of the light counts from the true height of a tower. From that of
    // a cloud of 20 blocks a head would lie in the shade of its neighbours.
    let storm = SkyLevels {
      rain: 1.0,
      thunder: 1.0,
      gather: 1.0,
      tower: 1.0,
      cover: 0.45,
      trace: 0.0,
    };
    let mood = mood_of(storm, (12_100, 288.0), DARK);
    let twilight = mood.twilight.expect("the sun goes down");
    let sky = layer_of(&mood, 12_100);
    let rays = rays_of(&sky, &mood, 288.0);
    let way = Vec3::new(0.6, 0.0, 0.8);
    let brightest = |tone: [f64; 3]| tone.into_iter().fold(0.0, f64::max);
    let mut heads = 0;
    for iz in (0..1_024).step_by(8) {
      for ix in (0..1_024).step_by(8) {
        let rise = rise_at(&rays, (ix, iz));
        let ahead = [2, 5, 11].map(|cells| rise_at(&rays, (ix - cells, iz)));
        if rise < 90.0 || ahead.iter().any(|&high| high > rise) {
          continue;
        }
        heads += 1;
        for face in [Direction::West, Direction::Up] {
          let touch = touch_of(&rays, face, (ix, iz), way, 30.0);
          let tone = cloud_tone(&rays, [0.0; 3], &touch);
          let shade = dusk_shade(&twilight, touch.dir, rise);
          let more = brightest(tone) - brightest(shade);
          assert!(more > 25.0, "{face:?} of ({ix}, {iz}) by {more}");
        }
      }
    }
    assert!(heads > 100, "only {heads} towers");
  }

  #[test]
  fn r714_the_side_toward_the_sun_is_the_brightest() {
    let evening = [Direction::West, Direction::North, Direction::East];
    let morning = [Direction::East, Direction::North, Direction::West];
    for (time, faces) in [(12_300, evening), (23_700, morning)] {
      let mood = mood_of(SkyLevels::CLEAR, (time, 200.0), DARK);
      let sky = layer_of(&mood, time);
      let rays = rays_of(&sky, &mood, 200.0);
      let mut clouds = 0;
      for k in 0..1_024 {
        let cell = (k * 37, k);
        if rise_at(&rays, cell) < 10.0 {
          continue;
        }
        clouds += 1;
        let [sunny, across, lee] = faces.map(|face| {
          let way = Vec3::new(0.0, 0.0, 1.0);
          let touch = touch_of(&rays, face, cell, way, 40.0);
          sum(cloud_tone(&rays, [0.0; 3], &touch))
        });
        assert!(sunny > across + 3.0, "{cell:?} at {time}");
        assert!(across > lee + 3.0, "{cell:?} at {time}");
      }
      assert!(clouds > 20, "only {clouds} clouds at {time}");
    }
  }

  #[test]
  fn r714_far_away_a_step_has_the_light_of_its_slope() {
    // Close by a top and a side are told apart. From 200 blocks on they are
    // not, or the terraces of the evening were pink noise far away.
    let mood = mood_of(SkyLevels::CLEAR, (12_300, 230.0), DARK);
    let sky = layer_of(&mood, 12_300);
    let rays = rays_of(&sky, &mood, 230.0);
    let gap = |cell: (i64, i64), entry: f64| -> f64 {
      let [top, side] = [Direction::Up, Direction::East].map(|face| {
        let way = Vec3::new(0.5, 0.05, 1.0);
        let touch = touch_of(&rays, face, cell, way, entry);
        sum(cloud_tone(&rays, [0.0; 3], &touch))
      });
      (top - side).abs()
    };
    let mut near = 0.0_f64;
    for k in 0..1_024 {
      let cell = (k * 37, k);
      if rise_at(&rays, cell) > 0.0 {
        near = near.max(gap(cell, 40.0));
        assert!(gap(cell, 200.0) < 1e-9, "{cell:?}");
        assert!(gap(cell, 900.0) < 1e-9, "{cell:?}");
      }
    }
    assert!(near > 10.0, "{near} close by");
  }
}
