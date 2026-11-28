//! ScheduledTick: a block update due at a game tick.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockId;
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block update due at an absolute game tick (fluids 5.2.2, falling
/// blocks 5.4.2, fire 5.5.2).
///
/// The update runs only when the cell still holds `block`; a stale
/// tick does nothing. `due` is absolute in memory and relative on
/// disk (architecture section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScheduledTick {
  /// The cell to update.
  pub pos: BlockPos,
  /// The block the update is for.
  pub block: BlockId,
  /// The game tick (`World::game_time`) at which it is due.
  pub due: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn derive_class_is_copy_since_it_fits_32_bytes() {
    assert!(std::mem::size_of::<ScheduledTick>() <= 32);
    let t = ScheduledTick {
      pos: BlockPos::new(1, 2, 3),
      block: BlockId(4),
      due: 5,
    };
    let u = t;
    assert_eq!(t, u);
  }
}
