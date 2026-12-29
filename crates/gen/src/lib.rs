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
mod flat_land;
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
mod lake_cut;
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
mod builder_flights;
mod builder_gate;
mod builder_level;
mod builder_light;
mod builder_relief;
mod builder_sanctuary;
mod builder_shaft;
mod builder_shell;
mod builder_sight;
mod cell_box;
mod hall_mend;
#[cfg(test)]
mod hall_proof;
mod old_floors;
mod gatehouse_tower;
mod old_tower;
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
mod site_lookup;
mod site_ring;
mod stronghold_blocks;
mod stronghold_plan;
#[cfg(test)]
mod stronghold_proof;
mod stronghold_role;
mod stronghold_site;
mod stronghold_writer;
mod tower_crown;
#[cfg(test)]
mod tower_proof;
mod tower_stair;

// End ships (R567).
mod end_ship;
mod end_ship_shape;

// The great End ships and the site of their harbour (R600).
mod end_ground;
mod great_ship;
mod great_ship_plan;
mod harbour;
mod ship_cells;
mod ship_change;
mod ship_change_kind;
mod ship_decks;
mod ship_form;
mod ship_paint;
#[cfg(test)]
mod ship_proof;
mod ship_role;

// The island of the dream, with the house of the harbour (R616).
mod aether_ground;
mod aether_plan;

// The harbour with its house, and the road to it (R604).
mod harbour_plan;
mod house_plan;
mod road_stone;
mod ship_route;

// The plans of the End that are worked out once (R720).
mod end_plans;

// The town round the harbour (R642).
mod harbour_town;
mod town_light;
mod town_paint;
mod town_plan;
#[cfg(test)]
mod town_proof;
mod town_quays;
mod town_role;
mod town_rooms;
mod town_sketch;

// The stage of the dragon (R640, R643).
mod placed_cells;
mod stage_book;
mod stage_cells;
mod stage_island;
mod stage_paint;
mod stage_piece;
mod stage_plan;
#[cfg(test)]
mod stage_proof;
mod stage_role;
mod tower_archive;
mod tower_book;
mod tower_fork;
mod tower_garden;
mod tower_site;
mod tower_stack;
mod tower_stone;
mod tower_wreck;

pub use climate_sample::ClimateSample;
pub use fortress_map::FortressMap;
pub use fortress_site::FortressSite;
pub use end_exit::EndExit;
pub use generator::Generator;
pub use end_causeway::EndCauseway;
pub use monster_room::MonsterRoom;

// Stronghold sites and plans (R529).
pub use builder_gate::crown_cells;
pub use cell_box::CellBox;
pub use hall_mend::HallMend;
pub use gatehouse_tower::GatehouseTower;
pub use plan_box::PlanBox;
pub use plan_fill::PlanFill;
pub use plan_part::PlanPart;
pub use plan_point::PlanPoint;
pub use point_kind::{
  PointKind, ARENA_LAMP_SLOTS, ARENA_PLACE_SLOTS, CENTRAL_LAMP_SLOTS,
  FORMER_SIGN, FORMER_VAULT,
};
pub use stronghold_plan::StrongholdPlan;
pub use stronghold_role::StrongholdRole;
pub use site_lookup::SiteLookup;
pub use stronghold_site::StrongholdSite;

// End ships (R567).
pub use end_ship::EndShip;

// The great End ships and the site of their harbour (R600).
pub use great_ship::{pier_cells, GreatShip, HARBOUR_SHIP};
pub use great_ship_plan::ShipPlan;
pub use harbour::Harbour;
pub use ship_change::ShipChange;
pub use ship_change_kind::ShipChangeKind;

// The island of the dream (R616).
pub use aether_plan::AetherPlan;

// The harbour with its house, and the road to it (R604).
pub use harbour_plan::HarbourPlan;
pub use road_stone::RoadStone;
pub use ship_route::ShipRoute;

// The plans of the End that are worked out once (R720).
pub use end_plans::EndPlans;

// The town round the harbour (R642).
pub use harbour_town::HarbourTown;

// The stage of the dragon (R640, R643).
pub use stage_piece::{is_yard, StagePiece, YARD_FROM_CHUNK};
pub use stage_plan::StagePlan;
pub use tower_site::TowerSite;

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
