//! TripwireLinkError: why two Tripwire Hooks could not be linked by a
//! string (Spec 5.8.7; R311).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The refusal reasons of `World::link_tripwire` (R311).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TripwireLinkError {
  /// The cell holds no Tripwire Hook, or lies in an unloaded chunk.
  NoHook(BlockPos),
  /// The hooks do not face each other along one horizontal line (L2216).
  NotInLine,
  /// The hooks are this many blocks apart: 0, or more than 42 (L2216).
  TooFar(u32),
  /// A cell between the hooks holds a block other than air.
  Blocked(BlockPos),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for TripwireLinkError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      TripwireLinkError::NoHook(p) => {
        write!(f, "no tripwire hook at {}, {}, {}", p.x, p.y, p.z)
      }
      TripwireLinkError::NotInLine => {
        f.write_str("the hooks do not face each other in one line")
      }
      TripwireLinkError::TooFar(n) => {
        write!(f, "the hooks are {n} apart, outside 1 to 42")
      }
      TripwireLinkError::Blocked(p) => {
        write!(f, "the cell at {}, {}, {} is not air", p.x, p.y, p.z)
      }
    }
  }
}

impl std::error::Error for TripwireLinkError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r311_a_too_far_link_names_its_distance() {
    let text = TripwireLinkError::TooFar(43).to_string();
    assert_eq!(text, "the hooks are 43 apart, outside 1 to 42");
  }

  #[test]
  fn r311_a_missing_hook_names_its_cell() {
    let cell = BlockPos::new(1, 64, -2);
    let text = TripwireLinkError::NoHook(cell).to_string();
    assert_eq!(text, "no tripwire hook at 1, 64, -2");
  }
}
