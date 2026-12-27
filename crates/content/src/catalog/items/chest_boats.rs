//! Spec 8.10.4, 6.1.2 (L3828)(L2367)(L2834): expected rows 11 (R568).
//!
//! Kinds: one boat with a chest per tree wood, and the Bamboo Chest Raft,
//! in the order of `WoodType::WITH_BOAT`. The names are the spec's "Chest
//! Boat" and "Chest Raft" (L2834, L2912), which the item pictures of the
//! packs carry too.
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

/// What every row here shares: boats and rafts stack to 1 (L2367).
const CHEST_BOAT: ItemRow = ItemRow {
  max_stack: 1,
  ..ItemRow::BASE
};

/// The rows of the boats and the raft with a chest (Spec 8.10.4).
pub(crate) const CHEST_BOATS: &[ItemRow] = &[
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Oak),
    name: "oak_chest_boat",
    display_name: "Oak Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Oak),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Spruce),
    name: "spruce_chest_boat",
    display_name: "Spruce Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Spruce),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Birch),
    name: "birch_chest_boat",
    display_name: "Birch Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Birch),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Jungle),
    name: "jungle_chest_boat",
    display_name: "Jungle Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Jungle),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Acacia),
    name: "acacia_chest_boat",
    display_name: "Acacia Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Acacia),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Cherry),
    name: "cherry_chest_boat",
    display_name: "Cherry Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Cherry),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::DarkOak),
    name: "dark_oak_chest_boat",
    display_name: "Dark Oak Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::DarkOak),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::PaleOak),
    name: "pale_oak_chest_boat",
    display_name: "Pale Oak Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::PaleOak),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Mangrove),
    name: "mangrove_chest_boat",
    display_name: "Mangrove Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Mangrove),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Poplar),
    name: "poplar_chest_boat",
    display_name: "Poplar Chest Boat",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Poplar),
    ..CHEST_BOAT
  },
  ItemRow {
    kind: ItemKind::ChestBoat(WoodType::Bamboo),
    name: "bamboo_chest_raft",
    display_name: "Bamboo Chest Raft",
    use_kind: ItemUse::PlaceChestBoat(WoodType::Bamboo),
    ..CHEST_BOAT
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
