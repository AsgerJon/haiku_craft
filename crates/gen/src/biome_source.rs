//! BiomeSource: climate to biome selection and the biome temperature
//! rules (Spec 2.5, 2.6.1).
//!
//! The spec's tables name about sixty overworld biomes. The catalog has
//! the 52 surface biomes (the 14 original ones and 38 variants). Stage B:
//! selection follows the spec's tables, so all 52 surface biomes are
//! generated. Trees, plants, and surface blocks of the variants still
//! follow their fold (see `STAGE_A_FOLD`) until a later feature stage.
//! Cave biomes (2.5.4) are absent: v1 has no cave biomes (architecture
//! section 4.3), so depth does not select a biome.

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

/// Continentalness below which the lowest ocean is Mushroom Fields
/// (L513, L517).
const MUSHROOM_EDGE: f64 = -1.05;

/// Continentalness below which the ocean is deep (L513, L518).
const DEEP_OCEAN_EDGE: f64 = -0.455;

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
/// (columns) (L541 to L545).
const BASIC_MIDDLE: [[Biome; 5]; 5] = [
  [
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyTaiga,
    Biome::Taiga,
  ],
  [
    Biome::Plains,
    Biome::Plains,
    Biome::Forest,
    Biome::Taiga,
    Biome::OldGrowthSpruceTaiga,
  ],
  [
    Biome::FlowerForest,
    Biome::Plains,
    Biome::Forest,
    Biome::BirchForest,
    Biome::DarkForest,
  ],
  [
    Biome::Savanna,
    Biome::Savanna,
    Biome::Forest,
    Biome::Jungle,
    Biome::Jungle,
  ],
  [Biome::Desert; 5],
];

