//! Spec 6.10.1 (L2742 to L2754): expected rows 10 (R652).
//!
//! Kinds: `BannerPattern(p)` for each of the ten patterns that the Loom
//! needs an item for, with the rarity of the table and one to a stack
//! (L2367).
//!
//! APPROX: the document gives the name of the pattern and not of the item,
//! so each is called by its pattern and "Banner Pattern", as L3169 calls
//! the Globe's.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, PatternItem, Rarity};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The banner pattern items (R652).
pub(crate) const PATTERNS: &[ItemRow] = &[
  // [L2745][L2367] Flower Charge: Common, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::FlowerCharge),
    name: "flower_banner_pattern",
    display_name: "Flower Charge Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Common,
    ..ItemRow::BASE
  },
  // [L2746][L2367] Creeper Charge: Uncommon, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::CreeperCharge),
    name: "creeper_banner_pattern",
    display_name: "Creeper Charge Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2747][L2367] Skull Charge: Rare, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::SkullCharge),
    name: "skull_banner_pattern",
    display_name: "Skull Charge Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2748][L2367] Thing: Rare, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::Thing),
    name: "thing_banner_pattern",
    display_name: "Thing Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2749][L2367] Globe: Common, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::Globe),
    name: "globe_banner_pattern",
    display_name: "Globe Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Common,
    ..ItemRow::BASE
  },
  // [L2750][L2367] Snout: Uncommon, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::Snout),
    name: "snout_banner_pattern",
    display_name: "Snout Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2751][L2367] Flow: Rare, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::Flow),
    name: "flow_banner_pattern",
    display_name: "Flow Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2752][L2367] Guster: Rare, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::Guster),
    name: "guster_banner_pattern",
    display_name: "Guster Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2753][L2367] Field Masoned: Common, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::FieldMasoned),
    name: "field_masoned_banner_pattern",
    display_name: "Field Masoned Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Common,
    ..ItemRow::BASE
  },
  // [L2754][L2367] Bordure Indented: Common, stack 1.
  ItemRow {
    kind: ItemKind::BannerPattern(PatternItem::BordureIndented),
    name: "bordure_indented_banner_pattern",
    display_name: "Bordure Indented Banner Pattern",
    max_stack: 1,
    rarity: Rarity::Common,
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
