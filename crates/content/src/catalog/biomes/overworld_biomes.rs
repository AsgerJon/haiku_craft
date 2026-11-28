//! Spec 2.6.2, 8.2.5 (L607-L681)(L3370-L3432): expected rows 14.
//!
//! One `BiomeDef` per `Biome` (R7).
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
  // Not representable (no MobKind): Horse, Donkey, Zombie Horse,
  // Zombie Villager, Slime, Enderman, Witch.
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
  // Not representable (no MobKind): Wolf, Zombie Villager, Slime,
  // Enderman, Witch.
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
  // Not representable (no MobKind): Wolf, Rabbit, Fox, Zombie Villager,
  // Slime, Enderman, Witch.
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
    // [L634] No flowers listed for the taiga.
    flowers: &[],
  },
  // [L652] Snowy Plains: temperature 0.0, humidity 0.5, snow.
  // Not representable (no MobKind): Rabbit, Polar Bear, Stray,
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L652] Animals at creation 7 percent of the time.
    creature_probability: 0.07,
    // [L652] No flowers listed for snowy plains.
    flowers: &[],
  },
  // [L646] Desert: temperature 2.0, dry.
  // Not representable (no MobKind): Rabbit, Camel, Husk, Parched,
  // Zombie Villager, Slime, Enderman, Witch.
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
    // [L647][L3380] Spider 100, Zombie 19, Skeleton 50, Creeper 100.
    monsters: &[
      SpawnEntry {
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
    // No creature here maps to a MobKind.
    creatures: &[],
    // [L3442] Default creature probability.
    creature_probability: 0.1,
    // [L646] No flowers listed for the desert.
    flowers: &[],
  },
  // [L624] Savanna: temperature 2.0, dry. Farm set, Zombie 90.
  // Not representable (no MobKind): Horse, Donkey, Armadillo, Zombie
  // Horse, Zombie Villager, Slime, Enderman, Witch.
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
  // Not representable (no MobKind): Llama, Zombie Villager, Slime,
  // Enderman, Witch.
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
        mob: MobKind::Spider,
        weight: 100,
        min_group: 4,
        max_group: 4,
      },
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
