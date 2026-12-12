//! WorldSummary: a world list entry (Spec 12.2.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_player::GameMode;
use haiku_world::{Difficulty, GameRuleKey, GameRuleValue};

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
  /// When the world was created, in Unix milliseconds, or `None` for a
  /// world made before this was kept (R550).
  pub created_ms: Option<u64>,
  /// How long the world was played, in ticks: the game time, which only
  /// counts ticks of the open, unpaused world (R550).
  pub played_ticks: u64,
  /// The difficulty (R550).
  pub difficulty: Difficulty,
  /// The game rules that differ from their defaults (R550).
  pub changed_rules: Vec<(GameRuleKey, GameRuleValue)>,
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
