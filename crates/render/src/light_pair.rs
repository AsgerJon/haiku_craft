//! LightPair: the lights of one frame (R710; docs/sky_design.md, 2.8, 3.3
//! and 8.5): that where no cloud has gathered, that under the rain clouds,
//! and that at the eye. An evening makes them warm (R713).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_world::FALL_FROM;

use crate::cloud_veil::mixed;
use crate::fog::{channels_of, rgb_of};
use crate::light_map::LightMap;
use crate::overhead::Overhead;
use crate::renderer::{RAIN_BLEND, THUNDER_BLEND};
use crate::shower::{Shower, SHOWER_ROWS};
use crate::sky_constants::{
  FLASH_LAND, FLASH_LAND_BLOCKS, FLASH_TONE, LESS_LILAC,
};
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour of the sky's light at night (L204).
const NIGHT_LIGHT_RGB: Rgb = Rgb::from_hex(0x7A_7AFF);

/// The factor of the sky's light at night (L204).
const NIGHT_LIGHT_FACTOR: f32 = 0.24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The light maps of one frame (R710). Without weather, and in every place
/// that has none, all three are the same.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LightPair {
  /// The light where no cloud has gathered.
  pub(crate) dry: LightMap,
  /// The light under clouds that have gathered.
  pub(crate) wet: LightMap,
  /// The light at the eye, by the clouds over it. The creatures, the hand
  /// and the batches take it, since they are close to the eye.
  pub(crate) here: LightMap,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightPair {
  /// The one light `light` everywhere.
  pub(crate) fn one(light: LightMap) -> LightPair {
    LightPair {
      dry: light.clone(),
      wet: light.clone(),
      here: light,
    }
  }

  /// The lights under the open sky of the Overworld.
  ///
  /// `clear` is the colour and the factor of the sky's light by the clock
  /// (`Clock::light_tint`), and `weather` the rain and the thunder level.
  /// `over` has the clouds over the eye and what the hour and the weather
  /// make of the frame. `room` is the brightness of the settings and the
  /// ambient light, as `LightMap::build_in` takes them.
  ///
  /// While no cloud has gathered there is one light, that of `weather`. Once
  /// some have, the two go by the levels of the mood: under the clouds it is
  /// the light of L246, and beside them that of a clear day, or in a storm
  /// that of rain, so that nobody stands in bright sunshine while the world
  /// counts the hour as dark (docs/sky_design.md, 3.3; R713).
  pub(crate) fn under_the_sky(
    clear: (Rgb, f32),
    weather: (f32, f32),
    over: &Overhead<'_>,
    room: (f32, [f32; 3]),
  ) -> LightPair {
    let mood = over.mood();
    let clear = match &mood.twilight {
      Some(tones) => (evening_tint(clear.0, tones), clear.1),
      None => clear,
    };
    let (gamma, ambient) = room;
    let light = |rain: f32, thunder: f32, less: f64| {
      let (colour, factor) = weathered_light(clear, rain, thunder, less);
      LightMap::build_in(factor, colour, gamma, ambient)
    };
    let Some(shower) = &mood.shower else {
      return LightPair::one(light(weather.0, weather.1, 0.0));
    };
    let flash = flash_on_land(shower);
    let dry = light(mood.tower, 0.0, LESS_LILAC).lit_up(flash);
    let wet = light(mood.gather, mood.tower, LESS_LILAC).lit_up(flash);
    let here = dry.toward(&wet, shade_over(over, Vec3::ZERO));
    LightPair { dry, wet, here }
  }

  /// The light at the levels `block` and `sky` where the clouds overhead
  /// have swollen as far as `swell` says, from 0 to 1. With 0 it takes one
  /// sample, as before there were showers.
  pub(crate) fn sample(&self, block: f32, sky: f32, swell: f32) -> Rgb {
    let dry = self.dry.sample(block, sky);
    if swell <= 0.0 {
      return dry;
    }
    dry.lerp(self.wet.sample(block, sky), swell)
  }
}

