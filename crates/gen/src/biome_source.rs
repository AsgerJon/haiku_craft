//! BiomeSource: climate to biome selection and the biome temperature
//! rules (Spec 2.5, 2.6.1).
//!
//! The spec's tables name about sixty overworld biomes. The v1 catalog
//! has 14 (decision R7), so every spec biome is folded onto one of them
//! here, in the tables and the placement helpers. The fold map is our
//! own (APPROX): the spec digest S02a that held the 14-biome fold map is
//! not in this repository. Cave biomes (2.5.4) are absent: v1 has no
//! cave biomes (architecture section 4.3), so depth does not select a
//! biome.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, Content, TemperatureModifier};
use haiku_core::BlockPos;

use crate::climate_sample::ClimateSample;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Upper edges of the temperature bands 0 to 4 (L510).
const TEMPERATURE_EDGES: [f64; 4] = [-0.45, -0.15, 0.2, 0.55];

/// Upper edges of the humidity bands 0 to 4 (L511).
const HUMIDITY_EDGES: [f64; 4] = [-0.35, -0.1, 0.1, 0.3];

/// Upper edges of the erosion bands 0 to 6 (L512).
const EROSION_EDGES: [f64; 6] = [-0.78, -0.375, -0.2225, 0.05, 0.45, 0.55];

/// Continentalness below which the lowest ocean is mushroom fields,
/// which fold to the ocean (L513, R7).
const MUSHROOM_EDGE: f64 = -1.05;

/// Continentalness where the coast begins, below it the ocean (L513).
const OCEAN_EDGE: f64 = -0.19;

/// Upper edges of the coast, near inland, and mid inland zones (L513).
///
/// Zone 0 is the coast, 1 near inland, 2 mid inland, and 3 far inland.
const ZONE_EDGES: [f64; 3] = [-0.11, 0.03, 0.3];

/// Upper edges of the 13 ridge slices (L525-L537).
const RIDGE_EDGES: [f64; 12] = [
  -0.9333, -0.7667, -0.5667, -0.4, -0.2667, -0.05, 0.05, 0.2667, 0.4,
  0.5667, 0.7667, 0.9333,
];

/// Basic middle biome by temperature band (rows) and humidity band
/// (columns), folded to v1 (L541-L545).
///
/// Snowy Taiga and Old Growth Spruce Taiga fold to Taiga; Flower Forest
/// and Dark Forest fold to Forest; Jungle folds to Swamp.
const BASIC_MIDDLE: [[Biome; 5]; 5] = [
  [
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::Taiga,
    Biome::Taiga,
  ],
  [
    Biome::Plains,
    Biome::Plains,
    Biome::Forest,
    Biome::Taiga,
    Biome::Taiga,
  ],
  [
    Biome::Forest,
    Biome::Plains,
    Biome::Forest,
    Biome::BirchForest,
    Biome::Forest,
  ],
  [
    Biome::Savanna,
    Biome::Savanna,
    Biome::Forest,
    Biome::Swamp,
    Biome::Swamp,
  ],
  [Biome::Desert; 5],
];

/// Plateau biome by temperature band and humidity band, folded to v1
/// (L553-L557).
///
/// Meadow and Cherry Grove fold to Plains, Pale Garden to Forest,
/// Badlands to Desert, Wooded Badlands to Savanna.
const BASIC_PLATEAU: [[Biome; 5]; 5] = [
  [
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::Taiga,
    Biome::Taiga,
  ],
  [
    Biome::Plains,
    Biome::Plains,
    Biome::Forest,
    Biome::Taiga,
    Biome::Taiga,
  ],
  [
    Biome::Plains,
    Biome::Plains,
    Biome::Plains,
    Biome::Plains,
    Biome::Forest,
  ],
  [
    Biome::Savanna,
    Biome::Savanna,
    Biome::Forest,
    Biome::Forest,
    Biome::Swamp,
  ],
  [
    Biome::Desert,
    Biome::Desert,
    Biome::Desert,
    Biome::Savanna,
    Biome::Savanna,
  ],
];

