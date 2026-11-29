//! SkinError: why a player skin cannot be read (R162).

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

/// Why a player skin cannot be read (R162).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SkinError {
  /// The bytes are not a PNG the loader can read.
  Png {
    /// The reason the PNG could not be read.
    reason: String,
  },
  /// The colour type is not one the loader reads.
  Colour,
  /// The skin is not 64 texels square (R162).
  Size {
    /// The width of the skin in texels.
    width: u32,
    /// The height of the skin in texels.
    height: u32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for SkinError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      SkinError::Png { reason } => write!(f, "not a readable PNG: {reason}"),
      SkinError::Colour => write!(f, "the colour type is not supported"),
      SkinError::Size { width, height } => {
        write!(f, "a skin must be 64 by 64 texels, not {width} by {height}")
      }
    }
  }
}

impl std::error::Error for SkinError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_wrong_size_names_both_sides() {
    let err = SkinError::Size {
      width: 64,
      height: 32,
    };
    assert!(err.to_string().contains("64 by 32"));
  }
}
