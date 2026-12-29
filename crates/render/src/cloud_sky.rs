//! CloudSky: what the time and the weather make of the clouds in one
//! frame (R587).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{DimensionType, Direction, Rgb, SectionPos, Vec3};
use haiku_world::{Clock, CLOUD_WIND};

use crate::cloud_map::{strength_of, MAP_BLOCKS};
use crate::cloud_puff::MOST_RISE;
use crate::cloud_veil::mixed;
use crate::dream_look::{
  dream_clock, DREAM_CLOUD, DREAM_CLOUD_GLOW, HEAPS_SHEET, HEAPS_SHORE,
  SEA_SHEET, SEA_SHORE,
};
use crate::renderer::{RAIN_BLEND, THUNDER_BLEND};
use crate::sky_renderer::{fog_colour, sun_direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of the underside of every cumulus, and of the middle of the
/// haze: y 192, by the owner's word (R587).
pub(crate) const CLOUD_BASE: f64 = DimensionType::OVERWORLD.cloud_height;

/// The number of values a cell of the map can hold (structural, R123).
pub(crate) const MAP_VALUES: usize = 256;

/// The height of a cumulus at its rim in blocks, so that it ends in a
/// step and not in a sheet (APPROX, R587).
pub(crate) const LEAST_RISE: f64 = 3.0;

/// The strength over which there is cloud in full rain. In clear weather
/// that is 0 (APPROX, R587).
const RAIN_SHORE: f64 = -0.50;

/// The strength over which there is cloud in a full thunderstorm (APPROX,
/// R587).
const STORM_SHORE: f64 = -0.62;

/// How much of the sky the haze of clear weather hides, straight up, where
/// it is thickest: a third (APPROX, R587).
const FAIR_HAZE: f64 = 1.0 / 3.0;

/// How much of the sky the haze of full rain hides where it is thinnest
/// (APPROX, R587).
const RAIN_SHEET: f64 = 0.80;

/// How much of the sky the haze of a full thunderstorm hides where it is
/// thinnest (APPROX, R587).
const STORM_SHEET: f64 = 0.92;

/// The grey the clouds blend toward in rain, 0.24 of white (L246, R587).
const RAIN_GREY: Rgb = Rgb::from_hex(0x3D_3D_3D);

/// The grey the clouds blend toward in thunder, 0.095 of white (L246,
/// R587).
const STORM_GREY: Rgb = Rgb::from_hex(0x18_18_18);

/// How far full rain blends the colour of the sky toward grey (L246).
const SKY_RAIN_BLEND: f32 = 0.6;

/// How far full thunder blends the colour of the sky toward grey (L246).
const SKY_STORM_BLEND: f32 = 0.94;

/// The grey of a rainy sky as a share of the colour of its clouds, which
/// is about what the closed sheet shows from below, so that the end of
/// the sheet does not stand out over the horizon (APPROX, R587).
const SKY_GREY: f32 = 0.92;

/// The clouds of clear weather by day: white (L87, L317).
const FAIR_CLOUD: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The light of the lowest and of the highest top of a cumulus: the
/// lower terraces lie a little in the shade (APPROX, R587).
const TOP_LIGHT: (f64, f64) = (0.93, 1.0);

/// The light of a side that looks north or south (APPROX, R587).
const ACROSS_LIGHT: f64 = 0.90;

/// The light of a side that looks east or west (APPROX, R587).
const ALONG_LIGHT: f64 = 0.85;

/// The light of the underside where the cloud is thinnest and where it is
/// thickest (APPROX, R587).
const UNDER_LIGHT: (f64, f64) = (0.83, 0.70);

/// The light of the haze and of the inside of a cloud (APPROX, R587).
const MIST_LIGHT: f64 = 0.97;

/// How much of the glow of sunrise and sunset reaches a side turned to
/// the sun (APPROX, R587).
const SUNWARD_GLOW: f64 = 1.0;

/// How much of that glow reaches a side turned from the sun (APPROX,
/// R587).
const LEEWARD_GLOW: f64 = 0.4;

/// How much of that glow reaches the underside, which a low sun lights
/// from below (APPROX, R587).
const UNDER_GLOW: f64 = 0.8;

/// How much of that glow reaches a top (APPROX, R587).
const TOP_GLOW: f64 = 0.5;

/// How much of that glow reaches the haze, the inside of a cloud, and a
/// side that looks north or south (APPROX, R587).
const OTHER_GLOW: f64 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of the cloud layer in one frame (R587).
///
/// It is worked out from the game's own clocks and levels alone, so a
/// pause stops the clouds, a reload finds them where they were, and the
/// weather comes and goes in the steps of its levels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CloudSky {
  /// The height of the cloud in whole blocks for each value of the map,
  /// 0 for no cloud.
  rises: [u8; MAP_VALUES],
  /// How far the wind has moved the map, east and south, in blocks.
  drift: (f64, f64),
  /// The share of the sky the haze hides where the map has none.
  sheet: f64,
  /// The colour of a top at its brightest.
  top: [f64; 3],
  /// The colour of an underside in full light.
  under: [f64; 3],
  /// The colour of a side that looks north or south.
  across: [f64; 3],
  /// The colour of a side that looks west.
  west: [f64; 3],
  /// The colour of a side that looks east.
  east: [f64; 3],
  /// The colour of the haze and of the inside of a cloud.
  mist: [f64; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudSky {
  /// The layer at `ticks` of the game time, with the part of a tick, in
  /// the `weather`, the rain and the thunder level.
  ///
  /// `clock` gives the light: the clouds are white by day and a dark
  /// blue-grey at night (L203), and take the red of sunrise and sunset
  /// (L205), which rain hides. `partial` is the part of a tick for the
  /// place of the sun.
  ///
  /// # Panics
  ///
  /// When a level of the weather or `partial` is outside 0 to 1.
  pub(crate) fn of(
    ticks: f64,
    weather: (f32, f32),
    clock: &Clock,
    partial: f32,
  ) -> CloudSky {
    let level = 0.0..=1.0;
    assert!(
      level.contains(&weather.0) && level.contains(&weather.1),
      "a weather level of {weather:?} is outside 0 to 1"
    );
    let (rain, thunder) = (f64::from(weather.0), f64::from(weather.1));
    let shore = in_weather((RAIN_SHORE, STORM_SHORE), (rain, thunder));
    let sheet = in_weather((RAIN_SHEET, STORM_SHEET), (rain, thunder));
    let day = rain_cloud(weather.0, weather.1);
    let light = fog_colour(day, clock.sky_color_factor());
    let glow = clock.horizon_glow().map(|(colour, alpha)| {
      (channels(colour), f64::from(alpha) * (1.0 - rain))
    });
    let sun = sun_direction(clock.sun_angle(partial));
    CloudSky::lit(ticks, (shore, sheet), light, glow, sun)
  }

  /// The layer of clear weather at `ticks` of the game time, with the part
  /// of a tick, under a sky that is shut as far as `closed` says, from 0 to
  /// 1 (`SkyMood::closed`, R710).
  ///
  /// The weather lies over it: `SkyMood` raises and darkens the clouds where
  /// they have gathered, and leaves the others as they are. Only the red of
  /// sunrise and sunset goes, as far as the sky is shut. At 0 this is what
  /// `of` gives without weather.
  pub(crate) fn under(
    ticks: f64,
    closed: f32,
    clock: &Clock,
    partial: f32,
  ) -> CloudSky {
    let light = fog_colour(FAIR_CLOUD, clock.sky_color_factor());
    let left = 1.0 - f64::from(closed);
    let glow = clock
      .horizon_glow()
      .map(|(colour, alpha)| (channels(colour), f64::from(alpha) * left));
    let sun = sun_direction(clock.sun_angle(partial));
    CloudSky::lit(ticks, (0.0, 0.0), light, glow, sun)
  }

  /// A layer of the dream at `ticks` of the game time, with the part of a
  /// tick: the closed sea under the island, or with `upper` the heaps over
  /// it (docs/aether_design.md, 4; APPROX, R617).
  ///
  /// The wind moves it as it moves the clouds of a world. Its light stands
  /// still, and neither the day clock of the world nor its weather has a
  /// say in it, so neither is asked for.
  pub(crate) fn dream(ticks: f64, upper: bool) -> CloudSky {
    let cover = if upper {
      (HEAPS_SHORE, HEAPS_SHEET)
    } else {
      (SEA_SHORE, SEA_SHEET)
    };
    let (colour, alpha) = DREAM_CLOUD_GLOW;
    let glow = Some((channels(colour), f64::from(alpha)));
    let sun = sun_direction(dream_clock().sun_angle(0.0));
    CloudSky::lit(ticks, cover, DREAM_CLOUD, glow, sun)
  }

  /// The layer at `ticks` of the game time that has cloud over the strength
  /// `cover.0` and whose haze hides `cover.1` of the sky where it is
  /// thinnest, in the light `light` (R587, R617).
  ///
  /// `glow` is the colour of a low sun, with channels from 0 to 255, and how
  /// strong it is, from 0 to 1. It reaches the side of the clouds that is
  /// turned to `sun`, the direction of the sun, more than the others.
  fn lit(
    ticks: f64,
    cover: (f64, f64),
    light: Rgb,
    glow: Option<([f64; 3], f64)>,
    sun: Vec3,
  ) -> CloudSky {
    let (shore, sheet) = cover;
    let rises = std::array::from_fn(|value| {
      rise_of(strength_of(value as u8), shore)
    });
    let light = channels(light);
    let tone = |shade: f64, reach: f64| -> [f64; 3] {
      let own = light.map(|channel| channel * shade);
      match glow {
        Some((colour, alpha)) => mixed(own, colour, alpha * reach),
        None => own,
      }
    };
    // The sun is in the east in the morning and in the west after noon.
    let morning = sun.x > 0.0;
    let (to_west, to_east) = if morning {
      (LEEWARD_GLOW, SUNWARD_GLOW)
    } else {
      (SUNWARD_GLOW, LEEWARD_GLOW)
    };
    CloudSky {
      rises,
      drift: (
        (CLOUD_WIND.0 * ticks).rem_euclid(MAP_BLOCKS),
        (CLOUD_WIND.1 * ticks).rem_euclid(MAP_BLOCKS),
      ),
      sheet,
      top: tone(1.0, TOP_GLOW),
      under: tone(1.0, UNDER_GLOW),
      across: tone(ACROSS_LIGHT, OTHER_GLOW),
      west: tone(ALONG_LIGHT, to_west),
      east: tone(ALONG_LIGHT, to_east),
      mist: tone(MIST_LIGHT, OTHER_GLOW),
    }
  }

  /// The height of the cloud in blocks where the map holds `value`, 0 for
  /// no cloud. A larger value never gives a lower cloud.
  pub(crate) fn rise(&self, value: u8) -> f64 {
    f64::from(self.rises[usize::from(value)])
  }

  /// How far the wind has moved the map, east and south, in blocks.
  pub(crate) fn drift(&self) -> (f64, f64) {
    self.drift
  }

  /// The share of the sky the haze hides, straight up, where the map
  /// holds the haze `thick`, from 0 to 1. Rain closes the sheet.
  pub(crate) fn haze(&self, thick: f64) -> f64 {
    let own = thick * FAIR_HAZE;
    own + (1.0 - own) * self.sheet
  }

  /// The colour of the haze and of the inside of a cloud, red, green and
  /// blue from 0 to 255.
  pub(crate) fn mist(&self) -> [f64; 3] {
    self.mist
  }

  /// The colour of the face of a cloud that looks toward `face`, on a
  /// column `rise` blocks high, red, green and blue from 0 to 255.
  ///
  /// The tops are the brightest, the higher the brighter, the sides are
  /// darker, and the underside is the darkest, the thicker the darker. A
  /// tower of the rain has the colour of a cloud of `MOST_RISE`, and
  /// `cloud_tone` lays the weather over it (R714).
  pub(crate) fn tone(&self, face: Direction, rise: f64) -> [f64; 3] {
    let high = (rise / MOST_RISE).min(1.0);
    let shaded = |tone: [f64; 3], light: (f64, f64)| -> [f64; 3] {
      tone.map(|c| c * (light.0 + (light.1 - light.0) * high))
    };
    match face {
      Direction::Up => shaded(self.top, TOP_LIGHT),
      Direction::Down => shaded(self.under, UNDER_LIGHT),
      Direction::North | Direction::South => self.across,
      Direction::West => self.west,
      Direction::East => self.east,
    }
  }
}

/// The colour of the clouds by day at the weather levels `rain` and
/// `thunder`: white, blended toward the greys of L246 as far as the light
/// is (APPROX, R587: L246 gives the greys and not how far).
pub(crate) fn rain_cloud(rain: f32, thunder: f32) -> Rgb {
  FAIR_CLOUD
    .lerp(RAIN_GREY, RAIN_BLEND * rain * (1.0 - thunder))
    .lerp(STORM_GREY, THUNDER_BLEND * thunder)
}

/// The colour `clear` of the open sky or of its fog, before the time of
/// day, at the weather levels `rain` and `thunder`: blended toward the
/// grey of the clouds (L246, R587).
pub(crate) fn rain_sky(clear: Rgb, rain: f32, thunder: f32) -> Rgb {
  let grey = rain_cloud(rain, thunder).scale(SKY_GREY);
  let blend =
    SKY_RAIN_BLEND * rain * (1.0 - thunder) + SKY_STORM_BLEND * thunder;
  clear.lerp(grey, blend)
}

/// Whether the section `pos` lies over the underside of the clouds. The
/// whole of a section lies on one side, since the clouds begin where a
/// section does.
///
/// What is translucent is drawn before the clouds on the far side of them
/// from the eye, and after them on its own side (R587).
pub(crate) fn over_clouds(pos: SectionPos) -> bool {
  f64::from(pos.min_block().y) >= CLOUD_BASE
}

/// The value of the weather `levels`, the rain and the thunder level: 0
/// in clear weather, the first of `full` in full rain, and the second in
/// a full thunderstorm. `Weather::thunder` is scaled by the rain already.
fn in_weather(full: (f64, f64), levels: (f64, f64)) -> f64 {
  let (rain, thunder) = levels;
  full.0 * rain * (1.0 - thunder) + full.1 * thunder
}

/// The height in whole blocks of a cloud of the strength `strength`, when
/// there is cloud over the strength `shore` (`CloudPuff`).
fn rise_of(strength: f64, shore: f64) -> u8 {
  if strength <= shore {
    return 0;
  }
  let share = ((strength - shore) / (1.0 - shore)).sqrt();
  (share * MOST_RISE).round().max(LEAST_RISE) as u8
}

/// The channels of `colour`, red, green and blue from 0 to 255.
fn channels(colour: Rgb) -> [f64; 3] {
  [colour.r, colour.g, colour.b].map(f64::from)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The clock at `ticks` of the day.
  fn clock_at(ticks: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(ticks);
    clock
  }

  /// The layer at noon of the first day in the weather `weather`.
  fn noon(weather: (f32, f32)) -> CloudSky {
    CloudSky::of(0.0, weather, &clock_at(6_000), 0.0)
  }

  /// The mean of the channels of `tone`.
  fn grey(tone: [f64; 3]) -> f64 {
    tone.iter().sum::<f64>() / 3.0
  }

  #[test]
  fn r587_the_clouds_begin_where_a_section_does() {
    // The renderer draws the translucent sections under the clouds and
    // those over them apart, so none may lie on both sides.
    assert_eq!(CLOUD_BASE, 192.0);
    assert_eq!(CLOUD_BASE % f64::from(haiku_core::SECTION_SIZE), 0.0);
    for (y, over) in [(-4, false), (0, false), (11, false), (12, true)] {
      let pos = SectionPos { x: 3, y, z: -2 };
      assert_eq!(over_clouds(pos), over, "section {y}");
    }
  }

  #[test]
  fn r587_a_stronger_cell_is_never_lower_in_any_weather() {
    for weather in [(0.0, 0.0), (0.4, 0.0), (1.0, 0.0), (1.0, 1.0)] {
      let sky = noon(weather);
      assert_eq!(sky.rise(0), 0.0, "the floor is never cloud");
      assert_eq!(sky.rise(255), MOST_RISE);
      for value in 1..=255_u8 {
        let (low, high) = (sky.rise(value - 1), sky.rise(value));
        assert!(low <= high, "{value} in {weather:?}");
        // The rim is a step of 3 blocks, and from there it goes on in
        // steps of one block at a time.
        let step = high - low;
        assert!(step <= 1.0 || (low == 0.0 && high <= 4.0), "{value}");
      }
    }
  }

  #[test]
  fn r587_rain_comes_and_goes_without_a_jump() {
    // The levels of the weather move by 0.01 a tick.
    let mut last = noon((0.0, 0.0));
    let clear = last.clone();
    for step in 1..=200_i32 {
      let part = f64::from(step.min(100)) / 100.0;
      let more = f64::from((step - 100).max(0)) / 100.0;
      let sky = noon((part as f32, more as f32));
      for value in 0..=255_u8 {
        let gap = sky.rise(value) - last.rise(value);
        let rim = last.rise(value) == 0.0 && sky.rise(value) <= 4.0;
        assert!((0.0..=1.0).contains(&gap) || rim, "{value} at {step}");
      }
      assert!((sky.sheet - last.sheet).abs() < 0.02);
      // Darker by two levels at the most. The colours are whole bytes, so
      // a step may also be one level the other way.
      let gap = grey(sky.mist()) - grey(last.mist());
      assert!((-2.5..=1.0).contains(&gap), "{gap} at step {step}");
      last = sky;
    }
    assert_eq!(last, noon((1.0, 1.0)));
    assert_ne!(last, clear);
  }

  #[test]
  fn r587_the_tops_are_bright_the_sides_darker_and_the_underside_darkest() {
    for weather in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
      let sky = noon(weather);
      let side = grey(sky.tone(Direction::North, 5.0));
      let end = grey(sky.tone(Direction::West, 5.0));
      assert_eq!(sky.tone(Direction::East, 5.0), sky.west, "at noon");
      for rise in [3.0, 10.0, 20.0] {
        assert!(grey(sky.tone(Direction::Up, rise)) > side);
        assert!(side > end);
        assert!(end > grey(sky.tone(Direction::Down, rise)));
      }
      let thin = grey(sky.tone(Direction::Down, 3.0));
      assert!(thin > grey(sky.tone(Direction::Down, 20.0)));
    }
    let white = noon((0.0, 0.0)).tone(Direction::Up, MOST_RISE);
    assert_eq!(white, [255.0; 3], "white by day");
  }

  #[test]
  fn r587_the_clouds_take_the_light_of_the_time_of_day() {
    // Without weather the colour is the one the clouds always had.
    let night = CloudSky::of(0.0, (0.0, 0.0), &clock_at(18_000), 0.0);
    let top = night.tone(Direction::Up, MOST_RISE);
    assert_eq!(top, [12.0, 16.0, 24.0], "a dark blue-grey");
    // At dusk the sun is in the west, and that side is the reddest.
    let dusk = CloudSky::of(0.0, (0.0, 0.0), &clock_at(12_400), 0.0);
    let red = |tone: [f64; 3]| tone[0] / tone[2];
    let west = red(dusk.tone(Direction::West, 8.0));
    let east = red(dusk.tone(Direction::East, 8.0));
    assert!(west > east && east > 1.0, "{west} and {east}");
    let dawn = CloudSky::of(0.0, (0.0, 0.0), &clock_at(100), 0.0);
    assert!(red(dawn.east) > red(dawn.west));
    // Under rain clouds there is no red light.
    let wet = CloudSky::of(0.0, (1.0, 0.0), &clock_at(12_400), 0.0);
    assert!(red(wet.west) <= 1.0);
  }

  #[test]
  fn r710_a_shut_sky_takes_the_red_of_the_evening_and_nothing_else() {
    for ticks in [100, 6_000, 12_400, 18_000] {
      let clock = clock_at(ticks);
      let clear = CloudSky::of(7.5, (0.0, 0.0), &clock, 0.25);
      let open = CloudSky::under(7.5, 0.0, &clock, 0.25);
      assert_eq!(open, clear, "no weather at {ticks}");
      let shut = CloudSky::under(7.5, 1.0, &clock, 0.25);
      assert_eq!(shut.rises, clear.rises);
      assert_eq!(shut.drift(), clear.drift());
      assert_eq!(shut.haze(0.4), clear.haze(0.4));
    }
    let clock = clock_at(12_400);
    let red = |closed: f32| {
      let tone = CloudSky::under(0.0, closed, &clock, 0.0).west;
      tone[0] / tone[2]
    };
    assert!(red(0.0) > red(0.5) && red(0.5) > red(1.0));
    assert!(red(1.0) <= 1.0);
  }

  #[test]
  fn r587_the_wind_moves_the_sky_a_block_a_second() {
    let at = |ticks: f64| {
      CloudSky::of(ticks, (0.0, 0.0), &clock_at(6_000), 0.0).drift()
    };
    assert_eq!(at(0.0), (0.0, 0.0));
    let (east, south) = at(200.0);
    assert!((east.hypot(south) - 10.0).abs() < 1e-9, "ten seconds");
    // After a year of play the drift is still one within the map.
    let (east, south) = at(630_720_000.5);
    assert!((0.0..MAP_BLOCKS).contains(&east));
    assert!((0.0..MAP_BLOCKS).contains(&south));
  }

  #[test]
  fn r587_rain_greys_the_sky_and_thunder_darkens_it_more() {
    let blue = Rgb::from_hex(0x78_A7_FF);
    assert_eq!(rain_sky(blue, 0.0, 0.0), blue);
    let rain = rain_sky(blue, 1.0, 0.0);
    let storm = rain_sky(blue, 1.0, 1.0);
    let spread = |c: Rgb| c.b - c.r;
    assert!(spread(blue) > spread(rain) && spread(rain) > spread(storm));
    assert!(rain.b > storm.b && storm.b > 0x60, "{rain:?} {storm:?}");
    assert_eq!(rain_cloud(1.0, 0.0), Rgb::from_hex(0xC2_C2_C2));
    assert_eq!(rain_cloud(1.0, 1.0), Rgb::from_hex(0x85_85_85));
  }

  #[test]
  fn r617_the_sea_has_no_hole_and_ends_under_the_lawn() {
    // The lawn is the layer 212, and who stands on it has his feet at 213.
    let sea = CloudSky::dream(0.0, false);
    for value in 0..=255_u8 {
      let rise = sea.rise(value);
      assert!((3.0..=MOST_RISE).contains(&rise), "{rise} at {value}");
      assert!(CLOUD_BASE + rise <= 212.0, "{value} reaches the lawn");
    }
    assert_eq!(sea.rise(0), 3.0, "a cloud where the map has the least");
    assert_eq!(sea.rise(255), MOST_RISE);
    // Its haze hides half of what is under it, and more where the map has
    // some, and never all.
    assert_eq!(sea.haze(0.0), 0.5);
    assert!((0.6..0.7).contains(&sea.haze(1.0)));
  }

  #[test]
  fn r617_the_heaps_over_the_island_are_those_of_clear_weather() {
    let heaps = CloudSky::dream(0.0, true);
    let fair = noon((0.0, 0.0));
    assert_eq!(heaps.rises, fair.rises);
    assert_eq!(heaps.sheet, fair.sheet);
    assert_eq!(heaps.rise(0), 0.0, "open sky between them");
  }

  #[test]
  fn r617_the_wind_moves_the_dream_and_its_light_stands_still() {
    let world = |ticks: f64| {
      CloudSky::of(ticks, (0.0, 0.0), &clock_at(6_000), 0.0).drift()
    };
    for upper in [false, true] {
      let first = CloudSky::dream(0.0, upper);
      let later = CloudSky::dream(98_765.25, upper);
      assert_eq!(first.drift(), (0.0, 0.0));
      assert_eq!(later.drift(), world(98_765.25), "the wind of a world");
      let still = CloudSky {
        drift: first.drift,
        ..later
      };
      assert_eq!(still, first, "nothing but the wind goes by the time");
      // The glow comes from the west, where the sun has set.
      let red = |tone: [f64; 3]| tone[0] / tone[2];
      assert!(red(first.west) > red(first.east) + 0.1);
      assert!(red(first.east) > 1.0);
    }
  }
}
