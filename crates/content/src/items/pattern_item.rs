//! PatternItem: the ten banner pattern items (6.10.1, L2742; R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::BannerPattern;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sheet of paper that shows the Loom one of the ten patterns that it
/// does not know by itself (L2742). The Loom does not use it up (R652).
///
/// The members stand in the order of the table of the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PatternItem {
  /// The sheet of Flower Charge.
  FlowerCharge,
  /// The sheet of Creeper Charge.
  CreeperCharge,
  /// The sheet of Skull Charge.
  SkullCharge,
  /// The sheet of Thing.
  Thing,
  /// The sheet of Globe.
  Globe,
  /// The sheet of Snout.
  Snout,
  /// The sheet of Flow.
  Flow,
  /// The sheet of Guster.
  Guster,
  /// The sheet of Field Masoned.
  FieldMasoned,
  /// The sheet of Bordure Indented.
  BordureIndented,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PatternItem {
  /// Every sheet, in the order of the document's table.
  pub const ALL: [PatternItem; 10] = [
    PatternItem::FlowerCharge,
    PatternItem::CreeperCharge,
    PatternItem::SkullCharge,
    PatternItem::Thing,
    PatternItem::Globe,
    PatternItem::Snout,
    PatternItem::Flow,
    PatternItem::Guster,
    PatternItem::FieldMasoned,
    PatternItem::BordureIndented,
  ];

  /// The pattern that the sheet shows.
  pub fn pattern(self) -> BannerPattern {
    match self {
      PatternItem::FlowerCharge => BannerPattern::FlowerCharge,
      PatternItem::CreeperCharge => BannerPattern::CreeperCharge,
      PatternItem::SkullCharge => BannerPattern::SkullCharge,
      PatternItem::Thing => BannerPattern::Thing,
      PatternItem::Globe => BannerPattern::Globe,
      PatternItem::Snout => BannerPattern::Snout,
      PatternItem::Flow => BannerPattern::Flow,
      PatternItem::Guster => BannerPattern::Guster,
      PatternItem::FieldMasoned => BannerPattern::FieldMasoned,
      PatternItem::BordureIndented => BannerPattern::BordureIndented,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r652_the_ten_sheets_show_ten_patterns_of_their_own() {
    for item in PatternItem::ALL {
      assert_eq!(item.pattern().item(), Some(item), "{item:?}");
      // The document lists the patterns that need an item last (L2742).
      assert!(usize::from(item.pattern().code()) >= 32, "{item:?}");
    }
  }
}