/// How much of the light under rain clouds, `LightPair::wet`, a place takes
/// that lies at `place` from the eye, from 0 to 1: how far the clouds over
/// it have swollen, a little inside of the shower. 0 while nothing has
/// gathered (`vs_section` in terrain.wgsl; docs/sky_design.md, 3.3; R713).
pub(crate) fn shade_over(over: &Overhead<'_>, place: Vec3) -> f32 {
  let shower = over.mood().shower.as_ref();
  let depth = over.depth_over(place);
  depth.zip(shower).map_or(0.0, |(depth, shower)| {
    shower.swell(depth - FALL_FROM) as f32
  })
}

/// The colour and the factor of the sky's light after the weather: `clear`,
/// those of the clock, blended toward those of the night by the stronger of
/// `rain` and `thunder` (L246, R572). `Weather::thunder` is already scaled
/// by the rain, so in a storm both are high, and their sum would darken
/// twice. `less` is that of `weathered_tint`.
fn weathered_light(
  clear: (Rgb, f32),
  rain: f32,
  thunder: f32,
  less: f64,
) -> (Rgb, f32) {
  let (colour, factor) = clear;
  let blend = (RAIN_BLEND * rain).max(THUNDER_BLEND * thunder);
  (
    weathered_tint(colour, blend, less),
    factor + (NIGHT_LIGHT_FACTOR - factor) * blend,
  )
}

/// The colour `clear` of the sky's light, `blend` of the way toward that of
/// the night (L246), with the share `less` of its lilac left out, from 0 to
/// 1. On white snow that lilac turns the ground lavender, and falling snow
/// would show it in every cold land. The strongest channel stays, so nobody
/// sees less and no rule about light changes (docs/sky_design.md, 3.3;
/// R713).
fn weathered_tint(clear: Rgb, blend: f32, less: f64) -> Rgb {
  let tint = clear.lerp(NIGHT_LIGHT_RGB, blend);
  if blend <= 0.0 || less <= 0.0 {
    return tint;
  }
  let most = strongest(channels_of(tint));
  let plain = as_strong(channels_of(clear), most);
  rgb_of(as_strong(mixed(channels_of(tint), plain, less), most))
}

/// The colour `clear` of the sky's light in the twilight `tones`: warm by
/// the light on the clouds, with the strongest channel that it had, so that
/// nobody sees less in an evening than before (docs/sky_design.md, 2.8;
/// R713).
fn evening_tint(clear: Rgb, tones: &TwilightTones) -> Rgb {
  let own = channels_of(clear);
  let most = strongest(own);
  let lit = mixed(
    tones.colour(TwilightColour::LitNear),
    tones.colour(TwilightColour::LitFar),
    0.5,
  );
  let share = tones.warm * tones.level;
  rgb_of(as_strong(mixed(own, as_strong(lit, most), share), most))
}

/// The strongest of the three channels of a colour.
fn strongest(colour: [f64; 3]) -> f64 {
  colour[0].max(colour[1]).max(colour[2])
}

/// The hue of `colour` with `most` for its strongest channel.
///
/// # Panics
///
/// When `colour` is black, which has no hue.
fn as_strong(colour: [f64; 3], most: f64) -> [f64; 3] {
  let own = strongest(colour);
  assert!(own > 0.0, "a light that is black has no hue");
  colour.map(|channel| channel / own * most)
}

