//! PropertySpec: one property of a block and its value range.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{GATE_HEART, TALLY_HEART};

use crate::PropertyKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Axis with default Y (`Axis::index` 1).
const AXIS_Y: PropertySpec = PropertySpec::new(PropertyKey::Axis, 0, 2, 1);

/// Horizontal facing with default north (index 0).
const FACING_NORTH: PropertySpec =
  PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0);

/// Six-way facing with default north (index 2), APPROX (R234: the spec
/// gives no default facing for the Dispenser, Dropper, or Observer).
const FACING_SIX_NORTH: PropertySpec =
  PropertySpec::new(PropertyKey::Facing, 0, 5, 2);

/// Waterlogged, default false.
const DRY: PropertySpec =
  PropertySpec::flag(PropertyKey::Waterlogged, false);

/// Sapling stage, default 0.
const STAGE: PropertySpec = PropertySpec::new(PropertyKey::Stage, 0, 1, 0);

/// Copper wax, default unwaxed (R421). APPROX: the spec gives no default.
const WAXED: PropertySpec = PropertySpec::flag(PropertyKey::Waxed, false);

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

  /// Redstone Torch: lit, default on (L2180; R303). Its unlit form is 0.
  pub const REDSTONE_TORCH: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Lit, true)];

  /// Redstone Wall Torch: facing, and lit, default on (L2183; R303).
  pub const REDSTONE_WALL_TORCH: &'static [PropertySpec] =
    &[FACING_NORTH, PropertySpec::flag(PropertyKey::Lit, true)];

  /// End Portal Frame: the eye, default empty (L1518, R229). APPROX: the
  /// spec gives no default for the eye, so empty is ours.
  pub const END_PORTAL_FRAME: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Eye, false)];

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

  /// Fence gate: facing, open, in wall, and powered, the input that the gate
  /// saw last (L1659; R625).
  pub const FENCE_GATE: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::flag(PropertyKey::Open, false),
    PropertySpec::flag(PropertyKey::InWall, false),
    PropertySpec::flag(PropertyKey::Powered, false),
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

  /// Age 0 to 3: Beetroots (L1689), Nether Wart (L1687, R256).
  pub const AGE_3: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 3, 0)];

  /// Age 0 to 15: Cactus, Sugar Cane (L1687), Fire (L2017).
  pub const AGE_15: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 15, 0)];

  /// Age 0 to 5: Chorus Flower (L1687), default 0. R252. APPROX: the spec
  /// says the flower grows up to five-stage branches, read here as the
  /// five stages after age 0, so the range is 0 to 5.
  pub const AGE_5: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 5, 0)];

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

  /// Composter: the level 0 to 8, default 0 (L1520, L1741). The level is
  /// the fill (R231), which only a farmer raises (R575).
  pub const COMPOSTER: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Level, 0, 8, 0)];

  /// Bee Nest and Beehive: facing, default north (APPROX, R232: the spec
  /// gives no facing), and the honey level 0 to 5, default 0 (L1520,
  /// L1741).
  pub const HONEY_NEST: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::HoneyLevel, 0, 5, 0),
  ];

  /// Barrel: the six-way facing (toward the one who places it, R682),
  /// default up, and the open state (L1741, L1767; R223).
  pub const BARREL: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Facing, 0, 5, 1),
    PropertySpec::flag(PropertyKey::Open, false),
  ];

  /// Shulker Box: the six-way facing, which is the way its lid opens, away
  /// from what it was set against, default up (the owner, R681), and the
  /// open state (L1767; R237), default false (APPROX: the spec gives no
  /// default open state). A box has no waterlogged key, as the spec names
  /// none. A chunk file keeps the facing under another word
  /// (`saved_state.rs` of the world crate).
  pub const SHULKER_BOX: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Facing, 0, 5, 1),
    PropertySpec::flag(PropertyKey::Open, false),
  ];

  /// Dispenser, Dropper, and Observer: the six-way facing, default north
  /// (L1741 for the Dispenser and Dropper, 5.10; 5.8.3 for the Observer;
  /// R234). The default is APPROX.
  pub const SIX_WAY_NORTH: &'static [PropertySpec] = &[FACING_SIX_NORTH];

  /// Dispenser, Dropper, and Crafter: the six-way facing, default north
  /// (APPROX, R234), and triggered, off by default (L2272; R307). APPROX:
  /// the default off is ours, as the spec names no default.
  pub const TRIGGERED_SIX_WAY: &'static [PropertySpec] = &[
    FACING_SIX_NORTH,
    PropertySpec::flag(PropertyKey::Triggered, false),
  ];

  /// Observer: the six-way facing, default north (APPROX, R234), and
  /// powered, off by default (L2194; R305). The powered state is its 2 tick
  /// pulse from the back (5.8.3). APPROX: the default is ours.
  pub const OBSERVER: &'static [PropertySpec] = &[
    FACING_SIX_NORTH,
    PropertySpec::flag(PropertyKey::Powered, false),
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

  /// Sculk Vein: the six faces it covers, none by default (L6081; R680). The
  /// floor comes last. A vein that was saved without it lies on none.
  pub const SCULK_VEIN: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Up, false),
    PropertySpec::flag(PropertyKey::North, false),
    PropertySpec::flag(PropertyKey::East, false),
    PropertySpec::flag(PropertyKey::South, false),
    PropertySpec::flag(PropertyKey::West, false),
    PropertySpec::flag(PropertyKey::Down, false),
  ];

  /// Sculk Catalyst: whether it blooms, at rest by default and when it was
  /// saved without the key (L6129; R679).
  pub const SCULK_CATALYST: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Bloom, false)];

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

  /// Candles: 1 to 4 per block, default 1, unlit, and water (L1709,
  /// L1520, L1512). R235. APPROX: the spec gives the range only, so the
  /// default count 1 and the default unlit state are ours.
  pub const CANDLES: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Candles, 1, 4, 1),
    PropertySpec::flag(PropertyKey::Lit, false),
    DRY,
  ];

  /// Sea Pickle: 1 to 4 pickles, default 1, and water (L1520, L1512,
  /// L1734). R238. APPROX: the spec gives the range only, so the default
  /// count 1 and the default dry state are ours.
  pub const SEA_PICKLE: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Pickles, 1, 4, 1), DRY];

  /// Turtle Egg: 1 to 4 eggs, default 1, and hatch stage 0 to 2, default
  /// 0 (L1520, L1687). R238. APPROX: the defaults are ours.
  pub const TURTLE_EGG: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Eggs, 1, 4, 1),
    PropertySpec::new(PropertyKey::Hatch, 0, 2, 0),
  ];

  /// Age 0 to 25: the Kelp tip (L1520)(L1687), and the Weeping and
  /// Twisting Vines heads (L1687).
  pub const AGE_25: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Age, 0, 25, 0)];

  /// Cave Vines head: age 0 to 25, default 0, and lit, which is its
  /// berries, default unlit (L1687, L1726). R251. APPROX: L1687 gives an
  /// age but no range, so the range is the vines' 0 to 25 (L1687), and
  /// the defaults are ours.
  pub const CAVE_VINES: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Age, 0, 25, 0),
    PropertySpec::flag(PropertyKey::Lit, false),
  ];

  /// Cake: bites 0 to 6 (L1520), default 0, the whole cake (L1564). R239.
  pub const CAKE: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Bites, 0, 6, 0)];

  /// Respawn Anchor: charges 0 to 4 (L1520), default 0. R240. APPROX: the
  /// spec gives no default charge, so an anchor starts uncharged.
  pub const RESPAWN_ANCHOR: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Charges, 0, 4, 0)];

  /// Copper Bulb: lit (L1725), powered (L2169), and the wax flag (L1132,
  /// L2232; R421), all default false. R240. APPROX: the spec gives no
  /// defaults, so unlit, unpowered, and unwaxed are ours.
  pub const COPPER_BULB: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Lit, false),
    PropertySpec::flag(PropertyKey::Powered, false),
    WAXED,
  ];

  /// Copper with no shape of its own: the wax flag only (R421).
  pub const COPPER_WAXED: &'static [PropertySpec] = &[WAXED];

  /// Copper stairs: the STAIRS shape plus the wax flag (R421).
  pub const COPPER_STAIRS: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::Half, 0, 1, 0),
    PropertySpec::new(PropertyKey::StairsShape, 0, 4, 0),
    DRY,
    WAXED,
  ];

  /// Copper slab: the SLAB type plus the wax flag (R421).
  pub const COPPER_SLAB: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::SlabType, 0, 2, 0), DRY, WAXED];

  /// Copper bars: four connections plus the wax flag (R421).
  pub const COPPER_CONNECTED: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::North, false),
    PropertySpec::flag(PropertyKey::East, false),
    PropertySpec::flag(PropertyKey::South, false),
    PropertySpec::flag(PropertyKey::West, false),
    DRY,
    WAXED,
  ];

  /// Copper chain: the CHAIN axis plus the wax flag (R421).
  pub const COPPER_CHAIN: &'static [PropertySpec] = &[AXIS_Y, DRY, WAXED];

  /// Lightning rod: the ROD facing plus the wax flag (R421).
  pub const COPPER_ROD: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Facing, 0, 5, 1), DRY, WAXED];

  /// Copper lantern: the LANTERN hanging flag plus the wax flag (R421).
  pub const COPPER_LANTERN: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Hanging, false), DRY, WAXED];

  /// Copper chest: the CHEST shape plus the wax flag (R421).
  pub const COPPER_CHEST: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::ChestType, 0, 2, 0),
    DRY,
    WAXED,
  ];

  /// Chiseled Bookshelf: six slot flags (L1518, L1741), each default empty.
  /// R239. APPROX: the empty defaults are ours. The spec names no facing,
  /// so the schema has none.
  pub const CHISELED_BOOKSHELF: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Slot0Occupied, false),
    PropertySpec::flag(PropertyKey::Slot1Occupied, false),
    PropertySpec::flag(PropertyKey::Slot2Occupied, false),
    PropertySpec::flag(PropertyKey::Slot3Occupied, false),
    PropertySpec::flag(PropertyKey::Slot4Occupied, false),
    PropertySpec::flag(PropertyKey::Slot5Occupied, false),
  ];

  /// Hopper: its facing, down or to one side, default down (L2282; the
  /// default is APPROX, R246). It has no waterlogged key, as L1512 lists
  /// no hopper.
  pub const HOPPER: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::HopperFacing, 0, 4, 0)];

  /// Nether Portal: its horizontal axis, default x (APPROX, R249: the
  /// spec names the two orientations (L136) but no default).
  pub const NETHER_PORTAL: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::HorizontalAxis, 0, 1, 0)];

  /// Pointed Dripstone and Sulfur Spike: thickness 0 to 4 (L1538, L1589),
  /// default tip, and vertical direction 0 to 1, default up. R250. APPROX:
  /// the spec gives no defaults, so tip and up are ours, and the spike's
  /// placement rule is not in the spec.
  pub const SPELEOTHEM: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::SpeleothemThickness, 0, 4, 1),
    PropertySpec::new(PropertyKey::VerticalDirection, 0, 1, 0),
  ];

  /// Campfire and Soul Campfire: lit, default true (APPROX, R253). The
  /// spec lists the lit state (L1725, L1730) but gives no default, and a
  /// placed or camp campfire burns. The signal fire flag (L1518) is not
  /// built.
  pub const CAMPFIRE: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Lit, true)];

  /// Redstone Wire: power 0 to 15 (default 0) and four connections, each
  /// none, side, or up (default none) (L1520, L1533). R300. APPROX: the
  /// spec gives no default state, so an unpowered wire with no links is
  /// ours.
  pub const REDSTONE_WIRE: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Power, 0, 15, 0),
    PropertySpec::new(PropertyKey::WireNorth, 0, 2, 0),
    PropertySpec::new(PropertyKey::WireEast, 0, 2, 0),
    PropertySpec::new(PropertyKey::WireSouth, 0, 2, 0),
    PropertySpec::new(PropertyKey::WireWest, 0, 2, 0),
  ];

  /// Lever and buttons: attach face (floor 0, wall 1, ceiling 2), facing,
  /// and powered (L1529, L1520, L2121). Defaults are floor, north, off
  /// (APPROX, R301: the spec gives no default state). The facing is the
  /// direction away from the wall for a wall mount (APPROX, R301).
  pub const SWITCH: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::AttachFace, 0, 2, 0),
    PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0),
    PropertySpec::flag(PropertyKey::Powered, false),
  ];

  /// Stone, polished blackstone, and wooden pressure plates: powered, off
  /// by default (L2137, L2138; R302). APPROX: the spec gives no default
  /// state, so an unpressed plate is ours.
  pub const PRESSURE_PLATE: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Powered, false)];

  /// Light and heavy weighted pressure plates: power 0 to 15, default 0
  /// (L2139, L2140; R302). APPROX: the default is ours, as for the plate.
  pub const WEIGHTED_PRESSURE_PLATE: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Power, 0, 15, 0)];

  /// Dried Ghast: hydration 0 to 3, default 0 (L1520, L1687). R253.
  /// APPROX: the spec gives no default, so the dry ghast (0) is ours.
  pub const DRIED_GHAST: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Hydration, 0, 3, 0)];

  /// Repeater: facing, delay 1 to 4 (default 1), and powered, off by
  /// default (L1520, L2198; R304). APPROX: the defaults are ours, as the
  /// spec gives none, and the facing defaults to north.
  pub const REPEATER: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::Delay, 1, 4, 1),
    PropertySpec::flag(PropertyKey::Powered, false),
  ];

  /// Comparator: facing, mode (compare by default), powered, and output
  /// power 0 to 15 (default 0) (L1520, L1535, L2144; R304). APPROX: the
  /// defaults are ours, as the spec gives none.
  pub const COMPARATOR: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::ComparatorMode, 0, 1, 0),
    PropertySpec::flag(PropertyKey::Powered, false),
    PropertySpec::new(PropertyKey::Power, 0, 15, 0),
  ];

  /// Daylight Detector: output power 0 to 15 (default 0) and inverted, off
  /// by default (L2146, L2205; R306). APPROX: the defaults are ours, as the
  /// spec gives none; the output is the level the last update read.
  pub const DAYLIGHT_DETECTOR: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Power, 0, 15, 0),
    PropertySpec::flag(PropertyKey::Inverted, false),
  ];

  /// Target: output power 0 to 15, off by default (L2210; R366). APPROX:
  /// the default 0 is ours, as the spec gives none. The output is the
  /// level that the last projectile hit set (5.8.6).
  pub const TARGET: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Power, 0, 15, 0)];

  /// Note Block: the pitch 0 to 24 (L2163) and powered, off by default
  /// (R305). APPROX: the default pitch 0 and the default off are ours, as
  /// the spec gives none. Its instrument is not a property here (gap).
  pub const NOTE_BLOCK: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Note, 0, 24, 0),
    PropertySpec::flag(PropertyKey::Powered, false),
  ];

  /// Bell: whether it takes power now, off by default (L2173; R576). It
  /// rings when the flag rises. APPROX: the default is ours, as the spec
  /// gives none, and the attachment (L1536) is not a property here (gap).
  pub const BELL: &'static [PropertySpec] =
    &[PropertySpec::flag(PropertyKey::Powered, false)];

  /// Piston and Sticky Piston: six facings, north by default (APPROX, R234),
  /// and not extended (L2256; R309). The spec gives no default facing.
  pub const PISTON: &'static [PropertySpec] = &[
    FACING_SIX_NORTH,
    PropertySpec::flag(PropertyKey::Extended, false),
  ];

  /// Piston Head: six facings, north by default (APPROX, R234), and the
  /// type, default or sticky (L1535), default by default (R309).
  pub const PISTON_HEAD: &'static [PropertySpec] = &[
    FACING_SIX_NORTH,
    PropertySpec::new(PropertyKey::PistonType, 0, 1, 0),
  ];

  /// Rail: the shape, one of ten (L1534), north to south by default (APPROX,
  /// R310: the spec gives no default shape).
  pub const RAIL: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::RailShape, 0, 9, 0)];

  /// Powered, Detector, and Activator Rail: the shape (L1534) and the
  /// powered flag, off by default (L2295 to L2297; R310). APPROX: the
  /// default off is ours, as the spec gives none.
  pub const POWERED_RAIL: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::RailShape, 0, 9, 0),
    PropertySpec::flag(PropertyKey::Powered, false),
  ];

  /// Tripwire string: the axis of its line (0 is x, 1 is z, as the
  /// Nether Portal's, L2216; R311), and the flags `Powered`, `Disarmed`,
  /// and `Touched`, all off by default (APPROX, R311: the spec gives no
  /// default state).
  pub const TRIPWIRE: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::HorizontalAxis, 0, 1, 0),
    PropertySpec::flag(PropertyKey::Powered, false),
    PropertySpec::flag(PropertyKey::Disarmed, false),
    PropertySpec::flag(PropertyKey::Touched, false),
  ];

  /// Tripwire Hook: the attach face and the facing, as the lever and
  /// button (`SWITCH`, R301). Its facing is the direction of its line
  /// (APPROX, R311). The defaults are floor and north (APPROX, R311). It
  /// has no powered key: its output is read from its line (R311).
  pub const TRIPWIRE_HOOK: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::AttachFace, 0, 2, 0),
    PropertySpec::new(PropertyKey::HorizontalFacing, 0, 3, 0),
  ];

  /// Wooden and iron doors: facing, half, hinge, open, and powered, in
  /// that order (L1655, L1528; R372). Four facings, north by default; the
  /// lower half by default; the left hinge by default; closed and off by
  /// default. APPROX: the spec gives no default state, so these are ours.
  pub const DOOR: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::DoubleBlockHalf, 0, 1, 0),
    PropertySpec::new(PropertyKey::Hinge, 0, 1, 0),
    PropertySpec::flag(PropertyKey::Open, false),
    PropertySpec::flag(PropertyKey::Powered, false),
  ];

  /// Wooden and iron trapdoors: facing, half, open, powered, and water, in
  /// that order (L1657; R373). Four facings, north by default; the bottom
  /// half by default; closed, off, and dry by default. APPROX: the spec
  /// gives no default state, so these are ours. The half is `Half`, as the
  /// stairs have it (L1525).
  pub const TRAPDOOR: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::Half, 0, 1, 0),
    PropertySpec::flag(PropertyKey::Open, false),
    PropertySpec::flag(PropertyKey::Powered, false),
    DRY,
  ];

  /// Standing sign: the rotation, 0 to 15, and water (L1667, L1520, L1512;
  /// R374). The default rotation 0 is APPROX, as the spec names none.
  pub const SIGN: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::Rotation, 0, 15, 0),
    DRY,
  ];

  /// Wall sign and wall hanging sign: the facing, north by default, and
  /// water (L1667, L1512; R374). The default facing is APPROX.
  pub const WALL_SIGN: &'static [PropertySpec] = &[FACING_NORTH, DRY];

  /// Ceiling hanging sign: attached, off by default, and water (L1667,
  /// L1512; R374). APPROX: the default is ours, as the spec gives none.
  pub const HANGING_SIGN: &'static [PropertySpec] = &[
    PropertySpec::flag(PropertyKey::Attached, false),
    DRY,
  ];

  /// Standing banner: the rotation, 0 to 15 (L1520; R375). It takes no
  /// water, as L1512 names no banner. The default rotation 0 is APPROX, as
  /// the spec names none.
  pub const BANNER: &'static [PropertySpec] =
    &[PropertySpec::new(PropertyKey::Rotation, 0, 15, 0)];

  /// Wall banner: the facing, north by default (L1520; R375). It takes no
  /// water (L1512). The default facing is APPROX.
  pub const WALL_BANNER: &'static [PropertySpec] = &[FACING_NORTH];

  /// Coral wall fan: the facing, north by default, and water (L1512;
  /// R376). The facing and the default are APPROX: L1753 names the wall
  /// fan with no facing.
  pub const CORAL_WALL_FAN: &'static [PropertySpec] = &[FACING_NORTH, DRY];

  /// Wing gate: the axis it runs along, which of its nine cells the block
  /// is, whether it is open, and whether it is awake (APPROX, R632). The
  /// default is the middle cell of a gate along x, shut and asleep: the cell
  /// that the picture of the whole gate is drawn from.
  pub const WING_GATE: &'static [PropertySpec] = &[
    PropertySpec::new(PropertyKey::HorizontalAxis, 0, 1, 0),
    PropertySpec::new(PropertyKey::GateCell, 0, 8, GATE_HEART),
    PropertySpec::flag(PropertyKey::Open, false),
    PropertySpec::flag(PropertyKey::Lit, false),
  ];

  /// Tally gate: the side of the arena, which of its twelve cells the block
  /// is, how many marks it has, and whether it is open (APPROX, R695). The
  /// default is the middle cell of a shut gate with one mark whose arena
  /// lies in the north.
  pub const TALLY_GATE: &'static [PropertySpec] = &[
    FACING_NORTH,
    PropertySpec::new(PropertyKey::TallyCell, 0, 11, TALLY_HEART),
    PropertySpec::new(PropertyKey::Marks, 1, 5, 1),
    PropertySpec::flag(PropertyKey::Open, false),
  ];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_2_every_shared_schema_is_valid() {
    // R302 adds the pressure plate and weighted plate schemas: 50. R304
    // adds the repeater and comparator schemas: 52. R305 adds the observer
    // and note block schemas: 54. R306 adds the daylight detector schema:
    // 55. R307 adds the triggered block schema (Dispenser, Dropper, and
    // Crafter): 56. R309 adds the piston and piston head schemas: 58. R310
    // adds the rail and powered rail schemas: 60. R311 adds the tripwire and
    // tripwire hook schemas: 62. R372 adds the door schema: 63. R373 adds
    // the trapdoor schema: 64. R374 adds the standing sign, wall sign, and
    // ceiling hanging sign schemas: 67. R375 adds the standing banner and
    // wall banner schemas: 69. R376 adds the coral wall fan schema: 70.
    // R576 adds the bell schema: 71. R632 adds the wing gate schema: 72.
    // R695 adds the tally gate schema: 73.
    let schemas: [&[PropertySpec]; 73] = [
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
      PropertySpec::CANDLES,
      PropertySpec::MUSHROOM_BLOCK,
      PropertySpec::FLOWER_BED,
      PropertySpec::LEAF_LITTER,
      PropertySpec::COCOA,
      PropertySpec::AGE_25,
      PropertySpec::END_PORTAL_FRAME,
      PropertySpec::COMPOSTER,
      PropertySpec::HONEY_NEST,
      PropertySpec::SHULKER_BOX,
      PropertySpec::SEA_PICKLE,
      PropertySpec::TURTLE_EGG,
      PropertySpec::CAKE,
      PropertySpec::CHISELED_BOOKSHELF,
      PropertySpec::RESPAWN_ANCHOR,
      PropertySpec::COPPER_BULB,
      PropertySpec::HOPPER,
      PropertySpec::SPELEOTHEM,
      PropertySpec::CAVE_VINES,
      PropertySpec::REDSTONE_WIRE,
      PropertySpec::PRESSURE_PLATE,
      PropertySpec::WEIGHTED_PRESSURE_PLATE,
      PropertySpec::REPEATER,
      PropertySpec::COMPARATOR,
      PropertySpec::OBSERVER,
      PropertySpec::NOTE_BLOCK,
      PropertySpec::DAYLIGHT_DETECTOR,
      PropertySpec::TRIGGERED_SIX_WAY,
      PropertySpec::PISTON,
      PropertySpec::PISTON_HEAD,
      PropertySpec::RAIL,
      PropertySpec::POWERED_RAIL,
      PropertySpec::TRIPWIRE,
      PropertySpec::TRIPWIRE_HOOK,
      PropertySpec::DOOR,
      PropertySpec::TRAPDOOR,
      PropertySpec::SIGN,
      PropertySpec::WALL_SIGN,
      PropertySpec::HANGING_SIGN,
      PropertySpec::BANNER,
      PropertySpec::WALL_BANNER,
      PropertySpec::CORAL_WALL_FAN,
      PropertySpec::BELL,
      PropertySpec::WING_GATE,
      PropertySpec::TALLY_GATE,
    ];
    for schema in schemas {
      for spec in schema {
        spec.validate("shared schema");
      }
    }
  }

  #[test]
  fn r680_the_schemas_of_the_vein_and_the_catalyst_rest_by_default() {
    let vein = PropertySpec::SCULK_VEIN;
    assert_eq!(vein.len(), 6, "one flag for each side of the cell");
    assert_eq!(&vein[..5], PropertySpec::VINE, "the floor comes last");
    assert_eq!(vein[5].key, PropertyKey::Down);
    let catalyst = PropertySpec::SCULK_CATALYST;
    assert_eq!(catalyst.len(), 1);
    assert_eq!(catalyst[0].key, PropertyKey::Bloom);
    for spec in vein.iter().chain(catalyst) {
      spec.validate("sculk");
      assert_eq!(spec.default, 0, "{:?}", spec.key);
    }
  }

  #[test]
  fn r310_a_rail_holds_its_shape_and_a_powered_rail_adds_powered() {
    let rail = PropertySpec::RAIL;
    assert_eq!(rail.len(), 1);
    assert_eq!(rail[0].key, PropertyKey::RailShape);
    assert_eq!((rail[0].min, rail[0].max, rail[0].default), (0, 9, 0));
    let powered = PropertySpec::POWERED_RAIL;
    assert_eq!(powered.len(), 2);
    assert_eq!(powered[0].key, PropertyKey::RailShape);
    assert_eq!(powered[1].key, PropertyKey::Powered);
    assert_eq!((powered[1].min, powered[1].max), (0, 1));
    assert_eq!(powered[1].default, 0, "off by default (APPROX)");
  }

  #[test]
  fn r311_a_tripwire_holds_its_axis_and_three_flags() {
    let wire = PropertySpec::TRIPWIRE;
    let keys: Vec<PropertyKey> = wire.iter().map(|s| s.key).collect();
    assert_eq!(
      keys,
      [
        PropertyKey::HorizontalAxis,
        PropertyKey::Powered,
        PropertyKey::Disarmed,
        PropertyKey::Touched,
      ]
    );
    assert_eq!((wire[0].min, wire[0].max, wire[0].default), (0, 1, 0));
    for flag in &wire[1..] {
      assert_eq!((flag.min, flag.max, flag.default), (0, 1, 0), "off");
    }
  }

  #[test]
  fn r311_a_tripwire_hook_holds_face_and_facing_only() {
    let hook = PropertySpec::TRIPWIRE_HOOK;
    let keys: Vec<PropertyKey> = hook.iter().map(|s| s.key).collect();
    assert_eq!(
      keys,
      [PropertyKey::AttachFace, PropertyKey::HorizontalFacing]
    );
    assert_eq!((hook[0].count(), hook[0].default), (3, 0), "floor");
    assert_eq!((hook[1].count(), hook[1].default), (4, 0), "north");
  }

  #[test]
  fn count_spans_min_to_max() {
    let age = PropertySpec::new(PropertyKey::Age, 0, 7, 0);
    assert_eq!(age.count(), 8);
    assert_eq!(PropertySpec::flag(PropertyKey::Lit, true).default, 1);
  }

  #[test]
  fn r231_composter_level_is_0_to_8_with_default_0() {
    let level = PropertySpec::COMPOSTER[0];
    assert_eq!(level.key, PropertyKey::Level);
    assert_eq!((level.min, level.max, level.default), (0, 8, 0));
    level.validate("composter");
  }

  #[test]
  fn r232_honey_nest_schema_faces_north_and_holds_honey_0_to_5() {
    let schema = PropertySpec::HONEY_NEST;
    assert_eq!(schema.len(), 2);
    assert_eq!(schema[0].key, PropertyKey::HorizontalFacing);
    assert_eq!(schema[0].default, 0, "north");
    let honey = schema[1];
    assert_eq!(honey.key, PropertyKey::HoneyLevel);
    assert_eq!((honey.min, honey.max, honey.default), (0, 5, 0));
    for spec in schema {
      spec.validate("honey nest");
    }
  }

  #[test]
  fn r234_six_way_facing_has_six_values_and_defaults_to_north() {
    let schema = PropertySpec::SIX_WAY_NORTH;
    assert_eq!(schema.len(), 1);
    let facing = schema[0];
    assert_eq!(facing.key, PropertyKey::Facing);
    assert_eq!((facing.min, facing.max, facing.default), (0, 5, 2));
    facing.validate("dispenser");
  }

  #[test]
  fn r237_shulker_box_faces_six_ways_from_up_and_has_an_open_state() {
    let schema = PropertySpec::SHULKER_BOX;
    assert_eq!(schema.len(), 2);
    let facing = schema[0];
    assert_eq!(facing.key, PropertyKey::Facing);
    assert_eq!(facing.count(), 6);
    assert_eq!(facing.default, 1, "default up");
    assert_eq!(schema[1].key, PropertyKey::Open);
    assert_eq!(schema[1].default, 0, "shut by default");
  }

  #[test]
  fn r235_candles_schema_is_1_to_4_unlit_and_dry() {
    let schema = PropertySpec::CANDLES;
    assert_eq!(schema.len(), 3);
    let candles = schema[0];
    assert_eq!(candles.key, PropertyKey::Candles);
    assert_eq!((candles.min, candles.max, candles.default), (1, 4, 1));
    assert_eq!(schema[1].key, PropertyKey::Lit);
    assert_eq!(schema[1].default, 0, "unlit");
    assert_eq!(schema[2].key, PropertyKey::Waterlogged);
    for spec in schema {
      spec.validate("candle");
    }
  }

  #[test]
  fn r238_sea_pickle_and_turtle_egg_schemas_are_valid() {
    let pickle = PropertySpec::SEA_PICKLE;
    assert_eq!(pickle.len(), 2);
    assert_eq!(pickle[0].key, PropertyKey::Pickles);
    assert_eq!((pickle[0].min, pickle[0].max), (1, 4));
    assert_eq!(pickle[1].key, PropertyKey::Waterlogged);
    assert_eq!(pickle[1].default, 0, "dry by default");
    let egg = PropertySpec::TURTLE_EGG;
    assert_eq!(egg.len(), 2);
    assert_eq!(egg[0].key, PropertyKey::Eggs);
    assert_eq!((egg[0].min, egg[0].max), (1, 4));
    assert_eq!(egg[1].key, PropertyKey::Hatch);
    assert_eq!((egg[1].min, egg[1].max, egg[1].default), (0, 2, 0));
    for spec in pickle.iter().chain(egg) {
      spec.validate("water life");
    }
  }

  #[test]
  fn r239_cake_has_bites_from_0_and_the_bookshelf_six_empty_slots() {
    let cake = PropertySpec::CAKE;
    assert_eq!(cake.len(), 1);
    assert_eq!(cake[0].key, PropertyKey::Bites);
    assert_eq!((cake[0].min, cake[0].max, cake[0].default), (0, 6, 0));
    let shelf = PropertySpec::CHISELED_BOOKSHELF;
    assert_eq!(shelf.len(), 6);
    for (i, spec) in shelf.iter().enumerate() {
      assert_eq!(spec.count(), 2, "slot {i}");
      assert_eq!(spec.default, 0, "slot {i} starts empty");
    }
    assert_eq!(shelf[5].key, PropertyKey::Slot5Occupied);
    for spec in cake.iter().chain(shelf) {
      spec.validate("cake and bookshelf");
    }
  }

  #[test]
  fn r246_hopper_faces_down_or_a_side_with_default_down() {
    let facing = PropertySpec::HOPPER[0];
    assert_eq!(PropertySpec::HOPPER.len(), 1);
    assert_eq!(facing.key, PropertyKey::HopperFacing);
    assert_eq!((facing.min, facing.max, facing.default), (0, 4, 0));
    assert_eq!(facing.count(), 5, "down and four sides");
    facing.validate("hopper");
  }

  #[test]
  fn r253_campfires_start_lit_and_the_dried_ghast_starts_at_hydration_0() {
    let fire = PropertySpec::CAMPFIRE;
    assert_eq!(fire.len(), 1);
    assert_eq!(fire[0].key, PropertyKey::Lit);
    assert_eq!(fire[0].default, 1, "APPROX: lit by default");
    let ghast = PropertySpec::DRIED_GHAST;
    assert_eq!(ghast.len(), 1);
    assert_eq!(ghast[0].key, PropertyKey::Hydration);
    assert_eq!((ghast[0].min, ghast[0].max, ghast[0].default), (0, 3, 0));
    for spec in fire.iter().chain(ghast) {
      spec.validate("r253");
    }
  }

  #[test]
  fn r240_anchor_charges_start_at_0_and_the_bulb_is_unlit_and_unpowered() {
    let anchor = PropertySpec::RESPAWN_ANCHOR;
    assert_eq!(anchor.len(), 1);
    assert_eq!(anchor[0].key, PropertyKey::Charges);
    assert_eq!((anchor[0].min, anchor[0].max, anchor[0].default), (0, 4, 0));
    let bulb = PropertySpec::COPPER_BULB;
    assert_eq!(bulb.len(), 3, "lit, powered, and the wax flag (R421)");
    assert_eq!(bulb[0].key, PropertyKey::Lit);
    assert_eq!(bulb[1].key, PropertyKey::Powered);
    assert_eq!(bulb[2].key, PropertyKey::Waxed);
    for spec in bulb {
      assert_eq!((spec.min, spec.max, spec.default), (0, 1, 0));
    }
    for spec in anchor.iter().chain(bulb) {
      spec.validate("anchor and copper bulb");
    }
  }

  #[test]
  fn r250_speleothems_have_five_thicknesses_and_two_directions() {
    let schema = PropertySpec::SPELEOTHEM;
    assert_eq!(schema.len(), 2);
    assert_eq!(schema[0].key, PropertyKey::SpeleothemThickness);
    assert_eq!(schema[0].count(), 5);
    assert_eq!(schema[0].default, 1, "tip");
    assert_eq!(schema[1].key, PropertyKey::VerticalDirection);
    assert_eq!(schema[1].count(), 2);
    assert_eq!(schema[1].default, 0, "up");
    for spec in schema {
      spec.validate("speleothem");
    }
  }

  #[test]
  fn r252_a_chorus_flower_has_age_0_to_5_from_zero() {
    let schema = PropertySpec::AGE_5;
    assert_eq!(schema.len(), 1);
    assert_eq!(schema[0].key, PropertyKey::Age);
    assert_eq!(schema[0].count(), 6);
    assert_eq!(schema[0].default, 0);
    for spec in schema {
      spec.validate("chorus flower");
    }
  }

  #[test]
  fn r251_a_cave_vines_head_has_age_0_to_25_and_an_unlit_berry_flag() {
    let schema = PropertySpec::CAVE_VINES;
    assert_eq!(schema.len(), 2);
    assert_eq!(schema[0].key, PropertyKey::Age);
    assert_eq!(schema[0].count(), 26);
    assert_eq!(schema[0].default, 0);
    assert_eq!(schema[1].key, PropertyKey::Lit);
    assert_eq!(schema[1].default, 0, "unlit");
    for spec in schema {
      spec.validate("cave vines");
    }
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

  #[test]
  fn r300_redstone_wire_schema_is_power_and_four_connections() {
    let schema = PropertySpec::REDSTONE_WIRE;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(
      keys,
      [
        PropertyKey::Power,
        PropertyKey::WireNorth,
        PropertyKey::WireEast,
        PropertyKey::WireSouth,
        PropertyKey::WireWest,
      ]
    );
    assert_eq!(schema[0].count(), 16, "power 0 to 15");
    for spec in &schema[1..] {
      assert_eq!(spec.count(), 3, "none, side, up");
      assert_eq!(spec.default, 0, "default none");
    }
  }

  #[test]
  fn r302_a_pressure_plate_holds_powered_and_a_weighted_one_holds_power() {
    let plate = PropertySpec::PRESSURE_PLATE;
    assert_eq!(plate.len(), 1);
    assert_eq!(plate[0].key, PropertyKey::Powered);
    assert_eq!(plate[0].default, 0, "off");
    let weighted = PropertySpec::WEIGHTED_PRESSURE_PLATE;
    assert_eq!(weighted.len(), 1);
    assert_eq!(weighted[0].key, PropertyKey::Power);
    assert_eq!(weighted[0].count(), 16, "power 0 to 15");
    assert_eq!(weighted[0].default, 0, "off");
  }

  #[test]
  fn r304_a_repeater_holds_facing_delay_and_powered() {
    let schema = PropertySpec::REPEATER;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(
      keys,
      [
        PropertyKey::HorizontalFacing,
        PropertyKey::Delay,
        PropertyKey::Powered,
      ]
    );
    assert_eq!(schema[1].count(), 4, "delay 1 to 4 (L2198)");
    assert_eq!(schema[1].default, 1, "APPROX: the first setting");
    assert_eq!(schema[2].default, 0, "APPROX: off");
    assert_eq!(schema[0].count(), 4, "four facings");
  }

  #[test]
  fn r306_a_daylight_detector_holds_power_and_inverted() {
    let schema = PropertySpec::DAYLIGHT_DETECTOR;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Power, PropertyKey::Inverted]);
    assert_eq!(schema[0].count(), 16, "output 0 to 15 (L2146)");
    assert_eq!(schema[0].default, 0, "APPROX: no output");
    assert_eq!(schema[1].count(), 2, "inverted or not (L2205)");
    assert_eq!(schema[1].default, 0, "APPROX: not inverted");
  }

  #[test]
  fn r304_a_comparator_holds_facing_mode_powered_and_power() {
    let schema = PropertySpec::COMPARATOR;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(
      keys,
      [
        PropertyKey::HorizontalFacing,
        PropertyKey::ComparatorMode,
        PropertyKey::Powered,
        PropertyKey::Power,
      ]
    );
    assert_eq!(schema[1].count(), 2, "compare and subtract (L1535)");
    assert_eq!(schema[3].count(), 16, "output 0 to 15 (L2144)");
    assert_eq!(schema[3].default, 0, "APPROX: no output");
  }

  #[test]
  fn r305_an_observer_holds_six_facings_and_powered() {
    let schema = PropertySpec::OBSERVER;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Facing, PropertyKey::Powered]);
    assert_eq!((schema[0].count(), schema[0].default), (6, 2), "north");
    assert_eq!(schema[1].default, 0, "APPROX: off");
    for spec in schema {
      spec.validate("observer");
    }
  }

  #[test]
  fn r305_a_note_block_holds_pitch_0_to_24_and_powered() {
    let schema = PropertySpec::NOTE_BLOCK;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Note, PropertyKey::Powered]);
    assert_eq!((schema[0].min, schema[0].max), (0, 24), "L2163");
    assert_eq!(schema[0].count(), 25, "25 pitch values");
    assert_eq!(schema[0].default, 0, "APPROX: the lowest pitch");
    assert_eq!(schema[1].default, 0, "APPROX: off");
    for spec in schema {
      spec.validate("note block");
    }
  }

  #[test]
  fn r307_a_triggered_block_holds_six_facings_and_triggered() {
    let schema = PropertySpec::TRIGGERED_SIX_WAY;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Facing, PropertyKey::Triggered]);
    assert_eq!((schema[0].count(), schema[0].default), (6, 2), "north");
    assert_eq!(schema[1].count(), 2, "boolean");
    assert_eq!(schema[1].default, 0, "APPROX: off");
    for spec in schema {
      spec.validate("triggered block");
    }
  }

  #[test]
  fn r309_a_piston_holds_six_facings_and_extended_not_extended() {
    let schema = PropertySpec::PISTON;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Facing, PropertyKey::Extended]);
    assert_eq!((schema[0].count(), schema[0].default), (6, 2), "north");
    assert_eq!(schema[1].default, 0, "L2256: starts retracted");
    for spec in schema {
      spec.validate("piston");
    }
  }

  #[test]
  fn r309_a_piston_head_holds_six_facings_and_a_default_type() {
    let schema = PropertySpec::PISTON_HEAD;
    let keys: Vec<PropertyKey> = schema.iter().map(|s| s.key).collect();
    assert_eq!(keys, [PropertyKey::Facing, PropertyKey::PistonType]);
    assert_eq!((schema[0].count(), schema[0].default), (6, 2), "north");
    assert_eq!((schema[1].count(), schema[1].default), (2, 0), "default");
    for spec in schema {
      spec.validate("piston head");
    }
  }
}
