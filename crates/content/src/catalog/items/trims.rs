//! Spec 6.7 (L2612-L2628): expected rows 19 (R566).
//!
//! Kinds: `TrimTemplate(p)` for each of the 18 trim patterns, with the
//! rarity of 6.7.3, and the Resin Brick, the one trim material item of
//! 6.7.2 that the other tables lack.
//!
//! APPROX: the description gives a template no stack size, so each takes
//! the default of 64, as the Netherite Upgrade Smithing Template does
//! (R401). APPROX: the display names follow the pack's file names
//! (`bolt_armor_trim_smithing_template.png`) and the form of the netherite
//! template's name; the description says only "Sentry Armor Trim
//! template" (L1200).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, Rarity, TrimPattern};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The trim templates and the Resin Brick (R566).
pub(crate) const TRIMS: &[ItemRow] = &[
  // [L2623][L2624] Bolt: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Bolt),
    name: "bolt_armor_trim_smithing_template",
    display_name: "Bolt Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Coast: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Coast),
    name: "coast_armor_trim_smithing_template",
    display_name: "Coast Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Dune: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Dune),
    name: "dune_armor_trim_smithing_template",
    display_name: "Dune Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2625] Eye: Rare.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Eye),
    name: "eye_armor_trim_smithing_template",
    display_name: "Eye Armor Trim Smithing Template",
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Flow: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Flow),
    name: "flow_armor_trim_smithing_template",
    display_name: "Flow Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Host: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Host),
    name: "host_armor_trim_smithing_template",
    display_name: "Host Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Raiser: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Raiser),
    name: "raiser_armor_trim_smithing_template",
    display_name: "Raiser Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Rib: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Rib),
    name: "rib_armor_trim_smithing_template",
    display_name: "Rib Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Sentry: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Sentry),
    name: "sentry_armor_trim_smithing_template",
    display_name: "Sentry Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Shaper: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Shaper),
    name: "shaper_armor_trim_smithing_template",
    display_name: "Shaper Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2626] Silence: Epic.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Silence),
    name: "silence_armor_trim_smithing_template",
    display_name: "Silence Armor Trim Smithing Template",
    rarity: Rarity::Epic,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Snout: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Snout),
    name: "snout_armor_trim_smithing_template",
    display_name: "Snout Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2625] Spire: Rare.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Spire),
    name: "spire_armor_trim_smithing_template",
    display_name: "Spire Armor Trim Smithing Template",
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Tide: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Tide),
    name: "tide_armor_trim_smithing_template",
    display_name: "Tide Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2625] Vex: Rare.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Vex),
    name: "vex_armor_trim_smithing_template",
    display_name: "Vex Armor Trim Smithing Template",
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2623][L2625] Ward: Rare.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Ward),
    name: "ward_armor_trim_smithing_template",
    display_name: "Ward Armor Trim Smithing Template",
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Wayfinder: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Wayfinder),
    name: "wayfinder_armor_trim_smithing_template",
    display_name: "Wayfinder Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2623][L2624] Wild: Uncommon.
  ItemRow {
    kind: ItemKind::TrimTemplate(TrimPattern::Wild),
    name: "wild_armor_trim_smithing_template",
    display_name: "Wild Armor Trim Smithing Template",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2620][L2936] Resin Brick: the Resin trim material. Common and
  // stack 64, the defaults, as the description states neither.
  ItemRow {
    kind: ItemKind::ResinBrick,
    name: "resin_brick",
    display_name: "Resin Brick",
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

#[cfg(test)]
mod tests {
  use super::*;

  /// The rarity of the template row of `pattern`.
  fn rarity_of(pattern: TrimPattern) -> Rarity {
    TRIMS
      .iter()
      .find(|row| row.kind == ItemKind::TrimTemplate(pattern))
      .expect("every pattern has a template row")
      .rarity
  }

  #[test]
  fn r566_each_pattern_has_one_template_row_named_after_it() {
    for pattern in TrimPattern::ALL {
      let kind = ItemKind::TrimTemplate(pattern);
      let rows: Vec<&ItemRow> =
        TRIMS.iter().filter(|row| row.kind == kind).collect();
      assert_eq!(rows.len(), 1, "{pattern:?}");
      let want = format!("{}_armor_trim_smithing_template", pattern.name());
      assert_eq!(rows[0].name, want, "the pack's file name");
      assert_eq!(rows[0].max_stack, 64, "the default stack (APPROX)");
      assert_eq!(rows[0].max_damage, 0, "a template does not wear");
    }
    assert_eq!(TRIMS.len(), 19, "18 templates and the Resin Brick");
  }

  #[test]
  fn r566_template_rarities_follow_the_description() {
    let count = |rank: Rarity| {
      TrimPattern::ALL
        .iter()
        .filter(|p| rarity_of(**p) == rank)
        .count()
    };
    assert_eq!(count(Rarity::Uncommon), 13, "L2624");
    assert_eq!(count(Rarity::Rare), 4, "L2625");
    assert_eq!(count(Rarity::Epic), 1, "L2626");
    for rare in [
      TrimPattern::Ward,
      TrimPattern::Eye,
      TrimPattern::Vex,
      TrimPattern::Spire,
    ] {
      assert_eq!(rarity_of(rare), Rarity::Rare, "{rare:?} (L2625)");
    }
    assert_eq!(rarity_of(TrimPattern::Silence), Rarity::Epic, "L2626");
    assert_eq!(rarity_of(TrimPattern::Sentry), Rarity::Uncommon, "L2624");
  }

  #[test]
  fn r566_the_resin_brick_is_a_plain_common_item() {
    let row = TRIMS
      .iter()
      .find(|row| row.kind == ItemKind::ResinBrick)
      .expect("the Resin Brick has a row");
    assert_eq!(row.name, "resin_brick");
    assert_eq!(row.rarity, Rarity::Common);
    assert_eq!(row.max_stack, 64);
  }
}