/// How much of itself the light of the sky on the land gets more by the
/// lightnings of `shower`, for each channel: by how far away they are over
/// the ground from the eye (docs/sky_design.md, 3.6; R713).
fn flash_on_land(shower: &Shower) -> [f32; 3] {
  let light = |number: usize| {
    let [east, south, _, strength] =
      shower.rows[SHOWER_ROWS - 2 + number].map(f64::from);
    let away = east.hypot(south) / FLASH_LAND_BLOCKS;
    strength * (-away * away).exp()
  };
  let more = FLASH_LAND * (light(0) + light(1)).min(1.0);
  FLASH_TONE.map(|channel| (channel * more) as f32)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::light_map::OVERWORLD_AMBIENT;
  use crate::sky_mood::SkyMood;

  // This replaces `weather_takes_r10_levels_off_the_sky_light`: R10 counts
  // the levels of the game rules, and the light that is drawn follows L246.
  #[test]
  fn r572_weather_blends_the_sky_light_toward_that_of_the_night() {
    let white = Rgb::from_hex(0xFF_FF_FF);
    let factor = |clear: f32, rain: f32, thunder: f32| {
      weathered_light((white, clear), rain, thunder, 0.0).1
    };
    assert_eq!(factor(1.0, 0.0, 0.0), 1.0);
    assert!((factor(1.0, 1.0, 0.0) - 0.7625).abs() < 1e-6);
    // In a storm the rain is full too, and only the thunder counts.
    assert!((factor(1.0, 1.0, 1.0) - 0.599_219).abs() < 1e-5);
    // The night is as dark as the light of the sky gets.
    for (rain, thunder) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
      let night = factor(NIGHT_LIGHT_FACTOR, rain, thunder);
      assert!((night - NIGHT_LIGHT_FACTOR).abs() < 1e-6, "{night}");
    }
    let (clear, _) = weathered_light((white, 1.0), 0.0, 0.0, 0.0);
    assert_eq!(clear, white);
    let (storm, _) = weathered_light((white, 1.0), 1.0, 1.0, 0.0);
    assert_eq!(storm, white.lerp(NIGHT_LIGHT_RGB, THUNDER_BLEND));
  }

  #[test]
  fn r710_under_a_plain_sky_there_is_the_one_light_of_before() {
    let white = Rgb::from_hex(0xFF_FF_FF);
    let over = Overhead::new(None, Vec3::ZERO, &SkyMood::PLAIN);
    let room = (0.5, OVERWORLD_AMBIENT);
    for (rain, thunder) in [(0.0, 0.0), (0.4, 0.0), (1.0, 1.0)] {
      let pair =
        LightPair::under_the_sky((white, 1.0), (rain, thunder), &over, room);
      let (colour, factor) =
        weathered_light((white, 1.0), rain, thunder, 0.0);
      let want = LightMap::build_in(factor, colour, room.0, room.1);
      assert_eq!(pair, LightPair::one(want.clone()));
      for (block, sky) in [(0.0, 15.0), (3.5, 7.25), (15.0, 0.0)] {
        let own = want.sample(block, sky);
        assert_eq!(pair.sample(block, sky, 0.0), own);
        assert_eq!(pair.sample(block, sky, 1.0), own);
      }
    }
  }

  #[test]
  fn r710_a_place_takes_from_both_lights_by_the_clouds_over_it() {
    let grey = |hex: u32| {
      LightMap::build_in(1.0, Rgb::from_hex(hex), 0.0, [0.0; 3])
    };
    let pair = LightPair {
      dry: grey(0xC0_C0_C0),
      wet: grey(0x40_40_40),
      here: grey(0xC0_C0_C0),
    };
    let red = |swell: f32| pair.sample(0.0, 15.0, swell).r;
    assert_eq!((red(0.0), red(0.5), red(1.0)), (0xC0, 0x80, 0x40));
  }

  use crate::cloud_map::CloudMap;
  use crate::cloud_sky::CloudSky;
  use crate::sky_hour::SkyHour;
  use haiku_world::{Clock, SkyLevels};

  /// The brightness of the settings and the ambient light of the drawing
  /// tool (R713).
  const ROOM: (f32, [f32; 3]) = (0.5, OVERWORLD_AMBIENT);

  /// Rain over four tenths of the land (R713).
  const SHOWERS: SkyLevels = SkyLevels {
    rain: 1.0,
    thunder: 0.0,
    gather: 1.0,
    tower: 0.0,
    cover: 0.4,
    trace: 0.0,
  };

  /// The clock at the tick `time` of the day 4 (R713).
  fn clock_at(time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    clock
  }

  /// The lights at `levels` at the tick `time` of the day 4 under no clouds
  /// that are known, with the lightnings `flashes` (R713).
  fn lights_at(
    levels: SkyLevels,
    time: u64,
    flashes: [[f32; 4]; 2],
  ) -> LightPair {
    let clock = clock_at(time);
    let hour = SkyHour {
      flashes,
      ..SkyHour::reference(&clock)
    };
    let mood = SkyMood::of(levels, &hour);
    let over = Overhead::new(None, Vec3::ZERO, &mood);
    let weather = (levels.rain, levels.thunder);
    LightPair::under_the_sky(clock.light_tint(), weather, &over, ROOM)
  }

  /// Whether no channel of `got` is more than a level from `want` (R713).
  fn alike(got: Rgb, want: [f64; 3]) -> bool {
    let mut pairs = channels_of(got).into_iter().zip(want);
    pairs.all(|(a, b)| (a - b).abs() <= 1.0)
  }

  /// No lightning (R713).
  const DARK: [[f32; 4]; 2] = [[0.0; 4]; 2];

  #[test]
  fn r713_the_two_lights_are_those_of_the_drawing_tool() {
    // The light under the open sky, where no cloud has gathered and under
    // rain clouds: in showers, in half a storm, and in a storm.
    let half = SkyLevels {
      rain: 0.5,
      thunder: 0.25,
      gather: 0.75,
      tower: 0.5,
      cover: 0.8,
      trace: 0.25,
    };
    let storm = SkyLevels {
      thunder: 1.0,
      tower: 1.0,
      cover: 0.7,
      ..SHOWERS
    };
    let cases = [
      ((SHOWERS, 6_000), [255.0; 3], [217.0, 217.0, 230.0]),
      ((half, 6_000), [239.0, 239.0, 245.0], [224.0, 224.0, 234.0]),
      ((storm, 6_000), [217.0, 217.0, 230.0], [189.0, 189.0, 207.0]),
      ((SHOWERS, 18_000), [71.0, 71.0, 129.0], [71.0, 71.0, 129.0]),
    ];
    for ((levels, time), dry, wet) in cases {
      let pair = lights_at(levels, time, DARK);
      let (open, under) =
        (pair.dry.sample(0.0, 15.0), pair.wet.sample(0.0, 15.0));
      assert!(alike(open, dry), "{open:?} for {dry:?} at {time}");
      assert!(alike(under, wet), "{under:?} for {wet:?} at {time}");
      assert_eq!(pair.here, pair.dry, "no cloud is over the eye");
    }
  }

  #[test]
  fn r713_the_strongest_channel_of_the_light_is_that_of_today() {
    // By L246 with all of its lilac and with a part of it left out, at noon,
    // at dusk and at night, in rain and in a storm.
    let most = |c: Rgb| c.r.max(c.g).max(c.b);
    for time in [6_000, 11_900, 12_300, 12_600, 18_000, 23_800] {
      let clock = clock_at(time);
      let clear = clock.light_tint();
      let hour = SkyHour::reference(&clock);
      let evening = SkyMood::of(SkyLevels::CLEAR, &hour)
        .twilight
        .map_or(clear, |tones| (evening_tint(clear.0, &tones), clear.1));
      for (rain, thunder) in [(0.0, 0.0), (0.4, 0.0), (1.0, 0.0), (1.0, 1.0)]
      {
        let table = |clear: (Rgb, f32), less: f64| {
          let (tint, factor) = weathered_light(clear, rain, thunder, less);
          LightMap::build_in(factor, tint, 0.5, OVERWORLD_AMBIENT)
        };
        // An evening alone, and the lilac alone.
        let pairs = [
          (table(clear, 0.0), table(clear, LESS_LILAC)),
          (table(evening, 0.0), table(evening, LESS_LILAC)),
        ];
        for (was, now) in pairs {
          for (index, (a, b)) in
            was.colours().iter().zip(now.colours()).enumerate()
          {
            // With a lamp near by it may be more, since the light of the sky
            // is nearer to the hue of the lamp.
            let same = index >= 16 || most(*a) == most(*b);
            assert!(same && most(*b) >= most(*a), "{a:?} and {b:?}");
          }
        }
      }
      let own = weathered_light(clear, 0.0, 0.0, 0.0).0;
      assert_eq!(most(evening.0), most(own), "at tick {time}");
    }
  }

  #[test]
  fn r713_an_evening_is_warm_on_the_land() {
    // The hue of the drawing tool, 217, 174 and 191, as strong as white.
    let clock = clock_at(12_150);
    let mood = SkyMood::of(SkyLevels::CLEAR, &SkyHour::reference(&clock));
    let tones = mood.twilight.expect("it is evening");
    let (tint, _) = clock.light_tint();
    let warm = evening_tint(tint, &tones);
    assert!(alike(warm, [255.0, 204.5, 224.4]), "{warm:?}");
    let pair = lights_at(SkyLevels::CLEAR, 12_150, DARK);
    assert_eq!(pair, LightPair::one(pair.here.clone()), "one light");
    let open = pair.here.sample(0.0, 15.0);
    assert!(alike(open, [213.0, 173.0, 189.0]), "{open:?}");
    // In a cave there is no evening.
    let day = lights_at(SkyLevels::CLEAR, 9_000, DARK);
    assert_eq!(pair.here.sample(7.0, 0.0), day.here.sample(7.0, 0.0));
  }

  #[test]
  fn r713_the_light_at_the_eye_goes_by_the_clouds_over_it() {
    let clock = clock_at(6_000);
    let map = CloudMap::title();
    let sky = CloudSky::dream(0.0, false);
    let light_under = |cover: f32| {
      let levels = SkyLevels { cover, ..SHOWERS };
      let mood = SkyMood::of(levels, &SkyHour::reference(&clock));
      let over = Overhead::new(Some((map, &sky)), Vec3::ZERO, &mood);
      let shade = shade_over(&over, Vec3::ZERO);
      let tint = clock.light_tint();
      let pair = LightPair::under_the_sky(tint, (1.0, 0.0), &over, ROOM);
      (shade, pair)
    };
    // Rain clouds over all of the land.
    let (shade, pair) = light_under(1.15);
    assert_eq!((shade, &pair.here), (1.0, &pair.wet));
    // The edge of a shower over the eye: the cell has the readiness 126.
    let (shade, pair) = light_under(0.45);
    assert!((shade - 0.353).abs() < 0.002, "{shade}");
    assert_eq!(pair.here, pair.dry.toward(&pair.wet, shade));
    // Clouds that rain nowhere yet.
    let (shade, pair) = light_under(0.0);
    assert_eq!((shade, &pair.here), (0.0, &pair.dry));
    assert_ne!(pair.dry, pair.wet);
  }

  #[test]
  fn r713_a_lightning_lights_the_land_at_night() {
    let storm = SkyLevels {
      thunder: 1.0,
      tower: 1.0,
      cover: 0.7,
      ..SHOWERS
    };
    // 80 blocks east of the eye and 30 north, as the drawing tool had it.
    let flash = [[80.0, -30.0, 34.0, 1.0], [0.0; 4]];
    let lit = lights_at(storm, 18_000, flash);
    let open = lit.wet.sample(0.0, 15.0);
    assert!(alike(open, [89.33, 89.82, 166.59]), "{open:?}");
    let dark = lights_at(storm, 18_000, DARK);
    for level in [0.0, 6.0, 15.0] {
      let cave = lit.dry.sample(level, 0.0);
      assert_eq!(cave, dark.dry.sample(level, 0.0), "none in a cave");
    }
    // Two of them are no more than one can be.
    let both = lights_at(storm, 18_000, [flash[0], flash[0]]);
    let most = both.wet.sample(0.0, 15.0);
    assert!(most.b >= open.b && most.b <= 168, "{most:?}");
  }
}
