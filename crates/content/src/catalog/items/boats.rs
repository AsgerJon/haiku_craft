//! Spec 8.10.4, 6.1.2 (L3826-L3828)(L2367): expected rows 11 (R554).
//!
//! Kinds: one boat per tree wood, and the Bamboo Raft. The Chest variants
//! are in chest_boats.rs (R568).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, ItemUse, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What every boat row shares: boats stack to 1 (L2367).
const BOAT: ItemRow = ItemRow {
  max_stack: 1,
  ..ItemRow::BASE
};

/// Boat and raft rows (Spec 8.10.4).
pub(crate) const BOATS: &[ItemRow] = &[
  ItemRow {
    kind: ItemKind::Boat(WoodType::Oak),
    name: "oak_boat",
    display_name: "Oak Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Oak),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Spruce),
    name: "spruce_boat",
    display_name: "Spruce Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Spruce),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Birch),
    name: "birch_boat",
    display_name: "Birch Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Birch),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Jungle),
    name: "jungle_boat",
    display_name: "Jungle Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Jungle),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Acacia),
    name: "acacia_boat",
    display_name: "Acacia Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Acacia),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Cherry),
    name: "cherry_boat",
    display_name: "Cherry Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Cherry),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::DarkOak),
    name: "dark_oak_boat",
    display_name: "Dark Oak Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::DarkOak),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::PaleOak),
    name: "pale_oak_boat",
    display_name: "Pale Oak Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::PaleOak),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Mangrove),
    name: "mangrove_boat",
    display_name: "Mangrove Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Mangrove),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Poplar),
    name: "poplar_boat",
    display_name: "Poplar Boat",
    use_kind: ItemUse::PlaceBoat(WoodType::Poplar),
    ..BOAT
  },
  ItemRow {
    kind: ItemKind::Boat(WoodType::Bamboo),
    name: "bamboo_raft",
    display_name: "Bamboo Raft",
    use_kind: ItemUse::PlaceBoat(WoodType::Bamboo),
    ..BOAT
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
