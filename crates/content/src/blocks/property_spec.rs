//! PropertySpec: one property of a block and its value range.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PropertyKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Axis with default Y (`Axis::index` 1).
const AXIS_Y: PropertySpec = PropertySpec::new(PropertyKey::Axis, 0, 2, 1);

/// Horizontal facing with default north (index 0).
const FACING_NORTH: PropertySpec =
  PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0);

/// Waterlogged, default false.
const DRY: PropertySpec =
  PropertySpec::flag(PropertyKey::Waterlogged, false);

/// Sapling stage, default 0.
const STAGE: PropertySpec = PropertySpec::new(PropertyKey::Stage, 0, 1, 0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One entry of a block's property schema (architecture 4.1).
///
/// The schema is the ordered list `BlockDef.properties`; the last
/// property varies fastest in the state numbering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PropertySpec {
  /// Which property.
  pub key: PropertyKey,
  /// Smallest stored value.
  pub min: u8,
  /// Largest stored value.
  pub max: u8,
  /// Value of the block's default state.
  pub default: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PropertySpec {
  /// A spec with an explicit range and default.
  pub const fn new(
    key: PropertyKey,
    min: u8,
    max: u8,
    default: u8,
  ) -> PropertySpec {
    PropertySpec {
      key,
      min,
      max,
      default,
    }
  }

  /// A boolean property (0 false, 1 true) with the given default.
  pub const fn flag(key: PropertyKey, default: bool) -> PropertySpec {
    PropertySpec {
      key,
      min: 0,
      max: 1,
      default: default as u8,
    }
  }

  /// How many values the property takes.
  pub fn count(&self) -> u16 {
    u16::from(self.max) - u16::from(self.min) + 1
  }

  /// Whether `v` lies in `min..=max`.
  pub fn contains(&self, v: u8) -> bool {
    (self.min..=self.max).contains(&v)
  }

  /// Checks the spec against the key's bounds.
  ///
  /// # Panics
  ///
  /// When `min > max`, the default lies outside the range, the range
  /// leaves the key's bounds, or a boolean or enumerated key does not
  /// use its full range. `owner` names the block in the message.
  pub fn validate(&self, owner: &str) {
    let (lo, hi) = self.key.bounds();
    assert!(
      self.min <= self.max,
      "{owner}: {:?} has min {} above max {}",
      self.key,
      self.min,
      self.max
    );
    assert!(
      self.contains(self.default),
      "{owner}: {:?} default {} is outside {}..={}",
      self.key,
      self.default,
      self.min,
      self.max
    );
    assert!(
      lo <= self.min && self.max <= hi,
      "{owner}: {:?} range {}..={} leaves its bounds {lo}..={hi}",
      self.key,
      self.min,
      self.max
    );
    if !self.key.is_integer() {
      assert!(
        self.min == lo && self.max == hi,
        "{owner}: {:?} must use its whole range {lo}..={hi}",
        self.key
      );
    }
  }
}

/// The shared schemas catalog rows use (Spec 4.2 and the family lines).
///
/// Defaults are ours where the spec states none (README, APPROX).
impl PropertySpec {
  /// Log and pillar axis, default Y (L1523)(L1646).
  pub const AXIS: &'static [PropertySpec] = &[AXIS_Y];

  /// Four-way facing, default north (L1524).
  pub const HORIZONTAL_FACING: &'static [PropertySpec] = &[FACING_NORTH];

  /// Furnace family: facing and lit (L1727)(L1737).
  pub const FURNACE: &'static [PropertySpec] =
    &[FACING_NORTH, PropertySpec::flag(PropertyKey::Lit, false)];

  /// Lit only (Redstone Ore) (L1638).
  pub const LIT: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Lit, false)];

  /// Snowy only (Grass Block) (L1605).
  pub const SNOWY: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Snowy, false)];

  /// Waterlogged only (L1512).
  pub const WATERLOGGED: &'static [PropertySpec] = &[DRY];

  /// Slab: type, default bottom, and water (L1598).
  pub const SLAB: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::SlabType, 0, 2, 0), DRY];

  /// Stairs: facing, half, shape, water (L1597).
  pub const STAIRS: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::Half, 0, 1, 0),
    PropertySpec::new(PropertyKey::StairsShape, 0, 4, 0),
    DRY,
  ];

  /// Wall: post (default shown), four sides, water (L1600).
  pub const WALL: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Up, true),
    PropertySpec::new(PropertyKey::WallNorth, 0, 2, 0),
    PropertySpec::new(PropertyKey::WallEast, 0, 2, 0),
    PropertySpec::new(PropertyKey::WallSouth, 0, 2, 0),
    PropertySpec::new(PropertyKey::WallWest, 0, 2, 0),
    DRY,
  ];

  /// Fences, panes, and bars: four connections and water (L1557).
  pub const CONNECTED: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::North, false),
    PropertySpec::flag(PropertyKey::East, false),
    PropertySpec::flag(PropertyKey::South, false),
    PropertySpec::flag(PropertyKey::West, false),
    DRY,
  ];

  /// Fence gate: facing, open, in wall (L1659) (powered is SHOULD).
  pub const FENCE_GATE: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::flag(PropertyKey::Open, false),
    PropertySpec::flag(PropertyKey::InWall, false),
  ];

  /// Leaves: distance 1 to 7 (default 7), persistent, water (L1675).
  pub const LEAVES: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Distance, 1, 7, 7),
    PropertySpec::flag(PropertyKey::Persistent, false),
    DRY,
  ];

  /// Sapling: stage 0 to 1 (L1679).
  pub const SAPLING: &'static [PropertySpec] = &[STAGE];

  /// Mangrove Propagule: stage, and whether it hangs (L1679).
  pub const PROPAGULE: &'static [PropertySpec] =
    &[STAGE, PropertySpec::flag(PropertyKey::Hanging, false)];

  /// Age 0 to 7: Wheat, Carrots, Potatoes, both stems (L1689).
  pub const AGE_7: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 7, 0)];

  /// Age 0 to 3: Beetroots (L1689).
  pub const AGE_3: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 3, 0)];

  /// Age 0 to 15: Cactus, Sugar Cane (L1687), Fire (L2017).
  pub const AGE_15: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 15, 0)];

  /// Two-block plants: lower or upper half (L1525).
  pub const TALL_PLANT: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::DoubleBlockHalf, 0, 1, 0)];

  /// Snow: 1 to 8 layers (L1611).
  pub const SNOW_LAYER: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Layers, 1, 8, 1)];

  /// Water and Lava: level 0 (source) to 15 (L1520).
  pub const FLUID: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Level, 0, 15, 0)];

  /// Farmland: moisture 0 to 7 (L1607).
  pub const FARMLAND: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Moisture, 0, 7, 0)];

  /// Bed: facing, part (default foot), occupied (L1530)(L1711).
  pub const BED: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::BedPart, 0, 1, 0),
    PropertySpec::flag(PropertyKey::Occupied, false),
  ];

  /// Chest: facing, type (default single), water (L1741).
  pub const CHEST: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::ChestType, 0, 2, 0),
    DRY,
  ];

  /// Ladder: the facing away from its wall, and water (L1564).
  pub const LADDER: &'static [PropertySpec] = &[FACING_NORTH, DRY];

  /// Lantern: hanging and water (L1564).
  pub const LANTERN: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Hanging, false), DRY];

  /// Chain: axis, default Y, and water (L1557)(L1512).
  pub const CHAIN: &'static [PropertySpec] = &[AXIS_Y, DRY];

  /// Lightning rod: six-way facing, default up, and water (L1718).
  /// APPROX: L1718 states no properties; powered is redstone (DEFER).
  pub const ROD: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Facing, 0, 5, 1), DRY];

  /// Vine: the top and four side faces it covers, none by default
  /// (L1518)(L1687).
  pub const VINE: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Up, false),
    PropertySpec::flag(PropertyKey::North, false),
    PropertySpec::flag(PropertyKey::East, false),
    PropertySpec::flag(PropertyKey::South, false),
    PropertySpec::flag(PropertyKey::West, false),
  ];

  /// Huge mushroom blocks: six cap faces, all shown by default (L1518).
  pub const MUSHROOM_BLOCK: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Up, true),
    PropertySpec::flag(PropertyKey::Down, true),
    PropertySpec::flag(PropertyKey::North, true),
    PropertySpec::flag(PropertyKey::East, true),
    PropertySpec::flag(PropertyKey::South, true),
    PropertySpec::flag(PropertyKey::West, true),
  ];

  /// Wildflowers: facing and 1 to 4 flowers (L1520)(L1685).
  pub const FLOWER_BED: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::FlowerAmount, 1, 4, 1),
  ];

  /// Leaf Litter: facing and 1 to 4 segments (L1520)(L1685).
  pub const LEAF_LITTER: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::SegmentAmount, 1, 4, 1),
  ];

  /// Cocoa: the side its log is on, and age 0 to 2 (L1687).
  pub const COCOA: &'static [PropertySpec] =
    &[FACING_NORTH, PropertySpec::new(PropertyKey::Age, 0, 2, 0)];

  /// Age 0 to 25: the Kelp tip (L1520)(L1687).
  pub const AGE_25: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 25, 0)];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_2_every_shared_schema_is_valid() {
    let schemas: [&[PropertySpec]; 33] = [
      PropertySpec::AXIS,
      PropertySpec::HORIZONTAL_FACING,
      PropertySpec::FURNACE,
      PropertySpec::LIT,
      PropertySpec::SNOWY,
      PropertySpec::WATERLOGGED,
      PropertySpec::SLAB,
      PropertySpec::STAIRS,
      PropertySpec::WALL,
      PropertySpec::CONNECTED,
      PropertySpec::FENCE_GATE,
      PropertySpec::LEAVES,
      PropertySpec::SAPLING,
      PropertySpec::PROPAGULE,
      PropertySpec::AGE_7,
      PropertySpec::AGE_3,
      PropertySpec::AGE_15,
      PropertySpec::TALL_PLANT,
      PropertySpec::SNOW_LAYER,
      PropertySpec::FLUID,
      PropertySpec::FARMLAND,
      PropertySpec::BED,
      PropertySpec::CHEST,
      PropertySpec::LADDER,
      PropertySpec::LANTERN,
      PropertySpec::CHAIN,
      PropertySpec::ROD,
      PropertySpec::VINE,
      PropertySpec::MUSHROOM_BLOCK,
      PropertySpec::FLOWER_BED,
      PropertySpec::LEAF_LITTER,
      PropertySpec::COCOA,
      PropertySpec::AGE_25,
    ];
    for schema in schemas {
      for spec in schema {
        spec.validate("shared schema");
      }
    }
  }

  #[test]
  fn count_spans_min_to_max() {
    let age = PropertySpec::new(PropertyKey::Age, 0, 7, 0);
    assert_eq!(age.count(), 8);
    assert_eq!(PropertySpec::flag(PropertyKey::Lit, true).default, 1);
  }

  #[test]
  fn spec_4_2_valid_specs_pass() {
    PropertySpec::new(PropertyKey::Layers, 1, 8, 1).validate("snow");
    PropertySpec::new(PropertyKey::Axis, 0, 2, 1).validate("log");
    PropertySpec::new(PropertyKey::Age, 0, 3, 0).validate("beetroots");
  }

  #[test]
  #[should_panic(expected = "leaves its bounds")]
  fn spec_4_2_layers_cannot_reach_zero() {
    PropertySpec::new(PropertyKey::Layers, 0, 8, 1).validate("snow");
  }

  #[test]
  #[should_panic(expected = "default 9 is outside")]
  fn default_must_lie_in_range() {
    PropertySpec::new(PropertyKey::Age, 0, 7, 9).validate("wheat");
  }

  #[test]
  #[should_panic(expected = "whole range")]
  fn enumerated_keys_use_their_whole_range() {
    PropertySpec::new(PropertyKey::Facing, 0, 3, 0).validate("furnace");
  }
}
