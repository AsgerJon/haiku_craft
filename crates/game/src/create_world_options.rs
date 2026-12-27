//! CreateWorldOptions: the inputs of the create world screen.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::WorldSeed;
use haiku_player::GameMode;
use haiku_world::Difficulty;

use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The world name the creation screen starts with (L342).
const DEFAULT_NAME: &str = "New World";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The options chosen on the create world screen (Spec 1.10.1, 12.2.4).
///
/// Hardcore is absent: it is DEFER (Spec 9.9.4, coverage row 9.9.4).
#[derive(Clone, Debug, PartialEq)]
pub struct CreateWorldOptions {
  /// The world name (L342, L5452).
  pub name: String,
  /// The seed text. Blank means a random seed (L350, L5453).
  pub seed_text: String,
  /// The game mode (L343, L5452).
  pub game_mode: GameMode,
  /// The difficulty (L344, L5452).
  pub difficulty: Difficulty,
  /// Allow Commands (L345, L5452).
  pub commands_allowed: bool,
  /// Whether the player has turned Allow Commands himself. Until then it
  /// has the default of the game mode (L345, R572).
  pub commands_chosen: bool,
  /// The save folder name. `None` picks a unique folder from the name
  /// (L342). `Some` names exactly this folder, which must be absent or
  /// empty (headless creation).
  pub folder: Option<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CreateWorldOptions {
  /// The options the creation screen starts with.
  ///
  /// Survival, Normal difficulty, and commands off (L343, L344, L345).
  pub fn defaults() -> CreateWorldOptions {
    CreateWorldOptions {
      name: DEFAULT_NAME.to_string(),
      seed_text: String::new(),
      game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      commands_allowed: false,
      commands_chosen: false,
      folder: None,
    }
  }

  /// Chooses the game mode. Allow Commands gets the default of the mode,
  /// on for Creative and off for Survival, unless the player has turned it
  /// himself (L343, L345; R15, R572).
  ///
  /// APPROX: the documents give no default for Adventure and Spectator,
  /// which are off here.
  pub fn choose_mode(&mut self, mode: GameMode) {
    self.game_mode = mode;
    if !self.commands_chosen {
      self.commands_allowed = mode == GameMode::Creative;
    }
  }

  /// Turns Allow Commands on or off as the player asks. A later choice of
  /// the game mode leaves it so (R572).
  pub fn toggle_commands(&mut self) {
    self.commands_allowed = !self.commands_allowed;
    self.commands_chosen = true;
  }

  /// The world seed: the seed text, or `random` when the text is blank.
  ///
  /// The caller draws `random` only when the text is blank (L350). Text
  /// is read by `WorldSeed::from_text`.
  pub fn resolve_seed(&self, random: i64) -> WorldSeed {
    match WorldSeed::from_text(&self.seed_text) {
      Some(seed) => seed,
      None => WorldSeed(random),
    }
  }

  /// Checks the options before a world is created.
  ///
  /// # Errors
  ///
  /// `GameError::InvalidOptions` when the name is blank, or when
  /// `folder` is empty, is `.` or `..`, or holds a path separator.
  pub fn validate(&self) -> Result<(), GameError> {
    if self.name.trim().is_empty() {
      return Err(GameError::InvalidOptions(
        "the world name is blank".to_string(),
      ));
    }
    if let Some(folder) = &self.folder {
      let single = !folder.is_empty()
        && folder != "."
        && folder != ".."
        && !folder.contains(['/', '\\']);
      if !single {
        return Err(GameError::InvalidOptions(format!(
          "the folder name {folder:?} is not a single folder name"
        )));
      }
    }
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_2_4_defaults_are_survival_normal_no_commands() {
    let options = CreateWorldOptions::defaults();
    assert_eq!(options.name, "New World");
    assert_eq!(options.game_mode, GameMode::Survival);
    assert_eq!(options.difficulty, Difficulty::Normal);
    assert!(!options.commands_allowed);
    assert!(!options.commands_chosen);
    assert_eq!(options.folder, None);
    assert!(options.validate().is_ok());
  }

  #[test]
  fn r572_commands_follow_the_mode_until_the_player_turns_them() {
    let mut options = CreateWorldOptions::defaults();
    options.choose_mode(GameMode::Creative);
    assert!(options.commands_allowed, "L345: on for Creative");
    options.choose_mode(GameMode::Survival);
    assert!(!options.commands_allowed, "L345: off for Survival");
    options.toggle_commands();
    options.choose_mode(GameMode::Creative);
    options.choose_mode(GameMode::Adventure);
    assert!(options.commands_allowed, "his own choice stays");
    options.toggle_commands();
    options.choose_mode(GameMode::Creative);
    assert!(!options.commands_allowed, "off stays off as well");
  }

  #[test]
  fn spec_1_10_1_blank_seed_takes_the_random_value() {
    let mut options = CreateWorldOptions::defaults();
    assert_eq!(options.resolve_seed(77), WorldSeed(77));
    options.seed_text = "12345".to_string();
    assert_eq!(options.resolve_seed(77), WorldSeed(12_345));
  }

  #[test]
  fn validate_rejects_blank_name_and_bad_folders() {
    let mut options = CreateWorldOptions::defaults();
    options.name = "  ".to_string();
    assert!(options.validate().is_err());
    options.name = "Home".to_string();
    options.folder = Some("../escape".to_string());
    assert!(options.validate().is_err());
    options.folder = Some(String::new());
    assert!(options.validate().is_err());
    options.folder = Some("home".to_string());
    assert!(options.validate().is_ok());
  }
}
