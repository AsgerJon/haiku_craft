//! Shower: how deep in a shower a cell of the map of the clouds lies, and
//! what that makes of its cloud (R710; docs/sky_design.md, 3.1 and 9).
//!
//! It holds the rows of `struct Shower` in `shaders/shower.wgsl` as they go
//! to the GPU, and has the functions of that text under the same names for
//! the processor, which reads the same rows.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_world::{
  SkyLevels, CLOUD_WIND_WAY, FALL_FROM, FALL_FULL, MOST_COVER,
};

use crate::cloud_map::{smooth_step, strength_of};
use crate::cloud_puff::MOST_RISE;
use crate::cloud_rays::INNER_BLOCKS;
use crate::cloud_sky::LEAST_RISE;
use crate::cloud_veil::mixed;
use crate::shower_sky::ShowerSky;
use crate::sky_constants::{
  BOW_SUN_END, BOW_SUN_START, CLOSED_END, CLOSED_START, INNER_GATHERED,
  LOW_END, LOW_GONE_END, LOW_GONE_START, LOW_START, MOST_TALL, OVER_END,
  OVER_START, RAIN_CLOSED, RAIN_SHOWER, RAIN_STORM, SUN_LAST_END,
  SUN_LAST_START, SWELL, SWELL_END, SWELL_START, TALL_END, TALL_RAIN,
  TALL_START, TALL_STORM, UNDER_YOUNG, YOUNG,
};
use crate::twilight_colour::TwilightColour;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rows of `struct Shower` in the shader (structural, R123).
pub(crate) const SHOWER_ROWS: usize = 11;

/// The lanes of one vec4 (structural, R123).
const LANES: usize = 4;

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

/// The largest value of a table of the map of the clouds (structural,
/// R123).
const TABLE_MOST: f64 = 255.0;

/// The colour of the sunlight on the rain by day, FFFAEE, 0 to 1 (APPROX,
/// R710; docs/sky_design.md, 4).
const DAY_LIGHT: [f64; 3] = [1.0, 250.0 / 255.0, 238.0 / 255.0];