/// Warm patch temperature of a frozen biome (L613).
const FROZEN_PATCH_TEMPERATURE: f32 = 0.2;

/// Frozen noise above this value makes a warm patch (APPROX, L613).
const FROZEN_PATCH_THRESHOLD: f64 = 0.3;

/// Y above which temperature drops with altitude (L612).
const ALTITUDE_START_Y: i32 = 80;

/// Temperature drop per block above `ALTITUDE_START_Y`: 0.05 per 40
/// blocks (L612, the small noise term is absent).
const ALTITUDE_DROP_PER_BLOCK: f32 = 0.05 / 40.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Selects the biome of a climate and reads biome temperatures (Spec
/// 2.5, 2.6.1).
///
/// The biome data comes from the content catalog, which this type
/// holds for its whole life.
#[derive(Clone, Debug, PartialEq)]
pub struct BiomeSource {
  /// The catalog that holds the 14 v1 biomes.
  content: &'static Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BiomeSource {
  /// A source that reads biome data from `content`.
  pub fn new(content: &'static Content) -> BiomeSource {
    BiomeSource { content }
  }

  /// The v1 biome of a climate (Spec 2.5.2, 2.5.3, decision R7).
  ///
  /// Continentalness picks the ocean layer or the land layer. On land
  /// the ridges pick one of 13 slices, and the slice, erosion, and zone
  /// pick the biome. Ridges at or above 0 select the variant tables.
  /// Depth is ignored, since v1 has no cave biomes.
  pub fn biome(&self, c: &ClimateSample) -> Biome {
    if c.continentalness < MUSHROOM_EDGE {
      return Biome::Ocean;
    }
    let t = band(c.temperature, &TEMPERATURE_EDGES);
    if c.continentalness < OCEAN_EDGE {
      return if t == 0 {
        Biome::FrozenOcean
      } else {
        Biome::Ocean
      };
    }
    let h = band(c.humidity, &HUMIDITY_EDGES);
    let e = band(c.erosion, &EROSION_EDGES);
    let z = band(c.continentalness, &ZONE_EDGES);
    let positive = c.ridges >= 0.0;
    match band(c.ridges, &RIDGE_EDGES) {
      0 | 4 | 8 | 12 => mid(t, h, e, z, positive),
      1 | 3 | 9 | 11 => high(t, h, e, z, positive),
      2 | 10 => peaks(t, h, e, z, positive),
      5 | 7 => low(t, h, e, z, positive),
      _ => valleys(t, h, e, z, positive),
    }
  }

  /// The temperature of `biome` at `pos` (Spec 2.6.1).
  ///
  /// A frozen biome has warm patches where the frozen noise `frozen`
  /// (`NoiseRouter::frozen`) is above its threshold. Temperature drops
  /// above Y 80 by 0.05 per 40 blocks.
  ///
  /// # Panics
  ///
  /// When the catalog has no row for `biome`, which `Content::build`
  /// rules out.
  pub fn temperature(
    &self,
    biome: Biome,
    pos: BlockPos,
    frozen: f64,
  ) -> f32 {
    let def = self.content.biome(biome);
    let base = match def.temperature_modifier {
      TemperatureModifier::Frozen if frozen > FROZEN_PATCH_THRESHOLD => {
        FROZEN_PATCH_TEMPERATURE
      }
      _ => def.temperature,
    };
    if pos.y > ALTITUDE_START_Y {
      let above = (pos.y - ALTITUDE_START_Y) as f32;
      base - above * ALTITUDE_DROP_PER_BLOCK
    } else {
      base
    }
  }
}

/// The number of edges at or below `value`, which is its band.
fn band(value: f64, edges: &[f64]) -> usize {
  edges.iter().filter(|&&edge| value >= edge).count()
}

/// The biome of a middle slice (L540-L551, L561).
fn mid(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  if z == 0 && e <= 2 {
    // Stony Shore, folded to Beach.
    return Biome::Beach;
  }
  if e == 6 && z >= 1 {
    return if t == 0 {
      middle(t, h, positive)
    } else {
      Biome::Swamp
    };
  }
  match e {
    0 => slope(t, h, positive),
    1 => match z {
      1 | 2 => mid_or_badlands_or_slope(t, h, positive),
      _ => {
        if t == 0 {
          slope(t, h, positive)
        } else {
          plateau(t, h, positive)
        }
      }
    },
    2 => match z {
      2 => mid_or_badlands(t, h, positive),
      _ => plateau(t, h, positive),
    },
    3 => {
      if z <= 1 {
        middle(t, h, positive)
      } else {
        mid_or_badlands(t, h, positive)
      }
    }
    4 => {
      if z == 0 {
        coast_beach_or_middle(t, h, positive)
      } else {
        middle(t, h, positive)
      }
    }
    5 => match z {
      0 => shattered_coast(t, h, positive),
      1 => windswept_choice(t, h, positive),
      _ => shattered(t, h, positive),
    },
    _ => {
      if z == 0 {
        coast_beach_or_middle(t, h, positive)
      } else {
        middle(t, h, positive)
      }
    }
  }
}

/// The biome of a high slice (L581-L584, L561).
fn high(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  match e {
    0 => match z {
      0 => middle(t, h, positive),
      1 => slope(t, h, positive),
      _ => peak(t, h, positive),
    },
    1 => match z {
      0 => middle(t, h, positive),
      1 => mid_or_badlands_or_slope(t, h, positive),
      _ => slope(t, h, positive),
    },
    2 => {
      if z < 2 {
        middle(t, h, positive)
      } else {
        plateau(t, h, positive)
      }
    }
    3 => match z {
      0 | 1 => middle(t, h, positive),
      2 => mid_or_badlands(t, h, positive),
      _ => plateau(t, h, positive),
    },
    5 => {
      if z < 2 {
        windswept_choice(t, h, positive)
      } else {
        shattered(t, h, positive)
      }
    }
    _ => middle(t, h, positive),
  }
}

/// The biome of a peaks slice (L573-L579, L561).
fn peaks(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  match e {
    0 => peak(t, h, positive),
    1 => {
      if z < 2 {
        mid_or_badlands_or_slope(t, h, positive)
      } else {
        peak(t, h, positive)
      }
    }
    2 => {
      if z < 2 {
        middle(t, h, positive)
      } else {
        plateau(t, h, positive)
      }
    }
    3 => match z {
      0 | 1 => middle(t, h, positive),
      2 => mid_or_badlands(t, h, positive),
      _ => plateau(t, h, positive),
    },
    5 => {
      if z < 2 {
        windswept_choice(t, h, positive)
      } else {
        shattered(t, h, positive)
      }
    }
    _ => middle(t, h, positive),
  }
}

/// The biome of a low slice (L592-L594, L561).
fn low(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  if z == 0 && e != 5 {
    // Stony Shore and the coast beaches, folded to Beach.
    return Biome::Beach;
  }
  if e == 6 && z >= 1 {
    return if t == 0 {
      middle(t, h, positive)
    } else {
      Biome::Swamp
    };
  }
  match e {
    0 | 1 => {
      if z == 1 {
        mid_or_badlands(t, h, positive)
      } else {
        mid_or_badlands_or_slope(t, h, positive)
      }
    }
    2 | 3 => {
      if z == 1 {
        middle(t, h, positive)
      } else {
        mid_or_badlands(t, h, positive)
      }
    }
    4 => mid_or_badlands(t, h, positive),
    5 => match z {
      0 => shattered_coast(t, h, positive),
      1 => windswept_choice(t, h, positive),
      _ => middle(t, h, positive),
    },
    _ => middle(t, h, positive),
  }
}

/// The biome of a valleys slice (L596-L599, L561).
fn valleys(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  match e {
    0 | 1 => {
      if z >= 2 {
        mid_or_badlands(t, h, positive)
      } else {
        river(t)
      }
    }
    2..=5 => river(t),
    _ => {
      if z == 0 {
        river(t)
      } else if t == 0 {
        Biome::FrozenRiver
      } else {
        Biome::Swamp
      }
    }
  }
}

/// The middle biome, with the variant table on the positive side
/// (L541-L551).
fn middle(t: usize, h: usize, positive: bool) -> Biome {
  if positive {
    if let Some(variant) = middle_variant(t, h) {
      return variant;
    }
  }
  BASIC_MIDDLE[t][h]
}

/// The plateau biome, with the variant table on the positive side
/// (L553-L558).
fn plateau(t: usize, h: usize, positive: bool) -> Biome {
  if positive {
    if let Some(variant) = plateau_variant(t, h) {
      return variant;
    }
  }
  BASIC_PLATEAU[t][h]
}

/// The variant middle biome of a cell, where the spec gives one.
fn middle_variant(t: usize, h: usize) -> Option<Biome> {
  match (t, h) {
    // Ice Spikes.
    (0, 0) => Some(Biome::SnowyPlains),
    // Snowy Taiga.
    (0, 2) => Some(Biome::Taiga),
    // Dappled Forest.
    (1, 0) => Some(Biome::Forest),
    // Old Growth Pine Taiga.
    (1, 4) => Some(Biome::Taiga),
    // Sunflower Plains.
    (2, 0) => Some(Biome::Plains),
    // Old Growth Birch Forest.
    (2, 3) => Some(Biome::BirchForest),
    // Plains.
    (3, 2) => Some(Biome::Plains),
    // Sparse and Bamboo Jungle.
    (3, 3) | (3, 4) => Some(Biome::Swamp),
    _ => None,
  }
}

/// The variant plateau biome of a cell, where the spec gives one
/// (L558).
fn plateau_variant(t: usize, h: usize) -> Option<Biome> {
  match (t, h) {
    // Ice Spikes.
    (0, 0) => Some(Biome::SnowyPlains),
    // Cherry Grove and Meadow.
    (1, 0) | (1, 2) | (1, 3) => Some(Biome::Plains),
    // Old Growth Pine Taiga.
    (1, 4) => Some(Biome::Taiga),
    // Cherry Grove.
    (2, 0) | (2, 1) => Some(Biome::Plains),
    (2, 2) => Some(Biome::Forest),
    (2, 3) => Some(Biome::BirchForest),
    // Eroded Badlands.
    (4, 0) | (4, 1) => Some(Biome::Desert),
    _ => None,
  }
}

/// The shattered (windswept) biome, from band 3 the middle biome
/// (L559).
fn shattered(t: usize, h: usize, positive: bool) -> Biome {
  if t <= 2 {
    Biome::WindsweptHills
  } else {
    middle(t, h, positive)
  }
}

/// The windswept savanna rule, else the shattered biome (L565).
fn windswept_choice(t: usize, h: usize, positive: bool) -> Biome {
  if t > 1 && h < 4 && positive {
    Biome::Savanna
  } else {
    shattered(t, h, positive)
  }
}

/// The shattered coast: beach on the negative side, else the middle
/// biome, then the windswept savanna rule (L567).
fn shattered_coast(t: usize, h: usize, positive: bool) -> Biome {
  if positive {
    if t > 1 && h < 4 {
      Biome::Savanna
    } else {
      middle(t, h, positive)
    }
  } else {
    beach(t)
  }
}

/// The coast of erosion 4 and 6: beach on the negative side, else the
/// middle biome (L590, L594).
fn coast_beach_or_middle(t: usize, h: usize, positive: bool) -> Biome {
  if positive {
    middle(t, h, positive)
  } else {
    beach(t)
  }
}

/// The beach, Desert at band 4 (L566). Snowy Beach folds to Beach.
fn beach(t: usize) -> Biome {
  if t == 4 {
    Biome::Desert
  } else {
    Biome::Beach
  }
}

/// The badlands choice, folded: Desert, or Savanna for wooded (L564).
fn badlands(h: usize) -> Biome {
  if h >= 3 {
    Biome::Savanna
  } else {
    Biome::Desert
  }
}

/// The slope biome (L568): plateau at bands 3 and 4, else Snowy Slopes
/// (folded to Snowy Plains) or Grove (folded to Taiga).
fn slope(t: usize, h: usize, positive: bool) -> Biome {
  if t >= 3 {
    plateau(t, h, positive)
  } else if h <= 1 {
    Biome::SnowyPlains
  } else {
    Biome::Taiga
  }
}

/// The middle biome, or the badlands choice at band 4 (L562).
fn mid_or_badlands(t: usize, h: usize, positive: bool) -> Biome {
  if t == 4 {
    badlands(h)
  } else {
    middle(t, h, positive)
  }
}

/// The slope at band 0, else the middle or badlands choice (L563).
fn mid_or_badlands_or_slope(t: usize, h: usize, positive: bool) -> Biome {
  if t == 0 {
    slope(t, h, positive)
  } else {
    mid_or_badlands(t, h, positive)
  }
}

/// The peak biome (L569). Frozen Peaks fold to Snowy Plains, Jagged and
/// Stony Peaks to Windswept Hills.
fn peak(t: usize, h: usize, positive: bool) -> Biome {
  match t {
    0..=2 => {
      if positive {
        Biome::SnowyPlains
      } else {
        Biome::WindsweptHills
      }
    }
    3 => Biome::WindsweptHills,
    _ => badlands(h),
  }
}

/// The river of a temperature band: Frozen River at band 0 (L597).
fn river(t: usize) -> Biome {
  if t == 0 {
    Biome::FrozenRiver
  } else {
    Biome::River
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rng;

  fn climate(t: f64, h: f64, c: f64, e: f64, r: f64) -> ClimateSample {
    ClimateSample {
      temperature: t,
      humidity: h,
      continentalness: c,
      erosion: e,
      ridges: r,
      peaks_valleys: ClimateSample::fold_ridges(r),
      depth: 0.0,
    }
  }

  fn source() -> BiomeSource {
    BiomeSource::new(Content::get())
  }

  #[test]
  fn spec_2_5_1_temperature_humidity_and_erosion_bands() {
    assert_eq!(band(-0.5, &TEMPERATURE_EDGES), 0);
    assert_eq!(band(-0.3, &TEMPERATURE_EDGES), 1);
    assert_eq!(band(0.0, &TEMPERATURE_EDGES), 2);
    assert_eq!(band(0.3, &TEMPERATURE_EDGES), 3);
    assert_eq!(band(0.9, &TEMPERATURE_EDGES), 4);
    assert_eq!(band(-0.9, &HUMIDITY_EDGES), 0);
    assert_eq!(band(0.0, &HUMIDITY_EDGES), 2);
    assert_eq!(band(0.5, &HUMIDITY_EDGES), 4);
    assert_eq!(band(-1.0, &EROSION_EDGES), 0);
    assert_eq!(band(0.0, &EROSION_EDGES), 3);
    assert_eq!(band(0.6, &EROSION_EDGES), 6);
  }

  #[test]
  fn spec_2_5_1_continentalness_zones() {
    assert_eq!(band(-0.15, &ZONE_EDGES), 0);
    assert_eq!(band(0.0, &ZONE_EDGES), 1);
    assert_eq!(band(0.1, &ZONE_EDGES), 2);
    assert_eq!(band(0.5, &ZONE_EDGES), 3);
  }

  #[test]
  fn spec_2_5_2_ocean_layer_by_temperature() {
    let s = source();
    let at = |t: f64, c: f64| s.biome(&climate(t, 0.0, c, 0.0, 0.0));
    assert_eq!(at(-0.9, -0.5), Biome::FrozenOcean);
    assert_eq!(at(0.0, -0.5), Biome::Ocean);
    assert_eq!(at(0.9, -0.3), Biome::Ocean);
  }

  #[test]
  fn spec_2_5_2_mushroom_fields_fold_to_ocean_in_any_climate() {
    let s = source();
    let at = |t: f64| s.biome(&climate(t, 0.0, -1.1, 0.0, 0.0));
    assert_eq!(at(-0.9), Biome::Ocean);
    assert_eq!(at(0.9), Biome::Ocean);
  }

  #[test]
  fn spec_2_5_3_positive_ridges_select_the_variant() {
    let s = source();
    // Band 1 humidity 0 at mid inland and erosion 4 is Plains on the
    // negative side and Forest (Dappled Forest) on the positive side.
    let neg = s.biome(&climate(-0.3, -0.5, 0.5, 0.2, -0.3));
    let pos = s.biome(&climate(-0.3, -0.5, 0.5, 0.2, 0.3));
    assert_eq!(neg, Biome::Plains);
    assert_eq!(pos, Biome::Forest);
  }

  #[test]
  fn spec_2_5_3_hot_middle_is_desert() {
    let s = source();
    let c = climate(0.9, 0.0, 0.5, 0.2, -0.3);
    assert_eq!(s.biome(&c), Biome::Desert);
  }

  #[test]
  fn spec_2_5_3_every_v1_biome_is_reachable() {
    let s = source();
    let mut rng = Rng::new(77);
    let mut seen = [false; 14];
    for _ in 0..200_000 {
      let mut draw = || rng.next_f64() * 2.0 - 1.0;
      let c = ClimateSample {
        temperature: draw(),
        humidity: draw(),
        continentalness: draw() * 1.1 + 0.1,
        erosion: draw(),
        ridges: draw(),
        peaks_valleys: 0.0,
        depth: 0.0,
      };
      let biome = s.biome(&c);
      let index = Biome::ALL
        .iter()
        .position(|&b| b == biome)
        .expect("ALL lists every biome");
      seen[index] = true;
    }
    assert!(seen.iter().all(|&s| s), "seen {seen:?}");
  }

  #[test]
  fn spec_2_6_1_altitude_drop_is_0_05_per_40_blocks() {
    let s = source();
    let base = s.temperature(Biome::Plains, BlockPos::new(0, 80, 0), 0.0);
    let high = s.temperature(Biome::Plains, BlockPos::new(0, 120, 0), 0.0);
    assert!((base - 0.8).abs() < 1e-6);
    assert!((base - high - 0.05).abs() < 1e-5);
  }

  #[test]
  fn spec_2_6_1_frozen_patch_is_warm_about_0_2() {
    let s = source();
    let pos = BlockPos::new(0, 60, 0);
    let patch = s.temperature(Biome::FrozenOcean, pos, 1.0);
    let plain = s.temperature(Biome::FrozenOcean, pos, 0.0);
    assert!((patch - 0.2).abs() < 1e-6);
    assert!(plain.abs() < 1e-6);
    let river = s.temperature(Biome::FrozenRiver, pos, 1.0);
    assert!(river.abs() < 1e-6);
  }

  #[test]
  fn spec_1_5_5_precipitation_is_snow_below_0_15() {
    use haiku_content::Precipitation;
    let c = source().content;
    let plains = c.biome(Biome::Plains);
    assert_eq!(plains.precipitation(0.1), Precipitation::Snow);
    assert_eq!(plains.precipitation(0.2), Precipitation::Rain);
    let desert = c.biome(Biome::Desert);
    assert_eq!(desert.precipitation(2.0), Precipitation::None);
  }
}
