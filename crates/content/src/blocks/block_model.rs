//! BlockModel: the geometry family of a block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PropertyKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Keys of a slab (L1598).
const SLAB_KEYS: [PropertyKey; 2] =
  [PropertyKey::SlabType, PropertyKey::Waterlogged];

/// Keys of stairs (L1597).
const STAIRS_KEYS: [PropertyKey; 4] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::Half,
  PropertyKey::StairsShape,
  PropertyKey::Waterlogged,
];

/// Keys of a fence or pane: four connections (L1557).
const CONNECTED_KEYS: [PropertyKey; 5] = [
  PropertyKey::North,
  PropertyKey::East,
  PropertyKey::South,
  PropertyKey::West,
  PropertyKey::Waterlogged,
];

/// Keys of a fence gate (L1659).
const GATE_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::Open,
  PropertyKey::InWall,
];

/// Keys of a wall (L1600).
const WALL_KEYS: [PropertyKey; 6] = [
  PropertyKey::Up,
  PropertyKey::WallNorth,
  PropertyKey::WallEast,
  PropertyKey::WallSouth,
  PropertyKey::WallWest,
  PropertyKey::Waterlogged,
];

/// Keys of a bed (L1530).
const BED_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::BedPart,
  PropertyKey::Occupied,
];

/// Keys of a chest (L1741).
const CHEST_KEYS: [PropertyKey; 3] = [
  PropertyKey::HorizontalFacing,
  PropertyKey::ChestType,
  PropertyKey::Waterlogged,
];

/// Keys of a ladder: wall side and water (L1512).
const LADDER_KEYS: [PropertyKey; 2] =
  [PropertyKey::HorizontalFacing, PropertyKey::Waterlogged];

/// Keys of a lantern (L1564).
const LANTERN_KEYS: [PropertyKey; 2] =
  [PropertyKey::Hanging, PropertyKey::Waterlogged];

/// Keys of a vine: the faces it covers (L1687)(L1518).
const VINE_KEYS: [PropertyKey; 5] = [
  PropertyKey::Up,
  PropertyKey::North,
  PropertyKey::East,
  PropertyKey::South,
  PropertyKey::West,
];

/// Keys of a cocoa pod: the side its log is on, and its age (L1687).
const COCOA_KEYS: [PropertyKey; 2] =
  [PropertyKey::HorizontalFacing, PropertyKey::Age];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a block's shapes and mesh are built from its state (Spec 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockModel {
  /// Not drawn and without boxes (air).
  Invisible,
  /// A full cube.
  Cube,
  /// A full cube with an axis (logs).
  Column,
  /// Crossed planes without collision (plants, saplings) (L1565).
  Cross,
  /// A crop whose outline grows with `Age` (L1565).
  Crop,
  /// A slab (L1552).
  Slab,
  /// Stairs (L1553).
  Stairs,
  /// A fence: post and arms, tall collision (L1557).
  Fence,
  /// A fence gate (L1555).
  FenceGate,
  /// A wall (L1556).
  Wall,
  /// A pane or bars (L1557).
  Pane,
  /// A carpet, 1 high (L1558).
  Carpet,
  /// Snow layers (L1559).
  SnowLayer,
  /// A fluid surface without boxes (Spec 5.2.1).
  Fluid,
  /// A standing torch (L1564).
  Torch,
  /// A torch on a wall (L1564).
  WallTorch,
  /// A ladder against a wall (L1564).
  Ladder,
  /// A bed half, 9 high (L1564).
  Bed,
  /// A chest, 14 high (L1563).
  Chest,
  /// A cactus (L1561).
  Cactus,
  /// A lantern (L1564).
  Lantern,
  /// Fire, without boxes (Spec 5.5.1).
  Fire,
  /// Farmland and Dirt Path, 15 high (L1560).
  Farmland,
  /// A crop stem whose outline grows with `Age` (L1689).
  Stem,
  /// A chain: a thin rod along its `Axis` (L1557).
  Chain,
  /// A lightning rod: a thin rod along its `Facing` (L1718).
  Rod,
  /// A vine: thin panels on the faces it covers, no collision (L1687).
  Vine,
  /// A lily pad: 14 wide and flat, on water (L1561).
  LilyPad,
  /// A cocoa pod on the side of a log, larger with `Age` (L1687).
  Cocoa,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockModel {
  /// The keys every block of this model must declare.
  ///
  /// The registry panics when a row omits one, since the shapes read
  /// them.
  pub fn required_keys(self) -> &'static [PropertyKey] {
    match self {
      BlockModel::Column => &[PropertyKey::Axis],
      BlockModel::Crop | BlockModel::Stem => &[PropertyKey::Age],
      BlockModel::Slab => &SLAB_KEYS,
      BlockModel::Stairs => &STAIRS_KEYS,
      BlockModel::Fence | BlockModel::Pane => &CONNECTED_KEYS,
      BlockModel::FenceGate => &GATE_KEYS,
      BlockModel::Wall => &WALL_KEYS,
      BlockModel::SnowLayer => &[PropertyKey::Layers],
      BlockModel::Fluid => &[PropertyKey::Level],
      BlockModel::WallTorch => &[PropertyKey::HorizontalFacing],
      BlockModel::Ladder => &LADDER_KEYS,
      BlockModel::Bed => &BED_KEYS,
      BlockModel::Chest => &CHEST_KEYS,
      BlockModel::Lantern => &LANTERN_KEYS,
      BlockModel::Chain => &[PropertyKey::Axis],
      BlockModel::Rod => &[PropertyKey::Facing],
      BlockModel::Vine => &VINE_KEYS,
      BlockModel::Cocoa => &COCOA_KEYS,
      BlockModel::Invisible
      | BlockModel::Cube
      | BlockModel::Cross
      | BlockModel::Carpet
      | BlockModel::Torch
      | BlockModel::Cactus
      | BlockModel::Farmland
      | BlockModel::Fire
      | BlockModel::LilyPad => &[],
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
  fn spec_4_4_2_stairs_need_facing_half_shape_and_water() {
    assert_eq!(BlockModel::Stairs.required_keys().len(), 4);
    assert!(BlockModel::Cube.required_keys().is_empty());
  }

  #[test]
  fn spec_4_3_the_new_shapes_read_their_keys() {
    assert_eq!(BlockModel::Chain.required_keys(), &[PropertyKey::Axis]);
    assert_eq!(BlockModel::Rod.required_keys(), &[PropertyKey::Facing]);
    assert_eq!(BlockModel::Vine.required_keys().len(), 5);
    assert_eq!(BlockModel::Cocoa.required_keys().len(), 2);
    assert!(BlockModel::Fire.required_keys().is_empty());
  }
}