/// Plateau biome by temperature band (rows) and humidity band (columns)
/// (L553 to L557).
const BASIC_PLATEAU: [[Biome; 5]; 5] = [
  [
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyPlains,
    Biome::SnowyTaiga,
    Biome::SnowyTaiga,
  ],
  [
    Biome::Meadow,
    Biome::Meadow,
    Biome::Forest,
    Biome::Taiga,
    Biome::OldGrowthSpruceTaiga,
  ],
  [
    Biome::Meadow,
    Biome::Meadow,
    Biome::Meadow,
    Biome::Meadow,
    Biome::PaleGarden,
  ],
  [
    Biome::SavannaPlateau,
    Biome::SavannaPlateau,
    Biome::Forest,
    Biome::Forest,
    Biome::Jungle,
  ],
  [
    Biome::Badlands,
    Biome::Badlands,
    Biome::Badlands,
    Biome::WoodedBadlands,
    Biome::WoodedBadlands,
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

/// Stage A: each variant with the biome whose catalog rows it copies
/// (test only). Stage B: selection yields the variant itself, at the
/// spec entry named in each comment. The rows still follow the fold
/// until a later feature stage, so this table records the row source.
#[cfg(test)]
pub(crate) const STAGE_A_FOLD: [(Biome, Biome); 38] = [
  // Middle variant (2, 0), L547 to L551.
  (Biome::SunflowerPlains, Biome::Plains),
  // Plateau table (1, 0), (1, 2), (1, 3), L553 to L557.
  (Biome::Meadow, Biome::Plains),
  // Plateau variant (1, 0), (2, 0), (2, 1), L558.
  (Biome::CherryGrove, Biome::Plains),
  // Plateau table (3, 0), (3, 1), L553 to L557.
  (Biome::SavannaPlateau, Biome::Savanna),
  // Windswept savanna rule, L565.
  (Biome::WindsweptSavanna, Biome::Savanna),
  // Middle variant (2, 3), L547 to L551.
  (Biome::OldGrowthBirchForest, Biome::BirchForest),
  // Middle table (2, 4), L541 to L545.
  (Biome::DarkForest, Biome::Forest),
  // Middle table (2, 0), L541 to L545.
  (Biome::FlowerForest, Biome::Forest),
  // Middle variant (1, 0), L547 to L551.
  (Biome::DappledForest, Biome::Forest),
  // Plateau table (2, 4), L553 to L557.
  (Biome::PaleGarden, Biome::Forest),
  // Middle variant (0, 2), L547 to L551.
  (Biome::SnowyTaiga, Biome::Taiga),
  // Middle variant (1, 4), L547 to L551.
  (Biome::OldGrowthPineTaiga, Biome::Taiga),
  // Middle table (1, 4), L541 to L545.
  (Biome::OldGrowthSpruceTaiga, Biome::Taiga),
  // Slope rule, L568.
  (Biome::Grove, Biome::Taiga),
  // Shattered table, L559.
  (Biome::WindsweptGravellyHills, Biome::WindsweptHills),
  // Shattered table, L559.
  (Biome::WindsweptForest, Biome::WindsweptHills),
  // Middle table (3, 3) and (3, 4), L541 to L545.
  (Biome::Jungle, Biome::Swamp),
  // Middle variant (3, 3), L547 to L551.
  (Biome::SparseJungle, Biome::Swamp),
  // Middle variant (3, 4), L547 to L551.
  (Biome::BambooJungle, Biome::Swamp),
  // Plateau table (4, 0) to (4, 2), L553 to L557.
  (Biome::Badlands, Biome::Desert),
  // Plateau variant (4, 0), (4, 1), L558.
  (Biome::ErodedBadlands, Biome::Desert),
  // Plateau table (4, 3), (4, 4), L553 to L557.
  (Biome::WoodedBadlands, Biome::Savanna),
  // Middle variant (0, 0), L547 to L551.
  (Biome::IceSpikes, Biome::SnowyPlains),
  // Slope rule, L568.
  (Biome::SnowySlopes, Biome::SnowyPlains),
  // Peak rule, L569.
  (Biome::FrozenPeaks, Biome::SnowyPlains),
  // Peak rule, L569.
  (Biome::JaggedPeaks, Biome::WindsweptHills),
  // Peak rule, L569.
  (Biome::StonyPeaks, Biome::WindsweptHills),
  // Beach rule, L566.
  (Biome::SnowyBeach, Biome::Beach),
  // Mid slice coast, L587.
  (Biome::StonyShore, Biome::Beach),
  // Mid slice swamp, L588.
  (Biome::MangroveSwamp, Biome::Swamp),
  // Mushroom Fields, lowest continentalness, L517.
  (Biome::MushroomFields, Biome::Ocean),
  // Ocean layer, deep ocean (L518).
  (Biome::DeepOcean, Biome::Ocean),
  // Ocean layer, cold ocean (L519).
  (Biome::ColdOcean, Biome::Ocean),
  // Ocean layer, deep cold ocean (L518).
  (Biome::DeepColdOcean, Biome::Ocean),
  // Ocean layer, deep frozen ocean (L518).
  (Biome::DeepFrozenOcean, Biome::FrozenOcean),
  // Ocean layer, lukewarm ocean (L519).
  (Biome::LukewarmOcean, Biome::Ocean),
  // Ocean layer, deep lukewarm ocean (L518).
  (Biome::DeepLukewarmOcean, Biome::Ocean),
  // Ocean layer, warm ocean (L519).
  (Biome::WarmOcean, Biome::Ocean),
];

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
  /// The catalog that holds the 52 overworld biomes.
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

  /// The biome of a climate (Spec 2.5.2, 2.5.3, decision R7).
  ///
  /// Continentalness picks the ocean layer or the land layer. On land
  /// the ridges pick one of 13 slices, and the slice, erosion, and zone
  /// pick the biome. Ridges at or above 0 select the variant tables.
  /// Depth is ignored, since v1 has no cave biomes.
  pub fn biome(&self, c: &ClimateSample) -> Biome {
    if c.continentalness < MUSHROOM_EDGE {
      return Biome::MushroomFields;
    }
    let t = band(c.temperature, &TEMPERATURE_EDGES);
    if c.continentalness < DEEP_OCEAN_EDGE {
      return deep_ocean(t);
    }
    if c.continentalness < OCEAN_EDGE {
      return ocean(t);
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

/// The biome of a middle slice (L586 to L590, L561).
fn mid(t: usize, h: usize, e: usize, z: usize, positive: bool) -> Biome {
  if z == 0 && e <= 2 {
    return Biome::StonyShore;
  }
  if e == 6 && z >= 1 {
    return if t == 0 {
      middle(t, h, positive)
    } else {
      swamp(t)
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
    // Stony Shore on erosion 0 to 2, else the coast beach.
    return if e <= 2 { Biome::StonyShore } else { beach(t) };
  }
  if e == 6 && z >= 1 {
    return if t == 0 {
      middle(t, h, positive)
    } else {
      swamp(t)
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
        swamp(t)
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

/// The variant middle biome of a cell, where the spec gives one
/// (L547 to L551).
fn middle_variant(t: usize, h: usize) -> Option<Biome> {
  match (t, h) {
    // Ice Spikes.
    (0, 0) => Some(Biome::IceSpikes),
    // Snowy Taiga.
    (0, 2) => Some(Biome::SnowyTaiga),
    // Dappled Forest.
    (1, 0) => Some(Biome::DappledForest),
    // Old Growth Pine Taiga.
    (1, 4) => Some(Biome::OldGrowthPineTaiga),
    // Sunflower Plains.
    (2, 0) => Some(Biome::SunflowerPlains),
    // Old Growth Birch Forest.
    (2, 3) => Some(Biome::OldGrowthBirchForest),
    // Plains.
    (3, 2) => Some(Biome::Plains),
    // Sparse Jungle.
    (3, 3) => Some(Biome::SparseJungle),
    // Bamboo Jungle.
    (3, 4) => Some(Biome::BambooJungle),
    _ => None,
  }
}

/// The variant plateau biome of a cell, where the spec gives one
/// (L558).
fn plateau_variant(t: usize, h: usize) -> Option<Biome> {
  match (t, h) {
    // Ice Spikes.
    (0, 0) => Some(Biome::IceSpikes),
    // Cherry Grove.
    (1, 0) | (2, 0) | (2, 1) => Some(Biome::CherryGrove),
    // Meadow.
    (1, 2) | (1, 3) => Some(Biome::Meadow),
    // Old Growth Pine Taiga.
    (1, 4) => Some(Biome::OldGrowthPineTaiga),
    // Forest and Birch Forest.
    (2, 2) => Some(Biome::Forest),
    (2, 3) => Some(Biome::BirchForest),
    // Eroded Badlands.
    (4, 0) | (4, 1) => Some(Biome::ErodedBadlands),
    _ => None,
  }
}

/// The shattered (windswept) biome of a cell (L559). Bands 3 and 4
/// fall back to the middle biome.
fn shattered(t: usize, h: usize, positive: bool) -> Biome {
  match t {
    0 | 1 => match h {
      0 | 1 => Biome::WindsweptGravellyHills,
      2 => Biome::WindsweptHills,
      _ => Biome::WindsweptForest,
    },
    2 => match h {
      0..=2 => Biome::WindsweptHills,
      _ => Biome::WindsweptForest,
    },
    _ => middle(t, h, positive),
  }
}

/// The windswept savanna where the spec gives it, else the shattered
/// biome (L565).
fn windswept_choice(t: usize, h: usize, positive: bool) -> Biome {
  if t > 1 && h < 4 && positive {
    Biome::WindsweptSavanna
  } else {
    shattered(t, h, positive)
  }
}

/// The shattered coast: beach on the negative side, else the middle
/// biome, then the windswept savanna rule (L567).
fn shattered_coast(t: usize, h: usize, positive: bool) -> Biome {
  if positive {
    if t > 1 && h < 4 {
      Biome::WindsweptSavanna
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

/// The beach: Snowy Beach at band 0, Desert (no beach) at band 4, and
/// Beach otherwise (L566).
fn beach(t: usize) -> Biome {
  match t {
    0 => Biome::SnowyBeach,
    4 => Biome::Desert,
    _ => Biome::Beach,
  }
}

/// The swamp of a temperature band 1 to 4: Swamp at bands 1 and 2,
/// Mangrove Swamp at bands 3 and 4 (L588, L598).
fn swamp(t: usize) -> Biome {
  if t <= 2 {
    Biome::Swamp
  } else {
    Biome::MangroveSwamp
  }
}

/// The badlands choice (L564): Badlands at humidity 0 to 2, except
/// Eroded Badlands at humidity 0 to 1 on the positive side; Wooded
/// Badlands at humidity 3 and 4.
fn badlands(h: usize, positive: bool) -> Biome {
  if h >= 3 {
    Biome::WoodedBadlands
  } else if h == 2 || !positive {
    Biome::Badlands
  } else {
    Biome::ErodedBadlands
  }
}

/// The slope biome (L568): plateau at bands 3 and 4, else Snowy Slopes
/// at humidity 0 to 1 or Grove at humidity 2 and above.
fn slope(t: usize, h: usize, positive: bool) -> Biome {
  if t >= 3 {
    plateau(t, h, positive)
  } else if h <= 1 {
    Biome::SnowySlopes
  } else {
    Biome::Grove
  }
}

/// The middle biome, or the badlands choice at band 4 (L562).
fn mid_or_badlands(t: usize, h: usize, positive: bool) -> Biome {
  if t == 4 {
    badlands(h, positive)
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

/// The peak biome (L569): Jagged Peaks on the negative side and Frozen
/// Peaks on the positive side at bands 0 to 2, Stony Peaks at band 3,
/// and the badlands choice at band 4.
fn peak(t: usize, h: usize, positive: bool) -> Biome {
  match t {
    0..=2 => {
      if positive {
        Biome::FrozenPeaks
      } else {
        Biome::JaggedPeaks
      }
    }
    3 => Biome::StonyPeaks,
    _ => badlands(h, positive),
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

/// The ocean of a temperature band (L519). Warm Ocean at band 4.
fn ocean(t: usize) -> Biome {
  match t {
    0 => Biome::FrozenOcean,
    1 => Biome::ColdOcean,
    2 => Biome::Ocean,
    3 => Biome::LukewarmOcean,
    _ => Biome::WarmOcean,
  }
}

/// The deep ocean of a temperature band (L518). There is no deep warm
/// ocean, so band 4 gives Warm Ocean.
fn deep_ocean(t: usize) -> Biome {
  match t {
    0 => Biome::DeepFrozenOcean,
    1 => Biome::DeepColdOcean,
    2 => Biome::DeepOcean,
    3 => Biome::DeepLukewarmOcean,
    _ => Biome::WarmOcean,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rng;

  /// One temperature inside each band 0 to 4 (Spec 2.5.1, L510).
  const T_SAMPLE: [f64; 5] = [-0.7, -0.3, 0.0, 0.4, 0.8];

  /// One humidity inside each band 0 to 4 (Spec 2.5.1, L511).
  const H_SAMPLE: [f64; 5] = [-0.7, -0.2, 0.0, 0.2, 0.6];

  /// One erosion inside each band 0 to 6 (Spec 2.5.1, L512).
  const E_SAMPLE: [f64; 7] = [-0.9, -0.5, -0.3, -0.1, 0.2, 0.5, 0.8];

  /// Continentalness on the coast (L513), and in the near, mid, and far
  /// inland zones.
  const COAST: f64 = -0.15;
  const NEAR: f64 = 0.0;
  const MID: f64 = 0.15;
  const FAR: f64 = 0.6;

  /// Ridges inside the mid, high, and peaks slices, negative and
  /// positive (L525 to L537).
  const NEG_MID: f64 = -0.33;
  const POS_MID: f64 = 0.33;
  const NEG_HIGH: f64 = -0.48;
  const POS_HIGH: f64 = 0.48;
  const NEG_PEAKS: f64 = -0.67;
  const POS_PEAKS: f64 = 0.67;

  /// Continentalness values that reach each ocean and land zone: mushroom
  /// fields, deep ocean, ocean, coast, near, mid, and far inland.
  const CONTINENTALNESS_GRID: [f64; 7] =
    [-1.15, -0.8, -0.3, -0.15, 0.0, 0.15, 0.6];

  /// Ridges inside each of the 13 slices, negative then positive
  /// (L525 to L537).
  const RIDGE_GRID: [f64; 14] = [
    -0.97, -0.85, -0.67, -0.48, -0.33, -0.16, -0.02, 0.02, 0.16, 0.33, 0.48,
    0.67, 0.85, 0.97,
  ];

  /// The basic middle table (L541 to L545).
  const BASIC_MIDDLE_SPEC: [[Biome; 5]; 5] = [
    [
      Biome::SnowyPlains,
      Biome::SnowyPlains,
      Biome::SnowyPlains,
      Biome::SnowyTaiga,
      Biome::Taiga,
    ],
    [
      Biome::Plains,
      Biome::Plains,
      Biome::Forest,
      Biome::Taiga,
      Biome::OldGrowthSpruceTaiga,
    ],
    [
      Biome::FlowerForest,
      Biome::Plains,
      Biome::Forest,
      Biome::BirchForest,
      Biome::DarkForest,
    ],
    [
      Biome::Savanna,
      Biome::Savanna,
      Biome::Forest,
      Biome::Jungle,
      Biome::Jungle,
    ],
    [Biome::Desert; 5],
  ];

  /// The variant middle table as (temperature, humidity, biome), positive
  /// side only (L547 to L551).
  const VARIANT_MIDDLE_SPEC: [(usize, usize, Biome); 9] = [
    (0, 0, Biome::IceSpikes),
    (0, 2, Biome::SnowyTaiga),
    (1, 0, Biome::DappledForest),
    (1, 4, Biome::OldGrowthPineTaiga),
    (2, 0, Biome::SunflowerPlains),
    (2, 3, Biome::OldGrowthBirchForest),
    (3, 2, Biome::Plains),
    (3, 3, Biome::SparseJungle),
    (3, 4, Biome::BambooJungle),
  ];

  /// The plateau table (L553 to L557).
  const BASIC_PLATEAU_SPEC: [[Biome; 5]; 5] = [
    [
      Biome::SnowyPlains,
      Biome::SnowyPlains,
      Biome::SnowyPlains,
      Biome::SnowyTaiga,
      Biome::SnowyTaiga,
    ],
    [
      Biome::Meadow,
      Biome::Meadow,
      Biome::Forest,
      Biome::Taiga,
      Biome::OldGrowthSpruceTaiga,
    ],
    [
      Biome::Meadow,
      Biome::Meadow,
      Biome::Meadow,
      Biome::Meadow,
      Biome::PaleGarden,
    ],
    [
      Biome::SavannaPlateau,
      Biome::SavannaPlateau,
      Biome::Forest,
      Biome::Forest,
      Biome::Jungle,
    ],
    [
      Biome::Badlands,
      Biome::Badlands,
      Biome::Badlands,
      Biome::WoodedBadlands,
      Biome::WoodedBadlands,
    ],
  ];

  /// The plateau variants as (temperature, humidity, biome), positive
  /// side only (L558).
  const PLATEAU_VARIANT_SPEC: [(usize, usize, Biome); 11] = [
    (0, 0, Biome::IceSpikes),
    (1, 0, Biome::CherryGrove),
    (1, 2, Biome::Meadow),
    (1, 3, Biome::Meadow),
    (1, 4, Biome::OldGrowthPineTaiga),
    (2, 0, Biome::CherryGrove),
    (2, 1, Biome::CherryGrove),
    (2, 2, Biome::Forest),
    (2, 3, Biome::BirchForest),
    (4, 0, Biome::ErodedBadlands),
    (4, 1, Biome::ErodedBadlands),
  ];

  /// The shattered table for bands 0 to 2 (L559). Bands 3 and 4 fall
  /// back to the middle biome.
  const SHATTERED_SPEC: [[Biome; 5]; 3] = [
    [
      Biome::WindsweptGravellyHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptHills,
      Biome::WindsweptForest,
      Biome::WindsweptForest,
    ],
    [
      Biome::WindsweptGravellyHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptHills,
      Biome::WindsweptForest,
      Biome::WindsweptForest,
    ],
    [
      Biome::WindsweptHills,
      Biome::WindsweptHills,
      Biome::WindsweptHills,
      Biome::WindsweptForest,
      Biome::WindsweptForest,
    ],
  ];

  /// The windswept savanna rule on the positive side, with the shattered
  /// table and the middle biome (L565, L559). Rows are temperature bands.
  const WINDSWEPT_POS_SPEC: [[Biome; 5]; 5] = [
    [
      Biome::WindsweptGravellyHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptHills,
      Biome::WindsweptForest,
      Biome::WindsweptForest,
    ],
    [
      Biome::WindsweptGravellyHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptHills,
      Biome::WindsweptForest,
      Biome::WindsweptForest,
    ],
    [
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptForest,
    ],
    [
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::BambooJungle,
    ],
    [
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::WindsweptSavanna,
      Biome::Desert,
    ],
  ];

  /// The peak rule on the negative side (L569), rows are temperature
  /// bands 0 to 4.
  const PEAK_NEG_SPEC: [[Biome; 5]; 5] = [
    [Biome::JaggedPeaks; 5],
    [Biome::JaggedPeaks; 5],
    [Biome::JaggedPeaks; 5],
    [Biome::StonyPeaks; 5],
    [
      Biome::Badlands,
      Biome::Badlands,
      Biome::Badlands,
      Biome::WoodedBadlands,
      Biome::WoodedBadlands,
    ],
  ];

  /// The peak rule on the positive side (L569), rows are temperature
  /// bands 0 to 4.
  const PEAK_POS_SPEC: [[Biome; 5]; 5] = [
    [Biome::FrozenPeaks; 5],
    [Biome::FrozenPeaks; 5],
    [Biome::FrozenPeaks; 5],
    [Biome::StonyPeaks; 5],
    [
      Biome::ErodedBadlands,
      Biome::ErodedBadlands,
      Biome::Badlands,
      Biome::WoodedBadlands,
      Biome::WoodedBadlands,
    ],
  ];

  /// The biome of one cell: temperature band `t`, humidity band `h`,
  /// erosion band `e`, continentalness `c`, and ridges `r`.
  fn cell(t: usize, h: usize, e: usize, c: f64, r: f64) -> Biome {
    source().biome(&climate(T_SAMPLE[t], H_SAMPLE[h], c, E_SAMPLE[e], r))
  }

  /// The entry of a (temperature, humidity, biome) list for a cell.
  fn listed(
    list: &[(usize, usize, Biome)],
    t: usize,
    h: usize,
  ) -> Option<Biome> {
    list
      .iter()
      .find(|&&(lt, lh, _)| lt == t && lh == h)
      .map(|&(_, _, biome)| biome)
  }

  /// The middle biome of a cell on the positive side (L547 to L551).
  fn positive_middle(t: usize, h: usize) -> Biome {
    match listed(&VARIANT_MIDDLE_SPEC, t, h) {
      Some(biome) => biome,
      None => BASIC_MIDDLE_SPEC[t][h],
    }
  }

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

  /// Spec 2.5.2: the shallow ocean layer by temperature band (L519).
  #[test]
  fn spec_2_5_2_ocean_layer_by_temperature() {
    let s = source();
    let at = |t: f64, c: f64| s.biome(&climate(t, 0.0, c, 0.0, 0.0));
    assert_eq!(at(-0.9, -0.3), Biome::FrozenOcean);
    assert_eq!(at(-0.3, -0.3), Biome::ColdOcean);
    assert_eq!(at(0.0, -0.3), Biome::Ocean);
    assert_eq!(at(0.3, -0.3), Biome::LukewarmOcean);
    assert_eq!(at(0.9, -0.3), Biome::WarmOcean);
    assert_eq!(at(0.0, -0.4), Biome::Ocean);
  }

  /// Spec 2.5.2: the deep ocean layer by temperature band (L518), which
  /// begins at continentalness -1.05 and ends at -0.455 (L513).
  #[test]
  fn spec_2_5_2_deep_ocean_layer_by_temperature() {
    let s = source();
    let at = |t: f64, c: f64| s.biome(&climate(t, 0.0, c, 0.0, 0.0));
    assert_eq!(at(-0.9, -0.8), Biome::DeepFrozenOcean);
    assert_eq!(at(-0.3, -0.8), Biome::DeepColdOcean);
    assert_eq!(at(0.0, -0.8), Biome::DeepOcean);
    assert_eq!(at(0.3, -0.8), Biome::DeepLukewarmOcean);
    assert_eq!(at(0.9, -0.8), Biome::WarmOcean);
    assert_eq!(at(0.0, -0.5), Biome::DeepOcean);
    assert_eq!(at(0.0, -1.0), Biome::DeepOcean);
  }

  /// Spec 2.5.2: Mushroom Fields occupy the lowest continentalness at
  /// any temperature (L517), below -1.05 (L513).
  #[test]
  fn spec_2_5_2_mushroom_fields_at_the_lowest_continentalness() {
    let s = source();
    let at = |t: f64, c: f64| s.biome(&climate(t, 0.0, c, 0.0, 0.0));
    assert_eq!(at(-0.9, -1.1), Biome::MushroomFields);
    assert_eq!(at(0.9, -1.1), Biome::MushroomFields);
    assert_eq!(at(0.0, -1.04), Biome::DeepOcean);
  }

  #[test]
  fn spec_2_5_3_positive_ridges_select_the_variant() {
    let s = source();
    // Band 1 humidity 0 at mid inland and erosion 4 is Plains on the
    // negative side and Dappled Forest on the positive side (L547).
    let neg = s.biome(&climate(-0.3, -0.5, 0.5, 0.2, -0.3));
    let pos = s.biome(&climate(-0.3, -0.5, 0.5, 0.2, 0.3));
    assert_eq!(neg, Biome::Plains);
    assert_eq!(pos, Biome::DappledForest);
  }

  #[test]
  fn spec_2_5_3_hot_middle_is_desert() {
    let s = source();
    let c = climate(0.9, 0.0, 0.5, 0.2, -0.3);
    assert_eq!(s.biome(&c), Biome::Desert);
  }

  /// Spec 2.5.3: the basic middle table, negative side (L541 to L545).
  #[test]
  fn spec_2_5_3_basic_middle_table() {
    for (t, row) in BASIC_MIDDLE_SPEC.iter().enumerate() {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 3, NEAR, NEG_MID), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the variant middle table, positive side, with the
  /// basic table where the variant table has no entry (L547 to L551).
  #[test]
  fn spec_2_5_3_variant_middle_table() {
    for (t, row) in BASIC_MIDDLE_SPEC.iter().enumerate() {
      for (h, _) in row.iter().enumerate() {
        assert_eq!(
          cell(t, h, 3, NEAR, POS_MID),
          positive_middle(t, h),
          "t {t}, h {h}"
        );
      }
    }
    for &(t, h, want) in &VARIANT_MIDDLE_SPEC {
      assert_eq!(cell(t, h, 3, NEAR, POS_MID), want, "t {t}, h {h}");
    }
  }

  /// Spec 2.5.3: the plateau table, negative side (L553 to L557). The
  /// high slice at erosion 2 far inland gives the plateau.
  #[test]
  fn spec_2_5_3_plateau_table() {
    for (t, row) in BASIC_PLATEAU_SPEC.iter().enumerate() {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 2, FAR, NEG_HIGH), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the plateau variants, positive side (L558). Cells
  /// without an entry keep the plateau table.
  #[test]
  fn spec_2_5_3_plateau_variant_table() {
    for (t, row) in BASIC_PLATEAU_SPEC.iter().enumerate() {
      for (h, &basic) in row.iter().enumerate() {
        let want = match listed(&PLATEAU_VARIANT_SPEC, t, h) {
          Some(biome) => biome,
          None => basic,
        };
        assert_eq!(cell(t, h, 2, FAR, POS_HIGH), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the shattered table (L559). Bands 3 and 4 give the
  /// middle biome, on the positive side too.
  #[test]
  fn spec_2_5_3_shattered_table() {
    for (t, row) in SHATTERED_SPEC.iter().enumerate() {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 5, FAR, NEG_HIGH), want, "t {t}, h {h}");
      }
    }
    for (t, row) in BASIC_MIDDLE_SPEC.iter().enumerate().skip(3) {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 5, FAR, NEG_HIGH), want, "t {t}, h {h}");
      }
    }
    assert_eq!(cell(3, 2, 5, FAR, POS_HIGH), Biome::Plains);
  }

  /// Spec 2.5.3: the windswept savanna rule (L565). It replaces the
  /// shattered biome at bands 2 to 4 with humidity below 4, positive
  /// side only; the negative side keeps the shattered biome.
  #[test]
  fn spec_2_5_3_windswept_savanna_rule() {
    for (t, row) in WINDSWEPT_POS_SPEC.iter().enumerate() {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 5, NEAR, POS_MID), want, "t {t}, h {h}");
      }
    }
    for (t, row) in SHATTERED_SPEC.iter().enumerate() {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 5, NEAR, NEG_MID), want, "t {t}, h {h}");
      }
    }
    for (t, row) in BASIC_MIDDLE_SPEC.iter().enumerate().skip(3) {
      for (h, &want) in row.iter().enumerate() {
        assert_eq!(cell(t, h, 5, NEAR, NEG_MID), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the peak rule (L569). Jagged or Frozen Peaks at bands
  /// 0 to 2, Stony Peaks at band 3, and the badlands choice at band 4.
  #[test]
  fn spec_2_5_3_peak_table() {
    let rows = PEAK_NEG_SPEC.iter().zip(&PEAK_POS_SPEC).enumerate();
    for (t, (neg_row, pos_row)) in rows {
      for (h, (&neg, &pos)) in neg_row.iter().zip(pos_row).enumerate() {
        assert_eq!(cell(t, h, 0, MID, NEG_PEAKS), neg, "t {t}, h {h}");
        assert_eq!(cell(t, h, 0, MID, POS_PEAKS), pos, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the beach rule (L566): Snowy Beach at band 0, Desert
  /// at band 4, Beach otherwise, on the coast at erosion 4 (L590).
  #[test]
  fn spec_2_5_3_beach_by_temperature() {
    let want = [
      Biome::SnowyBeach,
      Biome::Beach,
      Biome::Beach,
      Biome::Beach,
      Biome::Desert,
    ];
    for (t, &biome) in want.iter().enumerate() {
      assert_eq!(cell(t, 2, 4, COAST, NEG_MID), biome, "temperature {t}");
    }
  }

  /// Spec 2.5.3: the mid slice puts Stony Shore on the coast at erosion
  /// 0 to 2, in every climate (L587).
  #[test]
  fn spec_2_5_3_stony_shore_on_the_coast() {
    for e in 0..3 {
      for t in 0..5 {
        for h in 0..5 {
          assert_eq!(
            cell(t, h, e, COAST, NEG_MID),
            Biome::StonyShore,
            "e {e}, t {t}, h {h}"
          );
        }
      }
    }
  }

  /// Spec 2.5.3: the slope rule (L568): plateau at bands 3 and 4, else
  /// Snowy Slopes at humidity 0 to 1 and Grove at humidity 2 and up.
  #[test]
  fn spec_2_5_3_slope_by_climate() {
    for (t, row) in BASIC_PLATEAU_SPEC.iter().enumerate() {
      for (h, &plateau) in row.iter().enumerate() {
        let want = if t >= 3 {
          plateau
        } else if h <= 1 {
          Biome::SnowySlopes
        } else {
          Biome::Grove
        };
        assert_eq!(cell(t, h, 0, NEAR, NEG_MID), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.3: the mid slice at erosion 6 (L588). Swamp at bands 1
  /// and 2, Mangrove Swamp at bands 3 and 4, the middle biome at 0.
  #[test]
  fn spec_2_5_3_swamp_by_temperature() {
    for (t, row) in BASIC_MIDDLE_SPEC.iter().enumerate() {
      for (h, &basic) in row.iter().enumerate() {
        let want = match t {
          0 => basic,
          1 | 2 => Biome::Swamp,
          _ => Biome::MangroveSwamp,
        };
        assert_eq!(cell(t, h, 6, MID, NEG_MID), want, "t {t}, h {h}");
      }
    }
  }

  /// Spec 2.5.2 and 2.5.3: a grid of climates that reaches every ocean
  /// and land layer produces each of the 52 surface biomes (L513,
  /// L517 to L519, L541 to L599).
  #[test]
  fn spec_2_5_3_grid_reaches_every_surface_biome() {
    let s = source();
    let mut seen = [false; 52];
    for ti in -10..=10 {
      for hi in -10..=10 {
        for &c in &CONTINENTALNESS_GRID {
          for &e in &E_SAMPLE {
            for &r in &RIDGE_GRID {
              let t = f64::from(ti) / 10.0;
              let h = f64::from(hi) / 10.0;
              let biome = s.biome(&climate(t, h, c, e, r));
              let index = Biome::overworld()
                .iter()
                .position(|&b| b == biome)
                .expect("Biome::ALL lists every variant");
              seen[index] = true;
            }
          }
        }
      }
    }
    let missing: Vec<&str> = Biome::overworld()
      .iter()
      .enumerate()
      .filter(|&(i, _)| !seen[i])
      .map(|(_, b)| b.name())
      .collect();
    assert!(missing.is_empty(), "never produced: {missing:?}");
  }

  /// Spec 2.5.3: random climates over the full range reach every surface
  /// biome. The sample is seeded, so the result is fixed.
  #[test]
  fn spec_2_5_3_every_surface_biome_is_reachable() {
    let s = source();
    let mut rng = Rng::new(77);
    let mut seen = [false; 52];
    for _ in 0..200_000 {
      let mut draw = || rng.next_f64() * 2.0 - 1.0;
      let c = ClimateSample {
        temperature: draw(),
        humidity: draw(),
        continentalness: draw() * 1.2,
        erosion: draw(),
        ridges: draw(),
        peaks_valleys: 0.0,
        depth: 0.0,
      };
      let biome = s.biome(&c);
      let index = Biome::overworld()
        .iter()
        .position(|&b| b == biome)
        .expect("Biome::ALL lists every variant");
      seen[index] = true;
    }
    let missing: Vec<&str> = Biome::overworld()
      .iter()
      .enumerate()
      .filter(|&(i, _)| !seen[i])
      .map(|(_, b)| b.name())
      .collect();
    assert!(missing.is_empty(), "never produced: {missing:?}");
  }

  /// The 14 biomes of the original set (R7, R88).
  const ORIGINAL: [Biome; 14] = [
    Biome::Plains,
    Biome::Forest,
    Biome::BirchForest,
    Biome::Taiga,
    Biome::SnowyPlains,
    Biome::Desert,
    Biome::Savanna,
    Biome::Swamp,
    Biome::WindsweptHills,
    Biome::Beach,
    Biome::River,
    Biome::FrozenRiver,
    Biome::Ocean,
    Biome::FrozenOcean,
  ];

  /// Spec 2.6.2 and Stage A: each variant copies the catalog rows of
  /// its fold, so its tint, flowers, monsters and creature probability
  /// are the same. Creatures follow the spec, not the fold (R435). Stage
  /// B keeps this, since the rows are not yet applied.
  #[test]
  fn stage_a_variants_copy_the_rows_of_their_fold() {
    let c = Content::get();
    for (new, fold) in STAGE_A_FOLD {
      let (a, b) = (c.biome(new), c.biome(fold));
      assert_eq!(a.sky_color, b.sky_color, "{new:?} sky");
      assert_eq!(a.fog_color, b.fog_color, "{new:?} fog");
      assert_eq!(a.water_color, b.water_color, "{new:?} water");
      assert_eq!(a.water_fog_color, b.water_fog_color, "{new:?}");
      assert_eq!(a.grass_color, b.grass_color, "{new:?} grass");
      assert_eq!(a.foliage_color, b.foliage_color, "{new:?} foliage");
      assert_eq!(a.grass_modifier, b.grass_modifier, "{new:?}");
      assert_eq!(a.flowers, b.flowers, "{new:?} flowers");
      assert_eq!(a.monsters, b.monsters, "{new:?} monsters");
      // Creatures follow the spec (R435): the lists are not compared.
      let p = a.creature_probability - b.creature_probability;
      assert!(p.abs() < 1e-6, "{new:?} creature probability");
    }
  }

  #[test]
  fn stage_a_fold_covers_each_variant_once() {
    let selected: Vec<Biome> = ORIGINAL.to_vec();
    let variants: Vec<Biome> = Biome::overworld()
      .into_iter()
      .filter(|b| !selected.contains(b))
      .collect();
    assert_eq!(variants.len(), 38);
    for v in variants {
      let hits = STAGE_A_FOLD.iter().filter(|(n, _)| *n == v).count();
      assert_eq!(hits, 1, "{v:?} is listed {hits} times");
    }
    for (_, fold) in STAGE_A_FOLD {
      assert!(selected.contains(&fold), "{fold:?} is not selected");
    }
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
