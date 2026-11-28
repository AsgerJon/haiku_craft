//! PropertyValueError: why the text of a property value was rejected.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::num::ParseIntError;

use crate::PropertyKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `PropertyKey::parse_value` rejected a text (Spec 4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyValueError {
  /// An integer key's text is not a number from 0 to 255.
  NotAnInteger {
    /// The key being read.
    key: PropertyKey,
    /// The rejected text.
    text: String,
    /// Why the text is not a `u8`.
    source: ParseIntError,
  },
  /// An integer key's number lies outside `PropertyKey::bounds`.
  OutOfBounds {
    /// The key being read.
    key: PropertyKey,
    /// The number read.
    value: u8,
    /// The smallest value the key allows.
    min: u8,
    /// The largest value the key allows.
    max: u8,
  },
  /// No value of a boolean or enumerated key has this text.
  UnknownValue {
    /// The key being read.
    key: PropertyKey,
    /// The rejected text.
    text: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for PropertyValueError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      PropertyValueError::NotAnInteger { key, text, source } => write!(
        f,
        "{}: {text:?} is not a number from 0 to 255 ({source})",
        key.name()
      ),
      PropertyValueError::OutOfBounds {
        key,
        value,
        min,
        max,
      } => write!(f, "{}: {value} is outside {min}..={max}", key.name()),
      PropertyValueError::UnknownValue { key, text } => {
        write!(f, "{}: {text:?} is not a value", key.name())
      }
    }
  }
}

impl std::error::Error for PropertyValueError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      PropertyValueError::NotAnInteger { source, .. } => Some(source),
      PropertyValueError::OutOfBounds { .. }
      | PropertyValueError::UnknownValue { .. } => None,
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
  fn not_an_integer_keeps_the_parse_failure_as_its_source() {
    let source = "x".parse::<u8>().expect_err("x is not a number");
    let e = PropertyValueError::NotAnInteger {
      key: PropertyKey::Age,
      text: "x".to_string(),
      source,
    };
    assert!(e.source().is_some());
    assert!(e.to_string().starts_with("age: \"x\" is not a number"));
  }

  #[test]
  fn display_names_the_key_and_the_range() {
    let e = PropertyValueError::OutOfBounds {
      key: PropertyKey::Layers,
      value: 9,
      min: 1,
      max: 8,
    };
    assert_eq!(e.to_string(), "layers: 9 is outside 1..=8");
    assert!(e.source().is_none());
    let e = PropertyValueError::UnknownValue {
      key: PropertyKey::Axis,
      text: "w".to_string(),
    };
    assert_eq!(e.to_string(), "axis: \"w\" is not a value");
  }
}
