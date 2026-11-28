//! StateParseError: why a block state text could not be read.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

use crate::{PropertyKey, PropertyValueError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `BlockRegistry::parse_state` rejected a text (Spec 4.2).
///
/// The text has the form `describe` writes: a block name, optionally
/// followed by `[key=value,...]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateParseError {
  /// A `[` opens the properties but the text does not end with `]`.
  UnclosedBracket {
    /// The whole rejected text.
    text: String,
  },
  /// No block has this name.
  UnknownBlock {
    /// The name read.
    name: String,
  },
  /// A property entry has no `=`.
  MissingEquals {
    /// The block named by the text.
    block: &'static str,
    /// The entry read.
    entry: String,
  },
  /// The block has no property of this name.
  UnknownProperty {
    /// The block named by the text.
    block: &'static str,
    /// The key name read.
    key: String,
  },
  /// A property appears twice.
  RepeatedProperty {
    /// The block named by the text.
    block: &'static str,
    /// The repeated property.
    key: PropertyKey,
  },
  /// The value text is not a value of its key.
  BadValue {
    /// The block named by the text.
    block: &'static str,
    /// Why the value was rejected.
    source: PropertyValueError,
  },
  /// The value is valid for its key but outside the block's range.
  OutOfRange {
    /// The block named by the text.
    block: &'static str,
    /// The property.
    key: PropertyKey,
    /// The value read.
    value: u8,
    /// The block's smallest value.
    min: u8,
    /// The block's largest value.
    max: u8,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for StateParseError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      StateParseError::UnclosedBracket { text } => {
        write!(f, "{text:?}: the property list has no closing ]")
      }
      StateParseError::UnknownBlock { name } => {
        write!(f, "no block is named {name:?}")
      }
      StateParseError::MissingEquals { block, entry } => {
        write!(f, "{block}: property entry {entry:?} has no =")
      }
      StateParseError::UnknownProperty { block, key } => {
        write!(f, "{block} has no property {key:?}")
      }
      StateParseError::RepeatedProperty { block, key } => {
        write!(f, "{block}: property {} appears twice", key.name())
      }
      StateParseError::BadValue { block, source } => {
        write!(f, "{block}: {source}")
      }
      StateParseError::OutOfRange {
        block,
        key,
        value,
        min,
        max,
      } => write!(
        f,
        "{block}: {} {value} is outside {min}..={max}",
        key.name()
      ),
    }
  }
}

impl std::error::Error for StateParseError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      StateParseError::BadValue { source, .. } => Some(source),
      StateParseError::UnclosedBracket { .. }
      | StateParseError::UnknownBlock { .. }
      | StateParseError::MissingEquals { .. }
      | StateParseError::UnknownProperty { .. }
      | StateParseError::RepeatedProperty { .. }
      | StateParseError::OutOfRange { .. } => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::error::Error;

  #[test]
  fn bad_value_keeps_the_value_error_as_its_source() {
    let e = StateParseError::BadValue {
      block: "deepslate",
      source: PropertyValueError::UnknownValue {
        key: PropertyKey::Axis,
        text: "w".to_string(),
      },
    };
    assert_eq!(e.to_string(), "deepslate: axis: \"w\" is not a value");
    assert!(e.source().is_some());
  }

  #[test]
  fn display_names_the_block_and_the_range() {
    let e = StateParseError::OutOfRange {
      block: "wheat",
      key: PropertyKey::Age,
      value: 9,
      min: 0,
      max: 7,
    };
    assert_eq!(e.to_string(), "wheat: age 9 is outside 0..=7");
    assert!(e.source().is_none());
  }
}
