//! RockKind: the stone and rock family (Spec 4.4.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One overworld stone or rock (Spec 4.4.1 (L1570-L1594)).
///
/// Nether and End rock, infested blocks, and the other DEFER rows
/// of 4.4.1 are absent (scope 4.4, R75).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RockKind {
  /// Stone (L1575).
  Stone,
  /// Cobblestone (L1576).
  Cobblestone,
  /// Mossy Cobblestone (L1576).
  MossyCobblestone,
  /// Smooth Stone (L1576).
  SmoothStone,
  /// Stone Bricks (L1575).
  StoneBricks,
  /// Mossy Stone Bricks (L1575).
  MossyStoneBricks,
  /// Cracked Stone Bricks (L1575).
  CrackedStoneBricks,
  /// Chiseled Stone Bricks (L1575).
  ChiseledStoneBricks,
  /// Granite (L1575).
  Granite,
  /// Polished Granite (L1575).
  PolishedGranite,
  /// Diorite (L1575).
  Diorite,
  /// Polished Diorite (L1575).
  PolishedDiorite,
  /// Andesite (L1575).
  Andesite,
  /// Polished Andesite (L1575).
  PolishedAndesite,
  /// Deepslate, with an axis (L1578).
  Deepslate,
  /// Cobbled Deepslate (L1578).
  CobbledDeepslate,
  /// Polished Deepslate (L1578).
  PolishedDeepslate,
  /// Deepslate Bricks (L1578).
  DeepslateBricks,
  /// Cracked Deepslate Bricks (L1578).
  CrackedDeepslateBricks,
  /// Deepslate Tiles (L1578).
  DeepslateTiles,
  /// Cracked Deepslate Tiles (L1578).
  CrackedDeepslateTiles,
  /// Chiseled Deepslate (L1578).
  ChiseledDeepslate,
  /// Tuff (L1580).
  Tuff,
  /// Polished Tuff (L1580).
  PolishedTuff,
  /// Chiseled Tuff (L1580).
  ChiseledTuff,
  /// Tuff Bricks (L1580).
  TuffBricks,
  /// Chiseled Tuff Bricks (L1580).
  ChiseledTuffBricks,
  /// Calcite (L1580).
  Calcite,
  /// Dripstone Block (L1580).
  DripstoneBlock,
  /// Sandstone (L1584).
  Sandstone,
  /// Chiseled Sandstone (L1584).
  ChiseledSandstone,
  /// Cut Sandstone (L1584).
  CutSandstone,
  /// Smooth Sandstone (L1576).
  SmoothSandstone,
  /// Red Sandstone (L1584).
  RedSandstone,
  /// Chiseled Red Sandstone (L1584).
  ChiseledRedSandstone,
  /// Cut Red Sandstone (L1584).
  CutRedSandstone,
  /// Smooth Red Sandstone (L1576).
  SmoothRedSandstone,
  /// Bricks (L1585).
  Bricks,
  /// Mud Bricks (L1585).
  MudBricks,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RockKind {
  /// Every member in declaration order.
  pub const ALL: [RockKind; 39] = [
    RockKind::Stone,
    RockKind::Cobblestone,
    RockKind::MossyCobblestone,
    RockKind::SmoothStone,
    RockKind::StoneBricks,
    RockKind::MossyStoneBricks,
    RockKind::CrackedStoneBricks,
    RockKind::ChiseledStoneBricks,
    RockKind::Granite,
    RockKind::PolishedGranite,
    RockKind::Diorite,
    RockKind::PolishedDiorite,
    RockKind::Andesite,
    RockKind::PolishedAndesite,
    RockKind::Deepslate,
    RockKind::CobbledDeepslate,
    RockKind::PolishedDeepslate,
    RockKind::DeepslateBricks,
    RockKind::CrackedDeepslateBricks,
    RockKind::DeepslateTiles,
    RockKind::CrackedDeepslateTiles,
    RockKind::ChiseledDeepslate,
    RockKind::Tuff,
    RockKind::PolishedTuff,
    RockKind::ChiseledTuff,
    RockKind::TuffBricks,
    RockKind::ChiseledTuffBricks,
    RockKind::Calcite,
    RockKind::DripstoneBlock,
    RockKind::Sandstone,
    RockKind::ChiseledSandstone,
    RockKind::CutSandstone,
    RockKind::SmoothSandstone,
    RockKind::RedSandstone,
    RockKind::ChiseledRedSandstone,
    RockKind::CutRedSandstone,
    RockKind::SmoothRedSandstone,
    RockKind::Bricks,
    RockKind::MudBricks,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      RockKind::Stone => "stone",
      RockKind::Cobblestone => "cobblestone",
      RockKind::MossyCobblestone => "mossy_cobblestone",
      RockKind::SmoothStone => "smooth_stone",
      RockKind::StoneBricks => "stone_bricks",
      RockKind::MossyStoneBricks => "mossy_stone_bricks",
      RockKind::CrackedStoneBricks => "cracked_stone_bricks",
      RockKind::ChiseledStoneBricks => "chiseled_stone_bricks",
      RockKind::Granite => "granite",
      RockKind::PolishedGranite => "polished_granite",
      RockKind::Diorite => "diorite",
      RockKind::PolishedDiorite => "polished_diorite",
      RockKind::Andesite => "andesite",
      RockKind::PolishedAndesite => "polished_andesite",
      RockKind::Deepslate => "deepslate",
      RockKind::CobbledDeepslate => "cobbled_deepslate",
      RockKind::PolishedDeepslate => "polished_deepslate",
      RockKind::DeepslateBricks => "deepslate_bricks",
      RockKind::CrackedDeepslateBricks => "cracked_deepslate_bricks",
      RockKind::DeepslateTiles => "deepslate_tiles",
      RockKind::CrackedDeepslateTiles => "cracked_deepslate_tiles",
      RockKind::ChiseledDeepslate => "chiseled_deepslate",
      RockKind::Tuff => "tuff",
      RockKind::PolishedTuff => "polished_tuff",
      RockKind::ChiseledTuff => "chiseled_tuff",
      RockKind::TuffBricks => "tuff_bricks",
      RockKind::ChiseledTuffBricks => "chiseled_tuff_bricks",
      RockKind::Calcite => "calcite",
      RockKind::DripstoneBlock => "dripstone_block",
      RockKind::Sandstone => "sandstone",
      RockKind::ChiseledSandstone => "chiseled_sandstone",
      RockKind::CutSandstone => "cut_sandstone",
      RockKind::SmoothSandstone => "smooth_sandstone",
      RockKind::RedSandstone => "red_sandstone",
      RockKind::ChiseledRedSandstone => "chiseled_red_sandstone",
      RockKind::CutRedSandstone => "cut_red_sandstone",
      RockKind::SmoothRedSandstone => "smooth_red_sandstone",
      RockKind::Bricks => "bricks",
      RockKind::MudBricks => "mud_bricks",
    }
  }

  /// Kinds with a stairs block, the v1 subset of Spec 4.4.2
  /// (L1601) (Smooth Stone, Cut Sandstone, and Cut Red Sandstone
  /// have a slab only).
  pub const WITH_STAIRS: [RockKind; 24] = [
    RockKind::Stone,
    RockKind::Cobblestone,
    RockKind::MossyCobblestone,
    RockKind::StoneBricks,
    RockKind::MossyStoneBricks,
    RockKind::Granite,
    RockKind::PolishedGranite,
    RockKind::Diorite,
    RockKind::PolishedDiorite,
    RockKind::Andesite,
    RockKind::PolishedAndesite,
    RockKind::Sandstone,
    RockKind::SmoothSandstone,
    RockKind::RedSandstone,
    RockKind::SmoothRedSandstone,
    RockKind::Bricks,
    RockKind::MudBricks,
    RockKind::CobbledDeepslate,
    RockKind::PolishedDeepslate,
    RockKind::DeepslateTiles,
    RockKind::DeepslateBricks,
    RockKind::Tuff,
    RockKind::PolishedTuff,
    RockKind::TuffBricks,
  ];

  /// Kinds with a slab block, the v1 subset of Spec 4.4.2 (L1601).
  pub const WITH_SLAB: [RockKind; 27] = [
    RockKind::Stone,
    RockKind::Cobblestone,
    RockKind::MossyCobblestone,
    RockKind::StoneBricks,
    RockKind::MossyStoneBricks,
    RockKind::Granite,
    RockKind::PolishedGranite,
    RockKind::Diorite,
    RockKind::PolishedDiorite,
    RockKind::Andesite,
    RockKind::PolishedAndesite,
    RockKind::Sandstone,
    RockKind::SmoothSandstone,
    RockKind::RedSandstone,
    RockKind::SmoothRedSandstone,
    RockKind::Bricks,
    RockKind::MudBricks,
    RockKind::CobbledDeepslate,
    RockKind::PolishedDeepslate,
    RockKind::DeepslateTiles,
    RockKind::DeepslateBricks,
    RockKind::Tuff,
    RockKind::PolishedTuff,
    RockKind::TuffBricks,
    RockKind::SmoothStone,
    RockKind::CutSandstone,
    RockKind::CutRedSandstone,
  ];

  /// Kinds with a wall block, the v1 subset of Spec 4.4.2 (L1600).
  pub const WITH_WALL: [RockKind; 18] = [
    RockKind::Cobblestone,
    RockKind::MossyCobblestone,
    RockKind::Bricks,
    RockKind::RedSandstone,
    RockKind::MossyStoneBricks,
    RockKind::Granite,
    RockKind::StoneBricks,
    RockKind::MudBricks,
    RockKind::Andesite,
    RockKind::Sandstone,
    RockKind::Diorite,
    RockKind::CobbledDeepslate,
    RockKind::PolishedDeepslate,
    RockKind::DeepslateBricks,
    RockKind::DeepslateTiles,
    RockKind::Tuff,
    RockKind::PolishedTuff,
    RockKind::TuffBricks,
  ];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_4_2_every_stairs_kind_also_has_a_slab() {
    for kind in RockKind::WITH_STAIRS {
      assert!(RockKind::WITH_SLAB.contains(&kind), "{kind:?}");
    }
  }

  #[test]
  fn spec_4_4_2_family_lists_have_no_duplicates() {
    for list in [
      &RockKind::WITH_STAIRS[..],
      &RockKind::WITH_SLAB[..],
      &RockKind::WITH_WALL[..],
    ] {
      for (i, a) in list.iter().enumerate() {
        assert!(!list[i + 1..].contains(a), "{a:?} listed twice");
      }
    }
  }
}
