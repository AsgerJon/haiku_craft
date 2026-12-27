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
pub use debug_option::DebugOption;
pub use debug_options::DebugOptions;
pub use defender_unit::DefenderUnit;
pub use fight::Fight;
pub use fight_strength::FightStrength;
pub use fight_table::FightTable;
pub use game::Game;
pub use game_config::GameConfig;
pub use game_error::GameError;
pub use input_event::InputEvent;
pub use key::Key;
pub use key_bindings::KeyBindings;
pub use lore_text::LoreText;
pub use permission_level::PermissionLevel;
pub use portal_link::PortalLink;
pub use reveal_run::{RevealRun, SINK_TICKS};
pub use reward_tier::RewardTier;
pub use session::{Session, MOB_SPAWN_CHUNK_RADIUS, SIMULATION_DISTANCE};
pub use stronghold_op::StrongholdOp;
pub use stronghold_cells::StrongholdCells;
pub use stronghold_place::StrongholdPlace;
pub use stronghold_sync::StrongholdSync;
pub use stronghold_watch::StrongholdWatch;
pub use settings::{
  Settings, DEFAULT_RESOURCE_PACKS, MAX_RENDER_DISTANCE,
  MIN_RENDER_DISTANCE,
};
pub use target_readout::TargetReadout;
pub use text_edit::{Modifiers, TextEdit};
pub use ui_frame::UiFrame;
pub use ui_prim::UiPrim;
pub use ui_rect::UiRect;
pub use vault_table::{VaultTable, REWARD_LEVELS};
pub use wave_plan::WavePlan;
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
mod debug_option;
mod debug_options;
mod debug_overlay;
mod defender_unit;
mod fight;
mod fight_strength;
mod fight_table;
mod footsteps;
mod game;
mod game_config;
mod game_error;
mod hopper;
mod input_event;
mod key;
mod key_bindings;
mod kill_target;
mod lore_text;
mod perf_counter;
mod perf_counters;
mod perf_counts;
mod perf_interval;
mod perf_log;
mod perf_phase;
mod permission_level;
mod portal_link;
mod portal_timer;
mod reveal_run;
mod reward_tier;
mod screen;
mod screen_layout;
mod session;
mod settings;
mod stronghold_cells;
mod stronghold_op;
mod stronghold_place;
mod stronghold_sync;
mod stronghold_watch;
mod target_readout;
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
mod vault_table;
mod wave_plan;
mod world_counts;
mod world_info;
mod xp_op;
mod xp_unit;
mod creative_input;
mod creative_list;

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
