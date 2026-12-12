//! Spec 6.5.3, 7.2.3 (L2587)(L2869): expected rows 4 (R558).
//!
//! Kinds: Elytra, and the Firework Rocket of each flight duration. The
//! stars of a rocket, and so its burst of colour, are a gap.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ArmorPiece, ItemKind, ItemUse, Rarity};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The wings and the rockets (R558).
pub(crate) const FLIGHT: &[ItemRow] = &[
  // [L2587][L2375] Elytra: Epic, durability 432, worn in the chest slot.
  ItemRow {
    kind: ItemKind::Elytra,
    name: "elytra",
    display_name: "Elytra",
    max_stack: 1,
    max_damage: 432,
    rarity: Rarity::Epic,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2869] Firework Rocket, by the gunpowder in it. APPROX: the names of
  // the longer two, as a stack here holds no flight duration.
  ItemRow {
    kind: ItemKind::FireworkRocket(1),
    name: "firework_rocket",
    display_name: "Firework Rocket",
    use_kind: ItemUse::Rocket(1),
    ..ItemRow::BASE
  },
  ItemRow {
    kind: ItemKind::FireworkRocket(2),
    name: "firework_rocket_2",
    display_name: "Firework Rocket (Flight Duration 2)",
    use_kind: ItemUse::Rocket(2),
    ..ItemRow::BASE
  },
  ItemRow {
    kind: ItemKind::FireworkRocket(3),
    name: "firework_rocket_3",
    display_name: "Firework Rocket (Flight Duration 3)",
    use_kind: ItemUse::Rocket(3),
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
