//! The structure types of Spec 3.1.1 with their biome, step and terrain
//! rules (Spec 3.1.3 to 3.1.5).
//!
//! Every row is one type of the spec's set table (L938 to L960), in the
//! same order: 54 rows in all, the 52 of the table plus the two big ocean
//! ruin rows of R354 (the spec's Cold and Warm Ocean Ruin rows are split
//! into a small and a big row each, so the 0.3 chance of a big ruin is a
//! weight). A row carries no shape until its unit
//! builds the type, so the start stage places nothing from a row without
//! one. The Ancient City row has no shape yet and its step has no
//! features (`FeatureStep::UndergroundDecoration`, R351). The Nether
//! Fortress and Nether Fossil rows are built by `nether_fortress.rs` and
//! `nether_fossil.rs`, the Bastion Remnant row by `bastion.rs`, and the
//! seven Ruined Portal rows by `ruined_portal.rs` (R356). The Igloo row
//! is built by `igloo.rs`, which keeps its own confined placement. The
//! Buried Treasure row is built by `buried_treasure.rs` (R352). The
//! Desert Pyramid, Jungle Temple and Swamp Hut rows are built by
//! `desert_pyramid.rs`, `jungle_temple.rs` and `swamp_hut.rs` (R353).
//! The Ocean Monument, Ocean Ruin, Shipwreck and Beached Shipwreck rows are
//! built by `ocean_monument.rs`, `ocean_ruin.rs` and `shipwreck.rs` (R354).
//! The Mineshaft and Mesa Mineshaft rows are built by `mineshaft.rs`, as
//! planned footprints that grow from the seed of their start (R355). The
//! Stronghold row builds nothing since R531: the stronghold is written by
//! `stronghold_writer.rs` from its own sites (R529).
//! The five Village rows are built by `village.rs` as planned footprints
//! of 161 blocks square, centred on their candidate chunk, with the thin
//! beard of Spec 3.1.5 (R357). The eighteen Abandoned Camp rows, the
//! Pillager Outpost, the Ancient City, the Trail Ruins, the Trial Chambers
//! and the Woodland Mansion are built by `abandoned_camp.rs`,
//! `pillager_outpost.rs`, `ancient_city.rs`, `trail_ruins.rs`,
//! `trial_chamber.rs` and `woodland_mansion.rs` as planned footprints
//! (R358).
//!
//! Every row's vertical placement is APPROX (no height rule in 3.1, so
//! the surface and underground ranges are ours, see `vertical.rs`).
//! Biome families carry their own APPROX labels (`biome_groups.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Biome;
use haiku_world::ChestLoot;

