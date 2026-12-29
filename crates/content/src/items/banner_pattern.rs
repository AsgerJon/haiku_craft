//! BannerPattern: the 42 patterns of a banner or a shield (6.10.1, L2737;
//! R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PatternItem;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of patterns that the Loom weaves without a pattern item, the
/// first of `BannerPattern::ALL` (L2741).
pub const FREE_PATTERNS: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One pattern of a banner (L2741, L2742). The names are those of heraldry:
/// dexter is the right side of the one who bears the arms, so the left of
/// one who looks at them.
///
/// The members stand in the order of the document, which is also the order
/// of `ALL`. The place of a member in `ALL` is its disk code, so a new
/// pattern goes at the end and no member ever moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BannerPattern {
  /// Base Dexter Canton.
  BaseDexterCanton,
  /// Base Sinister Canton.
  BaseSinisterCanton,
  /// Chief Dexter Canton.
  ChiefDexterCanton,
  /// Chief Sinister Canton.
  ChiefSinisterCanton,
  /// Base.
  Base,
  /// Chief.
  Chief,
  /// Pale Dexter.
  PaleDexter,
  /// Pale Sinister.
  PaleSinister,
  /// Pale.
  Pale,
  /// Fess.
  Fess,
  /// Bend.
  Bend,
  /// Bend Sinister.
  BendSinister,
  /// Paly.
  Paly,
  /// Saltire.
  Saltire,
  /// Cross.
  Cross,
  /// Chevron.
  Chevron,
  /// Inverted Chevron.
  InvertedChevron,
  /// Base Indented.
  BaseIndented,
  /// Chief Indented.
  ChiefIndented,
  /// Per Bend Sinister.
  PerBendSinister,
  /// Per Bend Sinister Inverted.
  PerBendSinisterInverted,
  /// Per Bend Inverted.
  PerBendInverted,
  /// Per Bend.
  PerBend,
  /// Roundel.
  Roundel,
  /// Lozenge.
  Lozenge,
  /// Per Pale.
  PerPale,
  /// Per Fess.
  PerFess,
  /// Per Pale Inverted.
  PerPaleInverted,
  /// Per Fess Inverted.
  PerFessInverted,
  /// Bordure.
  Bordure,
  /// Gradient.
  Gradient,
  /// Base Gradient.
  BaseGradient,
  /// Flower Charge.
  FlowerCharge,
  /// Creeper Charge.
  CreeperCharge,
  /// Skull Charge.
  SkullCharge,
  /// Thing.
  Thing,
  /// Globe.
  Globe,
  /// Snout.
  Snout,
  /// Flow.
  Flow,
  /// Guster.
  Guster,
  /// Field Masoned.
  FieldMasoned,
  /// Bordure Indented.
  BordureIndented,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BannerPattern {
  /// Every pattern, in declaration order. The index is the disk code.
  pub const ALL: [BannerPattern; 42] = [
    BannerPattern::BaseDexterCanton,
    BannerPattern::BaseSinisterCanton,
    BannerPattern::ChiefDexterCanton,
    BannerPattern::ChiefSinisterCanton,
    BannerPattern::Base,
    BannerPattern::Chief,
    BannerPattern::PaleDexter,
    BannerPattern::PaleSinister,
    BannerPattern::Pale,
    BannerPattern::Fess,
    BannerPattern::Bend,
    BannerPattern::BendSinister,
    BannerPattern::Paly,
    BannerPattern::Saltire,
    BannerPattern::Cross,
    BannerPattern::Chevron,
    BannerPattern::InvertedChevron,
    BannerPattern::BaseIndented,
    BannerPattern::ChiefIndented,
    BannerPattern::PerBendSinister,
    BannerPattern::PerBendSinisterInverted,
    BannerPattern::PerBendInverted,
    BannerPattern::PerBend,
    BannerPattern::Roundel,
    BannerPattern::Lozenge,
    BannerPattern::PerPale,
    BannerPattern::PerFess,
    BannerPattern::PerPaleInverted,
    BannerPattern::PerFessInverted,
    BannerPattern::Bordure,
    BannerPattern::Gradient,
    BannerPattern::BaseGradient,
    BannerPattern::FlowerCharge,
    BannerPattern::CreeperCharge,
    BannerPattern::SkullCharge,
    BannerPattern::Thing,
    BannerPattern::Globe,
    BannerPattern::Snout,
    BannerPattern::Flow,
    BannerPattern::Guster,
    BannerPattern::FieldMasoned,
    BannerPattern::BordureIndented,
  ];

  /// The name of the pattern as the player reads it (L2741, L2743).
  pub fn display_name(self) -> &'static str {
    match self {
      BannerPattern::BaseDexterCanton => "Base Dexter Canton",
      BannerPattern::BaseSinisterCanton => "Base Sinister Canton",
      BannerPattern::ChiefDexterCanton => "Chief Dexter Canton",
      BannerPattern::ChiefSinisterCanton => "Chief Sinister Canton",
      BannerPattern::Base => "Base",
      BannerPattern::Chief => "Chief",
      BannerPattern::PaleDexter => "Pale Dexter",
      BannerPattern::PaleSinister => "Pale Sinister",
      BannerPattern::Pale => "Pale",
      BannerPattern::Fess => "Fess",
      BannerPattern::Bend => "Bend",
      BannerPattern::BendSinister => "Bend Sinister",
      BannerPattern::Paly => "Paly",
      BannerPattern::Saltire => "Saltire",
      BannerPattern::Cross => "Cross",
      BannerPattern::Chevron => "Chevron",
      BannerPattern::InvertedChevron => "Inverted Chevron",
      BannerPattern::BaseIndented => "Base Indented",
      BannerPattern::ChiefIndented => "Chief Indented",
      BannerPattern::PerBendSinister => "Per Bend Sinister",
      BannerPattern::PerBendSinisterInverted => "Per Bend Sinister Inverted",
      BannerPattern::PerBendInverted => "Per Bend Inverted",
      BannerPattern::PerBend => "Per Bend",
      BannerPattern::Roundel => "Roundel",
      BannerPattern::Lozenge => "Lozenge",
      BannerPattern::PerPale => "Per Pale",
      BannerPattern::PerFess => "Per Fess",
      BannerPattern::PerPaleInverted => "Per Pale Inverted",
      BannerPattern::PerFessInverted => "Per Fess Inverted",
      BannerPattern::Bordure => "Bordure",
      BannerPattern::Gradient => "Gradient",
      BannerPattern::BaseGradient => "Base Gradient",
      BannerPattern::FlowerCharge => "Flower Charge",
      BannerPattern::CreeperCharge => "Creeper Charge",
      BannerPattern::SkullCharge => "Skull Charge",
      BannerPattern::Thing => "Thing",
      BannerPattern::Globe => "Globe",
      BannerPattern::Snout => "Snout",
      BannerPattern::Flow => "Flow",
      BannerPattern::Guster => "Guster",
      BannerPattern::FieldMasoned => "Field Masoned",
      BannerPattern::BordureIndented => "Bordure Indented",
    }
  }

  /// The stem of the pattern's picture in a pack, the same under
  /// `entity/banner` and `entity/shield`. APPROX (R652): which picture is
  /// which pattern is told from the pictures. Of the halves that the
  /// document calls inverted we take the lower one, as in Per Fess.
  pub fn file(self) -> &'static str {
    match self {
      BannerPattern::BaseDexterCanton => "square_bottom_left",
      BannerPattern::BaseSinisterCanton => "square_bottom_right",
      BannerPattern::ChiefDexterCanton => "square_top_left",
      BannerPattern::ChiefSinisterCanton => "square_top_right",
      BannerPattern::Base => "stripe_bottom",
      BannerPattern::Chief => "stripe_top",
      BannerPattern::PaleDexter => "stripe_left",
      BannerPattern::PaleSinister => "stripe_right",
      BannerPattern::Pale => "stripe_center",
      BannerPattern::Fess => "stripe_middle",
      BannerPattern::Bend => "stripe_downright",
      BannerPattern::BendSinister => "stripe_downleft",
      BannerPattern::Paly => "small_stripes",
      BannerPattern::Saltire => "cross",
      BannerPattern::Cross => "straight_cross",
      BannerPattern::Chevron => "triangle_bottom",
      BannerPattern::InvertedChevron => "triangle_top",
      BannerPattern::BaseIndented => "triangles_bottom",
      BannerPattern::ChiefIndented => "triangles_top",
      BannerPattern::PerBendSinister => "diagonal_left",
      BannerPattern::PerBendSinisterInverted => "diagonal_up_right",
      BannerPattern::PerBendInverted => "diagonal_up_left",
      BannerPattern::PerBend => "diagonal_right",
      BannerPattern::Roundel => "circle",
      BannerPattern::Lozenge => "rhombus",
      BannerPattern::PerPale => "half_vertical",
      BannerPattern::PerFess => "half_horizontal",
      BannerPattern::PerPaleInverted => "half_vertical_right",
      BannerPattern::PerFessInverted => "half_horizontal_bottom",
      BannerPattern::Bordure => "border",
      BannerPattern::Gradient => "gradient",
      BannerPattern::BaseGradient => "gradient_up",
      BannerPattern::FlowerCharge => "flower",
      BannerPattern::CreeperCharge => "creeper",
      BannerPattern::SkullCharge => "skull",
      BannerPattern::Thing => "mojang",
      BannerPattern::Globe => "globe",
      BannerPattern::Snout => "piglin",
      BannerPattern::Flow => "flow",
      BannerPattern::Guster => "guster",
      BannerPattern::FieldMasoned => "bricks",
      BannerPattern::BordureIndented => "curly_border",
    }
  }

  /// The item that the Loom needs for the pattern, or None for one of the
  /// 32 that need no item (L2741, L2742).
  pub fn item(self) -> Option<PatternItem> {
    PatternItem::ALL.into_iter().find(|item| item.pattern() == self)
  }

  /// The disk code of the pattern: its index in `ALL` (R652).
  ///
  /// # Panics
  ///
  /// When `ALL` does not list the pattern, which cannot happen.
  pub fn code(self) -> u8 {
    let index = BannerPattern::ALL
      .iter()
      .position(|p| *p == self)
      .expect("every banner pattern is listed in ALL");
    u8::try_from(index).expect("42 patterns fit a u8")
  }

  /// The pattern of a disk code, or None when no pattern has the code.
  pub fn from_code(code: u8) -> Option<BannerPattern> {
    BannerPattern::ALL.get(usize::from(code)).copied()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn r652_there_are_42_patterns_and_10_of_them_need_an_item() {
    let names: HashSet<&str> =
      BannerPattern::ALL.iter().map(|p| p.display_name()).collect();
    let files: HashSet<&str> =
      BannerPattern::ALL.iter().map(|p| p.file()).collect();
    assert_eq!((names.len(), files.len()), (42, 42), "no two alike");
    let (free, held) = BannerPattern::ALL.split_at(FREE_PATTERNS);
    assert!(free.iter().all(|p| p.item().is_none()), "32 need none");
    assert_eq!(held.len(), 10, "L2742");
    assert!(held.iter().all(|p| p.item().is_some()));
  }

  #[test]
  fn r652_a_pattern_code_is_its_place_and_reads_back() {
    for (i, pattern) in BannerPattern::ALL.into_iter().enumerate() {
      assert_eq!(usize::from(pattern.code()), i, "{pattern:?}");
      assert_eq!(BannerPattern::from_code(pattern.code()), Some(pattern));
    }
    assert_eq!(BannerPattern::BaseDexterCanton.code(), 0);
    assert_eq!(BannerPattern::BordureIndented.code(), 41);
    assert_eq!(BannerPattern::from_code(42), None);
  }

  #[test]
  fn r652_dexter_is_the_left_of_the_one_who_looks() {
    let file = |p: BannerPattern| p.file();
    assert_eq!(file(BannerPattern::PaleDexter), "stripe_left");
    assert_eq!(file(BannerPattern::PaleSinister), "stripe_right");
    assert_eq!(file(BannerPattern::ChiefDexterCanton), "square_top_left");
    // A bend falls from the dexter chief to the sinister base.
    assert_eq!(file(BannerPattern::Bend), "stripe_downright");
    assert_eq!(file(BannerPattern::BendSinister), "stripe_downleft");
  }
}
