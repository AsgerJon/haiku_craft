//! Overworld generation: noise, biome selection, terrain shaping,
//! surface rules, ores, caves, vegetation, and feature order.
//!
//! Contract: docs/architecture.md section 3.4.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod abandoned_camp;
mod adaptation;
mod ancient_city;
mod aquifer;
mod bastion;
mod biome_group;
mod biome_groups;
mod biome_source;
mod buried_treasure;
mod carver;
mod carver_kind;
mod climate_sample;
mod desert_pyramid;
mod ellipsoid;
mod end_island;
mod end_terrain;
mod exclusion;
mod feature;
mod feature_step;
mod fortress_box;
mod fortress_bridge;
mod fortress_corridor;
mod fortress_exit;
mod fortress_family;
mod fortress_frame;
mod fortress_growth;
mod fortress_kind;
mod fortress_piece;
mod fortress_shift;
mod fortress_supports;
mod generator;
mod height_distribution;
mod igloo;
mod jungle_temple;
mod lake;
mod lake_kind;
mod large_vein;
mod lattice;
mod layout_fill;
mod mineshaft;
mod monster_room;
mod nether_features;
mod nether_fortress;
mod nether_fossil;
mod nether_terrain;
mod noise_router;
mod ocean_monument;
mod ocean_ruin;
mod ore_feature;
mod ore_host;
mod pillager_outpost;
mod placement;
mod plan_grid;
mod planned_cell;
mod planned_layout;
mod plant_patch;
mod ring_layout;
mod ruined_portal;
mod set_kind;
mod shipwreck;
mod spread;
mod stronghold;
mod structure_set;
mod structure_start;
mod structure_starts;
mod structure_type;
mod structure_types;
mod surface_builder;
mod swamp_hut;
mod terrain_shaper;
mod trail_ruins;
mod trial_chamber;
mod tree_kind;
mod tree_target;
mod tunnel;
mod vertical;
mod village;
mod village_building;
mod village_layout;
mod village_style;
mod woodland_mansion;

pub use climate_sample::ClimateSample;
pub use generator::Generator;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
