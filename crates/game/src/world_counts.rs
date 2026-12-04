//! WorldCounts: the render counts of one drawn world, as the lag log
//! takes them (stage 13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The render counts of one drawn world (stage 13).
///
/// The app copies them from the render crate's counts, so this crate
/// does not name the render crate. The lag log adds the counts of every
/// drawn world in a span, and keeps `meshes_held` as the last one seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldCounts {
  /// The draw calls of the section layers and the batches.
  pub draws: u32,
  /// The chunk section meshes drawn.
  pub sections: u32,
  /// The meshed chunk sections outside the view frustum.
  pub culled: u32,
  /// The chunk section meshes cached when the world was drawn.
  pub meshes_held: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
