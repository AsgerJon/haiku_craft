//! SkyLook: `shaders/twilight.wgsl` on the processor, with the same names
//! (R710; docs/sky_design.md, 9).
//!
//! Colours go from 0 to 255 here and from 0 to 1 in the shader. What the
//! text has for one kind of surface alone is where that surface is drawn.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::cloud_map::smooth_step;
use crate::cloud_veil::mixed;
use crate::sky_constants::{
  FAR_LAYERS, FRONT_HALF, GLARE_POWER, GLARE_SHARE, HALO_POWER, HALO_SHARE,
  SUN_LAYERS,
};
use crate::sky_mood::SkyMood;
use crate::twilight_colour::TwilightColour;
use crate::twilight_tones::TwilightTones;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The colour `t` of the way from `a` to `b`, mixed as light. So orange and
/// blue meet in rose and not in grey.
pub(crate) fn light_mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
  let square = |colour: [f64; 3]| colour.map(|channel| channel * channel);
  mixed(square(a), square(b), t).map(|light| light.max(0.0).sqrt())
}

/// How far the unit direction `dir` looks to the side of the sun, 0 to 1.
pub(crate) fn sunward(t: &TwilightTones, dir: Vec3) -> f64 {
  smooth_step((0.0, 1.0), 0.5 + 0.5 * dir.x * t.side)
}

/// How much of the sun the clouds along the unit direction `dir` still have,
/// 0 to 1: the night comes up out of the east and takes one after the other.
pub(crate) fn still_lit(t: &TwilightTones, dir: Vec3) -> f64 {
  let edge = (t.front - FRONT_HALF, t.front + FRONT_HALF);
  smooth_step(edge, dir.x * t.side)
}

/// The empty sky of the twilight `t` along the unit direction `dir`, under
/// the sun in the direction `sun`, 0 to 255.
pub(crate) fn twilight_sky(
  t: &TwilightTones,
  sun: Vec3,
  dir: Vec3,
) -> [f64; 3] {
  use TwilightColour::{
    Deep, FarHigh, FarLow, FarMid, Halo, SunHigh, SunLow, SunMid, Zenith,
  };
  let light = |name: TwilightColour| {
    t.colour(name).map(|channel| channel * channel / CHANNEL_MOST)
  };
  let w = sunward(t, dir);
  let layers = mixed(FAR_LAYERS, SUN_LAYERS, w);
  let e = layers.map(|layer| (-dir.y.abs() * layer).exp2());
  let below = dir.y < 0.0;
  let (top, high, far_mid) = if below {
    (light(Deep), light(Deep), light(FarLow))
  } else {
    let high = mixed(light(FarHigh), light(SunHigh), w);
    (light(Zenith), high, light(FarMid))
  };
  let mid = mixed(far_mid, light(SunMid), w);
  let low = mixed(light(FarLow), light(SunLow), w * w);
  let own: [f64; 3] = std::array::from_fn(|k| {
    top[k]
      + (high[k] - top[k]) * e[0]
      + (mid[k] - high[k]) * e[1]
      + (low[k] - mid[k]) * e[2]
  });
  let near = dir.dot(sun).max(0.0);
  let halo = light(Halo);
  let wide = HALO_SHARE * t.glow * near.powf(HALO_POWER);
  let glare = GLARE_SHARE * t.glow * near.powf(GLARE_POWER);
  mixed(mixed(own, halo, wide), halo, glare)
    .map(|channel| (channel.max(0.0) * CHANNEL_MOST).sqrt())
}

