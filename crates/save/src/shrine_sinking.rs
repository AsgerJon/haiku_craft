//! ShrineSinking: the sinking of a shrine as a save keeps it (stronghold
//! design 13.2, R549).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sinking of the shrine of one stronghold that was under way when
/// the world was saved (design 13.2; R549).
///
/// The start is a game time. The level keeps the game time too, and it
/// does not move while the world is closed, so after a load the sinking
/// is as far as it was at the save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShrineSinking {
  /// The site index of the stronghold, 0 to 127.
  pub site: u32,
  /// The game time the sinking began at.
  pub start: u64,
  /// Whether the `stronghold reveal` command began it, so that no lack
  /// of the credit stops it.
  pub forced: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
