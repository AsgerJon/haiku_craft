//! Game state, tick orchestration, commands, UI screen models,
//! settings, and key bindings.
//!
//! Contract: docs/architecture.md section 3.10.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// Keeps each declared dependency linked until a real import of
// it lands; delete a line once the crate imports from that
// dependency (docs/architecture.md, Risks R33).
use haiku_content as _;
use haiku_core as _;
use haiku_gen as _;
use haiku_items as _;
use haiku_mobs as _;
use haiku_player as _;
use haiku_save as _;
use haiku_world as _;

pub use command_error::CommandError;
pub use command_output::CommandOutput;
pub use clipboard::{Clipboard, MemoryClipboard};
pub use create_world_options::CreateWorldOptions;
pub use game::Game;
pub use game_config::GameConfig;
pub use game_error::GameError;
pub use input_event::InputEvent;
pub use key::Key;
pub use key_bindings::KeyBindings;
pub use permission_level::PermissionLevel;
pub use session::{Session, MOB_SPAWN_CHUNK_RADIUS, SIMULATION_DISTANCE};
pub use settings::{
  Settings, DEFAULT_RESOURCE_PACKS, MAX_RENDER_DISTANCE,
  MIN_RENDER_DISTANCE,
};
pub use text_edit::{Modifiers, TextEdit};
pub use ui_frame::UiFrame;
pub use ui_prim::UiPrim;
pub use ui_rect::UiRect;
pub use world_counts::WorldCounts;

mod action;
mod arrival;
mod chat;
mod chat_line;
mod chunk_budget;
mod chunk_loader;
mod clipboard;
mod command;
mod command_error;
mod command_output;
mod container_drag;
mod container_input;
mod container_readings;
mod coord_arg;
mod create_world_options;
mod debug_overlay;
mod footsteps;
mod game;
mod game_config;
mod game_error;
mod hopper;
mod input_event;
mod key;
mod key_bindings;
mod kill_target;
mod perf_counter;
mod perf_counters;
mod perf_counts;
mod perf_interval;
mod perf_log;
mod perf_phase;
mod permission_level;
mod portal_timer;
mod screen;
mod screen_layout;
mod session;
mod settings;
mod text_edit;
mod tick_stats;
mod time_query;
mod triggered;
mod ui_frame;
mod ui_prim;
mod ui_rect;
mod use_edge;
mod use_sample;
mod use_trace;
mod world_counts;
mod xp_op;
mod xp_unit;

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
