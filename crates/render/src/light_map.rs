//! LightMap: the 16 by 16 light colours of one frame (Spec 13.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Light levels of each kind, 0 to 15 (Spec 13.1.3 (L5997)).
pub const LEVELS: usize = 16;

/// The highest light level as a float (Spec 13.1.3 (L5999)).
const MAX_LEVEL: f32 = 15.0;

/// Constant of the brightness curve `x / (4 - 3x)` (Spec 13.1.3 (L5999)).
const BRIGHT_BASE: f32 = 4.0;

/// Slope of the brightness curve `x / (4 - 3x)` (Spec 13.1.3 (L5999)).
const BRIGHT_SLOPE: f32 = 3.0;

/// Ambient light, about 4 percent of white (Spec 13.1.3 (L6008)).
const AMBIENT: f32 = 0.04;

/// The overworld ambient colour, the floor of every cell (Spec 13.1.3
/// (L6008)).
pub(crate) const OVERWORLD_AMBIENT: [f32; 3] = [AMBIENT; 3];

/// The Night Vision colour of step 2 (Spec 13.1.3 (L6000)), a half grey
/// at full strength. APPROX: the spec names the colour and the strength
/// in no section, and the effect has no fade, so both are ours (R91).
pub(crate) const NIGHT_VISION_AMBIENT: [f32; 3] = [0.5; 3];

/// The Nether's ambient light: its 0.1 brightness floor in a warm brown,
/// added to the dark grey (Spec 13.1.3 (L6009); the colour is APPROX,
/// R249).
pub(crate) const NETHER_AMBIENT: [f32; 3] =
  [AMBIENT + 0.1, AMBIENT + 0.075, AMBIENT + 0.05];

/// The ambient light of the End, the floor of every cell (own tunable,
/// APPROX, R603). The description gives the End an ambient light of 0.25
/// and a sky factor of 0 (L106, L6010), so that it is as bright under a
/// roof as in the open. Here most of the same light comes from the sky, so
/// that a room without a lamp is dark aboard an End ship.
pub(crate) const END_AMBIENT: [f32; 3] = [0.05; 3];

/// The factor of the sky's light in the End, by day and by night (own
/// tunable, APPROX, R603; see `END_AMBIENT`, with which it makes 0.25).
/// Since R646 the moods of the End have it (`EndMood::STILL`), and it stays
/// here for the tests, which hold the two together.
#[cfg(test)]
pub(crate) const END_SKY_FACTOR: f32 = 0.20;

/// The colour of the sky's light in the End, a pale greenish grey (own
/// palette, APPROX, R603). It is in `EndMood::STILL` as the factor is
/// (R646).
#[cfg(test)]
pub(crate) const END_SKY_RGB: Rgb = Rgb::from_hex(0xC8_D2_C4);

/// Warm default tint of block light, 0x00RRGGBB (Spec 13.1.3 (L6002), R21).
const BLOCK_TINT: u32 = 0xFFA85C;

/// Share of white mixed into block light at the parabola peak (Spec
/// 13.1.3 (L6002)).
const WHITE_MIX: f32 = 0.9;

/// Exponent of the brightness lift in step 7 (Spec 13.1.3 (L6005)).
const LIFT_POWER: i32 = 4;

