//! CommandError: why a command failed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::permission_level::PermissionLevel;
use haiku_world::GameRuleError;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a command line was refused or could not run (Spec 9.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
  /// The line held no command.
  Empty,
  /// The name is not one of the v1 commands (Spec 9.13, R63).
  Unknown(String),
  /// The sender lacks the level the command needs (Spec 11.4.1).
  PermissionDenied {
    /// The level the command needs.
    needed: PermissionLevel,
  },
  /// The arguments do not fit the command; `usage` shows its form.
  Syntax {
    /// The expected form of the command.
    usage: &'static str,
  },
  /// An item name that names no item.
  UnknownItem(String),
  /// A creature name that names no v1 mob (Spec 8.3).
  UnknownMob(String),
  /// A game rule name that names no rule (Spec 9.12).
  UnknownRule(String),
  /// A game rule refused its value (Spec 9.12).
  Rule(GameRuleError),
  /// A number outside the range its command allows.
  OutOfRange {
    /// What the number is.
    what: &'static str,
    /// The rejected number.
    value: i64,
  },
  /// No world is open to run the command in.
  NoWorld,
  /// The command was valid but could not run; the text says why.
  Failed(String),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for CommandError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CommandError::Empty => write!(f, "No command was given"),
      CommandError::Unknown(name) => write!(f, "Unknown command: {name}"),
      CommandError::PermissionDenied { needed } => write!(
        f,
        "You do not have permission to use this command (level {} needed)",
        needed.level()
      ),
      CommandError::Syntax { usage } => write!(f, "Usage: {usage}"),
      CommandError::UnknownItem(name) => write!(f, "Unknown item: {name}"),
      CommandError::UnknownMob(name) => write!(f, "Unknown mob: {name}"),
      CommandError::UnknownRule(name) => {
        write!(f, "Unknown game rule: {name}")
      }
      CommandError::Rule(err) => write!(f, "{err}"),
      CommandError::OutOfRange { what, value } => {
        write!(f, "{what} {value} is out of range")
      }
      CommandError::NoWorld => write!(f, "No world is open"),
      CommandError::Failed(text) => write!(f, "{text}"),
    }
  }
}

impl std::error::Error for CommandError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::CommandError;
  use crate::permission_level::PermissionLevel;

  #[test]
  fn unknown_names_are_quoted_in_the_message() {
    let err = CommandError::Unknown("help".to_string());
    assert_eq!(err.to_string(), "Unknown command: help");
  }

  #[test]
  fn permission_message_names_the_level() {
    let err = CommandError::PermissionDenied {
      needed: PermissionLevel::GameMaster,
    };
    assert!(err.to_string().ends_with("(level 2 needed)"));
  }

  #[test]
  fn syntax_message_shows_the_usage() {
    let err = CommandError::Syntax { usage: "seed" };
    assert_eq!(err.to_string(), "Usage: seed");
  }
}
