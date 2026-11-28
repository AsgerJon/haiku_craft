//! BlockTagRow: the members of one block tag, as a catalog row.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, BlockTag};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of catalog/tags/block_tags.rs (Spec 4.6).
///
/// Several rows may name one tag; a member may not repeat, and a
/// derived tag (`BlockTag::is_derived`) may not appear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct BlockTagRow {
  /// The tag.
  pub tag: BlockTag,
  /// Its members (the v1 part of the spec's list).
  pub members: &'static [BlockKind],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
