//! Feature: one placeable decoration of a feature step (Spec 2.12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::ChunkRegion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A decoration that writes blocks into the centre chunk of a region.
///
/// Every feature draws its choices from `Rng::for_chunk` with a salt of
/// its own, so its output does not depend on generation order or thread
/// (architecture section 4.9).
pub(crate) trait Feature {
  /// Writes this feature into the centre chunk of `region` for `seed`.
  ///
  /// Writes go through `ChunkRegion::set_block`, and every position the
  /// region does not contain is skipped, so a feature never writes
  /// outside the region.
  fn place(&self, region: &mut ChunkRegion, seed: i64);
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
