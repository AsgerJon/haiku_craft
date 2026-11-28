//! ToolConversionRow: a block a tool turns into another block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, ToolKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One secondary tool action (Spec 6.2.5 (L2440-L2442), (L1794)).
///
/// Axe rows answer `Content::stripped` (stripping and copper
/// scraping), Hoe rows `Content::tilled`, Shovel rows
/// `Content::flattened`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ToolConversionRow {
  /// Axe, Hoe, or Shovel.
  pub tool: ToolKind,
  /// The block used on.
  pub from: BlockKind,
  /// The block it becomes; properties carry over where both have them.
  pub to: BlockKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
