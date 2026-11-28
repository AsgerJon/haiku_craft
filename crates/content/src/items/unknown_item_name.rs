//! UnknownItemName: an item name text that names no item.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `ItemRegistry::by_name` rejected a text (C6, R81).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownItemName {
  /// The rejected text.
  pub name: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for UnknownItemName {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "no item is named {:?}", self.name)
  }
}

impl std::error::Error for UnknownItemName {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::error::Error;

  #[test]
  fn display_quotes_the_rejected_text() {
    let e = UnknownItemName {
      name: "diamond pick".to_string(),
    };
    assert_eq!(e.to_string(), "no item is named \"diamond pick\"");
    assert!(e.source().is_none());
  }
}
