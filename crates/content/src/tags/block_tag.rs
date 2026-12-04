//! BlockTag: the v1 block tags (Spec 4.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block tag of Spec 4.6, limited to v1 blocks.
///
/// The derived tags (`is_derived`) are filled from block rows; every
/// other tag from catalog/tags/block_tags.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockTag {
  /// Derived: rows with `mineable: Some(Pickaxe)` (L1782).
  MineablePickaxe,
  /// Derived: rows with `mineable: Some(Axe)` (L1779).
  MineableAxe,
  /// Derived: rows with `mineable: Some(Shovel)` (L1781).
  MineableShovel,
  /// Derived: rows with `mineable: Some(Hoe)` (L1780).
  MineableHoe,
  /// Derived: rows with `harvest_tier: Stone` (L1783).
  NeedsStoneTool,
  /// Derived: rows with `harvest_tier: Iron` (L1783).
  NeedsIronTool,
  /// Derived: rows with `harvest_tier: Diamond` (L1783).
  NeedsDiamondTool,
  /// Swords mine these at 1.5 (L1784)(L2485).
  SwordEfficient,
  /// Shears mine these at 5: wool, carpets, wool slabs, and wool stairs
  /// (L1784)(L2446) (leaves, at 15, use `Leaves`).
  ShearsEfficient,
  /// Shears mine these at 2: Vine and Glow Lichen (L1784)(L2446).
  ShearsMinor,
  /// Derived: rows with the `REPLACEABLE` flag (L1792).
  Replaceable,
  /// Every log, wood, and stripped form; prevents leaf decay (L1796).
  Logs,
  /// Leaves (L1788).
  Leaves,
  /// Planks (L1788).
  Planks,
  /// Saplings (L1788).
  Saplings,
  /// Small flowers (L1788).
  SmallFlowers,
  /// Tall flowers (L1788).
  TallFlowers,
  /// Crops (L1788).
  Crops,
  /// Derived: rows with the `CLIMBABLE` flag (L1788).
  Climbable,
  /// Landing here resets fall distance (L1802).
  FallDamageResetting,
  /// Fire above never burns out (Overworld) (L1800).
  Infiniburn,
  /// May stand on farmland (L1795).
  MaintainsFarmland,
  /// Dirt-type ground (L1788).
  Dirt,
  /// Sand (L1788).
  Sand,
  /// Ice (L1788).
  Ice,
  /// Wool (L1788).
  Wool,
  /// Wool carpets (L1788).
  WoolCarpets,
  /// Beds (L1788).
  Beds,
  /// Candles, the plain one and the 16 dyed (L1788, L1709). R235.
  Candles,
  /// Shulker boxes, the plain one and the 16 dyed (L1788, L1712). R237.
  ShulkerBoxes,
  /// Fences (L1788).
  Fences,
  /// Fence gates (L1788).
  FenceGates,
  /// Walls (L1788).
  Walls,
  /// Slabs (L1788).
  Slabs,
  /// Stairs (L1788).
  Stairs,
  /// Stone that ore and carvers replace (Spec 2.8).
  BaseStoneOverworld,
  /// Animals may spawn on these (L1799).
  AnimalsSpawnableOn,
  /// Features never overwrite these (Spec 2.10).
  FeaturesCannotReplace,
  /// Snow layers cannot sit on these (L1611).
  SnowLayerCannotSurviveOn,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockTag {
  /// Every member in declaration order.
  pub const ALL: [BlockTag; 39] = [
    BlockTag::MineablePickaxe,
    BlockTag::MineableAxe,
    BlockTag::MineableShovel,
    BlockTag::MineableHoe,
    BlockTag::NeedsStoneTool,
    BlockTag::NeedsIronTool,
    BlockTag::NeedsDiamondTool,
    BlockTag::SwordEfficient,
    BlockTag::ShearsEfficient,
    BlockTag::ShearsMinor,
    BlockTag::Replaceable,
    BlockTag::Logs,
    BlockTag::Leaves,
    BlockTag::Planks,
    BlockTag::Saplings,
    BlockTag::SmallFlowers,
    BlockTag::TallFlowers,
    BlockTag::Crops,
    BlockTag::Climbable,
    BlockTag::FallDamageResetting,
    BlockTag::Infiniburn,
    BlockTag::MaintainsFarmland,
    BlockTag::Dirt,
    BlockTag::Sand,
    BlockTag::Ice,
    BlockTag::Wool,
    BlockTag::WoolCarpets,
    BlockTag::Beds,
    BlockTag::Candles,
    BlockTag::ShulkerBoxes,
    BlockTag::Fences,
    BlockTag::FenceGates,
    BlockTag::Walls,
    BlockTag::Slabs,
    BlockTag::Stairs,
    BlockTag::BaseStoneOverworld,
    BlockTag::AnimalsSpawnableOn,
    BlockTag::FeaturesCannotReplace,
    BlockTag::SnowLayerCannotSurviveOn,
  ];

  /// Whether the registry fills the tag from block rows, so a tag
  /// table must not list it.
  pub fn is_derived(self) -> bool {
    matches!(
      self,
      BlockTag::MineablePickaxe
        | BlockTag::MineableAxe
        | BlockTag::MineableShovel
        | BlockTag::MineableHoe
        | BlockTag::NeedsStoneTool
        | BlockTag::NeedsIronTool
        | BlockTag::NeedsDiamondTool
        | BlockTag::Replaceable
        | BlockTag::Climbable
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
