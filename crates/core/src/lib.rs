//! Math, ids, dimension data, randomness, tick units, and the binary
//! codec shared by every Haiku Craft crate.
//!
//! Contract: docs/architecture.md section 3.1. Every public item is
//! re-exported here, so downstream crates import from the root only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod aabb;
mod axis;
mod bin_reader;
mod bin_writer;
mod block_pos;
mod chunk_pos;
mod chunk_rect;
mod codec;
mod codec_error;
mod dimension_heights;
mod dimension_id;
mod dimension_type;
mod direction;
mod docks;
mod dragon_act;
mod dragon_record;
mod drift;
mod end_gate;
mod entity_id;
mod gate_sight;
mod gradient_noise;
mod grid_units;
mod octave_noise;
mod placement;
mod pos_hasher;
mod rgb;
mod ring_noise;
mod rng;
mod section_pos;
mod segment_gap;
mod ship_sight;
mod stone_patch;
mod story_news;
mod story_tick;
mod tally_light;
mod tally_move;
mod tally_sight;
mod tally_track;
mod text_metrics;
mod time_units;
mod tower;
mod tower_look;
mod tower_stage;
mod town_record;
mod turn;
mod vec3;
mod version_info;
mod world_seed;

pub use aabb::Aabb;
pub use axis::Axis;
pub use bin_reader::BinReader;
pub use bin_writer::BinWriter;
pub use block_pos::BlockPos;
pub use chunk_pos::ChunkPos;
pub use chunk_rect::ChunkRect;
pub use codec::Codec;
pub use codec_error::CodecError;
pub use dimension_heights::DimensionHeights;
pub use dimension_id::DimensionId;
pub use dimension_type::DimensionType;
pub use direction::Direction;
pub use docks::{in_docks, DOCKS_FROM, DOCKS_FROM_CHUNK, DOCKS_SHIFT};
pub use dragon_act::DragonAct;
pub use dragon_record::DragonRecord;
pub use drift::Drift;
pub use end_gate::EndGate;
pub use entity_id::EntityId;
pub use gate_sight::{
  gate_cells, gate_gap, gate_parted, GateSight, GATE_HEART, GATE_LEAD,
  GATE_LIGHT_TICKS, GATE_LINGER, GATE_NEAR, GATE_SIDE, GATE_TICKS,
};
pub use gradient_noise::GradientNoise;
pub use grid_units::{
  CHUNK_WIDTH, HORIZONTAL_LIMIT, SECTION_SIZE, SECTION_VOLUME,
};
pub use octave_noise::OctaveNoise;
pub use placement::Placement;
pub use pos_hasher::{PosHasher, PosMap, PosSet};
pub use rgb::Rgb;
pub use ring_noise::RingNoise;
pub use rng::{hash_block, mix64, Rng};
pub use section_pos::SectionPos;
pub use segment_gap::segment_gap;
pub use ship_sight::ShipSight;
pub use stone_patch::StonePatch;
pub use story_news::StoryNews;
pub use story_tick::StoryTick;
pub use tally_light::TallyLight;
pub use tally_move::TallyMove;
pub use tally_sight::{
  tally_cells, tally_of, TallySight, TALLY_AFTER, TALLY_COUNT_STEP,
  TALLY_FAR, TALLY_FLASH, TALLY_FLOOR, TALLY_FREE, TALLY_HALO,
  TALLY_HALO_INK, TALLY_HALO_RED, TALLY_HALO_REST, TALLY_HALO_WAVE,
  TALLY_HEART, TALLY_HEIGHT, TALLY_HIGH, TALLY_LEAD, TALLY_LEVEL,
  TALLY_LEVELS, TALLY_LINGER, TALLY_MEET, TALLY_NEAR, TALLY_PICTURE_TICKS,
  TALLY_SAYS, TALLY_SKIRT, TALLY_WHOLE, TALLY_WIDE,
};
pub use tally_track::{tally_ticks, tally_track, TallyTrack};
pub use text_metrics::{text_width, GLYPH_ADVANCE};
pub use time_units::{
  TICKS_PER_DAY, TICKS_PER_MINUTE, TICKS_PER_SECOND, TICK_MILLIS,
};
pub use tower::Tower;
pub use tower_look::TowerLook;
pub use tower_stage::TowerStage;
pub use town_record::TownRecord;
pub use turn::Turn;
pub use vec3::Vec3;
pub use version_info::VersionInfo;
pub use world_seed::WorldSeed;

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
