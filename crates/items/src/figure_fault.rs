//! FigureFault: why a set of pedestals is not the ritual figure (design
//! 6.2, T1; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The first way a figure around a keystone pedestal is invalid (design
/// 6.2; R533). The checks run in the order of the variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FigureFault {
  /// An edge cell holds no pedestal at the keystone's level. This
  /// covers a missing pedestal and one that stands a cell higher or
  /// lower (T1).
  Missing(BlockPos),
  /// An edge cell holds a keystone pedestal instead of an ordinary one.
  WrongKind(BlockPos),
  /// A corner or an inner cell holds a pedestal, which must stay empty.
  Stray(BlockPos),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
