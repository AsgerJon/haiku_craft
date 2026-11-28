//! UnknownBlockName: a block name text that names no block.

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

/// Why `BlockRegistry::by_name` rejected a text (C6, R81).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownBlockName {
  /// The rejected text.
  pub name: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for UnknownBlockName {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "no block is named {:?}", self.name)
  }
}

impl std::error::Error for UnknownBlockName {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::error::Error;

  #[test]
  fn display_quotes_the_rejected_text() {
    let e = UnknownBlockName {
      name: "stone brick".to_string(),
    };
    assert_eq!(e.to_string(), "no block is named \"stone brick\"");
    assert!(e.source().is_none());
  }
}
