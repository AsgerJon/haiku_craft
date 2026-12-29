//! DragonSlot: what moves a point of the dragon beside its joints
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many kinds of shifts there are, with the one that moves nothing.
pub(crate) const SLOTS: usize = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What moves a point beside its joints: its shift is multiplied by a number
/// from 0 to 1 that the frame has for this kind (`DragonLook::shifts`).
/// The numbers are the places in that row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragonSlot {
  /// Nothing.
  Still = 0,
  /// The collar opens.
  Collar = 1,
  /// The quills of the nape stand up.
  Quills = 2,
  /// The corners of the mouth rise.
  Lips = 3,
  /// The ribs before the heart swing aside.
  Doors = 4,
  /// The heart beats.
  Beat = 5,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
