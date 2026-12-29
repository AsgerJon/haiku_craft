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

/// One stone or rock block of the overworld, Nether, or End
/// (Spec 4.4.1 (L1570-L1594)).
///
/// The other DEFER rows of 4.4.1 are absent (scope 4.4, R75). The
/// infested blocks are built, but not the silverfish they release (R220).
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
  /// Blackstone (L1581).
  Blackstone,
  /// Polished Blackstone (L1581).
  PolishedBlackstone,
  /// Polished Blackstone Bricks (L1581).
  PolishedBlackstoneBricks,
  /// Cracked Polished Blackstone Bricks (L1581); worldgen
  /// cracking (L1127) is not built.
  CrackedPolishedBlackstoneBricks,
  /// Chiseled Polished Blackstone (L1581).
  ChiseledPolishedBlackstone,
  /// Gilded Blackstone (L1581); a rare drop of gold nuggets, else itself.
  GildedBlackstone,
  /// Basalt (L1582).
  Basalt,
  /// Polished Basalt (L1582).
  PolishedBasalt,
  /// Smooth Basalt (L1582); smelting (L2935) and geode shell
  /// (L883) are not built.
  SmoothBasalt,
  /// Netherrack (L1582); infiniburn (L90, L2023, R249).
  Netherrack,
  /// End Stone (L1583).
  EndStone,
  /// End Stone Bricks (L1583).
  EndStoneBricks,
  /// Purpur Block (L1583).
  PurpurBlock,
  /// Purpur Pillar, with an axis (L1583).
  PurpurPillar,
  /// Quartz Block (L1584).
  QuartzBlock,
  /// Chiseled Quartz Block (L1584).
  ChiseledQuartzBlock,
  /// Quartz Pillar, with an axis (L1584).
  QuartzPillar,
  /// Quartz Bricks (L1584).
  QuartzBricks,
  /// Smooth Quartz Block (L1576, L2935). Its textures are the Quartz
  /// Block's bottom file on every face (R219), since the pack has none of
  /// its own.
  SmoothQuartz,
  /// Infested Stone (L1577): looks like Stone and drops it (R220).
  InfestedStone,
  /// Infested Cobblestone (L1577): looks and drops like Cobblestone.
  InfestedCobblestone,
  /// Infested Stone Bricks (L1577): looks and drops like Stone Bricks.
  InfestedStoneBricks,
  /// Infested Mossy Stone Bricks (L1577): as Mossy Stone Bricks.
  InfestedMossyStoneBricks,
  /// Infested Cracked Stone Bricks (L1577): as Cracked Stone Bricks.
  InfestedCrackedStoneBricks,
  /// Infested Chiseled Stone Bricks (L1577): as Chiseled Stone Bricks.
  InfestedChiseledStoneBricks,
  /// Infested Deepslate (L1577), with an axis: as Deepslate.
  InfestedDeepslate,
  /// Prismarine (L1585).
  Prismarine,
  /// Prismarine Bricks (L1585).
  PrismarineBricks,
  /// Dark Prismarine (L1585).
  DarkPrismarine,
  /// Nether Bricks (L1585).
  NetherBricks,
  /// Red Nether Bricks (L1585).
  RedNetherBricks,
  /// Chiseled Nether Bricks (L1585).
  ChiseledNetherBricks,
  /// Cracked Nether Bricks (L1585); smelting (L2935) is not built.
  CrackedNetherBricks,
  /// Resin Bricks (L1585).
  ResinBricks,
  /// Chiseled Resin Bricks (L1585).
  ChiseledResinBricks,
  /// Sulfur (L1587).
  Sulfur,
  /// Polished Sulfur (L1587).
  PolishedSulfur,
  /// Sulfur Bricks (L1587).
  SulfurBricks,
  /// Chiseled Sulfur (L1587).
  ChiseledSulfur,
  /// Cinnabar (L1587).
  Cinnabar,
  /// Polished Cinnabar (L1587).
  PolishedCinnabar,
  /// Cinnabar Bricks (L1587).
  CinnabarBricks,
  /// Chiseled Cinnabar (L1587).
  ChiseledCinnabar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RockKind {
  /// Every member in declaration order.
  pub const ALL: [RockKind; 82] = [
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
    RockKind::Blackstone, // [L1581]
    RockKind::PolishedBlackstone, // [L1581]
    RockKind::PolishedBlackstoneBricks, // [L1581]
    RockKind::CrackedPolishedBlackstoneBricks, // [L1581]
    RockKind::ChiseledPolishedBlackstone, // [L1581]
    RockKind::GildedBlackstone, // [L1581]
    RockKind::Basalt, // [L1582]
    RockKind::PolishedBasalt, // [L1582]
    RockKind::SmoothBasalt, // [L1582]
    RockKind::Netherrack, // [L1582]
    RockKind::EndStone, // [L1583]
    RockKind::EndStoneBricks, // [L1583]
    RockKind::PurpurBlock, // [L1583]
    RockKind::PurpurPillar, // [L1583]
    RockKind::QuartzBlock, // [L1584]
    RockKind::ChiseledQuartzBlock, // [L1584]
    RockKind::QuartzPillar, // [L1584]
    RockKind::QuartzBricks, // [L1584]
    RockKind::SmoothQuartz, // [L1576]
    RockKind::InfestedStone, // [L1577]
    RockKind::InfestedCobblestone, // [L1577]
    RockKind::InfestedStoneBricks, // [L1577]
    RockKind::InfestedMossyStoneBricks, // [L1577]
    RockKind::InfestedCrackedStoneBricks, // [L1577]
    RockKind::InfestedChiseledStoneBricks, // [L1577]
    RockKind::InfestedDeepslate, // [L1577]
    RockKind::Prismarine, // [L1585]
    RockKind::PrismarineBricks, // [L1585]
    RockKind::DarkPrismarine, // [L1585]
    RockKind::NetherBricks, // [L1585]
    RockKind::RedNetherBricks, // [L1585]
    RockKind::ChiseledNetherBricks, // [L1585]
    RockKind::CrackedNetherBricks, // [L1585]
    RockKind::ResinBricks, // [L1585]
    RockKind::ChiseledResinBricks, // [L1585]
    RockKind::Sulfur, // [L1587]
    RockKind::PolishedSulfur, // [L1587]
    RockKind::SulfurBricks, // [L1587]
    RockKind::ChiseledSulfur, // [L1587]
    RockKind::Cinnabar, // [L1587]
    RockKind::PolishedCinnabar, // [L1587]
    RockKind::CinnabarBricks, // [L1587]
    RockKind::ChiseledCinnabar, // [L1587]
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
      RockKind::SmoothQuartz => "smooth_quartz",
      RockKind::InfestedStone => "infested_stone",
      RockKind::InfestedCobblestone => "infested_cobblestone",
      RockKind::InfestedStoneBricks => "infested_stone_bricks",
      RockKind::InfestedMossyStoneBricks => "infested_mossy_stone_bricks",
      RockKind::InfestedCrackedStoneBricks => {
        "infested_cracked_stone_bricks"
      }
      RockKind::InfestedChiseledStoneBricks => {
        "infested_chiseled_stone_bricks"
      }
      RockKind::InfestedDeepslate => "infested_deepslate",
      RockKind::RedSandstone => "red_sandstone",
      RockKind::ChiseledRedSandstone => "chiseled_red_sandstone",
      RockKind::CutRedSandstone => "cut_red_sandstone",
      RockKind::SmoothRedSandstone => "smooth_red_sandstone",
      RockKind::Bricks => "bricks",
      RockKind::MudBricks => "mud_bricks",
      RockKind::Blackstone => "blackstone",
      RockKind::PolishedBlackstone => "polished_blackstone",
      RockKind::PolishedBlackstoneBricks => "polished_blackstone_bricks",
      RockKind::CrackedPolishedBlackstoneBricks => {
        "cracked_polished_blackstone_bricks"
      }
      RockKind::ChiseledPolishedBlackstone => "chiseled_polished_blackstone",
      RockKind::GildedBlackstone => "gilded_blackstone",
      RockKind::Basalt => "basalt",
      RockKind::PolishedBasalt => "polished_basalt",
      RockKind::SmoothBasalt => "smooth_basalt",
      RockKind::Netherrack => "netherrack",
      RockKind::EndStone => "end_stone",
      RockKind::EndStoneBricks => "end_stone_bricks",
      RockKind::PurpurBlock => "purpur_block",
      RockKind::PurpurPillar => "purpur_pillar",
      RockKind::QuartzBlock => "quartz_block",
      RockKind::ChiseledQuartzBlock => "chiseled_quartz_block",
      RockKind::QuartzPillar => "quartz_pillar",
      RockKind::QuartzBricks => "quartz_bricks",
      RockKind::Prismarine => "prismarine",
      RockKind::PrismarineBricks => "prismarine_bricks",
      RockKind::DarkPrismarine => "dark_prismarine",
      RockKind::NetherBricks => "nether_bricks",
      RockKind::RedNetherBricks => "red_nether_bricks",
      RockKind::ChiseledNetherBricks => "chiseled_nether_bricks",
      RockKind::CrackedNetherBricks => "cracked_nether_bricks",
      RockKind::ResinBricks => "resin_bricks",
      RockKind::ChiseledResinBricks => "chiseled_resin_bricks",
      RockKind::Sulfur => "sulfur",
      RockKind::PolishedSulfur => "polished_sulfur",
      RockKind::SulfurBricks => "sulfur_bricks",
      RockKind::ChiseledSulfur => "chiseled_sulfur",
      RockKind::Cinnabar => "cinnabar",
      RockKind::PolishedCinnabar => "polished_cinnabar",
      RockKind::CinnabarBricks => "cinnabar_bricks",
      RockKind::ChiseledCinnabar => "chiseled_cinnabar",
    }
  }

  /// Kinds with a stairs block, the v1 subset of Spec 4.4.2
  /// (L1601) (Smooth Stone, Cut Sandstone, and Cut Red Sandstone
  /// have a slab only).
  pub const WITH_STAIRS: [RockKind; 43] = [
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
    RockKind::Blackstone, // [L1601]
    RockKind::PolishedBlackstone, // [L1601]
    RockKind::PolishedBlackstoneBricks, // [L1601]
    RockKind::EndStoneBricks, // [L1601]
    RockKind::PurpurBlock, // [L1601]
    RockKind::QuartzBlock, // [L1601]
    RockKind::SmoothQuartz, // [L1601], stairs (L2840)
    RockKind::Prismarine, // [L1601]
    RockKind::PrismarineBricks, // [L1601]
    RockKind::DarkPrismarine, // [L1601]
    RockKind::NetherBricks, // [L1601]
    RockKind::RedNetherBricks, // [L1601]
    RockKind::ResinBricks, // [L1601]
    RockKind::Sulfur, // [L1601]
    RockKind::PolishedSulfur, // [L1601]
    RockKind::SulfurBricks, // [L1601]
    RockKind::Cinnabar, // [L1601]
    RockKind::PolishedCinnabar, // [L1601]
    RockKind::CinnabarBricks, // [L1601]
  ];

  /// Kinds with a slab block, the v1 subset of Spec 4.4.2
  /// (L1599, L1601). APPROX rows copy the base values.
  pub const WITH_SLAB: [RockKind; 46] = [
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
    RockKind::Blackstone, // [L1599]
    RockKind::PolishedBlackstone, // [L1601]
    RockKind::PolishedBlackstoneBricks, // [L1599]
    RockKind::EndStoneBricks, // [L1601]
    RockKind::PurpurBlock, // [L1599]
    RockKind::QuartzBlock, // [L1599]
    RockKind::SmoothQuartz, // [L1599], slab (L2840)
    RockKind::Prismarine, // [L1601] APPROX: slab copies base values
    RockKind::PrismarineBricks, // [L1601] APPROX: slab copies base values
    RockKind::DarkPrismarine, // [L1601] APPROX: slab copies base values
    RockKind::NetherBricks, // [L1601] APPROX: slab copies base values
    RockKind::RedNetherBricks, // [L1601] APPROX: slab copies base values
    RockKind::ResinBricks, // [L1601] APPROX: slab copies base values
    RockKind::Sulfur, // [L1601] APPROX: slab copies base values
    RockKind::PolishedSulfur, // [L1601] APPROX: slab copies base values
    RockKind::SulfurBricks, // [L1601] APPROX: slab copies base values
    RockKind::Cinnabar, // [L1601] APPROX: slab copies base values
    RockKind::PolishedCinnabar, // [L1601] APPROX: slab copies base values
    RockKind::CinnabarBricks, // [L1601] APPROX: slab copies base values
  ];

  /// Kinds with a wall block, the v1 subset of Spec 4.4.2 (L1600).
  pub const WITH_WALL: [RockKind; 32] = [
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
    RockKind::Blackstone, // [L1600]
    RockKind::PolishedBlackstone, // [L1600]
    RockKind::PolishedBlackstoneBricks, // [L1600]
    RockKind::EndStoneBricks, // [L1600]
    RockKind::Prismarine, // [L1600]
    RockKind::NetherBricks, // [L1600]
    RockKind::RedNetherBricks, // [L1600]
    RockKind::ResinBricks, // [L1600]
    RockKind::Sulfur, // [L1600]
    RockKind::PolishedSulfur, // [L1600]
    RockKind::SulfurBricks, // [L1600]
    RockKind::Cinnabar, // [L1600]
    RockKind::PolishedCinnabar, // [L1600]
    RockKind::CinnabarBricks, // [L1600]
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