/// How much of a lightning's light goes on far beyond its reach, as a factor
/// of the squared distance (`flash_at` in the text; APPROX, R710).
const FLASH_FAR: f64 = 7.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The showers of one frame, once the clouds have begun to gather (R710).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shower {
  /// The rows in the order of the shader: state, levels, view, wind,
  /// horizon, dusk, side, sun, shine, flash_a, flash_b.
  pub(crate) rows: [[f32; LANES]; SHOWER_ROWS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Shower {
  /// The rows while nothing has gathered: no swell, no rain and no
  /// lightning, the highest cloud of clear weather, and what one sees inside
  /// of it.
  pub(crate) const PLAIN_ROWS: [[f32; LANES]; SHOWER_ROWS] = [
    [0.0, 0.0, 0.0, FALL_FULL.0 as f32],
    [0.0, 0.0, 0.0, MOST_RISE as f32],
    [UNDER_YOUNG as f32, INNER_BLOCKS as f32, 0.0, 0.0],
    [
      CLOUD_WIND_WAY.0 as f32,
      CLOUD_WIND_WAY.1 as f32,
      0.0,
      (1.0 / RAIN_SHOWER) as f32,
    ],
    [0.0; LANES],
    [0.0; LANES],
    [0.0; LANES],
    [0.0; LANES],
    [0.0; LANES],
    [0.0; LANES],
    [0.0; LANES],
  ];

  /// The showers at `levels` of the weather in the hour `sky`, or None while
  /// nothing has gathered.
  pub(crate) fn of(levels: SkyLevels, sky: &ShowerSky) -> Option<Shower> {
    let gather = f64::from(levels.gather);
    if gather <= 0.0 {
      return None;
    }
    let tower = f64::from(levels.tower);
    let cover = f64::from(levels.cover).min(MOST_COVER);
    let reach = cover * smooth_step((0.0, 1.0), gather);
    let closed = closed_by(levels);
    let clear = between(RAIN_SHOWER, RAIN_CLOSED, closed);
    let high = sky.sun.y;
    let not_low = smooth_step((LOW_END, LOW_START), high);
    let gone = smooth_step((LOW_GONE_START, LOW_GONE_END), high);
    let (glow, strength) = match sky.tones.glow {
      Some((colour, alpha)) => (bytes(colour), alpha),
      None => ([0.0; 3], 0.0),
    };
    let shine = match &sky.twilight {
      Some(tones) => {
        let lit = tones.colour(TwilightColour::LitNear);
        let twice = lit.map(|c| (c / CHANNEL_MOST) * (c / CHANNEL_MOST));
        mixed(DAY_LIGHT, twice, tones.level)
      }
      None => DAY_LIGHT,
    };
    Some(Shower {
      rows: [
        row(
          [reach, (YOUNG * gather).min(1.0), tower],
          FALL_FULL.0 + FALL_FULL.1 * reach.min(1.0),
        ),
        row(
          [closed, f64::from(levels.rain), f64::from(levels.trace)],
          MOST_TALL,
        ),
        row(
          [
            between(UNDER_YOUNG, 1.0, gather),
            between(INNER_BLOCKS, INNER_GATHERED, gather),
            smooth_step((OVER_START, OVER_END), sky.height),
          ],
          sky.seconds,
        ),
        row(
          [CLOUD_WIND_WAY.0, CLOUD_WIND_WAY.1, sky.render_blocks],
          between(1.0 / clear, 1.0 / RAIN_STORM, tower),
        ),
        row(unit(bytes(sky.tones.horizon)), f64::from(sky.day)),
        row(unit(glow), f64::from(strength)),
        row(unit(sky.side), (1.0 - not_low) * gone),
        row(
          [sky.sun.x, sky.sun.y, sky.sun.z],
          smooth_step((SUN_LAST_START, SUN_LAST_END), high),
        ),
        row(shine, smooth_step((BOW_SUN_START, BOW_SUN_END), high)),
        sky.flashes[0],
        sky.flashes[1],
      ],
    })
  }

  /// How deep in a shower a cell of the readiness `ready` lies, as a share
  /// of the map. Over 0 it is in one, and `FALL_FROM` deep it rains
  /// (`depth_of`).
  pub(crate) fn depth(&self, ready: u8) -> f64 {
    f64::from(ready) / TABLE_MOST - (1.0 - self.lane(0, 0))
  }

  /// How far the clouds have swollen at a depth, 0 to 1 (`swell_of`).
  pub(crate) fn swell(&self, depth: f64) -> f64 {
    self.lane(0, 1) * smooth_step((SWELL_START, SWELL_END), depth)
  }

  /// How near to the middle of its shower a depth is, 0 to 1 (`core_of`).
  /// Times the rain level it is how hard it rains there.
  pub(crate) fn core(&self, depth: f64) -> f64 {
    smooth_step((FALL_FROM, self.lane(0, 3)), depth)
  }

  /// The height in blocks of the cloud of a cell with the strength `value`
  /// and the readiness `ready` of the map, whose height in clear weather is
  /// `own` (`gathered_rise`).
  pub(crate) fn gathered_rise(&self, own: f64, value: u8, ready: u8) -> f64 {
    let depth = self.depth(ready);
    let swell = self.swell(depth);
    if swell <= 0.0 {
      return own;
    }
    let strength = strength_of(value);
    let lifted = strength + SWELL * swell;
    if lifted <= 0.0 {
      return own;
    }
    let high = (lifted.sqrt() * MOST_RISE).round().max(LEAST_RISE);
    let more = between(TALL_RAIN, TALL_STORM, self.lane(0, 2))
      * smooth_step((0.0, 1.0), swell)
      * smooth_step((TALL_START, TALL_END), strength)
      * self.core(depth);
    (high * (1.0 + more)).round().min(MOST_TALL).max(own)
  }

  /// What the lightnings of the frame add at the place `place` from the eye,
  /// whose height is that over the underside of the clouds, 0 to 1
  /// (`flash_at`). `reach` is how far their light goes, in blocks, and
  /// `tail` how much of it goes on.
  pub(crate) fn flash_at(&self, place: Vec3, reach: f64, tail: f64) -> f64 {
    let light = |number: usize| {
      let [east, south, height, strength] =
        self.rows[SHOWER_ROWS - 2 + number].map(f64::from);
      let off = (place - Vec3::new(east, height, south)) * (1.0 / reach);
      let near = off.length_sq();
      let here = (-near).exp() + tail * (-near / FLASH_FAR).exp();
      here * strength
    };
    (light(0) + light(1)).min(1.0)
  }

  /// The lane `lane` of the row `row`, as the shader has it.
  pub(crate) fn lane(&self, row: usize, lane: usize) -> f64 {
    f64::from(self.rows[row][lane])
  }
}

/// How far the clouds of `levels` have shut the sky, from 0 to 1: between
/// two showers it is open, and in steady rain it is shut
/// (docs/sky_design.md, 3.3).
pub(crate) fn closed_by(levels: SkyLevels) -> f64 {
  let cover = f64::from(levels.cover);
  let shut = smooth_step((CLOSED_START, CLOSED_END), cover);
  f64::from(levels.gather) * shut
}

/// The value `t` of the way from `a` to `b`.
fn between(a: f64, b: f64, t: f64) -> f64 {
  a + (b - a) * t
}

/// The channels of `colour`, from 0 to 255.
fn bytes(colour: haiku_core::Rgb) -> [f64; 3] {
  [colour.r, colour.g, colour.b].map(f64::from)
}

/// A colour from 0 to 255 as one from 0 to 1.
fn unit(colour: [f64; 3]) -> [f64; 3] {
  colour.map(|channel| channel / CHANNEL_MOST)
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
  use crate::sky_hour::SkyHour;
  use crate::sky_mood::SkyMood;
  use haiku_world::Clock;

  /// The clock at the tick `time` of the day 4.
  fn clock_at(time: u64) -> Clock {
    let mut clock = Clock::new();
    clock.set(4 * 24_000 + time);
    clock
  }

  /// The rows of the reference: the seed 3 at the tick `time` of the day 4,
  /// for an eye at the height `eye_y`, with a lightning in the first place.
  fn rows(
    levels: SkyLevels,
    (time, eye_y): (u64, f64),
    flash: [f32; 4],
  ) -> [[f32; 4]; SHOWER_ROWS] {
    let clock = clock_at(time);
    let hour = SkyHour {
      eye_y,
      flashes: [flash, [0.0; 4]],
      ..SkyHour::reference(&clock)
    };
    SkyMood::of(levels, &hour).shower_rows()
  }

  /// The showers of `levels` at dusk.
  fn shower(levels: SkyLevels) -> Shower {
    Shower {
      rows: rows(levels, (12_150, 90.0), [0.0; 4]),
    }
  }

  /// Rain out of clouds that have gathered over the share `cover`.
  fn rain(cover: f32) -> SkyLevels {
    SkyLevels {
      rain: 1.0,
      gather: 1.0,
      cover,
      ..SkyLevels::CLEAR
    }
  }

  /// Half a storm out of clouds that have not all gathered.
  const HALF: SkyLevels = SkyLevels {
    rain: 0.5,
    thunder: 0.25,
    gather: 0.75,
    tower: 0.5,
    cover: 0.8,
    trace: 0.25,
  };

  #[test]
  fn r710_the_rows_of_a_shower_are_those_of_the_drawing_tool() {
    let flash = [80.0, -30.0, 34.0, 1.0];
    let none = [0.0; 4];
    let cases = [
      (
        rows(rain(0.4), (12_150, 90.0), none),
        [
          [0.4, 1.0, 0.0, 0.24],
          [0.0, 1.0, 0.0, 96.0],
          [1.0, 32.0, 0.0, 100.0],
          [0.96, 0.28, 384.0, 0.009_524],
          [0.733_333, 0.784_314, 0.843_137, 0.843_039],
          [1.0, 0.541_176, 0.2, 0.4],
          [0.834, 0.650_471, 0.518, 1.0],
          [-0.999_647, -0.026_557, 0.0, 0.825_876],
          [1.0, 0.444_71, 0.046_894, 0.0],
          none,
          none,
        ],
      ),
      (
        rows(HALF, (12_400, 90.0), flash),
        [
          [0.675, 1.0, 0.5, 0.336_25],
          [0.524_606, 0.5, 0.25, 96.0],
          [0.862_5, 26.0, 0.0, 100.0],
          [0.96, 0.28, 384.0, 0.004_883],
          [0.576_471, 0.6, 0.635_294, 0.704_382],
          [1.0, 0.541_176, 0.2, 0.190_158],
          [0.684_162, 0.599_612, 0.542_833, 1.0],
          [-0.997_361, -0.072_602, 0.0, 0.184_065],
          [1.0, 0.660_673, 0.506_673, 0.0],
          flash,
          none,
        ],
      ),
      (
        rows(rain(1.1), (9_000, 196.0), none),
        [
          [1.1, 1.0, 0.0, 0.45],
          [1.0, 1.0, 0.0, 96.0],
          [1.0, 32.0, 0.5, 100.0],
          [0.96, 0.28, 384.0, 0.003_704],
          [0.764_706, 0.784_314, 0.811_765, 1.0],
          none,
          [0.85, 0.85, 0.85, 0.0],
          [-0.779_18, 0.626_8, 0.0, 1.0],
          [1.0, 0.980_392, 0.933_333, 1.0],
          none,
          none,
        ],
      ),
    ];
    for (case, (got, want)) in cases.into_iter().enumerate() {
      for (index, (got, want)) in got.into_iter().zip(want).enumerate() {
        // The sky and the side of a cloud are whole bytes before the mix, so
        // a channel may round the other way.
        let gap = if (4..7).contains(&index) { 0.005 } else { 1e-4 };
        let same = got.iter().zip(want).all(|(a, b)| (a - b).abs() < gap);
        assert!(same, "row {index} of {case}: {got:?} and {want:?}");
      }
    }
  }

  #[test]
  fn r710_a_cloud_swells_as_in_the_drawing_tool() {
    // The strength, the readiness, the height in clear weather, and that in
    // showers, in half a storm, and under a shut sky.
    let cells = [
      (0, 255, 0.0, [4.0, 4.0, 4.0]),
      (40, 200, 0.0, [11.0, 11.0, 11.0]),
      (110, 180, 4.0, [29.0, 63.0, 51.0]),
      (150, 170, 11.0, [25.0, 80.0, 64.0]),
      (200, 255, 16.0, [77.0, 96.0, 77.0]),
      (255, 240, 20.0, [83.0, 96.0, 83.0]),
      (255, 100, 20.0, [20.0, 31.0, 83.0]),
      (90, 165, 0.0, [17.0, 43.0, 36.0]),
    ];
    let showers = [shower(rain(0.4)), shower(HALF), shower(rain(1.1))];
    for (value, ready, own, want) in cells {
      let got =
        showers.map(|shower| shower.gathered_rise(own, value, ready));
      assert_eq!(got, want, "the cell {value}, {ready}");
    }
    let [first, ..] = showers;
    assert!((first.depth(180) - 0.105_88).abs() < 1e-5);
    assert_eq!(first.swell(first.depth(180)), 1.0);
    assert!((first.core(first.depth(180)) - 0.338_2).abs() < 1e-4);
    assert_eq!(first.core(first.depth(255)), 1.0);
  }

  #[test]
  fn r710_nothing_gathers_without_a_level() {
    let clear = rows(SkyLevels::CLEAR, (12_150, 90.0), [0.0; 4]);
    assert_eq!(clear, Shower::PLAIN_ROWS);
    // The share of the land alone makes no shower.
    let calm = SkyLevels {
      cover: 1.0,
      ..SkyLevels::CLEAR
    };
    assert_eq!(rows(calm, (9_000, 90.0), [0.0; 4]), Shower::PLAIN_ROWS);
    assert_eq!(closed_by(calm), 0.0);
    // The plain rows are those of the shaders before there was weather.
    let [state, levels, view, ..] = Shower::PLAIN_ROWS;
    assert_eq!((state[1], levels[3], view[1]), (0.0, 20.0, 8.0));
  }

  #[test]
  fn r710_both_a_strength_and_a_readiness_only_raise_a_cloud() {
    // So the most of each over a lump of cells bounds the lump.
    let showers = [shower(rain(0.4)), shower(HALF), shower(rain(1.1))];
    for shower in showers {
      let mut below = [0.0; 52];
      for ready in (0..=255_u8).step_by(5) {
        let mut last = 0.0;
        for (slot, value) in (0..=255_u8).step_by(5).enumerate() {
          let strength = strength_of(value);
          let own = if strength > 0.0 {
            (strength.sqrt() * MOST_RISE).round().max(LEAST_RISE)
          } else {
            0.0
          };
          let rise = shower.gathered_rise(own, value, ready);
          assert!(rise >= last && rise >= own && rise <= MOST_TALL);
          assert!(rise >= below[slot], "{value} at {ready}");
          (last, below[slot]) = (rise, rise);
        }
      }
    }
  }

  #[test]
  fn r710_a_lightning_lights_what_is_about_it() {
    let flash = [80.0, -30.0, 34.0, 1.0];
    let own = Shower {
      rows: rows(HALF, (12_400, 90.0), flash),
    };
    // It stands 80 blocks east, 30 north, and 34 over the underside.
    let at = Vec3::new(80.0, 34.0, -30.0);
    assert_eq!(own.flash_at(at, 130.0, 0.4), 1.0, "no more than all");
    let beside = at + Vec3::new(130.0, 0.0, 0.0);
    let want = (-1.0_f64).exp() + 0.4 * (-1.0_f64 / 7.0).exp();
    assert!((own.flash_at(beside, 130.0, 0.4) - want).abs() < 1e-9);
    let dark = shower(rain(0.4));
    assert_eq!(dark.flash_at(at, 130.0, 0.4), 0.0);
  }

  #[test]
  fn r710_the_shader_reads_the_shower_rows_in_the_order_written() {
    let source = include_str!("shaders/shower.wgsl");
    let start = source.find("struct Shower {").expect("it is there");
    let body = &source[start..];
    let names: Vec<&str> = body[..body.find('}').expect("it ends")]
      .lines()
      .skip(1)
      .map(str::trim)
      .filter(|line| !line.starts_with("//"))
      .map(|line| line.strip_suffix(": vec4<f32>,").expect("a vec4 of f32"))
      .collect();
    let written = [
      "state", "levels", "view", "wind", "horizon", "dusk", "side", "sun",
      "shine", "flash_a", "flash_b",
    ];
    assert_eq!(names, written);
    assert_eq!(names.len(), SHOWER_ROWS);
  }
}