/// The byte value of full intensity (structural, R123).
const BYTE_MAX: f32 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The colour of every (block level, sky level) pair for one frame.
///
/// Built once per frame from the sky state, so time of day never
/// remeshes a section (architecture section 8). Cell `(b, s)` is at
/// index `b * LEVELS + s`.
#[derive(Clone, Debug, PartialEq)]
pub struct LightMap {
  colours: Vec<Rgb>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightMap {
  /// Builds the table of an overworld frame with the plain ambient floor
  /// (Spec 13.1.3 steps 1 to 4 and 7). The renderer calls `build_in`, so
  /// Night Vision can raise the floor; this stays for the tests.
  ///
  /// `sky_factor` is the sky light multiplier of step 3 (1 by day, low at
  /// night), `sky_colour` the sky light colour (white by day, blue-violet
  /// at night), and `gamma` the brightness setting of step 7.
  ///
  /// # Panics
  ///
  /// When `sky_factor` or `gamma` lies outside 0 to 1.
  #[cfg(test)]
  pub fn build(sky_factor: f32, sky_colour: Rgb, gamma: f32) -> LightMap {
    LightMap::build_in(sky_factor, sky_colour, gamma, OVERWORLD_AMBIENT)
  }

  /// The table as `build`, with the dimension's `ambient` colour as the
  /// floor of every cell (Spec 13.1.3 step 2, R249).
  ///
  /// # Panics
  ///
  /// As `build`.
  pub(crate) fn build_in(
    sky_factor: f32,
    sky_colour: Rgb,
    gamma: f32,
    ambient: [f32; 3],
  ) -> LightMap {
    assert!(
      (0.0..=1.0).contains(&sky_factor),
      "sky factor {sky_factor} is outside 0..=1"
    );
    assert!(
      (0.0..=1.0).contains(&gamma),
      "gamma {gamma} is outside 0..=1"
    );
    let sky = unit_rgb(sky_colour);
    let tint = unit_rgb(Rgb::from_hex(BLOCK_TINT));
    let mut colours = Vec::with_capacity(LEVELS * LEVELS);
    for block in 0..LEVELS {
      for sky_level in 0..LEVELS {
        let colour = cell_colour(
          block as f32 / MAX_LEVEL,
          sky_level as f32 / MAX_LEVEL,
          sky_factor,
          sky,
          (tint, ambient),
          gamma,
        );
        colours.push(colour);
      }
    }
    LightMap { colours }
  }

  /// The colour of block level `b` and sky level `s`.
  ///
  /// # Panics
  ///
  /// When either level is 16 or more.
  fn colour(&self, b: usize, s: usize) -> Rgb {
    assert!(b < LEVELS && s < LEVELS, "light {b}, {s} is above 15");
    self.colours[b * LEVELS + s]
  }

  /// The cells in row-major order: cell `(b, s)` is at `b * 16 + s`.
  pub(crate) fn colours(&self) -> &[Rgb] {
    &self.colours
  }

  /// The table that lies `share` of the way from this one to `other`, from 0
  /// to 1, cell by cell (R713).
  ///
  /// # Panics
  ///
  /// When `share` is outside 0 to 1.
  pub(crate) fn toward(&self, other: &LightMap, share: f32) -> LightMap {
    let pairs = self.colours.iter().zip(&other.colours);
    LightMap {
      colours: pairs.map(|(own, there)| own.lerp(*there, share)).collect(),
    }
  }

  /// The same table under a sky that a lightning lights up: each channel of
  /// a cell gets the share `more` of itself more, as far as the light of the
  /// sky reaches it (R713). In a cave nothing changes.
  pub(crate) fn lit_up(&self, more: [f32; 3]) -> LightMap {
    let cells = self.colours.iter().enumerate();
    let brighter = cells.map(|(index, own)| {
      let sky = bright((index % LEVELS) as f32 / MAX_LEVEL);
      let lit = |channel: u8, more: f32| -> u8 {
        let c = f32::from(channel) * (1.0 + more * sky);
        c.round().min(BYTE_MAX) as u8
      };
      Rgb {
        r: lit(own.r, more[0]),
        g: lit(own.g, more[1]),
        b: lit(own.b, more[2]),
      }
    });
    LightMap {
      colours: brighter.collect(),
    }
  }

  /// The colour at fractional levels, blended between the four cells
  /// around them. Levels are clamped to 0 to 15.
  ///
  /// # Panics
  ///
  /// When either level is not finite.
  pub fn sample(&self, block: f32, sky: f32) -> Rgb {
    assert!(block.is_finite(), "block light {block} is not finite");
    assert!(sky.is_finite(), "sky light {sky} is not finite");
    let (b0, b1, fb) = bracket(block);
    let (s0, s1, fs) = bracket(sky);
    let top = self.colour(b0, s0).lerp(self.colour(b0, s1), fs);
    let bottom = self.colour(b1, s0).lerp(self.colour(b1, s1), fs);
    top.lerp(bottom, fb)
  }
}

/// The final colour of one cell (Spec 13.1.3 steps 1 to 4 and 7).
///
/// `block` and `sky` are level fractions in 0 to 1. The sky colour and
/// block tint are fractions per channel.
fn cell_colour(
  block: f32,
  sky: f32,
  sky_factor: f32,
  sky_colour: [f32; 3],
  (tint, ambient): ([f32; 3], [f32; 3]),
  gamma: f32,
) -> Rgb {
  let block_bright = bright(block);
  let sky_bright = bright(sky);
  let mix = WHITE_MIX * (2.0 * block - 1.0).powi(2);
  let mut lit = [0.0_f32; 3];
  for (k, slot) in lit.iter_mut().enumerate() {
    let warm = tint[k] + (1.0 - tint[k]) * mix;
    let sum = ambient[k]
      + sky_colour[k] * sky_bright * sky_factor
      + block_bright * warm;
    *slot = sum.clamp(0.0, 1.0);
  }
  // Step 7 lifts the strongest channel, and the other two keep their share
  // of it, so the light keeps its hue (L6005, R572).
  let strongest = lit[0].max(lit[1]).max(lit[2]);
  let lift = if strongest > 0.0 {
    (1.0 - (1.0 - strongest).powi(LIFT_POWER)) / strongest
  } else {
    1.0
  };
  let mut out = [0_u8; 3];
  for (slot, c) in out.iter_mut().zip(lit) {
    let blended = c + (c * lift - c) * gamma;
    *slot = (blended.clamp(0.0, 1.0) * BYTE_MAX).round() as u8;
  }
  Rgb {
    r: out[0],
    g: out[1],
    b: out[2],
  }
}

/// The brightness of a level fraction `x` in 0 to 1 (Spec 13.1.3 (L5999)).
fn bright(x: f32) -> f32 {
  x / (BRIGHT_BASE - BRIGHT_SLOPE * x)
}

/// The colour as three fractions in 0 to 1.
fn unit_rgb(c: Rgb) -> [f32; 3] {
  [
    f32::from(c.r) / BYTE_MAX,
    f32::from(c.g) / BYTE_MAX,
    f32::from(c.b) / BYTE_MAX,
  ]
}

/// The ambient floor of step 2 (Spec 13.1.3): with Night Vision active,
/// the larger of `ambient` and the Night Vision colour, channel by
/// channel; otherwise `ambient` as it is.
pub(crate) fn night_vision_floor(
  ambient: [f32; 3],
  night_vision: bool,
) -> [f32; 3] {
  if !night_vision {
    return ambient;
  }
  let mut floor = ambient;
  for (k, slot) in floor.iter_mut().enumerate() {
    *slot = slot.max(NIGHT_VISION_AMBIENT[k]);
  }
  floor
}

/// The two table indices around a level, and the fraction towards the
/// upper one.
fn bracket(level: f32) -> (usize, usize, f32) {
  let v = level.clamp(0.0, MAX_LEVEL);
  let lower = v.floor();
  let low = lower as usize;
  let high = (low + 1).min(LEVELS - 1);
  (low, high, v - lower)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_10_9_2_night_vision_lifts_the_ambient_floor() {
    // [L6000] step 2: the larger of the dimension ambient and the Night
    // Vision colour. A cell in the dark then shows, where it was black.
    let plain = night_vision_floor(OVERWORLD_AMBIENT, false);
    assert_eq!(plain, OVERWORLD_AMBIENT, "no effect, no change");
    let lifted = night_vision_floor(OVERWORLD_AMBIENT, true);
    assert_eq!(lifted, NIGHT_VISION_AMBIENT);
    let dark = LightMap::build_in(0.0, Rgb::from_hex(0xFFFFFF), 0.0, plain);
    let seen = LightMap::build_in(0.0, Rgb::from_hex(0xFFFFFF), 0.0, lifted);
    let before = dark.sample(0.0, 0.0).r;
    let after = seen.sample(0.0, 0.0).r;
    assert!(after > before, "Night Vision {after} over {before}");
  }

  #[test]
  fn spec_13_1_3_brightness_curve_ends_are_fixed() {
    assert_eq!(bright(0.0), 0.0);
    assert!((bright(1.0) - 1.0).abs() < 1e-6);
    assert!((bright(0.5) - 0.2).abs() < 1e-6, "x / (4 - 3x) at 0.5");
    assert!(bright(0.5) < 0.5, "the curve dims mid levels");
  }

  #[test]
  fn spec_13_1_3_dark_cell_is_ambient_only() {
    let map = LightMap::build(0.0, Rgb::from_hex(0xFFFFFF), 0.0);
    let c = map.colour(0, 0);
    assert_eq!((c.r, c.g, c.b), (10, 10, 10));
  }

  #[test]
  fn spec_13_1_3_the_nether_floor_is_a_warm_0_1_above_the_grey() {
    let map =
      LightMap::build_in(0.0, Rgb::from_hex(0xFFFFFF), 0.0, NETHER_AMBIENT);
    let c = map.colour(0, 0);
    assert!(c.r > 30 && c.r > c.g && c.g > c.b, "{c:?}");
  }

  #[test]
  fn r603_the_end_is_dark_under_a_roof_and_dim_in_the_open() {
    let map =
      LightMap::build_in(END_SKY_FACTOR, END_SKY_RGB, 0.0, END_AMBIENT);
    // A twentieth of full light under a roof, in no hue.
    let roof = map.colour(0, 0);
    assert_eq!((roof.r, roof.g, roof.b), (13, 13, 13));
    // The sky adds a fifth of its colour in the open.
    let open = map.colour(0, 15);
    assert_eq!((open.r, open.g, open.b), (53, 55, 52));
    // A lamp is full light, a little warm.
    let lamp = map.colour(15, 0);
    assert_eq!((lamp.r, lamp.g, lamp.b), (255, 255, 251));
  }

  #[test]
  fn brighter_block_level_is_brighter() {
    let map = LightMap::build(1.0, Rgb::from_hex(0xFFFFFF), 0.0);
    assert!(map.colour(15, 0).r > map.colour(1, 0).r);
    assert!(map.colour(0, 15).r > map.colour(0, 1).r);
  }

  #[test]
  fn r572_the_brightness_lift_keeps_the_hue_of_the_light() {
    // A torch at a middle level, warm and far from full on each channel.
    let white = Rgb::from_hex(0xFF_FFFF);
    let plain = LightMap::build(0.0, white, 0.0).colour(10, 0);
    let bright = LightMap::build(0.0, white, 1.0).colour(10, 0);
    assert!(plain.r > plain.g && plain.g > plain.b, "{plain:?}");
    let share = |weak: u8, strong: u8| f32::from(weak) / f32::from(strong);
    let green = share(bright.g, bright.r) - share(plain.g, plain.r);
    let blue = share(bright.b, bright.r) - share(plain.b, plain.r);
    assert!(green.abs() < 0.01, "green {green}: {plain:?} {bright:?}");
    assert!(blue.abs() < 0.01, "blue {blue}: {plain:?} {bright:?}");
    // The strongest channel is lifted by the curve of step 7.
    let c = f32::from(plain.r) / BYTE_MAX;
    let lifted = (1.0 - (1.0 - c).powi(LIFT_POWER)) * BYTE_MAX;
    assert!((f32::from(bright.r) - lifted).abs() < 2.0, "{bright:?}");
  }

  #[test]
  fn r713_a_table_goes_toward_another_cell_by_cell() {
    let white = Rgb::from_hex(0xFF_FFFF);
    let day = LightMap::build(1.0, white, 0.5);
    let rain = LightMap::build(0.6, Rgb::from_hex(0xE0_E0FF), 0.5);
    assert_eq!(day.toward(&rain, 0.0), day);
    assert_eq!(day.toward(&rain, 1.0), rain);
    let half = day.toward(&rain, 0.5);
    for (block, sky) in [(0, 0), (0, 15), (9, 4)] {
      let want = day.colour(block, sky).lerp(rain.colour(block, sky), 0.5);
      assert_eq!(half.colour(block, sky), want);
    }
  }

  #[test]
  fn r713_a_lightning_lights_what_the_sky_lights() {
    let map = LightMap::build(0.24, Rgb::from_hex(0x7A_7AFF), 0.0);
    assert_eq!(map.lit_up([0.0; 3]), map);
    let lit = map.lit_up([0.3, 0.2, 0.1]);
    let (open, before) = (lit.colour(0, 15), map.colour(0, 15));
    let more = |channel: u8, share: f32| {
      (f32::from(channel) * (1.0 + share)).round() as u8
    };
    assert_eq!(open.r, more(before.r, 0.3));
    assert_eq!(open.b, more(before.b, 0.1));
    for block in 0..LEVELS {
      assert_eq!(lit.colour(block, 0), map.colour(block, 0), "in a cave");
    }
  }

  #[test]
  fn sample_at_whole_levels_matches_the_cell() {
    let map = LightMap::build(0.5, Rgb::from_hex(0x8080FF), 0.5);
    assert_eq!(map.sample(3.0, 9.0), map.colour(3, 9));
    assert_eq!(map.sample(15.0, 15.0), map.colour(15, 15));
  }
}
