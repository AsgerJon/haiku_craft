//! Entities: the store, mob AI, spawning and despawning, drops,
//! experience orbs, item entities, primed TNT, falling blocks,
//! arrows, and lightning bolts.
//!
//! Contract: docs/architecture.md section 3.7.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

pub use arrow::Arrow;
pub use boat::{Boat, BOAT_CHEST_SLOTS, PADDLE_STEP};
pub use defender::Defender;
pub use defender_spec::DefenderSpec;
pub use ender_pearl::EnderPearl;
pub use entity::Entity;
pub use entity_event::EntityEvent;
pub use entity_kind::EntityKind;
pub use entity_store::EntityStore;
pub use entity_tick_timing::EntityTickTiming;
pub use equipment::Equipment;
pub use eye_flight::{EyeFlight, EyeStep};
pub use experience_orb::ExperienceOrb;
pub use falling_block::FallingBlock;
pub use item_entity::ItemEntity;
pub use lightning_bolt::LightningBolt;
pub use mob::Mob;
pub use mob_brain::MobBrain;
pub use mob_tick_context::MobTickContext;
pub use natural_spawner::NaturalSpawner;
pub use no_spawn_zones::NoSpawnZones;
pub use primed_tnt::PrimedTnt;
pub use spawn_reason::SpawnReason;
pub use summon_error::SummonError;
pub use thrown::Thrown;
pub use vex_flight::VexFlight;
pub use effect_cloud::EffectCloud;
pub use villager::held_places::HeldPlaces;
pub use villager::opinion::Opinion;
pub use villager::opinion_kind::OpinionKind;
pub use villager::wanted_site::WantedSite;
pub use villager::Villager;

mod arrow;
mod boat;
mod defender;
mod defender_spec;
mod ender_pearl;
mod entity;
mod entity_event;
mod entity_kind;
mod entity_store;
mod entity_tick_timing;
mod equipment;
mod eye_flight;
mod experience_orb;
mod falling_block;
mod item_entity;
mod kill_context;
mod knockback;
mod lightning_bolt;
mod mob;
mod mob_brain;
mod mob_tick_context;
mod natural_spawner;
mod no_spawn_zones;
mod primed_tnt;
mod projectile;
mod spawn_reason;
mod summon_error;
mod thrown;
mod vex_flight;
mod nether_pass;
mod coats;
mod effect_cloud;
mod claim_holder;
mod claims;
mod villager;
mod aim;
mod errand;
mod goal;
mod nav_block;
mod nav_table;
mod nav_view;
mod purpose;
mod reach;
mod route;
mod route_search;
mod route_step;
mod search_desk;
mod stand;
mod step_rules;
mod stride;
mod walk;
mod walk_state;
mod field_work;
mod hero_gift;
mod blow;
mod census;
mod prey;
mod seen;
mod golem_call;
mod applicant;
mod drop_rule;
mod finding;
mod nav_traits;
mod step_kind;
mod bed_swap;
mod crowd;
mod door_watch;
mod draft;
mod halt;
mod progress;
mod quest;
mod reservation;
mod trap_answer;
mod trap_memory;
mod walk_scene;
mod way;
mod yielding;
mod frontier;
mod refuge;
mod room;
mod shelters;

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
