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
mod end_exit;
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
mod fortress_map;
mod fortress_piece;
mod fortress_shift;
mod fortress_site;
mod fortress_supports;
mod generator;
mod height_distribution;
mod igloo;
mod jungle_temple;
mod keep_out;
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
mod end_causeway;

// Stronghold sites and plans (R529).
mod arena_layout;
mod arena_sketch;
mod arena_theme;
mod builder_accent;
mod builder_arena;
mod builder_deep;
mod builder_level;
mod builder_light;
mod builder_relief;
mod builder_sanctuary;
mod builder_shaft;
mod builder_shell;
mod builder_sight;
mod cell_box;
mod plan_box;
mod plan_builder;
mod plan_fill;
mod plan_part;
mod plan_point;
mod point_kind;
mod role_grid;
mod sight_line;
mod site_book;
mod sketch_cell;
mod site_fit;
mod site_ring;
mod stronghold_blocks;
mod stronghold_plan;
#[cfg(test)]
mod stronghold_proof;
mod stronghold_role;
mod stronghold_site;
mod stronghold_writer;

// End ships (R567).
mod end_ship;
mod end_ship_shape;

pub use climate_sample::ClimateSample;
pub use fortress_map::FortressMap;
pub use fortress_site::FortressSite;
pub use end_exit::EndExit;
pub use generator::Generator;
pub use end_causeway::EndCauseway;

// Stronghold sites and plans (R529).
pub use cell_box::CellBox;
pub use plan_box::PlanBox;
pub use plan_fill::PlanFill;
pub use plan_part::PlanPart;
pub use plan_point::PlanPoint;
pub use point_kind::{
  PointKind, ARENA_LAMP_SLOTS, ARENA_PLACE_SLOTS, CENTRAL_LAMP_SLOTS,
};
pub use stronghold_plan::StrongholdPlan;
pub use stronghold_role::StrongholdRole;
pub use stronghold_site::StrongholdSite;

// End ships (R567).
pub use end_ship::EndShip;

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
