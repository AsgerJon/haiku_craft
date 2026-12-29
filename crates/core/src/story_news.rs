//! StoryNews: what has just happened in the story of the dragon
//! (docs/dragon_design.md, 14.1; R640, R702).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::DragonAct;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Something that the record tells once, in the tick in which it is so. The
/// numbers are those of the towers, 0 to 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryNews {
  /// An act begins, with its clock at 0.
  Begins(DragonAct),
  /// The crystal of this tower strikes the floor.
  Lands(u8),
  /// The wave of its crystal comes out of the well of this tower (R702).
  Surges(u8),
  /// The crystal of this tower blows up.
  Blast(u8),
  /// Nothing is left of this tower.
  Down(u8),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
