//! Spec 6.4, 6.6 (L2540-L2548)(L2598-L2605): expected rows 3.
//!
//! Kinds: Shield (336, `ItemUse::Block`), Bow (384, `ItemUse::DrawBow`),
//! Arrow.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, ItemUse};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shield, bow, and arrow rows (Spec 6.4, 6.6).
pub(crate) const SHIELD_AND_BOW: &[ItemRow] = &[
  // [L2542][L2543] Shield: durability 336, blocks on use.
  ItemRow {
    kind: ItemKind::Shield,
    name: "shield",
    display_name: "Shield",
    max_stack: 1,
    max_damage: 336,
    use_kind: ItemUse::Block,
    ..ItemRow::BASE
  },
  // [L2601] Bow: durability 384, draws on use.
  ItemRow {
    kind: ItemKind::Bow,
    name: "bow",
    display_name: "Bow",
    max_stack: 1,
    max_damage: 384,
    use_kind: ItemUse::DrawBow,
    ..ItemRow::BASE
  },
  // [L2364][L2604] Arrow: default stack 64, no durability.
  ItemRow {
    kind: ItemKind::Arrow,
    name: "arrow",
    display_name: "Arrow",
    ..ItemRow::BASE
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
