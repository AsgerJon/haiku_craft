//! SkyMood: what the hour and the weather make of one frame (R710, R718;
//! docs/sky_design.md, 8.2 and 8.8).
//!
//! Both ways of drawing start from it, so they cannot drift apart. While it
//! is plain the picture is the one there was before it, byte by byte, and
//! nothing is asked of it: by day, at night, in the dream, the End and the
//! Nether, in a fluid, for a blind player, and behind the menus.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Direction, Vec3};
use haiku_world::{Clock, SkyLevels};

use crate::cloud_puff::MOST_RISE;
use crate::cloud_sky::{rain_sky, CloudSky, CLOUD_BASE};
use crate::shower::{closed_by, Shower, SHOWER_ROWS};
use crate::shower_sky::ShowerSky;
use crate::sky_hour::SkyHour;
use crate::sky_renderer::sun_direction;
use crate::sky_tones::SkyTones;
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rows of `struct Twilight` in the shader (structural, R123).
pub(crate) const TWILIGHT_ROWS: usize = 21;

/// The lanes of one vec4 (structural, R123).
const LANES: usize = 4;

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The twilight and the weather of one frame (R710).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkyMood {
  /// The evening or the morning, or None by day, at night and under a shut
  /// sky.
  pub(crate) twilight: Option<TwilightTones>,
  /// The showers, or None while nothing has gathered.
  pub(crate) shower: Option<Shower>,
  /// How far the clouds have shut the sky, from 0 to 1 (`closed_by`). It
  /// goes where the rain level went: `SkyTones::of` and `rain_sky`.
  pub(crate) closed: f32,
  /// How much of a storm that shut sky is, from 0 to 1. It goes where the
  /// thunder level went.
  #[allow(dead_code)] // R718: the greys of a shut sky will ask for it.
  pub(crate) storm: f32,
  /// How hard it rains, from 0 to 1.
  pub(crate) rain: f32,
  /// How far the clouds have gathered, from 0 to 1.
  pub(crate) gather: f32,
  /// How far they have grown to thunderclouds, from 0 to 1.
  pub(crate) tower: f32,
  /// The unit direction of the sun.
  pub(crate) sun: Vec3,
  /// How open the sky is over the eye, from 0 in a cave to 1 (`openness`).
  pub(crate) open: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyMood {
  /// Neither twilight nor weather, with the sun straight up, for whoever
  /// needs a mood that lasts.
  pub(crate) const PLAIN: SkyMood = SkyMood {
    twilight: None,
    shower: None,
    closed: 0.0,
    storm: 0.0,
    rain: 0.0,
    gather: 0.0,
    tower: 0.0,
    sun: Vec3::new(0.0, 1.0, 0.0),
    open: 1.0,
  };

  /// Neither twilight nor weather, under the sun in the direction `sun`: the
  /// picture without any of this.
  pub(crate) fn plain(sun: Vec3) -> SkyMood {
    SkyMood {
      sun,
      ..SkyMood::PLAIN
    }
  }

  /// The mood of the open sky of the Overworld as long as no showers are
  /// built: the twilight of the world with the seed `seed` at `time`, the
  /// clock and the part of a tick, and nothing else (R718). `open` is how
  /// open the sky is over the eye.
  ///
  /// The rain keeps the look that it had, which goes by its level `rain`
  /// from 0 to 1, and the twilight lies over that look. As much of it goes
  /// as there is of the rain, so nothing jumps while the rain comes, and in
  /// full rain the mood is plain. Neither `closed` nor `rain` is set. They
  /// are for a sky that showers have shut (`of`): here the rain would count
  /// twice, and `is_plain` does not look at them.
  pub(crate) fn twilight_alone(
    seed: i64,
    time: (&Clock, f32),
    rain: f32,
    open: f64,
  ) -> SkyMood {
    let (clock, partial) = time;
    let shut = f64::from(rain);
    // The sun shows through the rain of today, so the tint of its picture
    // has to go with the rest, or it would turn white again in one frame.
    let paler = |channel: f64| channel + (1.0 - channel) * shut;
    let own = TwilightTones::of(seed, clock, partial, shut);
    let twilight = own.map(|tones| TwilightTones {
      sun_tint: tones.sun_tint.map(paler),
      ..tones
    });
    SkyMood {
      twilight,
      open,
      ..SkyMood::plain(sun_direction(clock.sun_angle(partial)))
    }
  }

  /// The mood of the Overworld at `levels` of the weather in the hour
  /// `hour`. By day and at night without weather it is plain.
  ///
  /// `Renderer` is to ask for it once the showers are drawn. Until then
  /// `twilight_alone` stands in its place, since a frame with rain in its
  /// mood would end in the passes that are not built.
  #[allow(dead_code)] // R718: it waits for the weather.
  pub(crate) fn of(levels: SkyLevels, hour: &SkyHour<'_>) -> SkyMood {
    let (clock, partial) = (hour.clock, hour.partial);
    let shut = closed_by(levels);
    let closed = shut as f32;
    let storm = levels.tower * closed;
    let sun = sun_direction(clock.sun_angle(partial));
    let twilight = TwilightTones::of(hour.seed, clock, partial, shut);
    let (sky, fog) = hour.colours;
    let greyed =
      (rain_sky(sky, closed, storm), rain_sky(fog, closed, storm));
    let facing = if sun.x < 0.0 {
      Direction::West
    } else {
      Direction::East
    };
    // The place of the clouds has no say in their colours.
    let clouds = CloudSky::under(0.0, closed, clock, partial);
    let shower = Shower::of(
      levels,
      &ShowerSky {
        height: hour.eye_y - CLOUD_BASE,
        sun,
        tones: SkyTones::of(clock, closed, greyed),
        day: clock.sky_color_factor(),
        side: clouds.tone(facing, MOST_RISE),
        twilight,
        render_blocks: hour.render_blocks,
        seconds: hour.seconds,
        flashes: hour.flashes,
      },
    );
    SkyMood {
      twilight,
      shower,
      closed,
      storm,
      rain: levels.rain,
      gather: levels.gather,
      tower: levels.tower,
      sun,
      open: hour.open,
    }
  }

  /// Whether the picture is the one without any of this.
  pub(crate) fn is_plain(&self) -> bool {
    self.twilight.is_none() && self.shower.is_none()
  }

  /// How much of the sky behind land that the fog has taken is seen through
  /// it, from 0 to 1 (`CloudRays::melted`; R718).
  ///
  /// By day such land has the one colour of the fog and hides the clouds
  /// behind it. In an evening and behind showers it hides nothing. So that
  /// it does not open in one frame, it opens as the twilight comes, or as
  /// the clouds gather. The dream has a plain mood and a haze of its own,
  /// through which all is seen.
  pub(crate) fn seen_through(&self) -> f64 {
    if self.is_plain() {
      return 1.0;
    }
    let level = self.twilight.as_ref().map_or(0.0, |tones| tones.level);
    level.max(f64::from(self.gather))
  }

  /// Whether the pass of the rain has something to do: it rains, or a last
  /// thin rain hangs in the air for a bow.
  pub(crate) fn has_rain(&self) -> bool {
    self
      .shower
      .is_some_and(|own| own.lane(1, 1) > 0.0 || own.lane(1, 2) > 0.0)
  }

  /// The rows of `struct Twilight` in `shaders/twilight.wgsl`, in the order
  /// of the text. Without a twilight they hold how far the sky is shut and
  /// how hard it rains, and a sun with no tint.
  pub(crate) fn twilight_rows(&self) -> [[f32; LANES]; TWILIGHT_ROWS] {
    use TwilightColour::{
      Deep, EmberFar, EmberNear, FarHigh, FarLow, FarMid, Halo, LitFar,
      LitNear, ShadeFar, ShadeNear, SunHigh, SunLow, SunMid, Zenith,
    };
    let Vec3 { x, y, z } = self.sun;
    let sun = row([x, y, z], f64::from(self.closed));
    let rain = f64::from(self.rain);
    let Some(t) = &self.twilight else {
      let mut rows = [[0.0; LANES]; TWILIGHT_ROWS];
      rows[8] = row([0.0; 3], self.open);
      rows[19] = sun;
      rows[20] = row([1.0; 3], rain);
      return rows;
    };
    let plain = |name: TwilightColour| {
      t.colour(name).map(|channel| channel / CHANNEL_MOST)
    };
    // The colours of the sky are squared, since they are mixed as light.
    let light = |name: TwilightColour, last: f64| {
      row(plain(name).map(|channel| channel * channel), last)
    };
    let as_is = |name: TwilightColour| row(plain(name), 0.0);
    let (high, shade) = (plain(SunHigh), plain(ShadeNear));
    let dark = std::array::from_fn(|k| 0.5 * (high[k] + shade[k]));
    [
      light(Zenith, t.level),
      light(Deep, t.side),
      light(SunHigh, t.under),
      light(SunMid, t.top),
      light(SunLow, t.graze),
      light(FarHigh, t.front),
      light(FarMid, t.glow),
      light(FarLow, t.shafts),
      light(Halo, self.open),
      as_is(Halo),
      as_is(SunMid),
      as_is(FarMid),
      as_is(LitNear),
      as_is(LitFar),
      as_is(EmberNear),
      as_is(EmberFar),
      as_is(ShadeNear),
      as_is(ShadeFar),
      row(dark, 0.0),
      sun,
      row(t.sun_tint, rain),
    ]
  }

  /// The rows of `struct Shower` in `shaders/shower.wgsl`, in the order of
  /// the text: `Shower::PLAIN_ROWS` while nothing has gathered.
  pub(crate) fn shower_rows(&self) -> [[f32; LANES]; SHOWER_ROWS] {
    self.shower.map_or(Shower::PLAIN_ROWS, |shower| shower.rows)
  }
}

/// Three lanes and the last one as the shader has them.
fn row(lanes: [f64; 3], last: f64) -> [f32; LANES] {
  let [x, y, z] = lanes;
  [x, y, z, last].map(|lane| lane as f32)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The clock at the tick `time` of the day 4.
  fn clock_at(time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    clock
  }

  /// The mood at `levels` at the tick `time` of the day 4, in the hour of
  /// the drawing tool.
  fn mood(levels: SkyLevels, time: u64) -> SkyMood {
    let clock = clock_at(time);
    SkyMood::of(levels, &SkyHour::reference(&clock))
  }

  #[test]
  fn r710_the_rows_of_a_twilight_are_those_of_the_drawing_tool() {
    let half = SkyLevels {
      rain: 0.5,
      thunder: 0.25,
      gather: 0.75,
      tower: 0.5,
      cover: 0.8,
      trace: 0.25,
    };
    let showers = SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover: 0.4,
      ..SkyLevels::CLEAR
    };
    let cases = [
      (
        mood(showers, 12_150),
        [
          [0.089_718, 0.106_442, 0.646_398, 1.0],
          [0.341_677, 0.087_313, 0.427_769, -1.0],
          [0.908_024, 0.162_591, 0.369_028, 0.9],
          [1.0, 0.220_12, 0.103_518, 0.525],
          [1.0, 0.338_55, 0.006_809, 0.786_111],
          [0.260_288, 0.153_537, 0.711_667, -1.825],
          [0.922_723, 0.218_465, 0.493_407, 0.914_286],
          [0.472_081, 0.174_465, 0.641_889, 1.0],
          [1.0, 0.458_477, 0.025_629, 1.0],
          [1.0, 0.677_109, 0.160_092, 0.0],
          [1.0, 0.469_169, 0.321_742, 0.0],
          [0.960_585, 0.467_402, 0.702_43, 0.0],
          [1.0, 0.666_866, 0.216_551, 0.0],
          [1.0, 0.487_276, 0.520_366, 0.0],
          [1.0, 0.367_094, 0.236_891, 0.0],
          [0.974_059, 0.320_375, 0.549_726, 0.0],
          [0.596_8, 0.277_553, 0.627_036, 0.0],
          [0.446_66, 0.306_823, 0.732_319, 0.0],
          [0.774_851, 0.340_389, 0.617_256, 0.0],
          [-0.999_647, -0.026_557, 0.0, 0.0],
          [1.0, 0.901_961, 0.705_882, 1.0],
        ],
      ),
      (
        mood(half, 12_400),
        [
          [0.068_547, 0.049_514, 0.502_833, 0.475_394],
          [0.251_197, 0.042_538, 0.322_434, -1.0],
          [0.807_788, 0.071_897, 0.307_626, 1.0],
          [0.992_536, 0.118_614, 0.102_321, 0.26],
          [1.0, 0.283_478, 0.005_626, 0.633_333],
          [0.192_094, 0.075_349, 0.568_726, -1.2],
          [0.814_852, 0.115_891, 0.410_728, 0.94],
          [0.342_705, 0.087_807, 0.529_237, 0.833_333],
          [1.0, 0.355_222, 0.012_145, 1.0],
          [1.0, 0.596_005, 0.110_203, 0.0],
          [0.996_261, 0.344_403, 0.319_877, 0.0],
          [0.902_692, 0.340_427, 0.640_881, 0.0],
          [1.0, 0.554_85, 0.189_333, 0.0],
          [0.963_626, 0.374_497, 0.512_799, 0.0],
          [0.979_312, 0.261_794, 0.280_927, 0.0],
          [0.899_135, 0.217_389, 0.547_893, 0.0],
          [0.511_831, 0.204_828, 0.560_72, 0.0],
          [0.365_802, 0.225_91, 0.657_23, 0.0],
          [0.705_3, 0.236_483, 0.557_68, 0.0],
          [-0.997_361, -0.072_602, 0.0, 0.524_606],
          [1.0, 0.901_961, 0.705_882, 0.5],
        ],
      ),
    ];
    for (case, (mood, want)) in cases.into_iter().enumerate() {
      let rows = mood.twilight_rows();
      for (index, (got, want)) in rows.into_iter().zip(want).enumerate() {
        let near = |(a, b): (&f32, f32)| (a - b).abs() < 2e-5;
        let same = got.iter().zip(want).all(near);
        assert!(same, "row {index} of {case}: {got:?} and {want:?}");
      }
    }
  }

  #[test]
  fn r710_a_clear_day_and_a_clear_night_are_plain() {
    for time in [730, 3_000, 6_000, 11_270, 14_192, 18_000, 21_808] {
      let own = mood(SkyLevels::CLEAR, time);
      assert!(own.is_plain() && !own.has_rain(), "tick {time}");
      assert_eq!(own, SkyMood::plain(own.sun), "tick {time}");
      assert_eq!(own.shower_rows(), SkyMood::PLAIN.shower_rows());
      let rows = own.twilight_rows();
      let mut want = SkyMood::PLAIN.twilight_rows();
      want[19] = rows[19];
      assert_eq!(rows, want, "only the sun has moved");
      assert_eq!((rows[0][3], rows[19][3]), (0.0, 0.0), "tick {time}");
    }
    let evening = mood(SkyLevels::CLEAR, 12_300);
    assert!(!evening.is_plain() && evening.shower.is_none());
  }

  /// The mood without showers at the tick `time` of the day 4 in the rain
  /// `rain`, in the world of the drawing tool, under trees (R718).
  fn alone(time: u64, rain: f32) -> SkyMood {
    SkyMood::twilight_alone(3, (&clock_at(time), 0.0), rain, 0.75)
  }

  #[test]
  fn r718_by_day_at_night_and_in_full_rain_the_mood_is_plain() {
    for time in [730, 3_000, 6_000, 11_270, 14_192, 18_000, 21_808] {
      let own = alone(time, 0.0);
      assert!(own.is_plain() && !own.has_rain(), "tick {time}");
      let plain = SkyMood {
        open: 0.75,
        ..SkyMood::plain(own.sun)
      };
      assert_eq!(own, plain, "tick {time}");
    }
    for time in [0, 200, 11_600, 12_300, 13_800, 23_600] {
      assert!(!alone(time, 0.0).is_plain(), "tick {time}");
      assert!(!alone(time, 0.999).is_plain(), "tick {time}");
      assert!(alone(time, 1.0).is_plain(), "tick {time}");
    }
  }

  #[test]
  fn r718_a_clear_evening_is_the_one_of_the_weather_to_come() {
    for time in [100, 11_800, 12_300, 13_900, 23_700] {
      let clock = clock_at(time);
      let hour = SkyHour::reference(&clock);
      let own = SkyMood::twilight_alone(3, (&clock, 0.0), 0.0, hour.open);
      assert_eq!(own, SkyMood::of(SkyLevels::CLEAR, &hour), "tick {time}");
    }
  }

  #[test]
  fn r718_the_twilight_goes_as_the_rain_comes_and_counts_it_once() {
    let clear = alone(12_100, 0.0).twilight.expect("it is evening");
    assert_eq!(clear.level, 1.0);
    let mut last = clear.level;
    // The level of the rain moves by 0.01 a tick.
    for step in 1..100_u8 {
      let rain = f32::from(step) / 100.0;
      let own = alone(12_100, rain);
      let tones = own.twilight.expect("some of it is left");
      let lost = last - tones.level;
      assert!((0.009..0.011).contains(&lost), "{lost} at {rain}");
      last = tones.level;
      // Its colours stay, and the sun goes back to its own white with it.
      assert_eq!(tones.colours, clear.colours);
      for (now, whole) in tones.sun_tint.iter().zip(clear.sun_tint) {
        let want = 1.0 - (1.0 - whole) * (1.0 - f64::from(rain));
        assert!((now - want).abs() < 1e-9, "{now} and {want} at {rain}");
      }
      // The rest of the frame has the rain from elsewhere.
      assert!(own.shower.is_none() && !own.has_rain());
      assert_eq!((own.closed, own.storm, own.rain), (0.0, 0.0, 0.0));
    }
  }

  #[test]
  fn r718_land_in_the_fog_opens_with_the_twilight_or_the_clouds() {
    assert_eq!(SkyMood::PLAIN.seen_through(), 1.0, "the dream");
    let hours = [
      (11_271, 0.0),
      (11_600, 0.0),
      (12_300, 0.0),
      (12_300, 0.4),
      (14_100, 0.0),
    ];
    for (time, rain) in hours {
      let own = alone(time, rain);
      let level = own.twilight.expect("it is evening").level;
      assert_eq!(own.seen_through(), level, "tick {time}, rain {rain}");
    }
    assert!(alone(11_271, 0.0).seen_through() < 1e-4, "no jump");
    assert_eq!(alone(12_300, 0.0).seen_through(), 1.0);
    let gathering = SkyLevels {
      gather: 0.25,
      cover: 0.4,
      ..SkyLevels::CLEAR
    };
    assert_eq!(mood(gathering, 6_000).seen_through(), 0.25);
  }

  #[test]
  fn r710_a_shut_sky_has_no_evening_and_showers_keep_theirs() {
    let rain = |cover: f32| SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover,
      ..SkyLevels::CLEAR
    };
    let shut = mood(rain(1.1), 12_300);
    assert!(shut.twilight.is_none() && shut.has_rain());
    assert_eq!((shut.closed, shut.storm, shut.rain), (1.0, 0.0, 1.0));
    let showers = mood(rain(0.35), 12_300);
    assert_eq!(showers.closed, 0.0, "it is blue between them");
    let level = showers.twilight.expect("the evening is there").level;
    assert_eq!(level, 1.0);
    // The last thin rain asks for the pass too, clouds alone do not.
    let gone = SkyLevels {
      rain: 0.0,
      gather: 0.5,
      ..rain(0.35)
    };
    assert!(!mood(gone, 9_000).has_rain());
    let trace = SkyLevels { trace: 0.3, ..gone };
    assert!(mood(trace, 9_000).has_rain());
  }

  #[test]
  fn r710_the_shader_reads_the_twilight_rows_in_the_order_written() {
    let source = include_str!("shaders/twilight.wgsl");
    let start = source.find("struct Twilight {").expect("it is there");
    let body = &source[start..];
    let names: Vec<&str> = body[..body.find('}').expect("it ends")]
      .lines()
      .skip(1)
      .map(str::trim)
      .filter(|line| !line.starts_with("//"))
      .map(|line| line.strip_suffix(": vec4<f32>,").expect("a vec4 of f32"))
      .collect();
    let written = [
      "zenith",
      "deep",
      "sun_high",
      "sun_mid",
      "sun_low",
      "far_high",
      "far_mid",
      "far_low",
      "halo",
      "glow",
      "mist_near",
      "mist_far",
      "lit_near",
      "lit_far",
      "ember_near",
      "ember_far",
      "shade_near",
      "shade_far",
      "shaft_dark",
      "sun",
      "sun_tint",
    ];
    assert_eq!(names, written);
    assert_eq!(names.len(), TWILIGHT_ROWS);
  }
}
