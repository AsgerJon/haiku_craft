//! RangeSection: one section of a finished chunk inside the render
//! distance, as a frame reads it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::SectionPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One section of a `Full` chunk inside the render distance, with the
/// facts of it that a frame needs (lag stage 25).
///
/// The frame reads these once from the chunk it already holds, so the
/// mesh bookkeeping does not look the section up in the world again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RangeSection {
  /// Where the section is.
  pub(crate) pos: SectionPos,
  /// The section's change counter when the frame began.
  pub(crate) revision: u32,
  /// Whether the section holds only air, so that its mesh is empty.
  pub(crate) empty: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
