//! Spec 2.13, 8.2.5, 13.1.5 (L910)(L3386-L3390)(L6035): expected rows 5,
//! the Nether biomes (R249).
//!
//! One `BiomeDef` per Nether `Biome`. The spec gives no temperature,
//! humidity, sky, or water colour for them, so those are APPROX (R249).
//! Their fog colours follow the words of L6035; the exact values are our
//! own (APPROX, R21).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{
  Biome, BiomeDef, GrassModifier, MobKind, SpawnEntry, TemperatureModifier,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The temperature of every Nether biome: hot and dry, so rain never
/// falls there (APPROX, R249; the Nether has no weather, L94).
const NETHER_TEMPERATURE: f32 = 2.0;

/// The sky colour of the Nether biomes, which the Nether never draws: it
/// has no sky, only fog (L6029). APPROX, R249.
const NETHER_SKY: Rgb = Rgb::from_hex(0x000000);

/// Water colour of the Nether biomes. Water evaporates there (L100), so
/// it is never seen (APPROX, R249).
const NETHER_WATER: Rgb = Rgb::from_hex(0x3F76E4);

/// Underwater fog colour of the Nether biomes (APPROX, R249).
const NETHER_WATER_FOG: Rgb = Rgb::from_hex(0x050533);

/// One row per Nether biome (Spec 2.13, 8.2.5).
pub(crate) const NETHER_BIOMES: &[BiomeDef] = &[
  // [L910][L3386][L6035] Nether Wastes: a dark red fog. Its spawns are
  // Ghast, Zombified Piglin, Magma Cube, Enderman, Piglin, and Strider,
  // none of which is a `MobKind`, so it spawns nothing (R249).
  BiomeDef {
    biome: Biome::NetherWastes,
    name: "nether_wastes",
    display_name: "Nether Wastes",
    temperature: NETHER_TEMPERATURE,
    downfall: 0.0,
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    sky_color: NETHER_SKY,
    fog_color: Rgb::from_hex(0x330808),
    water_color: NETHER_WATER,
    water_fog_color: NETHER_WATER_FOG,
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[],
    creatures: &[],
    creature_probability: 0.0,
    flowers: &[],
  },
  // [L910][L3387][L6035] Soul Sand Valley: a dark teal fog. Skeleton
  // weight 20, group 5 (Nether skeleton spawn spec, Biome spawn tables,
  // which is newer than the packs of 4 of Four-creatures spec 6.2; R555).
  // One chunk pass still makes at most 4 of them (crates/mobs,
  // nether_pass.rs). Ghast, Enderman, and Strider are not `MobKind`s.
  BiomeDef {
    biome: Biome::SoulSandValley,
    name: "soul_sand_valley",
    display_name: "Soul Sand Valley",
    temperature: NETHER_TEMPERATURE,
    downfall: 0.0,
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    sky_color: NETHER_SKY,
    fog_color: Rgb::from_hex(0x1B4745),
    water_color: NETHER_WATER,
    water_fog_color: NETHER_WATER_FOG,
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[SpawnEntry {
      mob: MobKind::Skeleton,
      weight: 20,
      min_group: 5,
      max_group: 5,
    }],
    creatures: &[],
    creature_probability: 0.0,
    flowers: &[],
  },
  // [L910][L3389][L6035] Crimson Forest: a near black red fog. Its spawns
  // (Zombified Piglin, Hoglin, Piglin, Strider) are not `MobKind`s.
  BiomeDef {
    biome: Biome::CrimsonForest,
    name: "crimson_forest",
    display_name: "Crimson Forest",
    temperature: NETHER_TEMPERATURE,
    downfall: 0.0,
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    sky_color: NETHER_SKY,
    fog_color: Rgb::from_hex(0x330303),
    water_color: NETHER_WATER,
    water_fog_color: NETHER_WATER_FOG,
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[],
    creatures: &[],
    creature_probability: 0.0,
    flowers: &[],
  },
  // [L910][L3390][L6035] Warped Forest: a dark purple fog. Its spawns
  // (Enderman, Strider) are not `MobKind`s.
  BiomeDef {
    biome: Biome::WarpedForest,
    name: "warped_forest",
    display_name: "Warped Forest",
    temperature: NETHER_TEMPERATURE,
    downfall: 0.0,
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    sky_color: NETHER_SKY,
    fog_color: Rgb::from_hex(0x1A051A),
    water_color: NETHER_WATER,
    water_fog_color: NETHER_WATER_FOG,
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[],
    creatures: &[],
    creature_probability: 0.0,
    flowers: &[],
  },
  // [L910][L3388][L6035] Basalt Deltas: a grey-violet fog. Its spawns
  // (Ghast, Magma Cube, Strider) are not `MobKind`s.
  BiomeDef {
    biome: Biome::BasaltDeltas,
    name: "basalt_deltas",
    display_name: "Basalt Deltas",
    temperature: NETHER_TEMPERATURE,
    downfall: 0.0,
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    sky_color: NETHER_SKY,
    fog_color: Rgb::from_hex(0x685F70),
    water_color: NETHER_WATER,
    water_fog_color: NETHER_WATER_FOG,
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[],
    creatures: &[],
    creature_probability: 0.0,
    flowers: &[],
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r249_one_row_per_nether_biome_with_no_rain() {
    assert_eq!(NETHER_BIOMES.len(), Biome::NETHER.len());
    for (row, biome) in NETHER_BIOMES.iter().zip(Biome::NETHER) {
      assert_eq!(row.biome, biome);
      assert_eq!(row.name, biome.name());
      assert!(!row.has_precipitation);
    }
  }

  #[test]
  fn spec_13_1_5_nether_wastes_fog_is_a_dark_red() {
    let wastes = &NETHER_BIOMES[0];
    assert!(wastes.fog_color.r > wastes.fog_color.g);
  }

  #[test]
  fn r555_only_the_valley_lists_the_skeleton_at_20_in_groups_of_5() {
    // Nether skeleton spawn spec, Biome spawn tables: of the five Nether
    // biomes only the soul sand valley lists the skeleton, with weight 20
    // and group 5, and no creature list names it.
    for row in NETHER_BIOMES {
      let skeletons: Vec<&SpawnEntry> = row
        .monsters
        .iter()
        .filter(|entry| entry.mob == MobKind::Skeleton)
        .collect();
      if row.biome == Biome::SoulSandValley {
        assert_eq!(skeletons.len(), 1, "one skeleton entry");
        let entry = skeletons[0];
        assert_eq!(entry.weight, 20);
        assert_eq!((entry.min_group, entry.max_group), (5, 5));
      } else {
        assert!(skeletons.is_empty(), "{:?} lists one", row.biome);
      }
      let creature =
        row.creatures.iter().any(|e| e.mob == MobKind::Skeleton);
      assert!(!creature, "{:?} lists one as a creature", row.biome);
    }
  }
}
