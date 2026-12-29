//! TerrainShaper: height curves and the density formula (Spec 2.1, 2.3).
//!
//! The curves are piecewise linear through the anchor values the spec
//! gives. Between anchors and beyond the last one they are linear or
//! flat (APPROX, architecture section 1), because the spec leaves the
//! far inland tables and the steep ridge strips unstated.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::climate_sample::ClimateSample;
use crate::noise_router::{NoiseRouter, BASE_NOISE_LIMIT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lowest block of the overworld (L422).
pub const MIN_Y: i32 = -64;

/// Sea level: the water surface sits at this height (L423).
pub const SEA_LEVEL: i32 = 63;

/// Below this Y the global fluid is lava (L499).
pub const LAVA_LEVEL: i32 = -54;

/// Bedrock is none from this Y upward (L426).
const BEDROCK_NONE_FROM_Y: i32 = -59;

/// Deepslate is certain at or below this Y (L427).
const DEEPSLATE_CERTAIN_Y: i32 = 0;

/// Stone is certain at or above this Y (L427).
const DEEPSLATE_NONE_FROM_Y: i32 = 8;

/// Constant part of the final offset (L467).
const OFFSET_BASE: f64 = -0.50375;

/// Height gradient at `MIN_Y` (L482).
const GRADIENT_AT_MIN: f64 = 1.5;

/// Height gradient at `GRADIENT_END_Y` (L482).
const GRADIENT_AT_END: f64 = -1.5;

/// Y at which the height gradient reaches `GRADIENT_AT_END` (L482).
const GRADIENT_END_Y: i32 = 320;

/// Scale of the jagged noise inside the shape: half (L490).
const JAGGED_HALF: f64 = 0.5;

/// Factor by which a negative shape value shrinks (L490, inferred).
const NEGATIVE_SHRINK: f64 = 0.25;

/// Gain applied to the shape before the base noise is added (L490).
const SHAPE_GAIN: f64 = 4.0;

/// Solid constant that the bottom of the world blends from (L491).
const BOTTOM_BIAS_DENSITY: f64 = 0.1171875;

/// Y at which the bottom blend ends, reaching the formula (L491).
const BOTTOM_BIAS_END_Y: i32 = -40;

/// Y at which the top blend starts (L491).
const TOP_BIAS_START_Y: i32 = 240;

/// Y at which the top blend reaches its constant (L491).
const TOP_BIAS_END_Y: i32 = 256;

/// Empty constant that the top of the world blends to (L491).
const TOP_BIAS_DENSITY: f64 = -0.078125;

/// Scale of the density before the squeeze (L493).
const RESULT_SCALE: f64 = 0.64;

/// Input range of the squeeze, plus or minus one (APPROX, L493).
const SQUEEZE_LIMIT: f64 = 1.0;

/// Divisor of the cubic term in the squeeze (APPROX, L493).
const SQUEEZE_CUBIC: f64 = 24.0;

/// Highest Y searched for the preliminary surface (L496).
const PRELIM_TOP: i32 = 320;

/// Lowest Y searched for the preliminary surface (L496).
const PRELIM_BOTTOM: i32 = -40;

/// Continentalness where the coast begins, the offset anchors (L477).
const COAST_CONTINENTALNESS: f64 = -0.16;

/// Continentalness where the coast ends (L477).
const COAST_END_CONTINENTALNESS: f64 = -0.1;

/// Continentalness of the inland offset anchor (L478).
const INLAND_CONTINENTALNESS: f64 = 0.25;

/// Continentalness beyond which the inland offset is held (own tunable,
/// R90). The spec gives no edge past the far inland row (L479).
const FAR_INLAND_CONTINENTALNESS: f64 = 1.0;

/// Offset anchors on the continentalness axis before the coast (L474).
const SHELF_OFFSETS: [(f64, f64); 5] = [
  (-1.1, 0.044),
  (-1.02, -0.2222),
  (-0.51, -0.2222),
  (-0.44, -0.12),
  (-0.18, -0.12),
];

/// Erosion where the coast curve is at its low-erosion values (L480).
const COAST_LOW_EROSION: f64 = -0.85;

/// Erosion where the coast curve is at its high-erosion values (L480).
const COAST_HIGH_EROSION: f64 = 0.7;

/// Coast offset at low erosion by peaks and valleys (L480).
const COAST_LOW_EROSION_OFFSETS: [(f64, f64); 2] =
  [(-1.0, -0.09), (1.0, 0.69)];

/// Coast offset at high erosion by peaks and valleys (L480).
const COAST_HIGH_EROSION_OFFSETS: [(f64, f64); 2] =
  [(-1.0, -0.03), (1.0, 0.0)];

/// Erosion where the inland curve is at its low-erosion values (L481).
const INLAND_LOW_EROSION: f64 = -0.85;

/// Erosion from which the inland curve is nearly flat (L481).
const INLAND_HIGH_EROSION: f64 = 0.2;

/// Inland offset at low erosion by peaks and valleys (L481).
///
/// The middle value 0.72 sits at the middle of the axis (APPROX).
const INLAND_LOW_EROSION_OFFSETS: [(f64, f64); 3] =
  [(-1.0, 0.20), (0.0, 0.72), (1.0, 1.23)];

/// Inland offset at high erosion by peaks and valleys (L481).
const INLAND_HIGH_EROSION_OFFSETS: [(f64, f64); 2] =
  [(-1.0, 0.0), (1.0, 0.1)];

/// Factor anchors by continentalness (L484).
///
/// The far ocean value 3.95 sits at -0.19. The inland taper runs from
/// 6.3 at -0.1 down to 4.69 at 0.06, with 5.47 and 5.08 between them
/// at positions chosen by us (APPROX). The steep ridge dips of L484
/// (2.67, 0.625, 1.37 to 1.56) are absent: the spec gives them only as
/// examples.
const FACTOR_ANCHORS: [(f64, f64); 7] = [
  (-0.19, 3.95),
  (-0.11, 6.3),
  (-0.10, 6.3),
  (-0.02, 5.47),
  (0.02, 5.08),
  (0.06, 4.69),
  (1.0, 4.69),
];

/// Jaggedness weight by continentalness (L486).
const JAGGED_CONTINENTALNESS: [(f64, f64); 4] =
  [(-0.11, 0.0), (0.03, 1.0), (0.65, 1.0), (1.0, 1.0)];

/// Jaggedness weight by erosion (L486, the half amplitude is APPROX).
const JAGGED_EROSION: [(f64, f64); 4] =
  [(-1.0, 1.0), (-0.375, 1.0), (-0.2225, 0.5), (-0.2, 0.0)];

/// Jaggedness amplitude by peaks and valleys (L486).
const JAGGED_PEAKS: [(f64, f64); 2] = [(0.4, 0.3), (1.0, 0.63)];

/// Peaks and valleys below which jaggedness is zero (L486).
const JAGGED_PEAKS_START: f64 = 0.4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The height curves and density formula of the overworld (Spec 2.3).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TerrainShaper;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TerrainShaper {
  /// The shaper; it holds no state.
  pub fn new() -> TerrainShaper {
    TerrainShaper
  }

  /// The final offset: -0.50375 plus the offset curve (L467).
  pub fn offset(&self, c: &ClimateSample) -> f64 {
    OFFSET_BASE + offset_curve(c)
  }

  /// The factor: how steeply density changes with height (L468, L484).
  pub fn factor(&self, c: &ClimateSample) -> f64 {
    interpolate(&FACTOR_ANCHORS, c.continentalness)
  }

  /// The jaggedness: extra roughness at mountain tops (L469, L486).
  pub fn jaggedness(&self, c: &ClimateSample) -> f64 {
    let by_continentalness =
      interpolate(&JAGGED_CONTINENTALNESS, c.continentalness);
    let by_erosion = interpolate(&JAGGED_EROSION, c.erosion);
    let peaks = c.peaks_valleys;
    let by_peaks = if peaks < JAGGED_PEAKS_START {
      0.0
    } else {
      interpolate(&JAGGED_PEAKS, peaks)
    };
    by_continentalness * by_erosion * by_peaks
  }

  /// The depth gradient: +1.5 at Y -64 down to -1.5 at Y 320 (L482).
  pub fn height_gradient(&self, y: i32) -> f64 {
    let span = f64::from(GRADIENT_END_Y - MIN_Y);
    let t = f64::from(y - MIN_Y) / span;
    GRADIENT_AT_MIN + (GRADIENT_AT_END - GRADIENT_AT_MIN) * t
  }

  /// The density at height `y` for a column (Spec 2.3.2).
  ///
  /// A position is solid where the result is above zero. Steps 3 and 4
  /// of 2.3.2 (cave carving, noodle caves, and structure adaptation)
  /// are not applied here: they need the cave functions of 2.9.1, which
  /// this crate does not provide. `jagged` is
  /// `NoiseRouter::jagged` for the column and `base_3d` is
  /// `NoiseRouter::base_noise` for the position. Pass 0.0 as `base_3d`
  /// for the simplified density of the preliminary surface (L496).
  ///
  /// For the tests: the land is filled by `density_in`, a column at a time.
  #[cfg(test)]
  pub fn density(
    &self,
    y: i32,
    c: &ClimateSample,
    jagged: f64,
    base_3d: f64,
  ) -> f64 {
    self.density_in(y, self.column_terms(c, jagged), base_3d)
  }

  /// What the density formula takes from the climate of a column, the same
  /// at every height: the offset, the jagged part and the factor (R657).
  pub(crate) fn column_terms(
    &self,
    c: &ClimateSample,
    jagged: f64,
  ) -> [f64; 3] {
    [
      self.offset(c),
      self.jaggedness(c) * JAGGED_HALF * jagged,
      self.factor(c),
    ]
  }

  /// The density at height `y` of the column with these `column_terms`,
  /// for whoever asks for many heights of one column (R657).
  pub(crate) fn density_in(
    &self,
    y: i32,
    [offset, jagged, factor]: [f64; 3],
    base_3d: f64,
  ) -> f64 {
    let terrain = self.height_gradient(y) + offset + jagged;
    let mut shape = terrain * factor;
    if shape < 0.0 {
      shape *= NEGATIVE_SHRINK;
    }
    let shape = shape * SHAPE_GAIN + base_3d;
    squeeze(bias_towards(y, shape) * RESULT_SCALE)
  }

  /// The highest Y where the simplified density is solid (L496).
  ///
  /// The search runs from Y 320 down to Y -40 and returns -40 when no
  /// Y is solid. The spec's computed upper bound is replaced by 320
  /// (APPROX, architecture section 1).
  pub fn preliminary_surface(
    &self,
    router: &NoiseRouter,
    x: i32,
    z: i32,
  ) -> i32 {
    let c = router.column_climate(x, z);
    let terms = self.column_terms(&c, router.jagged(x, z));
    for y in (PRELIM_BOTTOM..=PRELIM_TOP).rev() {
      if self.density_in(y, terms, 0.0) > 0.0 {
        return y;
      }
    }
    PRELIM_BOTTOM
  }

  /// The highest solid block of the column (`x`, `z`) as the terrain is
  /// really made, before the carvers cut it (R657).
  ///
  /// The preliminary surface leaves the fine base noise out, which moves
  /// the ground up or down by several blocks. Whatever has to lie level
  /// with the land asks here. It is a function of the seed and the column,
  /// so every chunk gets the same answer.
  ///
  /// It reads the noise only below the height that its strongest value
  /// could fill, some 40 heights a column.
  pub(crate) fn land_surface(
    &self,
    router: &NoiseRouter,
    x: i32,
    z: i32,
  ) -> i32 {
    let c = router.column_climate(x, z);
    let terms = self.column_terms(&c, router.jagged(x, z));
    // With the same noise all the way up the density only falls, so half
    // of the heights go with each look. The bottom of the world is always
    // solid and the top always empty (L491).
    let (mut solid, mut empty) = (MIN_Y, PRELIM_TOP);
    while empty - solid > 1 {
      let y = solid + (empty - solid) / 2;
      if self.density_in(y, terms, BASE_NOISE_LIMIT) > 0.0 {
        solid = y;
      } else {
        empty = y;
      }
    }
    let warped = router.warped(x, z);
    (MIN_Y..=solid)
      .rev()
      .find(|&y| {
        let base = router.base_noise_in(warped, y);
        self.density_in(y, terms, base) > 0.0
      })
      .unwrap_or(MIN_Y)
  }

  /// The chance that the bottom layer is unbreakable at `y` (L426).
  ///
  /// Certain at Y -64, falling in steps to none at Y -59.
  pub fn bedrock_chance(y: i32) -> f64 {
    let span = f64::from(BEDROCK_NONE_FROM_Y - MIN_Y);
    (f64::from(BEDROCK_NONE_FROM_Y - y) / span).clamp(0.0, 1.0)
  }

  /// The chance that stone at `y` is Deepslate (L427).
  ///
  /// Certain at Y 0 and below, none at Y 8 and above, linear between.
  pub fn deepslate_chance(y: i32) -> f64 {
    let span = f64::from(DEEPSLATE_NONE_FROM_Y - DEEPSLATE_CERTAIN_Y);
    (f64::from(DEEPSLATE_NONE_FROM_Y - y) / span).clamp(0.0, 1.0)
  }
}

/// The offset curve before the final constant (L471-L481).
fn offset_curve(c: &ClimateSample) -> f64 {
  let peaks = c.peaks_valleys;
  let coast = lerp(
    interpolate(&COAST_LOW_EROSION_OFFSETS, peaks),
    interpolate(&COAST_HIGH_EROSION_OFFSETS, peaks),
    weight(c.erosion, COAST_LOW_EROSION, COAST_HIGH_EROSION),
  );
  let inland = lerp(
    interpolate(&INLAND_LOW_EROSION_OFFSETS, peaks),
    interpolate(&INLAND_HIGH_EROSION_OFFSETS, peaks),
    weight(c.erosion, INLAND_LOW_EROSION, INLAND_HIGH_EROSION),
  );
  let points = [
    SHELF_OFFSETS[0],
    SHELF_OFFSETS[1],
    SHELF_OFFSETS[2],
    SHELF_OFFSETS[3],
    SHELF_OFFSETS[4],
    (COAST_CONTINENTALNESS, coast),
    (COAST_END_CONTINENTALNESS, coast),
    (INLAND_CONTINENTALNESS, inland),
    (FAR_INLAND_CONTINENTALNESS, inland),
  ];
  interpolate(&points, c.continentalness)
}

/// Pulls the shape towards the solid or empty constants at the ends of
/// the world (L491).
fn bias_towards(y: i32, shape: f64) -> f64 {
  if y < BOTTOM_BIAS_END_Y {
    let span = f64::from(BOTTOM_BIAS_END_Y - MIN_Y);
    let t = f64::from(y - MIN_Y) / span;
    lerp(BOTTOM_BIAS_DENSITY, shape, t)
  } else if y > TOP_BIAS_START_Y {
    let span = f64::from(TOP_BIAS_END_Y - TOP_BIAS_START_Y);
    let t = (f64::from(y - TOP_BIAS_START_Y) / span).min(1.0);
    lerp(shape, TOP_BIAS_DENSITY, t)
  } else {
    shape
  }
}

/// Squeezes a density into a gentle range (APPROX, L493).
fn squeeze(x: f64) -> f64 {
  let c = x.clamp(-SQUEEZE_LIMIT, SQUEEZE_LIMIT);
  c / 2.0 - c * c * c / SQUEEZE_CUBIC
}

/// Piecewise linear value of `x` through `points`, flat beyond the ends.
///
/// The x values of `points` must rise strictly.
fn interpolate(points: &[(f64, f64)], x: f64) -> f64 {
  let (first_x, first_y) = points[0];
  if x <= first_x {
    return first_y;
  }
  let (last_x, last_y) = points[points.len() - 1];
  if x >= last_x {
    return last_y;
  }
  for pair in points.windows(2) {
    let (xa, ya) = pair[0];
    let (xb, yb) = pair[1];
    if x <= xb {
      return lerp(ya, yb, (x - xa) / (xb - xa));
    }
  }
  last_y
}

/// Linear blend from `a` (t 0) to `b` (t 1).
fn lerp(a: f64, b: f64, t: f64) -> f64 {
  a + (b - a) * t
}

/// Where `x` lies between `lo` (0) and `hi` (1), clamped to that range.
fn weight(x: f64, lo: f64, hi: f64) -> f64 {
  ((x - lo) / (hi - lo)).clamp(0.0, 1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::BlockPos;

  /// A climate with the given continentalness, erosion, and peaks.
  fn climate(c: f64, e: f64, pv: f64) -> ClimateSample {
    ClimateSample {
      temperature: 0.0,
      humidity: 0.0,
      continentalness: c,
      erosion: e,
      ridges: 0.0,
      peaks_valleys: pv,
      depth: 0.0,
    }
  }

  fn curve(c: f64, e: f64, pv: f64) -> f64 {
    TerrainShaper::new().offset(&climate(c, e, pv)) - OFFSET_BASE
  }

  #[test]
  fn spec_2_3_1_offset_shelf_anchor_values() {
    assert!((curve(-1.1, 0.0, 0.0) - 0.044).abs() < 1e-9);
    assert!((curve(-1.02, 0.0, 0.0) + 0.2222).abs() < 1e-9);
    assert!((curve(-0.51, 0.0, 0.0) + 0.2222).abs() < 1e-9);
    assert!((curve(-0.44, 0.0, 0.0) + 0.12).abs() < 1e-9);
    assert!((curve(-0.18, 0.0, 0.0) + 0.12).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_offset_final_constant_is_added() {
    let shaper = TerrainShaper::new();
    let c = climate(-0.51, 0.0, 0.0);
    assert!((shaper.offset(&c) - (-0.50375 - 0.2222)).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_coast_follows_erosion_and_peaks() {
    // Low erosion at a peak: 0.69; high erosion at a peak: 0.0.
    assert!((curve(-0.16, -0.85, 1.0) - 0.69).abs() < 1e-9);
    assert!(curve(-0.16, 0.7, 1.0).abs() < 1e-9);
    // High erosion at a valley: -0.03.
    assert!((curve(-0.1, 0.7, -1.0) + 0.03).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_inland_follows_erosion_and_peaks() {
    assert!((curve(0.25, -0.85, -1.0) - 0.20).abs() < 1e-9);
    assert!((curve(0.25, -0.85, 1.0) - 1.23).abs() < 1e-9);
    assert!((curve(0.25, 0.2, 1.0) - 0.1).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_factor_anchor_values() {
    let shaper = TerrainShaper::new();
    let f = |c: f64| shaper.factor(&climate(c, 0.0, 0.0));
    assert!((f(-0.19) - 3.95).abs() < 1e-9);
    assert!((f(-0.1) - 6.3).abs() < 1e-9);
    assert!((f(0.06) - 4.69).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_no_jagged_peaks_at_or_below_minus_0_11() {
    let shaper = TerrainShaper::new();
    let j = |c: f64| shaper.jaggedness(&climate(c, -0.9, 1.0));
    assert_eq!(j(-0.11), 0.0);
    assert_eq!(j(-0.5), 0.0);
    assert!((j(0.1) - 0.63).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_1_height_gradient_runs_from_1_5_to_minus_1_5() {
    let shaper = TerrainShaper::new();
    assert!((shaper.height_gradient(-64) - 1.5).abs() < 1e-9);
    assert!((shaper.height_gradient(320) + 1.5).abs() < 1e-9);
  }

  #[test]
  fn spec_2_3_2_bias_makes_the_bottom_solid_and_the_top_empty() {
    let shaper = TerrainShaper::new();
    let c = climate(0.25, 0.2, 0.0);
    assert!(shaper.density(-64, &c, 0.0, 0.0) > 0.0);
    assert!(shaper.density(256, &c, 0.0, 0.0) < 0.0);
    assert!(shaper.density(300, &c, 0.0, 0.0) < 0.0);
  }

  #[test]
  fn spec_2_3_2_inland_plain_is_solid_below_and_empty_above() {
    let shaper = TerrainShaper::new();
    let c = climate(0.25, 0.2, 0.0);
    assert!(shaper.density(40, &c, 0.0, 0.0) > 0.0);
    assert!(shaper.density(120, &c, 0.0, 0.0) < 0.0);
  }

  #[test]
  fn spec_2_3_3_preliminary_surface_stays_in_range() {
    let shaper = TerrainShaper::new();
    let router = NoiseRouter::new(17);
    for x in (-64..64).step_by(16) {
      for z in (-64..64).step_by(16) {
        let y = shaper.preliminary_surface(&router, x, z);
        assert!((PRELIM_BOTTOM..=PRELIM_TOP).contains(&y), "y {y}");
      }
    }
  }

  #[test]
  fn r657_the_terms_of_a_column_are_the_same_at_every_height() {
    let shaper = TerrainShaper::new();
    let router = NoiseRouter::new(17);
    for (x, z) in [(0, 0), (-913, 377), (5_120, -8_044)] {
      let column = router.column_climate(x, z);
      let jagged = router.jagged(x, z);
      let terms = shaper.column_terms(&column, jagged);
      let warped = router.warped(x, z);
      for y in (MIN_Y..PRELIM_TOP).step_by(7) {
        let here = column.clone().with_height(y);
        let base = router.base_noise(BlockPos::new(x, y, z));
        assert_eq!(router.base_noise_in(warped, y), base);
        let want = shaper.density(y, &here, jagged, base);
        assert_eq!(shaper.density_in(y, terms, base), want, "at {y}");
      }
    }
  }

  #[test]
  fn r657_the_land_surface_is_the_first_solid_block_from_above() {
    // Read as the generator reads it, from the top of the world down.
    let shaper = TerrainShaper::new();
    let router = NoiseRouter::new(17);
    let mut apart = 0;
    for x in (-600..600).step_by(75) {
      for z in (-600..600).step_by(75) {
        let c = router.column_climate(x, z);
        let jagged = router.jagged(x, z);
        let want = (MIN_Y..PRELIM_TOP).rev().find(|&y| {
          let base = router.base_noise(BlockPos::new(x, y, z));
          shaper.density(y, &c, jagged, base) > 0.0
        });
        let found = shaper.land_surface(&router, x, z);
        assert_eq!(Some(found), want, "column {x}, {z}");
        let simple = shaper.preliminary_surface(&router, x, z);
        apart = apart.max((found - simple).abs());
      }
    }
    assert!(apart > 2, "the two surfaces differ by {apart} at most");
  }

  #[test]
  fn spec_2_1_1_bedrock_and_deepslate_gradients() {
    assert_eq!(TerrainShaper::bedrock_chance(-64), 1.0);
    assert!((TerrainShaper::bedrock_chance(-60) - 0.2).abs() < 1e-9);
    assert_eq!(TerrainShaper::bedrock_chance(-59), 0.0);
    assert_eq!(TerrainShaper::deepslate_chance(0), 1.0);
    assert!((TerrainShaper::deepslate_chance(4) - 0.5).abs() < 1e-9);
    assert_eq!(TerrainShaper::deepslate_chance(8), 0.0);
  }
}
