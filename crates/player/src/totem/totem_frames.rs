//! TotemFrames: where the pictures of a totem animation come from (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::PackId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the pictures of a totem animation come from (the README, the
/// field `frames`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TotemFrames {
  /// The picture of the totem item itself, as the stack of resource packs
  /// gives it. Only the game's own animation has it.
  Item,
  /// Every `.png` file of a folder, in the order of the names. The files
  /// of all packs of the stack count together, and for two of the same
  /// name the pack placed higher gives the picture.
  Folder(PackId),
  /// These `.png` files, in this order: a list, or a single file.
  Files(Vec<PackId>),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
