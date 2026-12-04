//! The player: movement physics, survival stats, air, falls,
//! experience, game modes, sleep, respawn, damage intake, melee,
//! item use, and block interaction rules.
//!
//! Contract: docs/architecture.md section 3.6.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod abilities;
mod active_effects;
mod body;
mod body_params;
mod damage_window;
mod effect_instance;
mod effect_pulse;
mod entity_target;
mod experience;
mod experience_error;
mod food_data;
mod food_pulse;
mod game_mode;
mod hurt_outcome;
mod interaction;
mod item_use_state;
mod main_hand;
mod melee_hit;
mod mining_state;
mod mining_tool;
mod perspective;
mod player;
mod player_codec;
mod player_event;
mod player_input;
mod player_tick_context;
mod pose;
mod respawn_outcome;
mod respawn_point;
mod sleep_refusal;
mod sleep_state;
mod travel_outcome;
mod withering;

pub use abilities::Abilities;
pub use active_effects::ActiveEffects;
pub use body::Body;
pub use body_params::BodyParams;
pub use damage_window::DamageWindow;
pub use effect_instance::EffectInstance;
pub use effect_pulse::EffectPulse;
pub use entity_target::EntityTarget;
pub use experience::Experience;
pub use experience_error::ExperienceError;
pub use food_data::FoodData;
pub use food_pulse::FoodPulse;
pub use game_mode::GameMode;
pub use hurt_outcome::HurtOutcome;
pub use item_use_state::ItemUseState;
pub use main_hand::MainHand;
pub use melee_hit::MeleeHit;
pub use mining_state::MiningState;
pub use perspective::Perspective;
pub use player::Player;
pub use player_event::PlayerEvent;
pub use player_input::PlayerInput;
pub use player_tick_context::PlayerTickContext;
pub use pose::Pose;
pub use respawn_outcome::RespawnOutcome;
pub use respawn_point::RespawnPoint;
pub use sleep_refusal::SleepRefusal;
pub use sleep_state::SleepState;
pub use travel_outcome::TravelOutcome;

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
