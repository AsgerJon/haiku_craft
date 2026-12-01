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
mod codec;
mod codec_error;
mod dimension_heights;
mod dimension_id;
mod dimension_type;
mod direction;
mod entity_id;
mod gradient_noise;
mod grid_units;
mod octave_noise;
mod rgb;
mod rng;
mod section_pos;
mod text_metrics;
mod time_units;
mod vec3;
mod version_info;
mod world_seed;

pub use aabb::Aabb;
pub use axis::Axis;
pub use bin_reader::BinReader;
pub use bin_writer::BinWriter;
pub use block_pos::BlockPos;
pub use chunk_pos::ChunkPos;
pub use codec::Codec;
pub use codec_error::CodecError;
pub use dimension_heights::DimensionHeights;
pub use dimension_id::DimensionId;
pub use dimension_type::DimensionType;
pub use direction::Direction;
pub use entity_id::EntityId;
pub use gradient_noise::GradientNoise;
pub use grid_units::{
  CHUNK_WIDTH, HORIZONTAL_LIMIT, SECTION_SIZE, SECTION_VOLUME,
};
pub use octave_noise::OctaveNoise;
pub use rgb::Rgb;
pub use rng::{hash_block, mix64, Rng};
pub use section_pos::SectionPos;
pub use text_metrics::{text_width, GLYPH_ADVANCE};
pub use time_units::{
  TICKS_PER_DAY, TICKS_PER_MINUTE, TICKS_PER_SECOND, TICK_MILLIS,
};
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
