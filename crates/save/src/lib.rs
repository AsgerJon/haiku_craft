//! Save directory layout, region files, level data, player data, and
//! opaque entity blobs supplied by the game (Spec 11.5).
//!
//! Contract: docs/architecture.md section 3.8.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod atomic_write;
mod chunk_load;
mod chunk_record;
mod file_header;
mod level_data;
mod loaded_chunk;
mod record_change;
mod region_file;
mod region_pos;
mod save_error;
mod save_layout;
mod session_lock;
mod shrine_sinking;
mod stronghold_entry;
mod stronghold_record;
mod version_check;
mod version_entry;
mod world_save;
mod world_summary;

pub use chunk_load::ChunkLoad;
pub use chunk_record::ChunkRecord;
pub use file_header::FileHeader;
pub use level_data::LevelData;
pub use loaded_chunk::LoadedChunk;
pub use record_change::RecordChange;
pub use region_pos::RegionPos;
pub use save_error::SaveError;
pub use save_layout::SaveLayout;
pub use shrine_sinking::ShrineSinking;
pub use stronghold_entry::{
  StrongholdEntry, STRONGHOLD_ARENAS, STRONGHOLD_CHESTS, STRONGHOLD_LEVELS,
  STRONGHOLD_PLACES,
};
pub use stronghold_record::{StrongholdRecord, STRONGHOLD_SITES};
pub use version_check::VersionCheck;
pub use version_entry::VersionEntry;
pub use world_save::WorldSave;
pub use world_summary::WorldSummary;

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
