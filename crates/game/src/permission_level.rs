//! PermissionLevel: levels 0 to 4 (11.4.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A command permission level, 0 to 4 (Spec 11.4.1 (L5209)).
///
/// The levels are ordered, so a sender may run a command when their
/// level is at least the level the command needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PermissionLevel {
  /// Level 0, everyone (Spec 11.4.1 (L5209)).
  All,
  /// Level 1, moderators; no v1 command needs exactly this level.
  Moderator,
  /// Level 2, gamemasters (Spec 11.4.1 (L5211)).
  GameMaster,
  /// Level 3, admins (Spec 11.4.1 (L5212)).
  Admin,
  /// Level 4, owners (Spec 11.4.1 (L5213)).
  Owner,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PermissionLevel {
  /// The level a single-player sender has (Spec 11.4.2 (L5224), R15).
  ///
  /// With the "Allow Commands" flag on, that is level 2; with it off, 0.
  pub fn granted(commands_allowed: bool) -> PermissionLevel {
    if commands_allowed {
      PermissionLevel::GameMaster
    } else {
      PermissionLevel::All
    }
  }

  /// The numeric level, 0 to 4 (Spec 11.4.1 (L5209)).
  pub fn level(self) -> u8 {
    match self {
      PermissionLevel::All => 0,
      PermissionLevel::Moderator => 1,
      PermissionLevel::GameMaster => 2,
      PermissionLevel::Admin => 3,
      PermissionLevel::Owner => 4,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::PermissionLevel;

  #[test]
  fn spec_11_4_1_levels_run_from_0_to_4() {
    assert_eq!(PermissionLevel::All.level(), 0);
    assert_eq!(PermissionLevel::Moderator.level(), 1);
    assert_eq!(PermissionLevel::GameMaster.level(), 2);
    assert_eq!(PermissionLevel::Admin.level(), 3);
    assert_eq!(PermissionLevel::Owner.level(), 4);
  }

  #[test]
  fn spec_11_4_2_cheats_grant_level_2() {
    assert_eq!(PermissionLevel::granted(true), PermissionLevel::GameMaster);
    assert_eq!(PermissionLevel::granted(false), PermissionLevel::All);
  }

  #[test]
  fn levels_order_by_number() {
    assert!(PermissionLevel::All < PermissionLevel::GameMaster);
    assert!(PermissionLevel::Owner > PermissionLevel::Admin);
  }
}
