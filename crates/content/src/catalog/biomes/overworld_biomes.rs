//! Spec 2.6.2, 8.2.5 (L607-L681)(L3370-L3432): expected rows 52,
//! the 14 original biomes (R7) and 38 surface variants (Stage A rows,
//! selected by Stage B).
//!
//! One `BiomeDef` per `Biome` (R7).
//!
//! The rows name the Zombie Villager and the Witch as not built. R576 made
//! both kinds, but no list names them yet, so neither appears by itself (a
//! gap: L3376).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{
  Biome, BiomeDef, BlockKind, GrassModifier, MobKind, SmallFlower,
  SpawnEntry, TemperatureModifier,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// One row per overworld biome (Spec 2.6.2, 8.2.5).
pub(crate) const OVERWORLD_BIOMES: &[BiomeDef] = &[
  // [L620] Plains: temperature 0.8, humidity 0.4, rain.
  // Not built: Zombie Horse, Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::Plains,
    name: "plains",
    display_name: "Plains",
    temperature: 0.8,
    // [L620] Humidity 0.4.
    downfall: 0.4,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // [L620] Standard blue water.
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L620][L3376] Standard monsters, Zombie 90.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L620][L3404] Horse 5, groups 2 to 6 (R435).
      SpawnEntry {
        mob: MobKind::Horse,
        weight: 5,
        min_group: 2,
        max_group: 6,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // APPROX: "a mix" with no weights, so the default flowers (R46).
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L627] Forest: temperature 0.7, humidity 0.8, rain.
  // Not built: Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::Forest,
    name: "forest",
    display_name: "Forest",
    temperature: 0.7,
    // [L627] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L627][L3407] Wolf 5, group 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 5,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // APPROX: "forest flowers" with no weights, so the default (R46).
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L628] Birch Forest: temperature 0.6, humidity 0.6. Farm set only.
  // Not representable (no MobKind): Zombie Villager, Slime, Enderman,
  // Witch.
  BiomeDef {
    biome: Biome::BirchForest,
    name: "birch_forest",
    display_name: "Birch Forest",
    temperature: 0.6,
    // [L628] Humidity 0.6.
    downfall: 0.6,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // APPROX: "wildflowers" have no weights or kind, so the default (R46).
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L634] Taiga: temperature 0.25, humidity 0.8.
  // Not built: Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::Taiga,
    name: "taiga",
    display_name: "Taiga",
    temperature: 0.25,
    // [L634] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L634][L3407] Wolf 8, group 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L634][L3403] Rabbit 4, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 3,
      },
      // [L634][L3408] Fox 8, groups 2 to 4 (R441).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 8,
        min_group: 2,
        max_group: 4,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L634] No flowers listed for the taiga.
    flowers: &[],
  },
  // [L652] Snowy Plains: temperature 0.0, humidity 0.5, snow.
  // Not representable (no MobKind): Polar Bear, Stray,
  // Zombie Horse, Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::SnowyPlains,
    name: "snowy_plains",
    display_name: "Snowy Plains",
    temperature: 0.0,
    // [L652] Humidity 0.5.
    downfall: 0.5,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // [L6053] Snowy water is a deeper blue-violet (our value, R21).
    water_color: Rgb::from_hex(0x3B3DA6),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L652][L3382] Standard monsters with Skeleton 20, Zombie 90.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 20,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L652][L3382] Rabbit 10, groups 2 to 3 (R440).
    creatures: &[SpawnEntry {
      mob: MobKind::Rabbit,
      weight: 10,
      min_group: 2,
      max_group: 3,
    }],
    // [L652] Animals at creation 7 percent of the time.
    creature_probability: 0.07,
    // [L652] No flowers listed for snowy plains.
    flowers: &[],
  },
  // [L646] Desert: temperature 2.0, dry.
  // Not representable (no MobKind): Husk, Parched, Zombie Villager,
  // Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::Desert,
    name: "desert",
    display_name: "Desert",
    temperature: 2.0,
    // APPROX: a dry biome gives no humidity, so 0 (R21).
    downfall: 0.0,
    // [L646] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L647][L3380] Zombie 19, Skeleton 50, Creeper 100. The Spider
    // was removed (Cleanroom spec four hostile creatures, section 1).
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 19,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 50,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L647][L3380] Rabbit 12, groups 2 to 3 (R440). [L3417] Camel 1,
    // group 1 (R445).
    creatures: &[
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 12,
        min_group: 2,
        max_group: 3,
      },
      SpawnEntry {
        mob: MobKind::Camel,
        weight: 1,
        min_group: 1,
        max_group: 1,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L646] No flowers listed for the desert.
    flowers: &[],
  },
  // [L624] Savanna: temperature 2.0, dry. Farm set, Zombie 90.
  // Not built: Donkey, Zombie Horse, Zombie Villager, Slime, Enderman,
  // Witch.
  BiomeDef {
    biome: Biome::Savanna,
    name: "savanna",
    display_name: "Savanna",
    temperature: 2.0,
    // APPROX: a dry biome gives no humidity, so 0 (R21).
    downfall: 0.0,
    // [L624] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L624][L3376] Standard monsters, Zombie 90.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L624][L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L624][L3404] Horse 1, groups 2 to 6 (R435).
      SpawnEntry {
        mob: MobKind::Horse,
        weight: 1,
        min_group: 2,
        max_group: 6,
      },
      // [L624][L3414] Armadillo 10, groups 2 to 3 (R442).
      SpawnEntry {
        mob: MobKind::Armadillo,
        weight: 10,
        min_group: 2,
        max_group: 3,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L624][L857] Warm flowers, the same mix as the default.
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L664] Swamp: temperature 0.8, humidity 0.9, murky water.
  // Not representable (no MobKind): Frog, Bogged, Slime, Zombie Villager,
  // Enderman, Witch.
  BiomeDef {
    biome: Biome::Swamp,
    name: "swamp",
    display_name: "Swamp",
    temperature: 0.8,
    // [L664] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky and fog colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // [L664] Murky dark gray-green water (617B64).
    water_color: Rgb::from_hex(0x617B64),
    // APPROX: "very dark olive" underwater fog, our own (R21).
    water_fog_color: Rgb::from_hex(0x2A2C12),
    grass_color: None,
    // [L664] Olive-brown foliage (6A7039).
    foliage_color: Some(Rgb::from_hex(0x6A7039)),
    // [L664] Grass uses the swamp modifier.
    grass_modifier: GrassModifier::Swamp,
    // [L664][L3381] Standard monsters with Skeleton 70.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 70,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L664][L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L664] Blue Orchid, with no weight given, so 1 (APPROX, R46).
    flowers: &[(BlockKind::Flower(SmallFlower::BlueOrchid), 1)],
  },
  // [L639] Windswept Hills: temperature 0.2, humidity 0.3, rain.
  // Not representable (no MobKind): Zombie Villager, Slime, Enderman,
  // Witch.
  BiomeDef {
    biome: Biome::WindsweptHills,
    name: "windswept_hills",
    display_name: "Windswept Hills",
    temperature: 0.2,
    // [L639] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L639][L3397] Farm set, group 4.
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L639][L3406] Llama 5, groups 4 to 6 (R444).
      SpawnEntry {
        mob: MobKind::Llama,
        weight: 5,
        min_group: 4,
        max_group: 6,
      },
    ],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L639] No flowers listed for windswept hills.
    flowers: &[],
  },
  // [L658] Beach: temperature 0.8, humidity 0.4. Turtle only.
  // Not representable (no MobKind): Turtle, Zombie Villager, Slime,
  // Enderman, Witch.
  BiomeDef {
    biome: Biome::Beach,
    name: "beach",
    display_name: "Beach",
    temperature: 0.8,
    // [L658] Humidity 0.4.
    downfall: 0.4,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // APPROX: "Flowers" with no weights, so the default (R46).
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L661] River: temperature 0.5, humidity 0.5, rain.
  // Not representable (no MobKind): Salmon, Squid, Drowned, Zombie
  // Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::River,
    name: "river",
    display_name: "River",
    temperature: 0.5,
    // [L661] Humidity 0.5.
    downfall: 0.5,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L661][L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L661] No flowers listed for rivers.
    flowers: &[],
  },
  // [L660] Frozen River: temperature 0.0, icy violet-blue water.
  // Not representable (no MobKind): Salmon, Squid, Drowned, Zombie
  // Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::FrozenRiver,
    name: "frozen_river",
    display_name: "Frozen River",
    temperature: 0.0,
    // APPROX: no humidity is given, so 0.5 (R21).
    downfall: 0.5,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // [L660] Icy violet-blue water (our value, R21).
    water_color: Rgb::from_hex(0x4F55B8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L660][L3376] Standard monsters.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L660] No flowers listed for frozen rivers.
    flowers: &[],
  },
  // [L669] Ocean: temperature 0.5, water animals only.
  // Not representable (no MobKind): Squid, Dolphin, Nautilus, Cod,
  // Drowned, Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::Ocean,
    name: "ocean",
    display_name: "Ocean",
    temperature: 0.5,
    // APPROX: no humidity is given, so 0.5 (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: sky, fog and water colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // APPROX: default water colour, our own (R21).
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376][L3384] Standard monsters (Drowned has no MobKind).
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L669] No flowers listed for oceans.
    flowers: &[],
  },
  // [L672] Frozen Ocean: temperature 0.0, indigo water, frozen modifier.
  // Not representable (no MobKind): Salmon, Squid, Nautilus, Polar Bear,
  // Drowned, Zombie Villager, Slime, Enderman, Witch.
  BiomeDef {
    biome: Biome::FrozenOcean,
    name: "frozen_ocean",
    display_name: "Frozen Ocean",
    temperature: 0.0,
    // APPROX: no humidity is given, so 0.5 (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Frozen oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: sky and fog colours are our own (R21).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    // [L672] Indigo water (our value, R21).
    water_color: Rgb::from_hex(0x2E2C7A),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    // [L3376][L3384] Standard monsters (Drowned has no MobKind).
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L672] No flowers listed for frozen oceans.
    flowers: &[],
  },
  // [L621] Sunflower Plains: as Plains (L620): temperature 0.8, humidity
  // 0.4, rain. Fold: Plains.
  BiomeDef {
    biome: Biome::SunflowerPlains,
    name: "sunflower_plains",
    display_name: "Sunflower Plains",
    temperature: 0.8,
    // [L620] Humidity 0.4.
    downfall: 0.4,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Plains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L621][L3404] Horse 5, groups 2 to 6 (R435).
      SpawnEntry {
        mob: MobKind::Horse,
        weight: 5,
        min_group: 2,
        max_group: 6,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L622] Meadow: temperature 0.5, humidity 0.8, rain. Fold: Plains.
  BiomeDef {
    biome: Biome::Meadow,
    name: "meadow",
    display_name: "Meadow",
    temperature: 0.5,
    // [L622] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Plains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L622][L3403] Rabbit 2, groups 2 to 6 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 2,
        min_group: 2,
        max_group: 6,
      },
      // [L622][R435] No Horse: the spec lists none for Meadow. The farm
      // set here is a Stage A copy; Donkey is not built.
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L623] Cherry Grove: temperature 0.5, humidity 0.8, rain. Fold: Plains.
  BiomeDef {
    biome: Biome::CherryGrove,
    name: "cherry_grove",
    display_name: "Cherry Grove",
    temperature: 0.5,
    // [L623] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Plains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L623][L3403] Rabbit 2, groups 2 to 6 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 2,
        min_group: 2,
        max_group: 6,
      },
      // [L623][R435] No Horse: the spec lists none for Cherry Grove. The
      // farm set here is a Stage A copy.
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L624] Savanna Plateau: temperature 2.0, dry. Fold: Savanna.
  BiomeDef {
    biome: Biome::SavannaPlateau,
    name: "savanna_plateau",
    display_name: "Savanna Plateau",
    temperature: 2.0,
    // APPROX: dry, so no humidity is given: 0 as Savanna (R21).
    downfall: 0.0,
    // [L624] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Savanna (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L624][L3404] Horse 1, groups 2 to 6 (R435).
      SpawnEntry {
        mob: MobKind::Horse,
        weight: 1,
        min_group: 2,
        max_group: 6,
      },
      // [L624][L3406] Llama 8, group 4 (R444).
      SpawnEntry {
        mob: MobKind::Llama,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L624][L3407] Wolf 8, groups 4 to 8 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 4,
        max_group: 8,
      },
      // [L624][L3414] Armadillo 10, groups 2 to 3 (R442).
      SpawnEntry {
        mob: MobKind::Armadillo,
        weight: 10,
        min_group: 2,
        max_group: 3,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L624] Windswept Savanna: temperature 2.0, dry. Fold: Savanna.
  BiomeDef {
    biome: Biome::WindsweptSavanna,
    name: "windswept_savanna",
    display_name: "Windswept Savanna",
    temperature: 2.0,
    // APPROX: dry, so no humidity is given: 0 as Savanna (R21).
    downfall: 0.0,
    // [L624] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Savanna (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L624][L3404] Horse 1, groups 2 to 6 (R435).
      SpawnEntry {
        mob: MobKind::Horse,
        weight: 1,
        min_group: 2,
        max_group: 6,
      },
      // [L624][L3414] Armadillo 10, groups 2 to 3 (R442).
      SpawnEntry {
        mob: MobKind::Armadillo,
        weight: 10,
        min_group: 2,
        max_group: 3,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L629] Old Growth Birch Forest: as Birch Forest (L628): temperature 0.6,
  // humidity 0.6, rain. Fold: BirchForest.
  BiomeDef {
    biome: Biome::OldGrowthBirchForest,
    name: "old_growth_birch_forest",
    display_name: "Old Growth Birch Forest",
    temperature: 0.6,
    // [L628] Humidity 0.6.
    downfall: 0.6,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from BirchForest (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L630] Dark Forest: temperature 0.7, humidity 0.8, rain. Fold: Forest.
  BiomeDef {
    biome: Biome::DarkForest,
    name: "dark_forest",
    display_name: "Dark Forest",
    temperature: 0.7,
    // [L630] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Forest (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L630][R435] No Wolf: the spec gives Dark Forest the farm set.
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L631] Flower Forest: temperature 0.7, humidity 0.8, rain. Fold: Forest.
  BiomeDef {
    biome: Biome::FlowerForest,
    name: "flower_forest",
    display_name: "Flower Forest",
    temperature: 0.7,
    // [L631] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Forest (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L631][L3403] Rabbit 4, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 3,
      },
      // [L631][R435] No Wolf: the spec gives the farm set and Rabbit only.
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L632] Dappled Forest: temperature 0.6, humidity 0.6, rain. Fold:
  // Forest.
  BiomeDef {
    biome: Biome::DappledForest,
    name: "dappled_forest",
    display_name: "Dappled Forest",
    temperature: 0.6,
    // [L632] Humidity 0.6.
    downfall: 0.6,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Forest (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L632][L3403] Rabbit 4, groups 2 to 4 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 4,
      },
      // [L632][L3408] Fox 4, groups 2 to 4 (R441). No Wolf: the spec
      // gives the farm set, Rabbit and Fox (R435).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 4,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L633] Pale Garden: temperature 0.7, humidity 0.8, rain. Fold: Forest.
  BiomeDef {
    biome: Biome::PaleGarden,
    name: "pale_garden",
    display_name: "Pale Garden",
    temperature: 0.7,
    // [L633] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Forest (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L633][R435] No Wolf: the spec gives Pale Garden no creatures.
      // The farm set here is a Stage A copy (R435 gap).
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L635] Snowy Taiga: temperature -0.5, humidity 0.4. Fold: Taiga.
  BiomeDef {
    biome: Biome::SnowyTaiga,
    name: "snowy_taiga",
    display_name: "Snowy Taiga",
    temperature: -0.5,
    // [L635] Humidity 0.4.
    downfall: 0.4,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Taiga (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L635][L3407] Wolf 8, group 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L635][L3403] Rabbit 4, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 3,
      },
      // [L635][L3408] Fox 8, groups 2 to 4 (R441).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 8,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L636] Old Growth Pine Taiga: temperature 0.3, humidity 0.8. Fold:
  // Taiga.
  BiomeDef {
    biome: Biome::OldGrowthPineTaiga,
    name: "old_growth_pine_taiga",
    display_name: "Old Growth Pine Taiga",
    temperature: 0.3,
    // [L636] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Taiga (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L636][L3407] Wolf 8, group 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L636][L3403] Rabbit 4, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 3,
      },
      // [L636][L3408] Fox 8, groups 2 to 4 (R441).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 8,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L637] Old Growth Spruce Taiga: temperature 0.25, humidity 0.8. Fold:
  // Taiga.
  BiomeDef {
    biome: Biome::OldGrowthSpruceTaiga,
    name: "old_growth_spruce_taiga",
    display_name: "Old Growth Spruce Taiga",
    temperature: 0.25,
    // [L637] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Taiga (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L637][L3407] Wolf 8, group 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L637][L3403] Rabbit 4, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 4,
        min_group: 2,
        max_group: 3,
      },
      // [L637][L3408] Fox 8, groups 2 to 4 (R441).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 8,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L638] Grove: temperature -0.2, humidity 0.8. Fold: Taiga.
  BiomeDef {
    biome: Biome::Grove,
    name: "grove",
    display_name: "Grove",
    temperature: -0.2,
    // [L638] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Taiga (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L638][L3407] Wolf 1, group 1 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 1,
        min_group: 1,
        max_group: 1,
      },
      // [L638][L3403] Rabbit 8, groups 2 to 3 (R440).
      SpawnEntry {
        mob: MobKind::Rabbit,
        weight: 8,
        min_group: 2,
        max_group: 3,
      },
      // [L638][L3408] Fox 4, groups 2 to 4 (R441).
      SpawnEntry {
        mob: MobKind::Fox,
        weight: 4,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L639] Windswept Gravelly Hills: the windswept group: temperature 0.2,
  // humidity 0.3. Fold: WindsweptHills.
  BiomeDef {
    biome: Biome::WindsweptGravellyHills,
    name: "windswept_gravelly_hills",
    display_name: "Windswept Gravelly Hills",
    temperature: 0.2,
    // [L639] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from WindsweptHills (Stage
    // A, rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L639][L3406] Llama 5, groups 4 to 6 (R444).
      SpawnEntry {
        mob: MobKind::Llama,
        weight: 5,
        min_group: 4,
        max_group: 6,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L639] Windswept Forest: the windswept group: temperature 0.2, humidity
  // 0.3. Fold: WindsweptHills.
  BiomeDef {
    biome: Biome::WindsweptForest,
    name: "windswept_forest",
    display_name: "Windswept Forest",
    temperature: 0.2,
    // [L639] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from WindsweptHills (Stage
    // A, rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L639][L3406] Llama 5, groups 4 to 6 (R444).
      SpawnEntry {
        mob: MobKind::Llama,
        weight: 5,
        min_group: 4,
        max_group: 6,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L642] Jungle: temperature 0.95, humidity 0.9. Fold: Swamp.
  BiomeDef {
    biome: Biome::Jungle,
    name: "jungle",
    display_name: "Jungle",
    temperature: 0.95,
    // [L642] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Swamp (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x617B64),
    water_fog_color: Rgb::from_hex(0x2A2C12),
    grass_color: None,
    foliage_color: Some(Rgb::from_hex(0x6A7039)),
    grass_modifier: GrassModifier::Swamp,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 70,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[(BlockKind::Flower(SmallFlower::BlueOrchid), 1)],
  },
  // [L643] Sparse Jungle: temperature 0.95, humidity 0.8. Fold: Swamp.
  BiomeDef {
    biome: Biome::SparseJungle,
    name: "sparse_jungle",
    display_name: "Sparse Jungle",
    temperature: 0.95,
    // [L643] Humidity 0.8.
    downfall: 0.8,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Swamp (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x617B64),
    water_fog_color: Rgb::from_hex(0x2A2C12),
    grass_color: None,
    foliage_color: Some(Rgb::from_hex(0x6A7039)),
    grass_modifier: GrassModifier::Swamp,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 70,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L643][L3407] Wolf 8, groups 2 to 4 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 8,
        min_group: 2,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[(BlockKind::Flower(SmallFlower::BlueOrchid), 1)],
  },
  // [L644] Bamboo Jungle: temperature 0.95, humidity 0.9. Fold: Swamp.
  BiomeDef {
    biome: Biome::BambooJungle,
    name: "bamboo_jungle",
    display_name: "Bamboo Jungle",
    temperature: 0.95,
    // [L644] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Swamp (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x617B64),
    water_fog_color: Rgb::from_hex(0x2A2C12),
    grass_color: None,
    foliage_color: Some(Rgb::from_hex(0x6A7039)),
    grass_modifier: GrassModifier::Swamp,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 70,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[(BlockKind::Flower(SmallFlower::BlueOrchid), 1)],
  },
  // [L648] Badlands: the badlands group: temperature 2.0, dry. Fold: Desert.
  BiomeDef {
    biome: Biome::Badlands,
    name: "badlands",
    display_name: "Badlands",
    temperature: 2.0,
    // APPROX: dry, so no humidity is given: 0 as Savanna (R21).
    downfall: 0.0,
    // [L648] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Desert (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 19,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 50,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L648][L3414] Armadillo 6, groups 1 to 2 (R442). Gap: the farm set
    // that L648 lists for the badlands is not built, as these rows copy
    // the Desert fold.
    creatures: &[SpawnEntry {
      mob: MobKind::Armadillo,
      weight: 6,
      min_group: 1,
      max_group: 2,
    }],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L648] Eroded Badlands: the badlands group: temperature 2.0, dry. Fold:
  // Desert.
  BiomeDef {
    biome: Biome::ErodedBadlands,
    name: "eroded_badlands",
    display_name: "Eroded Badlands",
    temperature: 2.0,
    // APPROX: dry, so no humidity is given: 0 as Savanna (R21).
    downfall: 0.0,
    // [L648] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Desert (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 19,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 50,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L648][L3414] Armadillo 6, groups 1 to 2 (R442). Gap: the farm set
    // that L648 lists for the badlands is not built, as these rows copy
    // the Desert fold.
    creatures: &[SpawnEntry {
      mob: MobKind::Armadillo,
      weight: 6,
      min_group: 1,
      max_group: 2,
    }],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L649] Wooded Badlands: as Badlands (L648): temperature 2.0, dry. Fold:
  // Savanna.
  BiomeDef {
    biome: Biome::WoodedBadlands,
    name: "wooded_badlands",
    display_name: "Wooded Badlands",
    temperature: 2.0,
    // APPROX: dry, so no humidity is given: 0 as Savanna (R21).
    downfall: 0.0,
    // [L649] Dry, so no precipitation.
    has_precipitation: false,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Savanna (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
      // [L649][L3407] Wolf 2, groups 4 to 8 (R435).
      SpawnEntry {
        mob: MobKind::Wolf,
        weight: 2,
        min_group: 4,
        max_group: 8,
      },
      // [L649][L3414] Armadillo 6, groups 1 to 2 (R442).
      SpawnEntry {
        mob: MobKind::Armadillo,
        weight: 6,
        min_group: 1,
        max_group: 2,
      },
    ],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L653] Ice Spikes: temperature 0.0, snow. Fold: SnowyPlains.
  BiomeDef {
    biome: Biome::IceSpikes,
    name: "ice_spikes",
    display_name: "Ice Spikes",
    temperature: 0.0,
    // APPROX: no humidity is given: 0.5 as Snowy Plains (L652).
    downfall: 0.5,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from SnowyPlains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3B3DA6),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 20,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L652][L3382] Rabbit 10, groups 2 to 3 (R440). Polar Bear is not
    // built.
    creatures: &[SpawnEntry {
      mob: MobKind::Rabbit,
      weight: 10,
      min_group: 2,
      max_group: 3,
    }],
    creature_probability: 0.07,
    flowers: &[],
  },
  // [L654] Snowy Slopes: temperature -0.3, humidity 0.9, snow. Fold:
  // SnowyPlains.
  BiomeDef {
    biome: Biome::SnowySlopes,
    name: "snowy_slopes",
    display_name: "Snowy Slopes",
    temperature: -0.3,
    // [L654] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from SnowyPlains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3B3DA6),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 20,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L654][L3382] Rabbit 4, groups 2 to 3 (R440). Goat is not built.
    creatures: &[SpawnEntry {
      mob: MobKind::Rabbit,
      weight: 4,
      min_group: 2,
      max_group: 3,
    }],
    creature_probability: 0.07,
    flowers: &[],
  },
  // [L655] Frozen Peaks: temperature -0.7, humidity 0.9, snow. Fold:
  // SnowyPlains.
  BiomeDef {
    biome: Biome::FrozenPeaks,
    name: "frozen_peaks",
    display_name: "Frozen Peaks",
    temperature: -0.7,
    // [L655] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from SnowyPlains (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3B3DA6),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 90,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 20,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.07,
    flowers: &[],
  },
  // [L655] Jagged Peaks: as Frozen Peaks: temperature -0.7, humidity 0.9,
  // snow. Fold: WindsweptHills.
  BiomeDef {
    biome: Biome::JaggedPeaks,
    name: "jagged_peaks",
    display_name: "Jagged Peaks",
    temperature: -0.7,
    // [L655] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from WindsweptHills (Stage
    // A, rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L656] Stony Peaks: temperature 1.0, humidity 0.3, rain. Fold:
  // WindsweptHills.
  BiomeDef {
    biome: Biome::StonyPeaks,
    name: "stony_peaks",
    display_name: "Stony Peaks",
    temperature: 1.0,
    // [L656] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from WindsweptHills (Stage
    // A, rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L657] Snowy Beach: temperature 0.05, humidity 0.3. Fold: Beach.
  BiomeDef {
    biome: Biome::SnowyBeach,
    name: "snowy_beach",
    display_name: "Snowy Beach",
    temperature: 0.05,
    // [L657] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Beach (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L659] Stony Shore: temperature 0.2, humidity 0.3. Fold: Beach.
  BiomeDef {
    biome: Biome::StonyShore,
    name: "stony_shore",
    display_name: "Stony Shore",
    temperature: 0.2,
    // [L659] Humidity 0.3.
    downfall: 0.3,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Beach (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[
      (BlockKind::Flower(SmallFlower::Poppy), 2),
      (BlockKind::Flower(SmallFlower::Dandelion), 1),
    ],
  },
  // [L665] Mangrove Swamp: temperature 0.8, humidity 0.9. Fold: Swamp.
  BiomeDef {
    biome: Biome::MangroveSwamp,
    name: "mangrove_swamp",
    display_name: "Mangrove Swamp",
    temperature: 0.8,
    // [L665] Humidity 0.9.
    downfall: 0.9,
    has_precipitation: true,
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Swamp (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x617B64),
    water_fog_color: Rgb::from_hex(0x2A2C12),
    grass_color: None,
    foliage_color: Some(Rgb::from_hex(0x6A7039)),
    grass_modifier: GrassModifier::Swamp,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 70,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[
      SpawnEntry {
        mob: MobKind::Sheep,
        weight: 12,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Pig,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Chicken,
        weight: 10,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Cow,
        weight: 8,
        min_group: 4,
        max_group: 4,
      },
    ],
    creature_probability: 0.1,
    flowers: &[(BlockKind::Flower(SmallFlower::BlueOrchid), 1)],
  },
  // [L666] Mushroom Fields: temperature 0.9, humidity 1.0. Fold: Ocean.
  BiomeDef {
    biome: Biome::MushroomFields,
    name: "mushroom_fields",
    display_name: "Mushroom Fields",
    temperature: 0.9,
    // [L666] Humidity 1.0.
    downfall: 1.0,
    has_precipitation: true,
    // Not an ocean in the spec (L613), so no frozen modifier.
    temperature_modifier: TemperatureModifier::None,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    // [L666][L3410] Only the Mooshroom, weight 8 in groups of 4 to 8
    // (R596).
    creatures: &[SpawnEntry {
      mob: MobKind::Mooshroom,
      weight: 8,
      min_group: 4,
      max_group: 8,
    }],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L670] Deep Ocean: as Ocean (L669): temperature 0.5. Fold: Ocean.
  BiomeDef {
    biome: Biome::DeepOcean,
    name: "deep_ocean",
    display_name: "Deep Ocean",
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L671] Cold Ocean: water blue-violet, no temperature or humidity. Fold:
  // Ocean.
  BiomeDef {
    biome: Biome::ColdOcean,
    name: "cold_ocean",
    display_name: "Cold Ocean",
    // APPROX: no temperature is given: 0.5 as Ocean (L669).
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L671] Deep Cold Ocean: as Cold Ocean, no temperature or humidity. Fold:
  // Ocean.
  BiomeDef {
    biome: Biome::DeepColdOcean,
    name: "deep_cold_ocean",
    display_name: "Deep Cold Ocean",
    // APPROX: no temperature is given: 0.5 as Ocean (L669).
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L672] Deep Frozen Ocean: temperature 0.0, frozen modifier. Fold:
  // FrozenOcean.
  BiomeDef {
    biome: Biome::DeepFrozenOcean,
    name: "deep_frozen_ocean",
    display_name: "Deep Frozen Ocean",
    temperature: 0.0,
    // APPROX: no humidity is given: 0.5 as Frozen Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from FrozenOcean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x2E2C7A),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L673] Lukewarm Ocean: water light blue, no temperature or humidity.
  // Fold: Ocean.
  BiomeDef {
    biome: Biome::LukewarmOcean,
    name: "lukewarm_ocean",
    display_name: "Lukewarm Ocean",
    // APPROX: no temperature is given: 0.5 as Ocean (L669).
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L673] Deep Lukewarm Ocean: as Lukewarm Ocean, no temperature or
  // humidity. Fold: Ocean.
  BiomeDef {
    biome: Biome::DeepLukewarmOcean,
    name: "deep_lukewarm_ocean",
    display_name: "Deep Lukewarm Ocean",
    // APPROX: no temperature is given: 0.5 as Ocean (L669).
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
    flowers: &[],
  },
  // [L674] Warm Ocean: water turquoise, no temperature or humidity. Fold:
  // Ocean.
  BiomeDef {
    biome: Biome::WarmOcean,
    name: "warm_ocean",
    display_name: "Warm Ocean",
    // APPROX: no temperature is given: 0.5 as Ocean (L669).
    temperature: 0.5,
    // APPROX: no humidity is given: 0.5 as Ocean (R21).
    downfall: 0.5,
    has_precipitation: true,
    // [L613] Oceans use the frozen temperature modifier.
    temperature_modifier: TemperatureModifier::Frozen,
    // APPROX: colours, spawns and flowers copied from Ocean (Stage A,
    // rows still copy the fold, Stage B).
    sky_color: Rgb::from_hex(0xA6CCF2),
    fog_color: Rgb::from_hex(0xDCEAFB),
    water_color: Rgb::from_hex(0x3F76D8),
    water_fog_color: Rgb::from_hex(0x0B1B3D),
    grass_color: None,
    foliage_color: None,
    grass_modifier: GrassModifier::None,
    monsters: &[
      SpawnEntry {
        mob: MobKind::Zombie,
        weight: 95,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Skeleton,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
      SpawnEntry {
        mob: MobKind::Creeper,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
    ],
    creatures: &[],
    creature_probability: 0.1,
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
  use super::OVERWORLD_BIOMES;
  use crate::{Biome, GrassModifier, MobKind, TemperatureModifier};
  use haiku_core::Rgb;

  /// Temperature, downfall, precipitation, frozen modifier and the spec
  /// line of each Stage A variant (Spec 2.6.2, 2.6.1 L613).
  const STAGE_A_SPEC: [(Biome, f32, f32, bool, bool, u32); 38] = [
    (Biome::SunflowerPlains, 0.8, 0.4, true, false, 621),
    (Biome::Meadow, 0.5, 0.8, true, false, 622),
    (Biome::CherryGrove, 0.5, 0.8, true, false, 623),
    (Biome::SavannaPlateau, 2.0, 0.0, false, false, 624),
    (Biome::WindsweptSavanna, 2.0, 0.0, false, false, 624),
    (Biome::OldGrowthBirchForest, 0.6, 0.6, true, false, 629),
    (Biome::DarkForest, 0.7, 0.8, true, false, 630),
    (Biome::FlowerForest, 0.7, 0.8, true, false, 631),
    (Biome::DappledForest, 0.6, 0.6, true, false, 632),
    (Biome::PaleGarden, 0.7, 0.8, true, false, 633),
    (Biome::SnowyTaiga, -0.5, 0.4, true, false, 635),
    (Biome::OldGrowthPineTaiga, 0.3, 0.8, true, false, 636),
    (Biome::OldGrowthSpruceTaiga, 0.25, 0.8, true, false, 637),
    (Biome::Grove, -0.2, 0.8, true, false, 638),
    (Biome::WindsweptGravellyHills, 0.2, 0.3, true, false, 639),
    (Biome::WindsweptForest, 0.2, 0.3, true, false, 639),
    (Biome::Jungle, 0.95, 0.9, true, false, 642),
    (Biome::SparseJungle, 0.95, 0.8, true, false, 643),
    (Biome::BambooJungle, 0.95, 0.9, true, false, 644),
    (Biome::Badlands, 2.0, 0.0, false, false, 648),
    (Biome::ErodedBadlands, 2.0, 0.0, false, false, 648),
    (Biome::WoodedBadlands, 2.0, 0.0, false, false, 649),
    (Biome::IceSpikes, 0.0, 0.5, true, false, 653),
    (Biome::SnowySlopes, -0.3, 0.9, true, false, 654),
    (Biome::FrozenPeaks, -0.7, 0.9, true, false, 655),
    (Biome::JaggedPeaks, -0.7, 0.9, true, false, 655),
    (Biome::StonyPeaks, 1.0, 0.3, true, false, 656),
    (Biome::SnowyBeach, 0.05, 0.3, true, false, 657),
    (Biome::StonyShore, 0.2, 0.3, true, false, 659),
    (Biome::MangroveSwamp, 0.8, 0.9, true, false, 665),
    (Biome::MushroomFields, 0.9, 1.0, true, false, 666),
    (Biome::DeepOcean, 0.5, 0.5, true, true, 670),
    (Biome::ColdOcean, 0.5, 0.5, true, true, 671),
    (Biome::DeepColdOcean, 0.5, 0.5, true, true, 671),
    (Biome::DeepFrozenOcean, 0.0, 0.5, true, true, 672),
    (Biome::LukewarmOcean, 0.5, 0.5, true, true, 673),
    (Biome::DeepLukewarmOcean, 0.5, 0.5, true, true, 673),
    (Biome::WarmOcean, 0.5, 0.5, true, true, 674),
  ];

  /// One HEAD row: biome, temperature, downfall, precipitation, frozen
  /// modifier, water, foliage, swamp grass, creature probability, and
  /// the monster, creature and flower counts.
  type HeadRow = (
    Biome,
    f32,
    f32,
    bool,
    bool,
    u32,
    Option<u32>,
    bool,
    f32,
    usize,
    usize,
    usize,
  );

  /// The 14 rows as they stood at git HEAD (R7), field by field:
  /// temperature, downfall, precipitation, frozen modifier, water,
  /// foliage, swamp grass, creature probability, monster, creature and
  /// flower counts. R435 raised the creature count of Plains, Forest,
  /// Taiga and Savanna by one each (a horse or a wolf). R440 raised Taiga
  /// by one (a rabbit) and gave Snowy Plains and Desert one rabbit each,
  /// R441 raised Taiga by one more (a fox), R442 raised Savanna by one
  /// (an armadillo), R444 raised Windswept Hills by one more (a llama),
  /// and R445 raised Desert by one (a camel). The rows hold the counts
  /// after R445, less the Spider that Cleanroom spec four hostile
  /// creatures (section 1) removed from each monster list.
  const HEAD_ROWS: [HeadRow; 14] = [
    (
      Biome::Plains,
      0.8,
      0.4,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      5,
      2,
    ),
    (
      Biome::Forest,
      0.7,
      0.8,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      5,
      2,
    ),
    (
      Biome::BirchForest,
      0.6,
      0.6,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      4,
      2,
    ),
    (
      Biome::Taiga,
      0.25,
      0.8,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      7,
      0,
    ),
    (
      Biome::SnowyPlains,
      0.0,
      0.5,
      true,
      false,
      0x3B3DA6,
      None,
      false,
      0.07,
      3,
      1,
      0,
    ),
    (
      Biome::Desert,
      2.0,
      0.0,
      false,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      2,
      0,
    ),
    (
      Biome::Savanna,
      2.0,
      0.0,
      false,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      6,
      2,
    ),
    (
      Biome::Swamp,
      0.8,
      0.9,
      true,
      false,
      0x617B64,
      Some(0x6A7039),
      true,
      0.1,
      3,
      4,
      1,
    ),
    (
      Biome::WindsweptHills,
      0.2,
      0.3,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      5,
      0,
    ),
    (
      Biome::Beach,
      0.8,
      0.4,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      0,
      2,
    ),
    (
      Biome::River,
      0.5,
      0.5,
      true,
      false,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      0,
      0,
    ),
    (
      Biome::FrozenRiver,
      0.0,
      0.5,
      true,
      false,
      0x4F55B8,
      None,
      false,
      0.1,
      3,
      0,
      0,
    ),
    (
      Biome::Ocean,
      0.5,
      0.5,
      true,
      true,
      0x3F76D8,
      None,
      false,
      0.1,
      3,
      0,
      0,
    ),
    (
      Biome::FrozenOcean,
      0.0,
      0.5,
      true,
      true,
      0x2E2C7A,
      None,
      false,
      0.1,
      3,
      0,
      0,
    ),
  ];

  fn row(biome: Biome) -> &'static crate::BiomeDef {
    OVERWORLD_BIOMES
      .iter()
      .find(|d| d.biome == biome)
      .expect("every Stage A variant has a row")
  }

  #[test]
  fn spec_2_6_2_has_52_rows_one_per_biome() {
    assert_eq!(OVERWORLD_BIOMES.len(), 52);
  }

  #[test]
  fn spec_2_6_2_stage_a_rows_match_their_spec_lines() {
    for (biome, temp, down, precip, frozen, line) in STAGE_A_SPEC {
      let d = row(biome);
      assert!(
        (d.temperature - temp).abs() < 1e-6,
        "{biome:?} temperature {} is not {temp} (L{line})",
        d.temperature
      );
      assert!(
        (d.downfall - down).abs() < 1e-6,
        "{biome:?} downfall {} is not {down} (L{line})",
        d.downfall
      );
      assert_eq!(d.has_precipitation, precip, "{biome:?} (L{line})");
      let is_frozen = d.temperature_modifier == TemperatureModifier::Frozen;
      assert_eq!(is_frozen, frozen, "{biome:?} modifier (L613)");
    }
  }

  #[test]
  fn spec_2_6_2_v1_rows_are_unchanged_from_head() {
    for (
      biome,
      temp,
      down,
      precip,
      frozen,
      water,
      foliage,
      swamp,
      prob,
      monsters,
      creatures,
      flowers,
    ) in HEAD_ROWS
    {
      let d = row(biome);
      assert!((d.temperature - temp).abs() < 1e-6, "{biome:?} temp");
      assert!((d.downfall - down).abs() < 1e-6, "{biome:?} downfall");
      assert_eq!(d.has_precipitation, precip, "{biome:?} precipitation");
      let is_frozen = d.temperature_modifier == TemperatureModifier::Frozen;
      assert_eq!(is_frozen, frozen, "{biome:?} modifier");
      assert_eq!(d.water_color, Rgb::from_hex(water), "{biome:?} water");
      assert_eq!(
        d.foliage_color,
        foliage.map(Rgb::from_hex),
        "{biome:?} foliage"
      );
      let swamp_grass = d.grass_modifier == GrassModifier::Swamp;
      assert_eq!(swamp_grass, swamp, "{biome:?} grass modifier");
      assert!((d.creature_probability - prob).abs() < 1e-6);
      assert_eq!(d.monsters.len(), monsters, "{biome:?} monsters");
      assert_eq!(d.creatures.len(), creatures, "{biome:?} creatures");
      assert_eq!(d.flowers.len(), flowers, "{biome:?} flowers");
    }
  }

  /// The wolf and horse entries of R435, as (biome, mob, weight, min
  /// group, max group). Sources: the biome lists (L620, L621, L624, L627,
  /// L634, L635 to L638, L643, L649), the horse row of the table at L3404
  /// and the wolf row at L3407. Each variant has its own list in the
  /// spec (R435), so a variant the spec does not name lists neither.
  const R435_SPAWNS: [(Biome, MobKind, u32, u8, u8); 14] = [
    (Biome::Plains, MobKind::Horse, 5, 2, 6),
    (Biome::SunflowerPlains, MobKind::Horse, 5, 2, 6),
    (Biome::Forest, MobKind::Wolf, 5, 4, 4),
    (Biome::Taiga, MobKind::Wolf, 8, 4, 4),
    (Biome::SnowyTaiga, MobKind::Wolf, 8, 4, 4),
    (Biome::OldGrowthPineTaiga, MobKind::Wolf, 8, 4, 4),
    (Biome::OldGrowthSpruceTaiga, MobKind::Wolf, 8, 4, 4),
    (Biome::Grove, MobKind::Wolf, 1, 1, 1),
    (Biome::Savanna, MobKind::Horse, 1, 2, 6),
    (Biome::SavannaPlateau, MobKind::Horse, 1, 2, 6),
    (Biome::SavannaPlateau, MobKind::Wolf, 8, 4, 8),
    (Biome::WindsweptSavanna, MobKind::Horse, 1, 2, 6),
    (Biome::SparseJungle, MobKind::Wolf, 8, 2, 4),
    (Biome::WoodedBadlands, MobKind::Wolf, 2, 4, 8),
  ];

  #[test]
  fn r435_wolves_and_horses_are_listed_where_the_spec_says() {
    for (biome, mob, weight, lo, hi) in R435_SPAWNS {
      let found = row(biome).creatures.iter().find(|e| e.mob == mob);
      let e = found.unwrap_or_else(|| panic!("{biome:?} lists no {mob:?}"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} {mob:?}"
      );
    }
    for d in OVERWORLD_BIOMES {
      for e in d.creatures {
        if !matches!(e.mob, MobKind::Wolf | MobKind::Horse) {
          continue;
        }
        let listed = R435_SPAWNS
          .iter()
          .any(|&(b, m, _, _, _)| b == d.biome && m == e.mob);
        assert!(listed, "{:?} lists {:?} without R435", d.biome, e.mob);
      }
    }
  }

  #[test]
  fn r435_a_desert_lists_no_wolf_or_horse() {
    let desert = row(Biome::Desert);
    assert!(desert.creatures.iter().all(|e| e.mob != MobKind::Wolf));
    assert!(desert.creatures.iter().all(|e| e.mob != MobKind::Horse));
  }

  /// The rabbit entries of R440, as (biome, weight, min group, max group).
  /// Sources: the biome lists (L622, L623, L631, L632, L634 to L637, L638,
  /// L647, L652, L654) and the rabbit row of the table at L3403. The four
  /// taiga types each list the taiga creatures, so each lists the rabbit.
  const R440_SPAWNS: [(Biome, u32, u8, u8); 13] = [
    (Biome::Meadow, 2, 2, 6),
    (Biome::CherryGrove, 2, 2, 6),
    (Biome::FlowerForest, 4, 2, 3),
    (Biome::DappledForest, 4, 2, 4),
    (Biome::Taiga, 4, 2, 3),
    (Biome::SnowyTaiga, 4, 2, 3),
    (Biome::OldGrowthPineTaiga, 4, 2, 3),
    (Biome::OldGrowthSpruceTaiga, 4, 2, 3),
    (Biome::Grove, 8, 2, 3),
    (Biome::Desert, 12, 2, 3),
    (Biome::SnowyPlains, 10, 2, 3),
    (Biome::IceSpikes, 10, 2, 3),
    (Biome::SnowySlopes, 4, 2, 3),
  ];

  #[test]
  fn r440_rabbits_are_listed_where_the_spec_says() {
    for (biome, weight, lo, hi) in R440_SPAWNS {
      let found = row(biome)
        .creatures
        .iter()
        .find(|e| e.mob == MobKind::Rabbit);
      let e = found.unwrap_or_else(|| panic!("{biome:?} lists no rabbit"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} rabbit"
      );
    }
    for d in OVERWORLD_BIOMES {
      let listed = R440_SPAWNS.iter().any(|&(b, _, _, _)| b == d.biome);
      let count = d
        .creatures
        .iter()
        .filter(|e| e.mob == MobKind::Rabbit)
        .count();
      assert_eq!(count, usize::from(listed), "{:?} rabbit rows", d.biome);
    }
  }

  /// The fox entries of R441, as (biome, weight, min group, max group).
  /// Sources: the biome lists (L634 to L637 for the four taiga types,
  /// L632 for Dappled Forest, L638 for Grove) and the fox row of the
  /// table at L3408. The Dappled Forest and Grove lists name the fox at
  /// weight 4, and the four taiga types at weight 8.
  const R441_SPAWNS: [(Biome, u32, u8, u8); 6] = [
    (Biome::Taiga, 8, 2, 4),
    (Biome::SnowyTaiga, 8, 2, 4),
    (Biome::OldGrowthPineTaiga, 8, 2, 4),
    (Biome::OldGrowthSpruceTaiga, 8, 2, 4),
    (Biome::DappledForest, 4, 2, 4),
    (Biome::Grove, 4, 2, 4),
  ];

  #[test]
  fn r441_foxes_are_listed_where_the_spec_says() {
    for (biome, weight, lo, hi) in R441_SPAWNS {
      let found = row(biome)
        .creatures
        .iter()
        .find(|e| e.mob == MobKind::Fox);
      let e = found.unwrap_or_else(|| panic!("{biome:?} lists no fox"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} fox"
      );
    }
    for d in OVERWORLD_BIOMES {
      let listed = R441_SPAWNS.iter().any(|&(b, _, _, _)| b == d.biome);
      let count = d
        .creatures
        .iter()
        .filter(|e| e.mob == MobKind::Fox)
        .count();
      assert_eq!(count, usize::from(listed), "{:?} fox rows", d.biome);
    }
  }

  /// The armadillo entries of R442, as (biome, weight, min group, max
  /// group). Sources: the biome lists (L624 for the three savanna types,
  /// L648 for Badlands and Eroded Badlands, L649 for Wooded Badlands) and
  /// the armadillo row of the table at L3414. The savanna types weigh 10
  /// in groups of 2 to 3, the badlands types 6 in groups of 1 to 2.
  const R442_SPAWNS: [(Biome, u32, u8, u8); 6] = [
    (Biome::Savanna, 10, 2, 3),
    (Biome::SavannaPlateau, 10, 2, 3),
    (Biome::WindsweptSavanna, 10, 2, 3),
    (Biome::Badlands, 6, 1, 2),
    (Biome::ErodedBadlands, 6, 1, 2),
    (Biome::WoodedBadlands, 6, 1, 2),
  ];

  #[test]
  fn r442_armadillos_are_listed_where_the_spec_says() {
    for (biome, weight, lo, hi) in R442_SPAWNS {
      let found = row(biome)
        .creatures
        .iter()
        .find(|e| e.mob == MobKind::Armadillo);
      let e = found.unwrap_or_else(|| panic!("{biome:?} has no armadillo"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} armadillo"
      );
    }
    for d in OVERWORLD_BIOMES {
      let listed = R442_SPAWNS.iter().any(|&(b, _, _, _)| b == d.biome);
      let count = d
        .creatures
        .iter()
        .filter(|e| e.mob == MobKind::Armadillo)
        .count();
      assert_eq!(count, usize::from(listed), "{:?} armadillo rows", d.biome);
    }
  }

  /// The llama entries of R444, as (biome, weight, min group, max
  /// group). Sources: the biome lists (L624, L639) and the llama row of
  /// the table at L3406. Each variant has its own list in the spec
  /// (R435), so a variant the spec does not name lists none.
  const R444_LLAMAS: [(Biome, u32, u8, u8); 4] = [
    (Biome::SavannaPlateau, 8, 4, 4),
    (Biome::WindsweptHills, 5, 4, 6),
    (Biome::WindsweptGravellyHills, 5, 4, 6),
    (Biome::WindsweptForest, 5, 4, 6),
  ];

  #[test]
  fn r444_llamas_are_listed_where_the_spec_says() {
    for (biome, weight, lo, hi) in R444_LLAMAS {
      let found = row(biome)
        .creatures
        .iter()
        .find(|e| e.mob == MobKind::Llama);
      let e = found.unwrap_or_else(|| panic!("{biome:?} lists no llama"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} llama"
      );
    }
    for d in OVERWORLD_BIOMES {
      let listed = R444_LLAMAS.iter().any(|&(b, _, _, _)| b == d.biome);
      let has = d.creatures.iter().any(|e| e.mob == MobKind::Llama);
      assert_eq!(has, listed, "{:?} llama", d.biome);
    }
  }

  /// The camel entry of R445, as (biome, weight, min group, max group).
  /// Sources: the desert list (L647) and the camel row of the table at
  /// L3417. The spec names the desert alone, so no other biome lists one.
  const R445_CAMELS: [(Biome, u32, u8, u8); 1] = [(Biome::Desert, 1, 1, 1)];

  #[test]
  fn r445_camels_are_listed_in_the_desert_only() {
    for (biome, weight, lo, hi) in R445_CAMELS {
      let found = row(biome)
        .creatures
        .iter()
        .find(|e| e.mob == MobKind::Camel);
      let e = found.unwrap_or_else(|| panic!("{biome:?} lists no camel"));
      assert_eq!(
        (e.weight, e.min_group, e.max_group),
        (weight, lo, hi),
        "{biome:?} camel"
      );
    }
    for d in OVERWORLD_BIOMES {
      let listed = R445_CAMELS.iter().any(|&(b, _, _, _)| b == d.biome);
      let has = d.creatures.iter().any(|e| e.mob == MobKind::Camel);
      assert_eq!(has, listed, "{:?} camel", d.biome);
    }
  }

  #[test]
  fn r596_only_the_mushroom_fields_list_the_mooshroom_and_nothing_else() {
    // L666: "Only Mooshroom (8, groups 4 to 8) as creature".
    let fields = row(Biome::MushroomFields).creatures;
    assert_eq!(fields.len(), 1);
    let entry = fields[0];
    assert_eq!(entry.mob, MobKind::Mooshroom);
    let figures = (entry.weight, entry.min_group, entry.max_group);
    assert_eq!(figures, (8, 4, 8));
    for d in OVERWORLD_BIOMES {
      let has = d.creatures.iter().any(|e| e.mob == MobKind::Mooshroom);
      assert_eq!(has, d.biome == Biome::MushroomFields, "{:?}", d.biome);
    }
  }
}
