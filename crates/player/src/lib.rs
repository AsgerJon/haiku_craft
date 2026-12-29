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
mod armor_wear;
mod bed_view;
mod bedside;
mod body;
mod body_params;
mod bow_shot;
mod damage_window;
mod effect_instance;
mod effect_pulse;
mod entity_target;
mod experience;
mod experience_error;
mod food_data;
mod food_pulse;
mod game_mode;
mod glide;
mod guard;
mod guard_cue;
mod home;
mod homes;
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
mod respawn_anchor;
mod respawn_kind;
mod respawn_outcome;
mod respawn_point;
mod riding;
mod ritual;
mod ritual_step;
mod sign_work;
mod sleep_refusal;
mod sleep_state;
mod sweep_arc;
mod totem;
mod travel_outcome;
mod view_ease;
mod withering;
mod potion_use;

pub use abilities::Abilities;
pub use active_effects::ActiveEffects;
pub use bed_view::{BedView, LYING_EYE, PILLOW};
pub use body::Body;
pub use body_params::BodyParams;
pub use bow_shot::{BowShot, FULL_DRAW_TICKS};
pub use damage_window::DamageWindow;
pub use effect_instance::EffectInstance;
pub use effect_pulse::EffectPulse;
pub use entity_target::EntityTarget;
pub use experience::Experience;
pub use experience_error::ExperienceError;
pub use food_data::FoodData;
pub use food_pulse::FoodPulse;
pub use game_mode::GameMode;
pub use guard::Guard;
pub use guard_cue::GuardCue;
pub use home::Home;
pub use homes::Homes;
pub use hurt_outcome::HurtOutcome;
pub use item_use_state::ItemUseState;
pub use main_hand::MainHand;
pub use melee_hit::MeleeHit;
pub use mining_state::MiningState;
pub use perspective::Perspective;
pub use player::{
  waking_spot, world_spawn_spot, Player, PEARL_LAUNCH_SPEED,
};
pub use player_event::PlayerEvent;
pub use player_input::PlayerInput;
pub use player_tick_context::PlayerTickContext;
pub use pose::Pose;
pub use respawn_kind::RespawnKind;
pub use respawn_outcome::RespawnOutcome;
pub use respawn_point::RespawnPoint;
pub use riding::{BOAT_HEIGHT, BOAT_WIDTH, RIDER_DROP};
pub use ritual::{
  advance_ritual, complete_ritual, pedestal_item, pedestal_kind_at,
  ritual_near, ritual_progress_at, running_keystones,
  start_ritual_after_set,
};
pub use ritual_step::RitualStep;
pub use sign_work::SignWork;
pub use sleep_refusal::SleepRefusal;
pub use sleep_state::SleepState;
pub use sweep_arc::SweepArc;
pub use totem::{
  PackId, TotemAnimation, TotemCue, TotemEasing, TotemFault, TotemFlight,
  TotemFrames, TotemKeyframe, TotemLibrary, TotemMotion, TotemPlay,
  TotemPose, TotemSource, TotemTrack, TotemView,
};
pub use travel_outcome::TravelOutcome;
pub use view_ease::ViewEase;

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
