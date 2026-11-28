//! BiomeDef: the fixed data of one biome (Spec 2.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{
  Biome, BlockKind, GrassModifier, Precipitation, SpawnEntry,
  TemperatureModifier,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Below this temperature precipitation falls as snow (L250).
const SNOW_BELOW: f32 = 0.15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One biome as catalog/biomes/overworld_biomes.rs writes it.
#[derive(Clone, Debug, PartialEq)]
pub struct BiomeDef {
  /// The biome.
  pub biome: Biome,
  /// Snake_case name.
  pub name: &'static str,
  /// English display name.
  pub display_name: &'static str,
  /// Base temperature.
  pub temperature: f32,
  /// Humidity.
  pub downfall: f32,
  /// Whether it rains or snows at all.
  pub has_precipitation: bool,
  /// Temperature noise rule.
  pub temperature_modifier: TemperatureModifier,
  /// Sky colour.
  pub sky_color: Rgb,
  /// Fog colour.
  pub fog_color: Rgb,
  /// Water colour.
  pub water_color: Rgb,
  /// Underwater fog colour.
  pub water_fog_color: Rgb,
  /// Grass colour override.
  pub grass_color: Option<Rgb>,
  /// Foliage colour override.
  pub foliage_color: Option<Rgb>,
  /// Grass colour rule.
  pub grass_modifier: GrassModifier,
  /// Weighted monster spawns (Spec 8.2.5).
  pub monsters: &'static [SpawnEntry],
  /// Weighted animal spawns (Spec 8.2.5).
  pub creatures: &'static [SpawnEntry],
  /// Chance that a chunk gets animals at creation (Spec 8.2.7).
  pub creature_probability: f32,
  /// Weighted flowers for generation and bone meal (2.10.3, R46).
  pub flowers: &'static [(BlockKind, u32)],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BiomeDef {
  /// What falls at a spot of `temperature` (Spec 1.5.5 (L250)).
  pub fn precipitation(&self, temperature: f32) -> Precipitation {
    if !self.has_precipitation {
      Precipitation::None
    } else if temperature < SNOW_BELOW {
      Precipitation::Snow
    } else {
      Precipitation::Rain
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