use crate::abandoned_camp;
use crate::adaptation::Adaptation;
use crate::ancient_city;
use crate::bastion;
use crate::biome_group::BiomeGroup;
use crate::biome_groups::{
  BADLANDS, BEACH, DEEP_OCEAN, FOREST, HILL, JUNGLE, MINESHAFT_EXTRAS,
  MOUNTAIN, NETHER, OCEAN, PORTAL_EXTRAS, RIVER, SAVANNA_SWAMP, TAIGA,
  TRAIL_RUINS, TRIAL_PLAINS,
};
use crate::buried_treasure;
use crate::desert_pyramid;
use crate::feature_step::FeatureStep;
use crate::jungle_temple;
use crate::mineshaft;
use crate::nether_fortress;
use crate::nether_fossil;
use crate::ocean_monument;
use crate::ocean_ruin;
use crate::pillager_outpost;
use crate::ruined_portal;
use crate::set_kind::SetKind;
use crate::shipwreck;
use crate::structure_set::IGLOO_BIOMES;
use crate::structure_type::StructureType;
use crate::swamp_hut;
use crate::trail_ruins;
use crate::trial_chamber;
use crate::vertical::{
  Vertical, ANCIENT_CITY_FLOOR, BASTION_FLOOR, FOSSIL_HIGH, FOSSIL_LOW,
  NETHER_HIGH, NETHER_LOW, TRIAL_HIGH, TRIAL_LOW,
};
use crate::village;
use crate::woodland_mansion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Every structure type of Spec 3.1.1, one row each (L938 to L960).
pub(crate) const STRUCTURE_TYPES: [StructureType; 54] = [
  // Abandoned Camps: 18 camps of weight 1, one biome each [L940, L1008].
  // Their step is surface [L1053] and their terrain is thin beard [L1061].
  // Built (R358) as a planned camp of a campsite and a tent (L1206 to
  // L1214), with the gaps listed in `abandoned_camp.rs`.
  StructureType::new(
    "Abandoned Camp, Bamboo Jungle",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::BambooJungle]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Birch Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::BirchForest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Cherry Grove",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::CherryGrove]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Dappled Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::DappledForest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Flower Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::FlowerForest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::Forest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Meadow",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::Meadow]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Old Growth Pine Taiga",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::OldGrowthPineTaiga]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Old Growth Birch Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::OldGrowthBirchForest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Old Growth Spruce Taiga",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::OldGrowthSpruceTaiga]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Pale Garden",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::PaleGarden]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Savanna",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::Savanna]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Snowy Taiga",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::SnowyTaiga]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Sparse Jungle",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::SparseJungle]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Swamp",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::Swamp]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Taiga",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::Taiga]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Windswept Forest",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::WindsweptForest]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  StructureType::new(
    "Abandoned Camp, Wooded Badlands",
    SetKind::AbandonedCamps,
    1,
    BiomeGroup::new(&[&[Biome::WoodedBadlands]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(abandoned_camp::SIZE, abandoned_camp::grid),
  // Ancient City [L941, L1009, L1054, L1062]. Deep Dark is not in the v1
  // biome enum, so the group is empty and the type can never be placed.
  // Gap: Deep Dark. Step is underground decoration [L1054]; box beard
  // [L1062]. Start at absolute Y minus 27 [L1075]. APPROX: weight 1 (a lone
  // type, not weighted by the spec). Built (R358) as a planned city of 45
  // blocks, which no biome reaches (`ancient_city.rs`).
  StructureType::new(
    "Ancient City",
    SetKind::AncientCities,
    1,
    BiomeGroup::new(&[]),
    Vertical::Absolute(ANCIENT_CITY_FLOOR),
    Adaptation::BoxBeard,
    FeatureStep::UndergroundDecoration,
  )
  .with_plan(ancient_city::SIZE, ancient_city::grid),
  // Buried Treasure [L942, L1011, L1052, L1065, L1377] (R352). Built: one
  // chest at offset 9 in x and z [L982, L1377], one block under the beach
  // (APPROX depth, Vertical::Buried). Any beach (APPROX family,
  // biome_groups.rs). APPROX: weight 1 (a lone type). Gaps: the ocean
  // floor [L1377], since the biome rule names beaches only [L1011]; the
  // potions and the nautilus armour roll, and the Iron Spear, in the loot.
  StructureType::new(
    "Buried Treasure",
    SetKind::BuriedTreasures,
    1,
    BiomeGroup::new(&[BEACH]),
    Vertical::Buried,
    Adaptation::Unchanged,
    FeatureStep::UndergroundStructures,
  )
  .with_locate(buried_treasure::LOCATE.0, buried_treasure::LOCATE.1)
  .with_shape(buried_treasure::SIZE, buried_treasure::chest)
  .with_loot(ChestLoot::BuriedTreasure),
  // Desert Pyramid [L943, L1012, L1053, L1065, L1363]. Built (R353): a
  // sandstone pyramid 21 square [L1363] and 11 high (APPROX), with the
  // chamber, its four chests, and TNT under the floor. APPROX: weight 1.
  // Gaps: the stone pressure plate of the TNT trap, the archaeology sand,
  // and the Enchanted Book, horse armour and Dune trim loot (the drops are
  // in loot_tables.rs; the shape is in desert_pyramid.rs).
  StructureType::new(
    "Desert Pyramid",
    SetKind::DesertPyramids,
    1,
    BiomeGroup::new(&[&[Biome::Desert]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(desert_pyramid::SIZE, desert_pyramid::cell)
  .with_loot(ChestLoot::DesertPyramid),
  // End City [L944, L1013, L1053, L1065]. End Highlands and End Midlands
  // are not in the v1 biome enum, so the group is empty. Gap: the End.
  // APPROX: weight 1. R567: the ship of the city is placed by
  // end_ship.rs from this set's placement, with its own island rule, so
  // this row keeps no shape and the start stage skips it, as the igloo's.
  StructureType::new(
    "End City",
    SetKind::EndCities,
    1,
    BiomeGroup::new(&[]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  ),
  // Igloo [L945, L1014, L1053]. Built by igloo.rs with its own confined
  // placement (R192), so this row has no shape and the start stage skips
  // it. APPROX: weight 1. The group is `IGLOO_BIOMES`, which igloo.rs
  // uses.
  StructureType::new(
    "Igloo",
    SetKind::Igloos,
    1,
    BiomeGroup::new(&[&IGLOO_BIOMES]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  ),
  // Jungle Temple [L946, L1015, L1053, L1065, L1366]. Built (R353): a
  // mossy stone pyramid 13 by 15 and 7 high (all APPROX), with a main
  // chest and a hidden chest. APPROX: weight 1. R359: a planned footprint
  // (`jungle_temple::grid`) that carries the lever puzzle: two levers, two
  // tripwire hooks with their string, and two arrow dispensers that hold
  // fixed arrows, not loot. The puzzle's effect is a gap, since the spec
  // gives no link between its levers, strings and dispensers. Gaps: the
  // Bamboo, Enchanted Book, horse armour and Wild trim loot (the drops are
  // in loot_tables.rs; the grid in jungle_temple.rs).
  StructureType::new(
    "Jungle Temple",
    SetKind::JungleTemples,
    1,
    BiomeGroup::new(&[&[Biome::BambooJungle, Biome::Jungle]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(jungle_temple::SIZE, jungle_temple::grid),
  // Mineshaft [L947, L1016, L1052, L1065]. Weight 1 [L947]. The group is
  // the families and extras of L1016. APPROX: the underground vertical.
  // Built (R355): a plan of rooms and corridors (mineshaft.rs) with a
  // chest on the mineshaft table [L1358]. Gaps: the rails [L1357] and the
  // chest minecarts (absent), the cave spiders (mobs absent), and the
  // stairs of the assembly (not built). The table's items that are absent
  // are in loot_tables.rs.
  StructureType::new(
    "Mineshaft",
    SetKind::Mineshafts,
    1,
    BiomeGroup::new(&[
      OCEAN,
      RIVER,
      BEACH,
      MOUNTAIN,
      HILL,
      TAIGA,
      JUNGLE,
      FOREST,
      MINESHAFT_EXTRAS,
    ]),
    Vertical::Underground,
    Adaptation::Unchanged,
    FeatureStep::UndergroundStructures,
  )
  .with_plan(mineshaft::SIZE, mineshaft::grid),
  // Mesa Mineshaft [L947, L1017, L1052]. Weight 1 [L947]. APPROX: the
  // underground vertical. Built (R355) as the Mineshaft row, in dark oak
  // [L1352]. Gaps: the rails, which the spec says are more common here
  // (L1352), and the chest minecarts.
  StructureType::new(
    "Mesa Mineshaft",
    SetKind::Mineshafts,
    1,
    BiomeGroup::new(&[BADLANDS]),
    Vertical::Underground,
    Adaptation::Unchanged,
    FeatureStep::UndergroundStructures,
  )
  .with_plan(mineshaft::SIZE, mineshaft::mesa_grid),
  // Nether Fortress [L948, L1018, L1054, L1340]. Weight 2 of 5 [L948].
  // Built (R356) as a planned layout: a list of pieces grown
  // from the plan seed (spec 4), with the 14 kinds of spec 5 and the caps
  // of spec 6.2, in a centred envelope of 304 by 80 by 304 cells (APPROX,
  // nether_fortress.rs). The layout sets its own floor through
  // fortress_shift.rs (spec 3, point 6; the draw is (V)). The origin rule
  // skips the vertical rule for a layout, so Surface is named here only as
  // a placeholder and is never read. Supports stand under the bridge and
  // corridor spans only (APPROX, spec 7.4). Gaps: the Blaze spawner's
  // entity (only the block is built), and the creatures (spec 9). The
  // chest table's substitutes are named in the loot table (U9).
  StructureType::new(
    "Nether Fortress",
    SetKind::NetherComplexes,
    2,
    BiomeGroup::new(&[NETHER]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::UndergroundDecoration,
  )
  .with_layout(nether_fortress::ENVELOPE, nether_fortress::layout)
  .with_centred_origin(),
  // Bastion Remnant [L948, L1010, L1053, L1065, L1075]. Weight 3 of 5
  // [L948]. Built (R356) as one of four equally weighted layouts (L1328):
  // housing units, hoglin stable, treasure room or bridge, each a 40 by
  // 14 by 40 procedural box (APPROX, bastion.rs). The floor is absolute Y
  // 33 [L1075]. Gaps: the 167 templates (jigsaw, 3.3, not built), the
  // weathering processors (3.3.3), the piglins, brutes and hoglins and
  // the Magma Cube spawner (mobs), the chain depth 6 and the radius 80
  // (jigsaw), and the Snout and Netherite Upgrade items (dropped from the
  // tables). APPROX: the housing layout has 4 chests where the spec has
  // 29 in its Other table; the other tables keep their spec counts.
  StructureType::new(
    "Bastion Remnant",
    SetKind::NetherComplexes,
    3,
    BiomeGroup::new(&[&[
      Biome::CrimsonForest,
      Biome::NetherWastes,
      Biome::SoulSandValley,
      Biome::WarpedForest,
    ]]),
    Vertical::Absolute(BASTION_FLOOR),
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(bastion::SIZE, bastion::grid),
  // Nether Fossil [L949, L1019, L1054, L1061, L1414]. Built (R356) as 14
  // boxes of bone blocks, 1 to 7 per side, picked by the plan seed and set
  // in a 7 cube (APPROX, nether_fossil.rs; the 14 templates are not
  // reproduced). The origin is drawn inside the chunk, 16 columns each
  // (L1414). The floor is drawn from Y 32 up to 2 below the ceiling (L1414;
  // the ceiling is the height 128 of L910). APPROX: weight 1. Gap: the
  // thin beard of L1061 is not built, so the type is Unchanged and a
  // fossil in cave air is not anchored. It has no contents (L1414).
  StructureType::new(
    "Nether Fossil",
    SetKind::NetherFossils,
    1,
    BiomeGroup::new(&[&[Biome::SoulSandValley]]),
    Vertical::Between(FOSSIL_LOW, FOSSIL_HIGH),
    Adaptation::Unchanged,
    FeatureStep::UndergroundDecoration,
  )
  .with_plan(nether_fossil::SIZE, nether_fossil::grid)
  .with_origin_in_chunk(),
  // Ocean Monument [L950, L1020, L1053, L1386]. The deep oceans (APPROX
  // family). Built (R354): a prismarine temple 39 by 23 by 39 (all APPROX)
  // with a grid of rooms and a gold core. APPROX: weight 1. Gaps: the
  // Guardians and Elder Guardians inside (mobs), and the creature override
  // of L1387 (mobs). The monument names no chest, so it names no loot.
  StructureType::new(
    "Ocean Monument",
    SetKind::OceanMonuments,
    1,
    BiomeGroup::new(&[DEEP_OCEAN]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(ocean_monument::SIZE, ocean_monument::cell),
  // Cold Ocean Ruin, small [L951, L1021, L1053, L1383]. Built (R354): a
  // stone brick room 6 by 7 by 7 with integrity 90 percent (APPROX), one
  // chest. APPROX: the spec gives a big-ruin chance of 0.3 [L1383], so the
  // sizes take weights 7 and 3 of 10 (0.7 and 0.3 of a candidate). Gaps:
  // the 32 cold small templates (and the 8 warm ones), the cluster of
  // small ruins around a main piece (L1383), the Drowned markers (mobs),
  // and the archaeology sites.
  StructureType::new(
    "Cold Ocean Ruin, small",
    SetKind::OceanRuins,
    7,
    BiomeGroup::new(&[&[
      Biome::FrozenOcean,
      Biome::ColdOcean,
      Biome::Ocean,
      Biome::DeepFrozenOcean,
      Biome::DeepColdOcean,
      Biome::DeepOcean,
    ]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(ocean_ruin::SMALL_SIZE, ocean_ruin::cold_small)
  .with_loot(ChestLoot::OceanRuinSmall),
  // Cold Ocean Ruin, big [L951, L1021, L1053, L1383]. Weight 3 of 10 for
  // the big size (APPROX, see the small row). Built (R354): a room of 16
  // cubed with integrity 90 percent (APPROX), one chest.
  StructureType::new(
    "Cold Ocean Ruin, big",
    SetKind::OceanRuins,
    3,
    BiomeGroup::new(&[&[
      Biome::FrozenOcean,
      Biome::ColdOcean,
      Biome::Ocean,
      Biome::DeepFrozenOcean,
      Biome::DeepColdOcean,
      Biome::DeepOcean,
    ]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(ocean_ruin::BIG_SIZE, ocean_ruin::cold_big)
  .with_loot(ChestLoot::OceanRuinBig),
  // Warm Ocean Ruin, small [L951, L1022, L1053, L1383]. Weight 7 of 10
  // (APPROX, see the cold small row). Built (R354): a sandstone room 6 by 7
  // by 7 with integrity 80 percent (APPROX), one chest.
  StructureType::new(
    "Warm Ocean Ruin, small",
    SetKind::OceanRuins,
    7,
    BiomeGroup::new(&[&[
      Biome::LukewarmOcean,
      Biome::WarmOcean,
      Biome::DeepLukewarmOcean,
    ]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(ocean_ruin::SMALL_SIZE, ocean_ruin::warm_small)
  .with_loot(ChestLoot::OceanRuinSmall),
  // Warm Ocean Ruin, big [L951, L1022, L1053, L1383]. Weight 3 of 10
  // (APPROX). Built (R354): a sandstone room of 16 cubed with integrity 80
  // percent (APPROX), one chest.
  StructureType::new(
    "Warm Ocean Ruin, big",
    SetKind::OceanRuins,
    3,
    BiomeGroup::new(&[&[
      Biome::LukewarmOcean,
      Biome::WarmOcean,
      Biome::DeepLukewarmOcean,
    ]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(ocean_ruin::BIG_SIZE, ocean_ruin::warm_big)
  .with_loot(ChestLoot::OceanRuinBig),
  // Pillager Outpost [L952, L1023, L1053, L1061]. Frequency 0.2 and the
  // ten chunk exclusion are on the set (L992). Built (R358) as a tower on
  // a base plate with two chests (L1200); the pillagers and the banner are
  // gaps, as listed in `pillager_outpost.rs`. APPROX: weight 1.
  StructureType::new(
    "Pillager Outpost",
    SetKind::PillagerOutposts,
    1,
    BiomeGroup::new(&[
      &[
        Biome::Desert,
        Biome::Plains,
        Biome::Savanna,
        Biome::SnowyPlains,
        Biome::Taiga,
        Biome::Grove,
      ],
      MOUNTAIN,
    ]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(pillager_outpost::SIZE, pillager_outpost::grid),
  // Ruined Portal, standard [L953, L1024, L1053, L1392]. Weight 1 [L953].
  // Built (R356): a frame of obsidian with a pad and one chest (L1402),
  // as a plan in ruined_portal.rs (APPROX shape). Half underground and
  // half on the surface (L1392), by an even coin (APPROX: the spec gives
  // the halves, not the coin). Mossiness 0.2 (L1392). The air pocket is an
  // even coin between the spec's 1.0 and 0.0 (APPROX). Gaps: the cold
  // style ("can be cold", L1392), the netherrack, magma and lava scatter
  // (L1402), and the 10 standard templates (one shape stands for them).
  // The three cave biomes are not in the v1 enum (gap).
  StructureType::new(
    "Ruined Portal, standard",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[BEACH, RIVER, TAIGA, FOREST, PORTAL_EXTRAS]),
    Vertical::SurfaceOrUnderground,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::standard_grid),
  // Ruined Portal, desert [L953, L1025, L1053, L1392]. Weight 1 [L953].
  // Built (R356): partly buried (`Buried`, one block under the ground,
  // APPROX), with a sandstone pad (APPROX), no air pocket and mossiness 0
  // (L1392). Gap: the netherrack, magma and lava scatter (L1402).
  StructureType::new(
    "Ruined Portal, desert",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[&[Biome::Desert]]),
    Vertical::Buried,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::desert_grid),
  // Ruined Portal, jungle [L953, L1026, L1053, L1392]. Weight 1 [L953].
  // Built (R356): on the land surface (L1392), mossiness 0.8, no air
  // pocket. Gaps: the overgrowth and vines (L1392), and the scatter of
  // L1402.
  StructureType::new(
    "Ruined Portal, jungle",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[JUNGLE]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::jungle_grid),
  // Ruined Portal, swamp [L953, L1027, L1053, L1392]. Weight 1 [L953].
  // Built (R356): on the ocean floor, which the raw ground under the water
  // gives (L1392), mossiness 0.5, no air pocket. Gaps: the vines (L1392)
  // and the scatter of L1402.
  StructureType::new(
    "Ruined Portal, swamp",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[&[Biome::Swamp, Biome::MangroveSwamp]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::swamp_grid),
  // Ruined Portal, mountain [L953, L1028, L1053, L1392]. Weight 1 [L953].
  // Built (R356): in the mountain or on the surface, by an even coin
  // (L1392). "In the mountain" is read as the underground band (APPROX),
  // so the coin is `SurfaceOrUnderground`. Mossiness 0.2, air pocket as
  // the standard portal (APPROX coin). Gaps: the cold style and the
  // scatter of L1402.
  StructureType::new(
    "Ruined Portal, mountain",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[
      BADLANDS,
      HILL,
      &[
        Biome::SavannaPlateau,
        Biome::WindsweptSavanna,
        Biome::StonyShore,
      ],
      MOUNTAIN,
    ]),
    Vertical::SurfaceOrUnderground,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::mountain_grid),
  // Ruined Portal, ocean [L953, L1029, L1053, L1392]. Weight 1 [L953].
  // Built (R356): on the ocean floor (the raw ground under the water),
  // mossiness 0.8, no air pocket. Gaps: the cold style (L1392) and the
  // scatter of L1402.
  StructureType::new(
    "Ruined Portal, ocean",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[OCEAN]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::ocean_grid),
  // Ruined Portal, nether [L953, L1030, L1053, L1400]. Weight 1 [L953].
  // Built (R356): "in the Nether" (L1392) is read as the Nether band
  // (APPROX, `NETHER_LOW`). The stone is replaced by Blackstone (L1400),
  // and the interior holds the Nether Portal blocks of R249, so the frame
  // lights (APPROX: the spec names the portal frame, not its lit state).
  // The Nether starts are placed by `Generator::decorate` (R356).
  StructureType::new(
    "Ruined Portal, nether",
    SetKind::RuinedPortals,
    1,
    BiomeGroup::new(&[NETHER]),
    Vertical::Between(NETHER_LOW, NETHER_HIGH),
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(ruined_portal::SIZE, ruined_portal::nether_grid),
  // Shipwreck [L954, L1031, L1053, L1380]. Weight 1 [L954]. Built (R354): a
  // spruce hull 9 wide, 9 tall and 16 long [L1380] (APPROX shape, one
  // hull for the 20 templates). Its three chests are supply, map and
  // treasure, each with its own table (`with_chest_loot`). APPROX: weight
  // 1 and the count of one chest of each kind. Gaps: the 20 templates and
  // their degraded forms, the boats (absent), the integrity erosion of
  // ships [L1135] (no value named), and the table items the game lacks
  // (in loot_tables.rs).
  StructureType::new(
    "Shipwreck",
    SetKind::Shipwrecks,
    1,
    BiomeGroup::new(&[OCEAN]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(shipwreck::SIZE, shipwreck::cell)
  .with_chest_loot(shipwreck::chest_loot),
  // Beached Shipwreck [L954, L1032, L1053, L1380]. Weight 1 [L954]. Built
  // as the Shipwreck row (R354), on a beach. APPROX: the beached forms
  // (11 of the templates) are not each built, and the one hull stands in.
  StructureType::new(
    "Beached Shipwreck",
    SetKind::Shipwrecks,
    1,
    BiomeGroup::new(&[BEACH]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(shipwreck::SIZE, shipwreck::cell)
  .with_chest_loot(shipwreck::chest_loot),
  // Stronghold [L955, L1033, L1053, L1063]. RETIRED (R531): the old
  // labyrinth of stone bricks (R355, 41 by 5 by 41 on a floor between Y 10
  // and Y 40) is no longer generated by any chunk. The stronghold of the
  // design specification "a better stronghold" replaces it: its sites are
  // `Generator::stronghold_site_nearest` (R529) and its blocks are written
  // by `stronghold_writer.rs` as the last step of a chunk (R531). The row
  // stays, with no plan, so that the set of Strongholds still has a type
  // and `is_built` is false, as for the End City. Old worlds keep what
  // their chunks already hold.
  StructureType::new(
    "Stronghold",
    SetKind::Strongholds,
    1,
    BiomeGroup::overworld(),
    Vertical::Stronghold,
    Adaptation::Bury,
    FeatureStep::SurfaceStructures,
  ),
  // Swamp Hut [L956, L1034, L1053, L1369]. Built (R353): a stilted hut 7
  // by 9 [L1369] and 7 high (APPROX), with a crafting table and a cauldron.
  // APPROX: weight 1. Gaps: the potted red mushroom (potted states), and
  // the witch and the black cat (mobs). The hut has no chest, so it names
  // no loot.
  StructureType::new(
    "Swamp Hut",
    SetKind::SwampHuts,
    1,
    BiomeGroup::new(&[&[Biome::Swamp]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_shape(swamp_hut::SIZE, swamp_hut::cell),
  // Trail Ruins [L957, L1035, L1052, L1063]. Bury [L1063]. Start 15 blocks
  // below the surface [L1075]. APPROX: weight 1. Built (R358) as two
  // mud brick houses on a gravel road (`trail_ruins.rs`); the brushing of
  // the suspicious gravel is a gap (R241).
  StructureType::new(
    "Trail Ruins",
    SetKind::TrailRuins,
    1,
    BiomeGroup::new(&[TRAIL_RUINS]),
    Vertical::BelowSurface(trail_ruins::START_DEPTH),
    Adaptation::Bury,
    FeatureStep::UndergroundStructures,
  )
  .with_plan(trail_ruins::SIZE, trail_ruins::grid),
  // Trial Chambers [L958, L1036, L1052, L1064]. Encapsulate [L1064] is built
  // for a planned footprint (R358). The group reads "nearly every land and
  // ocean biome" (APPROX lists, biome_groups.rs). Start between Y minus 40
  // and minus 20 [L1075]. APPROX: weight 1. Built (R358) as a planned
  // complex of rooms and corridors (`trial_chamber.rs`).
  StructureType::new(
    "Trial Chambers",
    SetKind::TrialChambers,
    1,
    BiomeGroup::new(&[
      OCEAN,
      RIVER,
      BEACH,
      TRIAL_PLAINS,
      FOREST,
      TAIGA,
      JUNGLE,
      SAVANNA_SWAMP,
      BADLANDS,
      MOUNTAIN,
      HILL,
    ]),
    Vertical::Between(TRIAL_LOW, TRIAL_HIGH),
    Adaptation::Encapsulate,
    FeatureStep::UndergroundStructures,
  )
  .with_plan(trial_chamber::SIZE, trial_chamber::grid),
  // Village, plains [L959, L1037, L1053, L1061]. Weight 1 [L959].
  // Built (R357): a planned village of 161 blocks, centred on its
  // chunk (L1077), with the thin beard (L1061). The lots and tables
  // are APPROX (village.rs).
  StructureType::new(
    "Village, plains",
    SetKind::Villages,
    1,
    BiomeGroup::new(&[&[Biome::Plains, Biome::Meadow]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(village::SIZE, village::plains_grid)
  .with_centred_origin(),
  // Village, desert [L959, L1038, L1053, L1061]. Weight 1 [L959].
  // Built (R357): a planned village of 161 blocks, centred on its
  // chunk (L1077), with the thin beard (L1061). The lots and tables
  // are APPROX (village.rs).
  StructureType::new(
    "Village, desert",
    SetKind::Villages,
    1,
    BiomeGroup::new(&[&[Biome::Desert]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(village::SIZE, village::desert_grid)
  .with_centred_origin(),
  // Village, savanna [L959, L1039, L1053, L1061]. Weight 1 [L959].
  // Built (R357): a planned village of 161 blocks, centred on its
  // chunk (L1077), with the thin beard (L1061). The lots and tables
  // are APPROX (village.rs).
  StructureType::new(
    "Village, savanna",
    SetKind::Villages,
    1,
    BiomeGroup::new(&[&[Biome::Savanna]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(village::SIZE, village::savanna_grid)
  .with_centred_origin(),
  // Village, snowy [L959, L1040, L1053, L1061]. Weight 1 [L959].
  // Built (R357): a planned village of 161 blocks, centred on its
  // chunk (L1077), with the thin beard (L1061). The lots and tables
  // are APPROX (village.rs).
  StructureType::new(
    "Village, snowy",
    SetKind::Villages,
    1,
    BiomeGroup::new(&[&[Biome::SnowyPlains]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(village::SIZE, village::snowy_grid)
  .with_centred_origin(),
  // Village, taiga [L959, L1041, L1053, L1061]. Weight 1 [L959].
  // Built (R357): a planned village of 161 blocks, centred on its
  // chunk (L1077), with the thin beard (L1061). The lots and tables
  // are APPROX (village.rs).
  StructureType::new(
    "Village, taiga",
    SetKind::Villages,
    1,
    BiomeGroup::new(&[&[Biome::Taiga]]),
    Vertical::Surface,
    Adaptation::ThinBeard,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(village::SIZE, village::taiga_grid)
  .with_centred_origin(),
  // Woodland Mansion [L960, L1042, L1053]. APPROX: weight 1. Built (R358)
  // as a centred planned mansion of 47 blocks (`woodland_mansion.rs`).
  StructureType::new(
    "Woodland Mansion",
    SetKind::WoodlandMansions,
    1,
    BiomeGroup::new(&[&[Biome::DarkForest, Biome::PaleGarden]]),
    Vertical::Surface,
    Adaptation::Unchanged,
    FeatureStep::SurfaceStructures,
  )
  .with_plan(woodland_mansion::SIZE, woodland_mansion::grid)
  .with_centred_origin(),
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
  use super::STRUCTURE_TYPES;
  use crate::adaptation::Adaptation;
  use crate::set_kind::SetKind;
  use crate::structure_type::StructureType;
  use crate::vertical::Vertical;
  use haiku_content::Biome;
  use haiku_world::ChestLoot;

  #[test]
  fn r354_the_table_has_54_rows_for_the_52_spec_types() {
    // L938 to L960 name 52 types; the 3 underground decoration types are
    // rows with no features yet, and Igloo is a row built elsewhere. R354
    // splits the Cold and Warm Ocean Ruin rows by size (small and big), so
    // the table holds 54 rows. R351 asserted 52 rows.
    assert_eq!(STRUCTURE_TYPES.len(), 54);
  }

  #[test]
  fn r351_every_set_has_at_least_one_type() {
    for set in SetKind::ALL {
      assert!(
        STRUCTURE_TYPES.iter().any(|t| t.set == set),
        "{set:?} has no type"
      );
    }
  }

  #[test]
  fn r355_the_built_rows_add_the_mineshafts_and_the_stronghold() {
    // R351 asserted that no row had a shape, R352 that only Buried
    // Treasure had one, R353 added the Desert Pyramid, the Jungle Temple
    // and the Swamp Hut, and R354 the ocean types. R355 adds the two
    // Mineshafts and the Stronghold, which have a plan rather than a
    // shape, so `is_built` counts both. The igloo is built by igloo.rs,
    // and its row keeps neither, as before.
    // R356 adds the Nether Fortress, the Bastion Remnant, the Nether Fossil
    // and the seven Ruined Portals, all plans. R357 adds the five Villages,
    // all plans. R358 adds the eighteen Abandoned Camps, the Ancient City,
    // the Pillager Outpost, the Trail Ruins, the Trial Chambers and the
    // Woodland Mansion. The End City row stays unbuilt (3.17.2). The list
    // is in table order, so the camps come first and the mansion last.
    // R531 retires the Stronghold row (its plan is gone): the stronghold
    // is written by `stronghold_writer.rs`, so the row is no longer built
    // and the list lost its name.
    let built: Vec<&str> = STRUCTURE_TYPES
      .iter()
      .filter(|t| t.is_built())
      .map(|t| t.name)
      .collect();
    assert_eq!(
      built,
      [
        "Abandoned Camp, Bamboo Jungle",
        "Abandoned Camp, Birch Forest",
        "Abandoned Camp, Cherry Grove",
        "Abandoned Camp, Dappled Forest",
        "Abandoned Camp, Flower Forest",
        "Abandoned Camp, Forest",
        "Abandoned Camp, Meadow",
        "Abandoned Camp, Old Growth Pine Taiga",
        "Abandoned Camp, Old Growth Birch Forest",
        "Abandoned Camp, Old Growth Spruce Taiga",
        "Abandoned Camp, Pale Garden",
        "Abandoned Camp, Savanna",
        "Abandoned Camp, Snowy Taiga",
        "Abandoned Camp, Sparse Jungle",
        "Abandoned Camp, Swamp",
        "Abandoned Camp, Taiga",
        "Abandoned Camp, Windswept Forest",
        "Abandoned Camp, Wooded Badlands",
        "Ancient City",
        "Buried Treasure",
        "Desert Pyramid",
        "Jungle Temple",
        "Mineshaft",
        "Mesa Mineshaft",
        "Nether Fortress",
        "Bastion Remnant",
        "Nether Fossil",
        "Ocean Monument",
        "Cold Ocean Ruin, small",
        "Cold Ocean Ruin, big",
        "Warm Ocean Ruin, small",
        "Warm Ocean Ruin, big",
        "Pillager Outpost",
        "Ruined Portal, standard",
        "Ruined Portal, desert",
        "Ruined Portal, jungle",
        "Ruined Portal, swamp",
        "Ruined Portal, mountain",
        "Ruined Portal, ocean",
        "Ruined Portal, nether",
        "Shipwreck",
        "Beached Shipwreck",
        "Swamp Hut",
        "Trail Ruins",
        "Trial Chambers",
        "Village, plains",
        "Village, desert",
        "Village, savanna",
        "Village, snowy",
        "Village, taiga",
        "Woodland Mansion"
      ]
    );
  }

  /// The row of the type called `name` in the table (R355).
  fn row(name: &str) -> StructureType {
    STRUCTURE_TYPES
      .iter()
      .copied()
      .find(|t| t.name == name)
      .unwrap_or_else(|| panic!("no row called {name}"))
  }

  #[test]
  fn r358_the_camp_rows_are_planned_in_their_set() {
    let camps: Vec<&StructureType> = STRUCTURE_TYPES
      .iter()
      .filter(|t| t.set == SetKind::AbandonedCamps)
      .collect();
    assert_eq!(camps.len(), 18, "one row per camp biome (L1008)");
    for ty in camps {
      assert!(ty.plan.is_some(), "{} is not planned", ty.name);
      assert_eq!(ty.footprint(), Some(crate::abandoned_camp::SIZE));
      assert_eq!(ty.vertical, Vertical::Surface, "{}", ty.name);
      assert_eq!(ty.adaptation, Adaptation::ThinBeard, "{}", ty.name);
      assert_eq!(ty.loot, None, "{} names its loot per chest", ty.name);
    }
  }

  #[test]
  fn r358_the_trail_ruins_start_fifteen_below_the_ground() {
    let ty = row("Trail Ruins");
    assert!(ty.plan.is_some(), "the ruins are not planned");
    assert_eq!(ty.vertical, Vertical::BelowSurface(15), "L1319");
    assert_eq!(ty.adaptation, Adaptation::Bury);
    assert_eq!(ty.footprint(), Some([41, 6, 41]));
  }

  #[test]
  fn r358_the_trial_chambers_start_between_minus_forty_and_minus_twenty() {
    let ty = row("Trial Chambers");
    assert!(ty.plan.is_some(), "the chambers are not planned");
    assert_eq!(ty.vertical, Vertical::Between(-40, -19), "L1075");
    assert_eq!(ty.adaptation, Adaptation::Encapsulate);
    assert_eq!(ty.footprint(), Some([41, 6, 41]));
  }

  #[test]
  fn r358_the_ancient_city_starts_at_absolute_minus_twenty_seven() {
    let ty = row("Ancient City");
    assert!(ty.plan.is_some(), "the city is not planned");
    assert_eq!(ty.vertical, Vertical::Absolute(-27), "L1075");
    assert_eq!(ty.adaptation, Adaptation::BoxBeard);
    assert_eq!(ty.footprint(), Some([45, 11, 45]));
  }

  #[test]
  fn r358_the_mansion_is_planned_and_centred() {
    let ty = row("Woodland Mansion");
    assert!(ty.plan.is_some(), "the mansion is not planned");
    assert!(ty.centred, "the mansion grows around its candidate");
    assert_eq!(ty.set, SetKind::WoodlandMansions);
    assert_eq!(ty.footprint(), Some([47, 10, 47]));
  }

  #[test]
  fn r358_the_pillager_outpost_is_planned_on_the_surface() {
    let ty = row("Pillager Outpost");
    assert!(ty.plan.is_some(), "the outpost is not planned");
    assert_eq!(ty.vertical, Vertical::Surface, "L1053 surface step");
    assert_eq!(ty.adaptation, Adaptation::ThinBeard, "L1061");
    assert_eq!(ty.footprint(), Some([9, 10, 9]));
  }

  #[test]
  fn r355_the_mineshaft_rows_are_planned_in_their_set() {
    for name in ["Mineshaft", "Mesa Mineshaft"] {
      let ty = row(name);
      assert!(ty.plan.is_some(), "{name} is not planned");
      assert!(ty.shape.is_none(), "{name} has a fixed shape");
      assert_eq!(ty.set, SetKind::Mineshafts, "{name}");
      assert_eq!(ty.footprint(), Some([41, 5, 41]), "{name}");
      assert_eq!(ty.loot, None, "{name} names its loot per chest");
    }
  }

  #[test]
  fn r531_the_old_stronghold_row_is_retired_and_builds_nothing() {
    // The old 41 by 5 by 41 labyrinth of R355 had a plan and a footprint.
    // The row stays so that its set has a type, but no chunk builds it.
    let ty = row("Stronghold");
    assert!(ty.plan.is_none() && ty.shape.is_none() && ty.layout.is_none());
    assert!(!ty.is_built(), "the old stronghold is still built");
    assert_eq!(ty.footprint(), None);
    assert_eq!(ty.set, SetKind::Strongholds);
  }

  #[test]
  fn r354_the_ocean_rows_name_their_loot_and_sizes() {
    let find = |name: &str| {
      STRUCTURE_TYPES
        .iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| panic!("no row {name}"))
    };
    let small = find("Cold Ocean Ruin, small");
    assert_eq!(small.loot, Some(ChestLoot::OceanRuinSmall));
    assert_eq!(small.weight, 7, "0.7 of a candidate (APPROX)");
    let big = find("Cold Ocean Ruin, big");
    assert_eq!(big.loot, Some(ChestLoot::OceanRuinBig));
    assert_eq!(big.weight, 3, "0.3 of a candidate (APPROX)");
    let wreck = find("Shipwreck");
    assert_eq!(wreck.loot, None, "the ship names one loot per chest");
    assert!(wreck.chest_loot.is_some(), "the ship has a chest rule");
    let monument = find("Ocean Monument");
    assert_eq!(monument.loot, None, "the monument names no chest");
    assert!(monument.chest_loot.is_none());
  }

  #[test]
  fn r354_each_ocean_ruin_biome_weighs_seven_and_three() {
    for biome in [Biome::Ocean, Biome::WarmOcean] {
      let total: u32 = STRUCTURE_TYPES
        .iter()
        .filter(|t| t.set == SetKind::OceanRuins && t.biomes.contains(biome))
        .map(|t| t.weight)
        .sum();
      assert_eq!(total, 10, "{biome:?} takes both sizes of its style");
    }
  }

  #[test]
  fn r353_the_pyramid_and_temple_rows_name_their_loot() {
    for name in ["Desert Pyramid", "Jungle Temple"] {
      let ty = STRUCTURE_TYPES
        .iter()
        .find(|t| t.name == name)
        .expect("the row is in the table");
      assert!(ty.is_built(), "{name} is not built");
    }
    let desert = STRUCTURE_TYPES
      .iter()
      .find(|t| t.name == "Desert Pyramid")
      .expect("the desert pyramid row is in the table");
    assert!(desert.shape.is_some(), "the desert pyramid is a fixed shape");
    assert_eq!(desert.loot, Some(ChestLoot::DesertPyramid));
    // R359: the temple is a planned footprint, so each of its chests names
    // the temple table in its own cell (`jungle_temple::planned`), and the
    // row names no loot of its own.
    let temple = STRUCTURE_TYPES
      .iter()
      .find(|t| t.name == "Jungle Temple")
      .expect("the jungle temple row is in the table");
    assert!(temple.plan.is_some(), "the temple is a plan (R359)");
    assert_eq!(temple.loot, None, "its chests name their loot per cell");
  }

  #[test]
  fn r353_the_swamp_hut_row_names_no_loot() {
    let hut = STRUCTURE_TYPES
      .iter()
      .find(|t| t.name == "Swamp Hut")
      .expect("the swamp hut row is in the table");
    assert!(hut.shape.is_some(), "the hut is not built");
    assert_eq!(hut.loot, None, "the spec names no chest for the hut");
  }

  #[test]
  fn r352_the_buried_treasure_row_has_its_offset_shape_and_loot() {
    let ty = STRUCTURE_TYPES
      .iter()
      .find(|t| t.name == "Buried Treasure")
      .expect("the buried treasure row is in the table");
    assert_eq!(ty.locate, Some((9, 9)), "the offset of L982");
    assert_eq!(ty.vertical, Vertical::Buried);
    assert_eq!(ty.loot, Some(ChestLoot::BuriedTreasure));
    assert!(ty.shape.is_some(), "the row is not built");
  }

  #[test]
  fn r351_village_groups_are_the_five_rows_of_l1037_to_l1041() {
    let villages: Vec<_> = STRUCTURE_TYPES
      .iter()
      .filter(|t| t.set == SetKind::Villages)
      .collect();
    assert_eq!(villages.len(), 5);
    let want: [(&str, &[Biome]); 5] = [
      ("Village, plains", &[Biome::Plains, Biome::Meadow]),
      ("Village, desert", &[Biome::Desert]),
      ("Village, savanna", &[Biome::Savanna]),
      ("Village, snowy", &[Biome::SnowyPlains]),
      ("Village, taiga", &[Biome::Taiga]),
    ];
    for (name, biomes) in want {
      let ty = villages
        .iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| panic!("no row {name}"));
      for biome in Biome::overworld() {
        let listed = biomes.contains(&biome);
        assert_eq!(ty.biomes.contains(biome), listed, "{name} {biome:?}");
      }
    }
  }

  #[test]
  fn r351_stronghold_takes_every_overworld_biome() {
    let stronghold = STRUCTURE_TYPES
      .iter()
      .find(|t| t.set == SetKind::Strongholds)
      .expect("the stronghold row is in the table");
    assert!(stronghold.biomes.contains(Biome::Plains));
    assert!(!stronghold.biomes.contains(Biome::NetherWastes));
  }

  #[test]
  fn r351_end_city_and_ancient_city_have_no_biome_in_v1() {
    for set in [SetKind::EndCities, SetKind::AncientCities] {
      let ty = STRUCTURE_TYPES
        .iter()
        .find(|t| t.set == set)
        .expect("the set has a row");
      for biome in Biome::overworld() {
        assert!(!ty.biomes.contains(biome), "{set:?} takes {biome:?}");
      }
    }
  }

  #[test]
  fn r351_trail_ruins_and_trial_chambers_are_buried_and_encapsulated() {
    let find = |set: SetKind| {
      STRUCTURE_TYPES
        .iter()
        .find(|t| t.set == set)
        .map(|t| t.adaptation)
    };
    assert_eq!(find(SetKind::TrailRuins), Some(Adaptation::Bury));
    assert_eq!(find(SetKind::TrialChambers), Some(Adaptation::Encapsulate));
  }
}
