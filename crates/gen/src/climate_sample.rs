//! ClimateSample: the seven climate values at one position (Spec 2.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Centre of the folded ridge line, two thirds (L454).
const FOLD_CENTRE: f64 = 2.0 / 3.0;

/// Half-width subtracted after the fold, one third (L454).
const FOLD_WIDTH: f64 = 1.0 / 3.0;

/// Gain applied after the fold, minus three (L454).
const FOLD_GAIN: f64 = -3.0;

/// Upper edges of the named peaks and valleys bands (L455).
const PEAK_BAND_EDGES: [f64; 4] = [0.05, 0.2667, 0.4, 0.5667];

/// Blocks of height per unit of depth (APPROX, architecture section 1).
///
/// The spec puts surface biomes at depth 0 and the lowest layer near
/// depth 1.1 (L507, L605). This span gives 1.1 at Y -60.
const DEPTH_SPAN: f64 = 112.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The climate at one position (Spec 2.5.1).
///
/// The five noises do not depend on height, so every block of a column
/// shares them. Only `depth` changes with Y; see `with_height`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateSample {
  /// Temperature noise, about -1 (cold) to 1 (hot) (L451).
  pub temperature: f64,
  /// Humidity noise, about -1 (dry) to 1 (wet) (L452).
  pub humidity: f64,
  /// Continentalness: low is ocean, high is deep inland (L448).
  pub continentalness: f64,
  /// Erosion: low is mountainous, high is flat (L449).
  pub erosion: f64,
  /// Ridges, the "weirdness" noise (L450).
  pub ridges: f64,
  /// Peaks and valleys, folded from the ridges (L454).
  pub peaks_valleys: f64,
  /// Depth: 0 at sea level, growing downward (L507).
  pub depth: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ClimateSample {
  /// The peaks and valleys value of a ridges value (L454).
  ///
  /// It is 1 at a ridge of 2/3, 0 at 1/3 and at 1, and -1 at 0. The
  /// spec's text says -2 at 0, which its own formula does not give.
  pub fn fold_ridges(ridges: f64) -> f64 {
    FOLD_GAIN * ((ridges.abs() - FOLD_CENTRE).abs() - FOLD_WIDTH)
  }

  /// This sample with `depth` taken at height `y` (L507).
  pub fn with_height(self, y: i32) -> ClimateSample {
    let depth = f64::from(SEA_LEVEL - y) / DEPTH_SPAN;
    ClimateSample { depth, ..self }
  }

  /// The named peaks and valleys band, 0 (valley) to 4 (peak) (L455).
  pub fn peak_band(&self) -> usize {
    PEAK_BAND_EDGES
      .iter()
      .filter(|&&edge| self.peaks_valleys > edge)
      .count()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_2_2_1_folded_ridge_anchor_values() {
    assert!((ClimateSample::fold_ridges(2.0 / 3.0) - 1.0).abs() < 1e-12);
    assert!(ClimateSample::fold_ridges(1.0 / 3.0).abs() < 1e-12);
    assert!(ClimateSample::fold_ridges(1.0).abs() < 1e-12);
    assert!((ClimateSample::fold_ridges(0.0) + 1.0).abs() < 1e-12);
  }

  #[test]
  fn spec_2_2_1_folded_ridge_is_symmetric() {
    for r in [0.1, 0.45, 0.8] {
      let pos = ClimateSample::fold_ridges(r);
      assert!((pos - ClimateSample::fold_ridges(-r)).abs() < 1e-12);
    }
  }

  #[test]
  fn spec_2_2_1_peak_bands_follow_the_edges() {
    let at = |pv: f64| ClimateSample {
      temperature: 0.0,
      humidity: 0.0,
      continentalness: 0.0,
      erosion: 0.0,
      ridges: 0.0,
      peaks_valleys: pv,
      depth: 0.0,
    };
    assert_eq!(at(-0.5).peak_band(), 0);
    assert_eq!(at(0.1).peak_band(), 1);
    assert_eq!(at(0.3).peak_band(), 2);
    assert_eq!(at(0.5).peak_band(), 3);
    assert_eq!(at(0.9).peak_band(), 4);
  }

  #[test]
  fn spec_2_5_1_depth_is_zero_at_sea_level_and_near_1_1_at_the_bottom() {
    let base = ClimateSample {
      temperature: 0.0,
      humidity: 0.0,
      continentalness: 0.0,
      erosion: 0.0,
      ridges: 0.0,
      peaks_valleys: 0.0,
      depth: 0.0,
    };
    assert_eq!(base.clone().with_height(63).depth, 0.0);
    assert!((base.with_height(-60).depth - 1.1).abs() < 0.01);
  }
}
