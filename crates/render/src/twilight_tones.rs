//! TwilightTones: what one frame of a sunrise or a sunset is made of (R710;
//! docs/sky_design.md, 2.1 to 2.3).
//!
//! No two evenings are the same: the seed and the number of the day decide
//! how much of each kind is in one. All of it is worked out once a frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::mix64;
use haiku_world::Clock;

use crate::cloud_map::smooth_step;
use crate::twilight_colour::{TwilightColour, COLOURS};
use crate::twilight_keys::{
  colours_at, sun_tint_at, value_at, COMES, FRONT, GLOW, GOES, GRAZE, KINDS,
  SHAFTS, TOP, UNDER, WARM,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks of the day at which the sun goes under.
const SUNSET: f64 = 12_000.0;

/// Noon: until then the morning is nearer than the evening.
const NOON: f64 = 6_000.0;

/// Midnight: from then on the morning is nearer again, and it is that of
/// the next day.
const MIDNIGHT: f64 = 18_000.0;

/// The ticks of a day, as a float.
const DAY: f64 = haiku_core::TICKS_PER_DAY as f64;

/// What sets the evenings of a world apart from everything else that its
/// seed decides (own value, R710).
const DAY_SALT: u64 = 0x5457_494C_4947_4854;

/// How many kinds of an evening there are. They come first among the tables,
/// and the morning after them.
const EVENINGS: u64 = 3;

/// The table of a morning.
const DAWN: usize = 3;

/// The most of a second kind that an evening has (APPROX, R710).
const SECOND_KIND: f64 = 0.40;

/// The most of the evening of its day that a morning has (APPROX, R710).
const EVENING_IN_DAWN: f64 = 0.40;

/// How far the green of all colours goes up or down with the day, which
/// makes them more golden or more rose: in the middle, and to each side
/// (APPROX, R710).
const TILT: (f64, f64) = (-0.015, 0.04);

/// The largest of 16 bits, by which a part of the dice becomes a share.
const SHARE_MOST: f64 = 65_535.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The colours and the levels that all pixels of a twilight share (R710).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TwilightTones {
  /// How much of the look there is, over 0 and up to 1.
  pub(crate) level: f64,
  /// 1 with the sun in the east, else -1.
  pub(crate) side: f64,
  /// The colours in the order of `TwilightColour`, 0 to 255.
  pub(crate) colours: [[f64; 3]; COLOURS],
  /// What the picture of the sun is multiplied by, 0 to 1.
  pub(crate) sun_tint: [f64; 3],
  /// How much of the sun reaches the underside of a cloud.
  pub(crate) under: f64,
  /// How much of it reaches a top.
  pub(crate) top: f64,
  /// How much cloud on the way to the sun takes of the light.
  pub(crate) graze: f64,
  /// Where the light on the clouds has half gone, from -1 opposite the sun
  /// to 1 before it.
  pub(crate) front: f64,
  /// How strong the glow about the sun is.
  pub(crate) glow: f64,
  /// How strong the shafts of light are.
  pub(crate) shafts: f64,
  /// How warm the light on the land is.
  pub(crate) warm: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TwilightTones {
  /// The twilight of the world with the seed `seed` at `clock` and the part
  /// `partial` of a tick, under a sky that is shut as far as `closed` says,
  /// from 0 to 1. None by day, at night, and under a shut sky.
  pub(crate) fn of(
    seed: i64,
    clock: &Clock,
    partial: f32,
    closed: f64,
  ) -> Option<TwilightTones> {
    let time =
      clock.day_time() as f64 + clock.partial + f64::from(partial);
    let down = ticks_down(time);
    let level = level_at(down) * (1.0 - closed);
    if level <= 0.0 {
      return None;
    }
    let morning = is_morning(time);
    let day = clock.day() + u64::from(time >= MIDNIGHT);
    let (shares, tilt) = kinds_of(seed, day, morning);
    let green = 1.0 + TILT.0 + TILT.1 * tilt;
    Some(TwilightTones {
      level,
      side: if morning { 1.0 } else { -1.0 },
      colours: colours_at(down, shares, green),
      sun_tint: sun_tint_at(down),
      under: value_at(UNDER, down),
      top: value_at(TOP, down),
      graze: value_at(GRAZE, down),
      front: value_at(FRONT, down),
      glow: value_at(GLOW, down),
      shafts: value_at(SHAFTS, down),
      warm: value_at(WARM, down),
    })
  }

  /// The colour `name`, 0 to 255.
  pub(crate) fn colour(&self, name: TwilightColour) -> [f64; 3] {
    self.colours[name as usize]
  }
}

/// The ticks since the sun went under at the tick `time` of the day, or
/// those until it comes up.
fn ticks_down(time: f64) -> f64 {
  if time < NOON {
    -time
  } else if time < MIDNIGHT {
    time - SUNSET
  } else {
    DAY - time
  }
}

/// Whether the nearer end of the day at the tick `time` is its morning.
fn is_morning(time: f64) -> bool {
  !(NOON..MIDNIGHT).contains(&time)
}

/// How much of the look there is `down` ticks after the sun went under.
fn level_at(down: f64) -> f64 {
  smooth_step(COMES, down) * (1.0 - smooth_step(GOES, down))
}

/// How much of each table is in the evening of the day `day`, or in the
/// `morning` that belongs to it, and how its green is tilted, from -1 to 1.
///
/// A morning runs over the change of the day at tick 0, so before that tick
/// the number of the next day is given.
fn kinds_of(seed: i64, day: u64, morning: bool) -> ([f64; KINDS], f64) {
  let number = 2 * day + u64::from(!morning);
  let own = mix64(seed as u64 ^ DAY_SALT);
  let dice = mix64(own.wrapping_add(number));
  let first = dice % EVENINGS;
  let second = (first + 1 + (dice >> 8) % (EVENINGS - 1)) % EVENINGS;
  let share = |shift: u32| ((dice >> shift) & 0xFFFF) as f64 / SHARE_MOST;
  let mut shares = [0.0; KINDS];
  let (main, other, most) = if morning {
    (DAWN, first as usize, EVENING_IN_DAWN)
  } else {
    (first as usize, second as usize, SECOND_KIND)
  };
  shares[other] = most * share(16);
  shares[main] = 1.0 - shares[other];
  (shares, share(32) * 2.0 - 1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The clock at the tick `time` of the day `day`.
  fn clock_at(day: u64, time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(day * 24_000 + time);
    clock
  }

  /// The twilight of the seed `seed` at that moment under an open sky.
  fn tones(seed: i64, day: u64, time: u64) -> Option<TwilightTones> {
    TwilightTones::of(seed, &clock_at(day, time), 0.0, 0.0)
  }

  /// Whether no two values of the lists are `gap` apart.
  fn alike(got: &[f64], want: &[f64], gap: f64) -> bool {
    got.len() == want.len()
      && got.iter().zip(want).all(|(a, b)| (a - b).abs() < gap)
  }

  #[test]
  fn r710_the_evenings_of_a_world_are_those_of_the_drawing_tool() {
    let want = [
      ([0.0, 0.817_325, 0.182_675, 0.0], 0.916_136),
      ([0.942_852, 0.0, 0.057_148, 0.0], 0.662_104),
      ([0.702_779, 0.0, 0.297_221, 0.0], 0.006_668),
      ([0.633_838, 0.366_162, 0.0, 0.0], 0.910_796),
      ([0.0, 0.004_425, 0.995_575, 0.0], -0.135_119),
    ];
    for (day, (shares, tilt)) in want.into_iter().enumerate() {
      let (got, turn) = kinds_of(2_026, day as u64, false);
      assert!(alike(&got, &shares, 1e-5), "day {day}: {got:?}");
      assert!((turn - tilt).abs() < 1e-5, "day {day}: {turn}");
    }
  }

  #[test]
  fn r710_a_twilight_has_the_colours_of_the_drawing_tool() {
    use TwilightColour::{Deep, Halo, LitNear, ShadeFar, SunMid, Zenith};
    let names = [Zenith, SunMid, LitNear, ShadeFar, Halo, Deep];
    // The evening of the day 1 at tick 12,300, that of the day 0 at 13,500,
    // and the morning of the day 4 at tick 200.
    let cases = [
      (
        (1, 12_300),
        [
          [73.886, 64.706, 195.086],
          [255.0, 97.652, 87.143],
          [255.0, 165.623, 45.086],
          [100.457, 65.197, 182.4],
          [255.0, 171.577, 29.657],
          [138.343, 60.689, 161.485],
        ],
      ),
      (
        (0, 13_500),
        [
          [13.963, 19.366, 59.15],
          [134.8, 44.646, 89.978],
          [126.758, 53.224, 100.778],
          [29.269, 27.706, 83.172],
          [190.4, 88.923, 55.885],
          [35.506, 22.078, 62.631],
        ],
      ),
      (
        (4, 200),
        [
          [81.366, 173.263, 242.972],
          [255.0, 208.308, 173.951],
          [255.0, 229.283, 172.758],
          [158.846, 167.919, 237.06],
          [255.0, 225.143, 137.495],
          [185.436, 173.032, 228.208],
        ],
      ),
    ];
    for ((day, time), want) in cases {
      let t = tones(2_026, day, time).expect("the look is there");
      for (name, want) in names.into_iter().zip(want) {
        let got = t.colour(name);
        assert!(alike(&got, &want, 0.001), "{name:?} at {time}: {got:?}");
      }
    }
  }

  #[test]
  fn r710_a_twilight_has_the_levels_of_the_drawing_tool() {
    let levels = |t: &TwilightTones| {
      [
        t.level, t.side, t.under, t.top, t.graze, t.front, t.glow, t.shafts,
        t.warm,
      ]
    };
    let evening = tones(2_026, 1, 12_300).expect("it is evening");
    let want = [1.0, -1.0, 1.0, 0.3, 0.694_444, -1.45, 1.0, 1.0, 0.307_692];
    assert!(alike(&levels(&evening), &want, 1e-5), "{evening:?}");
    let tint = [1.0, 0.901_961, 0.705_882];
    assert!(alike(&evening.sun_tint, &tint, 1e-5));
    // Half a tick more, on the morning of the day 4, before tick 0.
    let clock = clock_at(3, 23_800);
    let morning = TwilightTones::of(2_026, &clock, 0.5, 0.0);
    let morning = morning.expect("it is morning");
    let want = [
      1.0, 1.0, 0.933, 0.450_75, 0.755_861, -1.701_25, 0.942_571, 1.0,
      0.369_538,
    ];
    assert!(alike(&levels(&morning), &want, 1e-5), "{morning:?}");
    let zenith = [64.566_03, 145.166_689, 236.522_764];
    let got = morning.colour(TwilightColour::Zenith);
    assert!(alike(&got, &zenith, 1e-4), "{got:?}");
    // A part of a tick that the clock itself holds counts as well.
    let mut held = clock_at(3, 23_800);
    held.partial = 0.5;
    let same = TwilightTones::of(2_026, &held, 0.0, 0.0);
    assert_eq!(same, Some(morning));
    // On its way in and on its way out.
    let early = tones(1, 0, 11_600).expect("it begins");
    assert!((early.level - 0.918_844).abs() < 1e-5);
    let late = tones(-7, 2, 14_000).expect("it is not over");
    assert!((late.level - 0.188_228).abs() < 1e-5);
  }

  #[test]
  fn r710_there_is_no_twilight_outside_of_its_hours_nor_under_a_shut_sky() {
    for time in [730, 3_000, 6_000, 11_270, 14_192, 18_000, 21_808] {
      assert_eq!(tones(3, 2, time), None, "tick {time}");
    }
    for time in [729, 11_271, 14_191, 21_809] {
      assert!(tones(3, 2, time).is_some(), "tick {time}");
    }
    let clock = clock_at(1, 12_300);
    let of = |closed: f64| TwilightTones::of(2_026, &clock, 0.0, closed);
    assert_eq!(of(1.0), None);
    let open = of(0.0).expect("it is evening");
    let half = of(0.5).expect("half of it is left");
    assert_eq!(half.level, open.level * 0.5);
    assert_eq!(half.colours, open.colours, "only its share is less");
  }

  #[test]
  fn r710_no_colour_moves_by_more_than_a_level_in_a_tick() {
    for seed in [1, 2_026] {
      for day in [0, 3] {
        // Over the evening, and over the morning with the change of the day.
        for (first, count) in [(11_271, 2_920), (21_809, 2_920)] {
          let at = |step: u64| {
            let clock = clock_at(day, first + step);
            let own = TwilightTones::of(seed, &clock, 0.0, 0.0);
            own.expect("the look has not gone")
          };
          let mut last = at(0);
          for step in 1..count {
            let here = at(step);
            assert_eq!(here.side, last.side);
            assert!((here.level - last.level).abs() < 0.005);
            let pairs = here.colours.iter().zip(&last.colours);
            for (name, (now, before)) in pairs.enumerate() {
              let same = alike(now, before, 1.0);
              assert!(same, "colour {name} at {first} and {step} ticks");
            }
            last = here;
          }
        }
      }
    }
  }
}
