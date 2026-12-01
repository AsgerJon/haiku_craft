//! SmallFlower: the v1 one-block flowers (Spec 4.4.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A one-block flower of Spec 4.4.7 (L1685) that v1 grows or crafts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SmallFlower {
  /// Dandelion (L1685).
  Dandelion,
  /// Poppy (L1685).
  Poppy,
  /// Blue Orchid (L1685).
  BlueOrchid,
  /// Allium (L1685).
  Allium,
  /// Azure Bluet (L1685).
  AzureBluet,
  /// Red Tulip (L1685).
  RedTulip,
  /// Orange Tulip (L1685).
  OrangeTulip,
  /// White Tulip (L1685).
  WhiteTulip,
  /// Pink Tulip (L1685).
  PinkTulip,
  /// Oxeye Daisy (L1685).
  OxeyeDaisy,
  /// Cornflower (L1685).
  Cornflower,
  /// Lily of the Valley (L1685).
  LilyOfTheValley,
  /// Torchflower (Spec 4.4.7 (L1685)). Its stew effect and its seed crop
  /// are not built (R206).
  Torchflower,
  /// Golden Dandelion, crafted from a Dandelion (Spec 4.4.7 (L1685),
  /// 7.2.3 (L2853)).
  GoldenDandelion,
  /// Wither Rose (Spec 4.4.7 (L1685)). It sits on dirt-type ground or on
  /// Netherrack, Soul Sand, and Soul Soil (R259). Its stew effect and its
  /// harm to creatures that touch it are not built (R259).
  WitherRose,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SmallFlower {
  /// Every member in declaration order.
  pub const ALL: [SmallFlower; 15] = [
    SmallFlower::Dandelion,
    SmallFlower::Poppy,
    SmallFlower::BlueOrchid,
    SmallFlower::Allium,
    SmallFlower::AzureBluet,
    SmallFlower::RedTulip,
    SmallFlower::OrangeTulip,
    SmallFlower::WhiteTulip,
    SmallFlower::PinkTulip,
    SmallFlower::OxeyeDaisy,
    SmallFlower::Cornflower,
    SmallFlower::LilyOfTheValley,
    SmallFlower::Torchflower,
    SmallFlower::GoldenDandelion,
    SmallFlower::WitherRose,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      SmallFlower::Dandelion => "dandelion",
      SmallFlower::Poppy => "poppy",
      SmallFlower::BlueOrchid => "blue_orchid",
      SmallFlower::Allium => "allium",
      SmallFlower::AzureBluet => "azure_bluet",
      SmallFlower::RedTulip => "red_tulip",
      SmallFlower::OrangeTulip => "orange_tulip",
      SmallFlower::WhiteTulip => "white_tulip",
      SmallFlower::PinkTulip => "pink_tulip",
      SmallFlower::OxeyeDaisy => "oxeye_daisy",
      SmallFlower::Cornflower => "cornflower",
      SmallFlower::LilyOfTheValley => "lily_of_the_valley",
      SmallFlower::Torchflower => "torchflower",
      SmallFlower::GoldenDandelion => "golden_dandelion",
      SmallFlower::WitherRose => "wither_rose",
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
  fn r259_the_wither_rose_is_a_small_flower_named_wither_rose() {
    assert_eq!(SmallFlower::ALL.len(), 15, "the v1 small flowers (R259)");
    assert!(SmallFlower::ALL.contains(&SmallFlower::WitherRose));
    assert_eq!(SmallFlower::WitherRose.name(), "wither_rose");
  }
}
