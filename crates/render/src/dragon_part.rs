//! DragonPart: the draw that a triangle of the dragon belongs to
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many parts there are.
pub(crate) const PARTS: usize = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The parts of the list of triangles, in the order in which they lie there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragonPart {
  /// What is solid, with depth. It is always drawn.
  Solid = 0,
  /// The loose scales: solid too, and only there with the night.
  Flakes = 1,
  /// Bones and heart, which shine through her in phase two.
  Inner = 2,
  /// The curtains of light of phase two.
  Veils = 3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
