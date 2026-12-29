//! TowerFall: how far the stones of a tower of the stage have followed the
//! story of the dragon (docs/dragon_design.md, 7.3; R644).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::{BlockPos, ChunkPos, TowerLook};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The work on the loaded stones of one tower, and its top while it falls.
/// Runtime only: a chunk that comes from the files is brought into agreement
/// with the record before anybody sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TowerFall {
  /// The look of the record that the stones have, or that the work in `left`
  /// brings them to.
  pub(crate) look: TowerLook,
  /// The ticks since its top was lifted, until the copy has fallen. The true
  /// stones go a moment after it.
  pub(crate) top: Option<u32>,
  /// Whether there is a copy of the top in the yard.
  pub(crate) copied: bool,
  /// The cells that are still to change, the next one last: where, what was
  /// there, and what comes there.
  pub(crate) left: Vec<(BlockPos, BlockStateId, BlockStateId)>,
  /// The chunks that `left` is about.
  pub(crate) chunks: Vec<ChunkPos>,
  /// The stones that wait until he is out of their cells, as in `left`.
  pub(crate) waits: Vec<(BlockPos, BlockStateId, BlockStateId)>,
  /// The ticks since its crystal has rung, while it swings by it.
  pub(crate) rung: Option<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
