//! GameMode: survival to spectator (Spec 9.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::abilities::Abilities;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the four game modes (Spec 9.10 (L4164)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameMode {
  /// Health, hunger, and every rule apply (L4174).
  Survival,
  /// Unlimited resources, free flying, instant breaking (L4175).
  Creative,
  /// Survival rules, with blocks protected from building (L4176).
  Adventure,
  /// Look but do not touch; flies through blocks (L4177).
  Spectator,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GameMode {
  /// The internal number of this mode, 0 to 3 (L4164).
  pub fn id(self) -> u8 {
    match self {
      GameMode::Survival => 0,
      GameMode::Creative => 1,
      GameMode::Adventure => 2,
      GameMode::Spectator => 3,
    }
  }

  /// The mode with internal number `id`, or `None` above 3.
  pub fn from_id(id: u8) -> Option<GameMode> {
    match id {
      0 => Some(GameMode::Survival),
      1 => Some(GameMode::Creative),
      2 => Some(GameMode::Adventure),
      3 => Some(GameMode::Spectator),
      _ => None,
    }
  }

  /// The lowercase name the game mode command uses.
  pub fn name(self) -> &'static str {
    match self {
      GameMode::Survival => "survival",
      GameMode::Creative => "creative",
      GameMode::Adventure => "adventure",
      GameMode::Spectator => "spectator",
    }
  }

  /// The mode whose lowercase name is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<GameMode> {
    match n {
      "survival" => Some(GameMode::Survival),
      "creative" => Some(GameMode::Creative),
      "adventure" => Some(GameMode::Adventure),
      "spectator" => Some(GameMode::Spectator),
      _ => None,
    }
  }

  /// The permissions this mode grants (the table of Spec 9.10, L4166).
  ///
  /// Spectators start flying (L4168); no mode starts with flight on
  /// except spectators, so the other modes begin on the ground.
  pub fn abilities(self) -> Abilities {
    match self {
      GameMode::Survival => Abilities {
        may_fly: false,
        flying: false,
        instabuild: false,
        invulnerable: false,
        may_build: true,
        infinite_materials: false,
      },
      GameMode::Creative => Abilities {
        may_fly: true,
        flying: false,
        instabuild: true,
        invulnerable: true,
        may_build: true,
        infinite_materials: true,
      },
      GameMode::Adventure => Abilities {
        may_fly: false,
        flying: false,
        instabuild: false,
        invulnerable: false,
        may_build: false,
        infinite_materials: false,
      },
      GameMode::Spectator => Abilities {
        may_fly: true,
        flying: true,
        instabuild: false,
        invulnerable: true,
        may_build: false,
        infinite_materials: false,
      },
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::GameMode;

  #[test]
  fn spec_9_10_ids_run_from_0_to_3() {
    assert_eq!(GameMode::Survival.id(), 0);
    assert_eq!(GameMode::Creative.id(), 1);
    assert_eq!(GameMode::Adventure.id(), 2);
    assert_eq!(GameMode::Spectator.id(), 3);
    assert_eq!(GameMode::from_id(4), None);
  }

  #[test]
  fn names_round_trip() {
    let all = [
      GameMode::Survival,
      GameMode::Creative,
      GameMode::Adventure,
      GameMode::Spectator,
    ];
    for mode in all {
      assert_eq!(GameMode::from_name(mode.name()), Some(mode));
      assert_eq!(GameMode::from_id(mode.id()), Some(mode));
    }
    assert_eq!(GameMode::from_name("Creative"), None);
  }

  #[test]
  fn spec_9_10_table_rows() {
    let creative = GameMode::Creative.abilities();
    assert!(creative.may_fly && creative.instabuild);
    assert!(creative.invulnerable && creative.infinite_materials);
    let adventure = GameMode::Adventure.abilities();
    assert!(!adventure.may_build && !adventure.may_fly);
    let spectator = GameMode::Spectator.abilities();
    assert!(spectator.flying && spectator.invulnerable);
    assert!(!spectator.may_build);
    let survival = GameMode::Survival.abilities();
    assert!(survival.may_build && !survival.invulnerable);
  }
}
