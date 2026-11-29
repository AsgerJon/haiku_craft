//! Chunks, sections, block access, light, fluids, gravity blocks,
//! fire, random and scheduled ticks, clock, weather, game rules, and
//! explosion block effects.
//!
//! Contract: docs/architecture.md section 3.3. Every public item is
//! re-exported here, so downstream crates import from the root only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod block_hit;
mod block_updates;
mod break_context;
mod broken_block;
mod chest_loot;
mod chunk;
mod chunk_region;
mod chunk_status;
mod clock;
mod collision;
mod difficulty;
mod explosion;
mod explosion_interaction;
mod explosion_outcome;
mod explosion_plan;
mod fire_spread;
mod fluid_flow;
mod fluid_mode;
mod game_rule_error;
mod game_rule_key;
mod game_rule_value;
mod game_rules;
mod gravity_blocks;
mod heightmap;
mod heightmap_kind;
mod light_engine;
mod light_layer;
mod moon_phase;
mod move_result;
mod nibble_array;
mod place_context;
mod place_error;
mod random_ticks;
mod scheduled_tick;
mod section;
mod set_block_flags;
mod tick_queue;
mod time_marker;
mod weather;
mod weather_effects;
mod weather_kind;
mod world;
mod world_error;
mod world_event;

pub use block_hit::BlockHit;
pub use break_context::BreakContext;
pub use broken_block::BrokenBlock;
pub use chest_loot::ChestLoot;
pub use chunk::Chunk;
pub use chunk_region::ChunkRegion;
pub use chunk_status::ChunkStatus;
pub use clock::Clock;
pub use difficulty::Difficulty;
pub use explosion::Explosion;
pub use explosion_interaction::ExplosionInteraction;
pub use explosion_outcome::ExplosionOutcome;
pub use explosion_plan::ExplosionPlan;
pub use fluid_mode::FluidMode;
pub use game_rule_error::GameRuleError;
pub use game_rule_key::GameRuleKey;
pub use game_rule_value::GameRuleValue;
pub use game_rules::GameRules;
pub use heightmap_kind::HeightmapKind;
pub use light_layer::LightLayer;
pub use moon_phase::MoonPhase;
pub use move_result::MoveResult;
pub use nibble_array::NibbleArray;
pub use place_context::PlaceContext;
pub use place_error::PlaceError;
pub use scheduled_tick::ScheduledTick;
pub use section::Section;
pub use set_block_flags::SetBlockFlags;
pub use time_marker::TimeMarker;
pub use weather::Weather;
pub use weather_kind::WeatherKind;
pub use world::World;
pub use world_error::WorldError;
pub use world_event::WorldEvent;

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
