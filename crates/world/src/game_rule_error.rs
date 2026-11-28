//! GameRuleError: a rejected game rule change.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::GameRuleKey;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `GameRules::set` refused a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameRuleError {
  /// A number for an on/off rule, or the other way round.
  WrongType {
    /// The rule.
    rule: GameRuleKey,
  },
  /// A number outside the rule's limits (Spec 9.12).
  OutOfRange {
    /// The rule.
    rule: GameRuleKey,
    /// The rejected value.
    value: i32,
    /// The lowest allowed value.
    min: i32,
    /// The highest allowed value.
    max: i32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for GameRuleError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      GameRuleError::WrongType { rule } => {
        write!(f, "game rule {} takes another kind of value", rule.name())
      }
      GameRuleError::OutOfRange {
        rule,
        value,
        min,
        max,
      } => write!(
        f,
        "game rule {} takes {min} to {max}, not {value}",
        rule.name()
      ),
    }
  }
}

impl std::error::Error for GameRuleError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn is_error<E: std::error::Error>(_: &E) -> bool {
    true
  }

  #[test]
  fn display_names_the_rule_and_limits() {
    let e = GameRuleError::OutOfRange {
      rule: GameRuleKey::SnowAccumulationHeight,
      value: 9,
      min: 0,
      max: 8,
    };
    assert!(is_error(&e));
    assert_eq!(
      e.to_string(),
      "game rule snow_accumulation_height takes 0 to 8, not 9"
    );
  }
}
