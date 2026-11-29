//! Overworld generation: noise, biome selection, terrain shaping,
//! surface rules, ores, caves, vegetation, and feature order.
//!
//! Contract: docs/architecture.md section 3.4.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod aquifer;
mod biome_source;
mod climate_sample;
mod feature;
mod feature_step;
mod generator;
mod height_distribution;
mod igloo;
mod large_vein;
mod noise_router;
mod ore_feature;
mod ore_host;
mod plant_patch;
mod structure_set;
mod surface_builder;
mod terrain_shaper;
mod tree_kind;
mod tree_target;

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
