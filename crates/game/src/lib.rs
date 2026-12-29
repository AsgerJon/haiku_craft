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

pub use bar_trial::BarTrial;
pub use card_size::CardSize;
pub use chat_row::ChatRow;
pub use command_error::CommandError;
pub use command_output::CommandOutput;
pub use clipboard::{Clipboard, MemoryClipboard};
pub use create_world_options::CreateWorldOptions;
pub use debug_option::DebugOption;
pub use debug_options::DebugOptions;
pub use defender_unit::DefenderUnit;
pub use dragon_op::DragonOp;
pub use dream_op::DreamOp;
pub use fight::Fight;
pub use fight_table::{FightTable, Waves};
pub use game::Game;
pub use game_config::GameConfig;
pub use game_error::GameError;
pub use input_event::InputEvent;
pub use key::Key;
pub use key_bindings::KeyBindings;
pub use land_maps::read_land;
pub use lore_text::LoreText;
pub use mood_name::MoodName;
pub use permission_level::PermissionLevel;
pub use point_state::PointState;
pub use portal_link::PortalLink;
pub use pose_name::PoseName;
pub use reveal_run::{RevealRun, SINK_TICKS};
pub use reward_tier::RewardTier;
pub use score_scene::ScoreScene;
pub use session::{Session, MOB_SPAWN_CHUNK_RADIUS, SIMULATION_DISTANCE};
pub use ship_op::ShipOp;
pub use stronghold_op::StrongholdOp;
pub use stronghold_cells::StrongholdCells;
pub use stronghold_place::StrongholdPlace;
pub use stronghold_sync::StrongholdSync;
pub use stronghold_watch::StrongholdWatch;
pub use settings::{
  Settings, DEFAULT_RESOURCE_PACKS, MAX_FOV, MAX_RENDER_DISTANCE, MIN_FOV,
  MIN_RENDER_DISTANCE,
};
pub use target_readout::TargetReadout;
pub use text_edit::{Modifiers, TextEdit};
pub use tower_deed::TowerDeed;
pub use ui_frame::UiFrame;
pub use ui_prim::UiPrim;
pub use ui_rect::UiRect;
pub use vault_table::VaultTable;
pub use wake_at::WakeAt;
pub use wake_point::WakePoint;
pub use world_counts::WorldCounts;
pub use world_picture::write_world_picture;

mod action;
mod arrival;
mod bar_trial;
mod before_his_eyes;
mod card_size;
mod chat;
mod chat_file;
mod chat_line;
mod chat_place;
mod chat_row;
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
mod departure;
mod dragon_op;
mod dream_op;
mod dream_trip;
mod drowsiness;
mod enchant_op;
mod fight;
mod fight_table;
mod fixed_stock;
mod fleet;
mod footsteps;
mod game;
mod game_config;
mod game_error;
mod gate_mind;
mod gate_motion;
mod hopper;
mod input_event;
mod key;
mod key_bindings;
mod kill_target;
mod land_job;
mod land_lanes;
mod land_maps;
mod land_order;
mod land_queue;
mod land_work;
mod lore_text;
mod mood_name;
mod near_ship;
mod new_land;
mod perf_counter;
mod perf_counters;
mod perf_counts;
mod perf_interval;
mod perf_log;
mod perf_phase;
mod permission_level;
mod point_state;
mod portal_link;
mod portal_timer;
mod pose_name;
mod reveal_run;
mod reward_tier;
mod save_run;
mod score_scene;
mod screen;
mod screen_layout;
mod session;
mod settings;
mod ship_op;
mod ship_look;
mod skyfall;
mod sound_input;
mod stone_agree;
mod stage_throw;
mod stronghold_cells;
mod stronghold_op;
mod stronghold_place;
mod stronghold_sync;
mod stronghold_watch;
mod tally_gate;
mod tally_motion;
mod tally_news;
mod tally_told;
mod tally_voice;
mod target_readout;
mod text_edit;
mod thrown;
mod tick_stats;
mod time_query;
mod totem_op;
mod totem_stage;
mod tower_deed;
mod town_lot;
mod tower_fall;
mod triggered;
mod ui_frame;
mod ui_prim;
mod ui_rect;
mod use_edge;
mod use_sample;
mod use_trace;
mod vault_table;
mod wake_at;
mod wake_card;
mod wake_field;
mod wake_input;
mod wake_point;
mod wake_view;
mod wing_gate;
mod world_counts;
mod world_info;
mod world_picture;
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