/// The colour of the fog of the mood `m` along the unit direction `dir`, 0
/// to 255. `fog` is that of the frame, already grey as far as the sky is
/// shut, and it is all there is without a twilight.
pub(crate) fn fog_behind(m: &SkyMood, fog: Rgb, dir: Vec3) -> [f64; 3] {
  let own = [fog.r, fog.g, fog.b].map(f64::from);
  match &m.twilight {
    Some(t) => mixed(own, twilight_sky(t, m.sun, dir), t.level),
    None => own,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::sky_renderer::sun_direction;
  use haiku_world::Clock;

  /// The twilight of the seed 2026 at the tick `time` of the day `day` under
  /// an open sky, and the direction of its sun.
  fn evening(day: u64, time: u64) -> (TwilightTones, Vec3) {
    let mut clock = Clock::new();
    clock.set(day * 24_000 + time);
    let tones = TwilightTones::of(2_026, &clock, 0.0, 0.0);
    (
      tones.expect("the look is there"),
      sun_direction(clock.sun_angle(0.0)),
    )
  }

  /// The five directions of the reference in the design.
  fn directions() -> [Vec3; 5] {
    [
      Vec3::new(-0.8, 0.6, 0.0),
      Vec3::new(0.8, 0.6, 0.0),
      Vec3::new(-0.995, 0.1, 0.0),
      Vec3::new(0.0, 0.05, 1.0),
      Vec3::new(0.6, -0.8, 0.0),
    ]
    .map(Vec3::normalized)
  }

  /// Whether no channel of the two colours is `gap` levels apart.
  fn alike(a: [f64; 3], b: [f64; 3], gap: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < gap)
  }

  #[test]
  fn r710_the_evening_sky_is_that_of_the_drawing_tool() {
    let cases = [
      (
        (1, 12_300),
        [
          [130.018, 70.671, 185.397],
          [110.22, 71.395, 195.708],
          [245.79, 153.253, 76.643],
          [203.164, 96.267, 167.417],
          [139.506, 61.712, 162.527],
        ],
      ),
      (
        (3, 23_800),
        [
          [104.825, 150.039, 236.932],
          [124.738, 148.984, 229.138],
          [188.532, 155.816, 230.455],
          [205.661, 161.49, 207.334],
          [160.197, 130.6, 211.587],
        ],
      ),
    ];
    for ((day, time), want) in cases {
      let (tones, sun) = evening(day, time);
      for (dir, want) in directions().into_iter().zip(want) {
        let got = twilight_sky(&tones, sun, dir);
        assert!(alike(got, want, 0.01), "{got:?} along {dir:?} at {time}");
      }
    }
  }

  #[test]
  fn r710_the_night_comes_up_opposite_the_sun() {
    let (tones, _) = evening(1, 12_300);
    let [west, east, ..] = directions();
    assert!((sunward(&tones, west) - 0.972).abs() < 1e-9);
    assert!((sunward(&tones, east) - 0.028).abs() < 1e-9);
    assert_eq!(still_lit(&tones, west), 1.0);
    assert!((still_lit(&tones, east) - 0.947_488).abs() < 1e-5);
    // In the morning the sun is in the east.
    let (tones, _) = evening(3, 23_800);
    assert!((sunward(&tones, east) - 0.972).abs() < 1e-9);
  }

  #[test]
  fn r710_two_colours_meet_as_light() {
    let (orange, blue) = ([255.0, 128.0, 0.0], [0.0, 64.0, 255.0]);
    assert_eq!(light_mix(orange, blue, 0.0), orange);
    assert_eq!(light_mix(orange, blue, 1.0), blue);
    // The roots of 32512.5, 10240 and 32512.5: brighter than the grey of
    // 127.5, 96 and 127.5.
    let middle = light_mix(orange, blue, 0.5);
    assert!(alike(middle, [180.312, 101.193, 180.312], 0.001));
  }

  #[test]
  fn r710_the_fog_takes_the_sky_behind_it_as_far_as_it_is_evening() {
    let (tones, sun) = evening(1, 12_300);
    let fog = Rgb::from_hex(0x40_50_60);
    let own = [64.0, 80.0, 96.0];
    let [dir, ..] = directions();
    let plain = SkyMood::plain(sun);
    assert_eq!(fog_behind(&plain, fog, dir), own);
    let half = TwilightTones {
      level: 0.5,
      ..tones
    };
    let mood = SkyMood {
      twilight: Some(half),
      ..plain
    };
    let sky = twilight_sky(&tones, sun, dir);
    let want = mixed(own, sky, 0.5);
    assert!(alike(fog_behind(&mood, fog, dir), want, 1e-9));
  }
}
