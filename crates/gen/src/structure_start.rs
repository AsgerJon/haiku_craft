//! StructureStart: one placed structure, fixed before any block is written
//! (Spec 3.1.4, L1048).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos};

use crate::structure_type::StructureType;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A structure placed by the start stage (Spec 3.1.4, L1048).
///
/// The start is a pure function of the seed, the candidate chunk and the
/// raw ground, so every chunk that a footprint reaches derives the same
/// start and writes only its own columns (R351).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StructureStart<'a> {
  /// The type of the structure, with its rules.
  pub(crate) ty: &'a StructureType,
  /// The candidate chunk the structure grew from (Spec 3.1.2, L964).
  pub(crate) candidate: ChunkPos,
  /// The west, floor and north corner of the footprint, in blocks.
  pub(crate) origin: BlockPos,
  /// The seed that grows a planned footprint (R355), drawn from the
  /// candidate's stream. A fixed shape takes no seed, so it is 0.
  pub(crate) plan: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
