//! WorldSummary: a world list entry (Spec 12.2.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_player::GameMode;

use crate::version_check::VersionCheck;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One world in the Select World list (L5442).
///
/// Derives `Clone, Debug, PartialEq, Eq`: it holds owned strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSummary {
  /// The world's folder name inside the saves root.
  pub folder: String,
  /// The world name from the level settings.
  pub name: String,
  /// When the world was last played, in Unix milliseconds.
  pub last_played_ms: u64,
  /// The default game mode, shown in the list.
  pub game_mode: GameMode,
  /// Whether commands are allowed, shown as the "Cheats" tag.
  pub commands_allowed: bool,
  /// How the save's version compares with this build.
  pub version: VersionCheck,
  /// Whether another running game holds the world's session lock.
  pub locked: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
