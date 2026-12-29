//! The Super Ender Pearl (the owner, 28 December 2026; R693): expected rows
//! 1.
//!
//! The owner: "It is enchanted with infinity. You "throw" it, but it never
//! gets used up." It is an item of its own and no enchanted Ender Pearl, so
//! no station, recipe or trade knows it.
//!
//! APPROX, our own: its name with "Ender" in it, and the rank Epic, which
//! colours the name as that of a thing of which there is one.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, ItemUse, Rarity};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Super Ender Pearl (R693).
pub(crate) const SUPER_PEARL: &[ItemRow] = &[
  // It is thrown as an Ender Pearl is, and what a throw costs is up to the
  // player crate, which lets this one stay.
  ItemRow {
    kind: ItemKind::SuperEnderPearl,
    name: "super_ender_pearl",
    display_name: "Super Ender Pearl",
    max_stack: 1,
    rarity: Rarity::Epic,
    use_kind: ItemUse::ThrowPearl,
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
