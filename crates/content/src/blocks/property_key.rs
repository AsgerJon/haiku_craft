//! PropertyKey: the named block state properties (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  AttachFace, BedPart, ChestType, DoorHinge, DoubleBlockHalf, Half,
  PropertyValueError, RailShape, RedstoneSide, SlabType, StairsShape,
  WallSide,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Value names of `Facing`, in `Direction::index` order (section 3.0).
const FACING_NAMES: [&str; 6] =
  ["down", "up", "north", "south", "west", "east"];

/// Value names of `HorizontalFacing`, in `Direction::HORIZONTAL` order.
const HORIZONTAL_NAMES: [&str; 4] = ["north", "east", "south", "west"];

/// Value names of `HopperFacing`: down, then the four sides (R246). A
/// hopper never faces up, so the six-way order loses "up".
const HOPPER_FACING_NAMES: [&str; 5] =
  ["down", "north", "south", "west", "east"];

/// Value names of `Axis`, in `Axis::index` order (section 3.0).
const AXIS_NAMES: [&str; 3] = ["x", "y", "z"];

/// Value names of `SpeleothemThickness`: tip merge, tip, frustum, middle,
/// base, in the order the spec lists them (Spec 4.2 (L1538), R250).
const THICKNESS_NAMES: [&str; 5] =
  ["tip_merge", "tip", "frustum", "middle", "base"];

/// Value names of `VerticalDirection`: up, or down (APPROX, R250: the spec
/// names the direction state but no values, so these follow the pack's
/// file names).
const VERTICAL_DIRECTION_NAMES: [&str; 2] = ["up", "down"];

/// Value names of `HorizontalAxis`: a Nether Portal faces along x or z
/// (Spec 1.3.2 (L136), R249).
const HORIZONTAL_AXIS_NAMES: [&str; 2] = ["x", "z"];

/// Value names of boolean properties: 0 is false, 1 is true.
const BOOL_NAMES: [&str; 2] = ["false", "true"];

/// The largest age any plant uses (L1520).
const AGE_MAX: u8 = 25;

/// Snow layers run from 1 to 8 (L1520).
const LAYERS_RANGE: (u8, u8) = (1, 8);

/// Leaf distance runs from 1 to 7 (L1520).
const DISTANCE_RANGE: (u8, u8) = (1, 7);

/// Farmland moisture runs from 0 to 7 (L1520).
const MOISTURE_RANGE: (u8, u8) = (0, 7);

/// Fluid levels run from 0 to 15 (L1520).
const LEVEL_RANGE: (u8, u8) = (0, 15);

/// Sapling stage runs from 0 to 1 (L1520).
const STAGE_RANGE: (u8, u8) = (0, 1);

/// Flower amount, segment amount, and candles run from 1 to 4 (L1520).
const AMOUNT_RANGE: (u8, u8) = (1, 4);

/// Honey level runs from 0 to 5 (L1520).
const HONEY_LEVEL_RANGE: (u8, u8) = (0, 5);

/// Turtle egg hatch stages run from 0 to 2 (L1520, L1687).
const HATCH_RANGE: (u8, u8) = (0, 2);

/// Cake bites run from 0 (whole) to 6 (L1520, L1564). R239.
const BITES_RANGE: (u8, u8) = (0, 6);

/// Respawn Anchor charges run from 0 to 4 (L1520, L1725). R240.
const CHARGES_RANGE: (u8, u8) = (0, 4);

/// Dried Ghast hydration, 0 (dry) to 3 (fully hydrated) (L1520, L1687).
/// R253.
const HYDRATION_RANGE: (u8, u8) = (0, 3);

/// Redstone signal strength runs from 0 to 15 (L2121, L1520). R300.
const POWER_RANGE: (u8, u8) = (0, 15);

/// Repeater delay settings run from 1 to 4, each step 2 ticks (L1520,
/// L2198). R304.
const DELAY_RANGE: (u8, u8) = (1, 4);

/// Value names of `ComparatorMode`: compare, then subtract (L1535, L2185).
/// R304.
const COMPARATOR_MODE_NAMES: [&str; 2] = ["compare", "subtract"];
/// Value names of `PistonType`: default, then sticky (L1535; R309).
const PISTON_TYPE_NAMES: [&str; 2] = ["default", "sticky"];
/// Note block pitch runs from 0 to 24, one semitone per step (L2163,
/// R305).
const NOTE_RANGE: (u8, u8) = (0, 24);

/// A standing sign's rotation runs from 0 to 15, one step of 22.5 degrees
/// each (L1520, L1667; R374).
const ROTATION_RANGE: (u8, u8) = (0, 15);

/// The nine cells of a wing gate are numbered from 0 to 8 (APPROX, R632).
const GATE_CELL_RANGE: (u8, u8) = (0, 8);

/// The twelve cells of a tally gate are numbered from 0 to 11 (APPROX,
/// R695).
const TALLY_CELL_RANGE: (u8, u8) = (0, 11);

/// A tally gate has from 1 to 5 marks, as many as its level (APPROX, R695).
const MARKS_RANGE: (u8, u8) = (1, 5);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block state property of the v1 subset of Spec 4.2 (L1516-L1547).
///
/// Values are stored as `u8` (section 3.0). Enumerated keys always use
/// their full range; integer keys take a block-specific range inside
/// the bounds `bounds` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertyKey {
  /// Log and pillar axis, `Axis::index` (L1523).
  Axis,
  /// Horizontal axis of a Nether Portal: 0 is x, 1 is z (Spec 1.3.2
  /// (L136), R249). It never stands upright, so y is not a value.
  HorizontalAxis,
  /// Six-way facing, `Direction::index` (L1524).
  Facing,
  /// Four-way facing, position in `Direction::HORIZONTAL` (L1524).
  HorizontalFacing,
  /// Hopper facing: down or to one side, `HOPPER_FACING_NAMES` order (L2282,
  /// R246). The spec gives no way to face up, so "up" is not a value.
  HopperFacing,
  /// Stair half, `Half::index` (L1525).
  Half,
  /// Slab type, `SlabType::index` (L1526).
  SlabType,
  /// Stairs corner shape, `StairsShape::index` (L1527).
  StairsShape,
  /// Holds a water source in the same cell (L1518).
  Waterlogged,
  /// Grass under snow (L1518).
  Snowy,
  /// Leaves placed by a player (L1518).
  Persistent,
  /// Emits its light only while lit (L1518).
  Lit,
  /// A copper bulb's powered state (L1518, L2169). The power rule sets it
  /// to the input seen at the last update (`consumers.rs`; R240, R305).
  Powered,
  /// Copper wax: 1 once honeycomb has waxed the block, 0 before (L1718,
  /// L4454). A waxed block never weathers. R421.
  Waxed,
  /// The eye of an End Portal Frame is in (L1518, R229).
  Eye,
  /// A bed someone sleeps in (L1518).
  Occupied,
  /// An open fence gate (L1518).
  Open,
  /// A fence gate lowered beside a wall (L1518).
  InWall,
  /// A lantern or propagule hanging from above (L1518).
  Hanging,
  /// Connects north (fences, panes) (L1518).
  North,
  /// Connects east (fences, panes) (L1518).
  East,
  /// Connects south (fences, panes) (L1518).
  South,
  /// Connects west (fences, panes) (L1518).
  West,
  /// Shows the wall post (L1600); for vines and huge mushroom blocks,
  /// covers the top face (L1518).
  Up,
  /// Covers the bottom face (huge mushroom blocks) (L1518), or lies on the
  /// floor of the cell (sculk veins, R680).
  Down,
  /// Wall arm north, `WallSide::index` (L1532).
  WallNorth,
  /// Wall arm east, `WallSide::index` (L1532).
  WallEast,
  /// Wall arm south, `WallSide::index` (L1532).
  WallSouth,
  /// Wall arm west, `WallSide::index` (L1532).
  WallWest,
  /// Bed half, `BedPart::index` (L1530).
  BedPart,
  /// Chest pairing, `ChestType::index` (L1531).
  ChestType,
  /// Two-block plant half, `DoubleBlockHalf::index` (L1525).
  DoubleBlockHalf,
  /// Door hinge side, `DoorHinge::index` (L1528; R372).
  Hinge,
  /// Plant age (L1520).
  Age,
  /// Snow layers (L1520).
  Layers,
  /// Leaf distance to a log (L1520).
  Distance,
  /// Farmland moisture (L1520).
  Moisture,
  /// Fluid level (L1520).
  Level,
  /// Sapling stage (L1520).
  Stage,
  /// Flowers in one block, 1 to 4 (Wildflowers) (L1520)(L1685).
  FlowerAmount,
  /// Segments in one block, 1 to 4 (Leaf Litter) (L1520)(L1685).
  SegmentAmount,
  /// Honey in a Bee Nest or Beehive, 0 to 5 (L1520, L1741, R232).
  HoneyLevel,
  /// Candles in one block, 1 to 4 (L1520, L1709). R235.
  Candles,
  /// Sea pickles in one block, 1 to 4 (L1520, L1561, L1734). R238.
  Pickles,
  /// Turtle eggs in one block, 1 to 4 (L1520, L1687). R238.
  Eggs,
  /// Turtle egg hatch stage, 0 (whole) to 2 (very cracked) (L1520,
  /// L1687). R238.
  Hatch,
  /// Cake bites taken, 0 to 6 (L1520, L1564). R239.
  Bites,
  /// Respawn Anchor charges, 0 to 4 (L1520, L1725). R240.
  Charges,
  /// Dried Ghast hydration, 0 to 3 (L1520, L1687). The spec says it
  /// becomes a ghast when fully hydrated (L1687), and its rules are
  /// inferred (L1810). R253.
  Hydration,
  /// The face a lever or button is mounted on, `AttachFace::index` (L1529,
  /// R301). Its key name is "face" (APPROX, R301).
  AttachFace,
  /// Redstone Wire signal level, 0 (off) to 15 (L2121, L1520). Only a wire
  /// stores it; other power is read from the neighbours (R300).
  Power,
  /// Redstone Wire connection toward north, `RedstoneSide::index` (L1533,
  /// R300). The name is the spec's "north" connection flag.
  WireNorth,
  /// Redstone Wire connection toward east, `RedstoneSide::index` (L1533,
  /// R300).
  WireEast,
  /// Redstone Wire connection toward south, `RedstoneSide::index` (L1533,
  /// R300).
  WireSouth,
  /// Redstone Wire connection toward west, `RedstoneSide::index` (L1533,
  /// R300).
  WireWest,
  /// Speleothem thickness, `THICKNESS_NAMES` order: tip merge, tip,
  /// frustum, middle, base (L1538, L1589). R250.
  SpeleothemThickness,
  /// Speleothem vertical direction, `VERTICAL_DIRECTION_NAMES` order: up or
  /// down (L1589; the value names are APPROX). R250.
  VerticalDirection,
  /// Chiseled bookshelf slot 0 holds an item (L1518, L1741). R239.
  Slot0Occupied,
  /// Chiseled bookshelf slot 1 holds an item (L1518, L1741). R239.
  Slot1Occupied,
  /// Chiseled bookshelf slot 2 holds an item (L1518, L1741). R239.
  Slot2Occupied,
  /// Chiseled bookshelf slot 3 holds an item (L1518, L1741). R239.
  Slot3Occupied,
  /// Chiseled bookshelf slot 4 holds an item (L1518, L1741). R239.
  Slot4Occupied,
  /// Chiseled bookshelf slot 5 holds an item (L1518, L1741). R239.
  Slot5Occupied,
  /// Repeater delay setting, 1 to 4, each step 2 ticks (L1520, L2198). A
  /// use cycles it (R304). Its key name is "delay" (APPROX, R304: the spec
  /// names the property and gives no key text).
  Delay,
  /// Comparator mode, `COMPARATOR_MODE_NAMES` order: compare, then subtract
  /// (L1535, L2185). A use toggles it (APPROX, R304: the spec gives no use).
  /// Its key name is "mode" (APPROX, R304).
  ComparatorMode,
  /// Note block pitch, 0 to 24, one semitone per step (L2163). A Note
  /// Block plays the pitch it holds when it becomes powered (R305). Its key
  /// name is "note" (APPROX, R305: the spec names the pitch, not the key).
  Note,
  /// Daylight detector inversion: 1 once it is inverted, so it gives 15
  /// minus the sun's level (L2205). A use toggles it (R306). Its key name
  /// is "inverted" (APPROX, R306: the spec names the mode, not the key).
  Inverted,
  /// A Dispenser, Dropper, or Crafter is triggered: 1 while a signal holds
  /// it, set at the rising signal (L2272, L2273; R307). Its key name is
  /// "triggered" (APPROX, R307: the spec names the state, not the key).
  Triggered,
  /// A Piston or Sticky Piston is extended: 1 while its head stands in
  /// front of it (L2256, L2265; R309). Its key name is "extended" (APPROX,
  /// R309: the spec names the state, not the key).
  Extended,
  /// The type of a Piston Head: default or sticky, `PISTON_TYPE_NAMES`
  /// order (L1535; R309). Its key name is "type" (APPROX, R309).
  PistonType,
  /// The shape of a rail, `RailShape::index`: ten values (L1534; R310). Its
  /// key name is "shape" (APPROX, R310: the spec names the shape, not the
  /// key).
  RailShape,
  /// A Tripwire string is disarmed: 1 once shears have been used on it
  /// (L2217; R311). Its key name is "disarmed" (APPROX, R311: the spec
  /// names the state, not the key).
  Disarmed,
  /// A Tripwire string was touched by an entity at the last settle: 1
  /// while contact holds, so its recheck stays powered (L2217; R311). Its
  /// key name is "touched" (APPROX, R311: the flag is ours).
  Touched,
  /// The rotation of a standing sign, 0 to 15 in steps of 22.5 degrees
  /// (L1520, L1667; R374). Its key name is "rotation" (APPROX, R374: the
  /// spec names the state, not the key).
  Rotation,
  /// A ceiling hanging sign is attached to the blocks beside it, or hangs
  /// from chains (L1667; R374). Its key name is "attached" (APPROX, R374).
  Attached,
  /// Which of the nine cells of a wing gate a block is, 0 to 8: from the
  /// lowest row up, and in each row towards the larger coordinate, so that 4
  /// is the middle one (`haiku_core::gate_cells`; APPROX, R632). Its key
  /// name is "cell".
  GateCell,
  /// A Sculk Catalyst blooms: 1 for the moment after something died near it
  /// (R679). Its key name is "bloom", by the names of its pictures (L6129).
  Bloom,
  /// Which of the twelve cells of a tally gate a block is, 0 to 11: from the
  /// lowest row up, and in each row towards the larger coordinate, so that 7
  /// is the middle one of the third row (`haiku_core::tally_cells`; APPROX,
  /// R695). Its key name is "cell".
  TallyCell,
  /// How many marks a tally gate has, 1 to 5: the level of its stronghold's
  /// arena (APPROX, R695). Its key name is "marks".
  Marks,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PropertyKey {
  /// The key name in state text, as in `oak_stairs[facing=north]`.
  ///
  /// Keys that never share a block share a name (`HorizontalFacing`,
  /// `HopperFacing`, and `Facing` are all "facing"; `Axis` and
  /// `HorizontalAxis` are both "axis"; `GateCell` and `TallyCell` are both
  /// "cell").
  pub fn name(self) -> &'static str {
    match self {
      PropertyKey::Axis | PropertyKey::HorizontalAxis => "axis",
      PropertyKey::Facing
      | PropertyKey::HorizontalFacing
      | PropertyKey::HopperFacing => "facing",
      PropertyKey::Half | PropertyKey::DoubleBlockHalf => "half",
      PropertyKey::SlabType | PropertyKey::ChestType => "type",
      PropertyKey::StairsShape => "shape",
      PropertyKey::Waterlogged => "waterlogged",
      PropertyKey::Snowy => "snowy",
      PropertyKey::Persistent => "persistent",
      PropertyKey::Lit => "lit",
      PropertyKey::Eye => "eye",
      PropertyKey::Occupied => "occupied",
      PropertyKey::Open => "open",
      PropertyKey::InWall => "in_wall",
      PropertyKey::Hanging => "hanging",
      PropertyKey::North | PropertyKey::WallNorth => "north",
      PropertyKey::East | PropertyKey::WallEast => "east",
      PropertyKey::South | PropertyKey::WallSouth => "south",
      PropertyKey::West | PropertyKey::WallWest => "west",
      PropertyKey::Up => "up",
      PropertyKey::Down => "down",
      PropertyKey::BedPart => "part",
      PropertyKey::Hinge => "hinge",
      PropertyKey::Age => "age",
      PropertyKey::Layers => "layers",
      PropertyKey::Distance => "distance",
      PropertyKey::Moisture => "moisture",
      PropertyKey::Level => "level",
      PropertyKey::Stage => "stage",
      PropertyKey::Candles => "candles",
      PropertyKey::Pickles => "pickles",
      PropertyKey::Eggs => "eggs",
      PropertyKey::Hatch => "hatch",
      PropertyKey::FlowerAmount => "flower_amount",
      PropertyKey::SegmentAmount => "segment_amount",
      PropertyKey::HoneyLevel => "honey_level",
      PropertyKey::Bites => "bites",
      PropertyKey::Charges => "charges",
      PropertyKey::Hydration => "hydration",
      PropertyKey::Power => "power",
      PropertyKey::WireNorth => "north",
      PropertyKey::WireEast => "east",
      PropertyKey::WireSouth => "south",
      PropertyKey::WireWest => "west",
      PropertyKey::SpeleothemThickness => "thickness",
      PropertyKey::VerticalDirection => "vertical_direction",
      PropertyKey::Powered => "powered",
      PropertyKey::Waxed => "waxed",
      PropertyKey::AttachFace => "face",
      PropertyKey::Slot0Occupied => "slot_0_occupied",
      PropertyKey::Slot1Occupied => "slot_1_occupied",
      PropertyKey::Slot2Occupied => "slot_2_occupied",
      PropertyKey::Slot3Occupied => "slot_3_occupied",
      PropertyKey::Slot4Occupied => "slot_4_occupied",
      PropertyKey::Slot5Occupied => "slot_5_occupied",
      PropertyKey::Delay => "delay",
      PropertyKey::ComparatorMode => "mode",
      PropertyKey::Note => "note",
      PropertyKey::Inverted => "inverted",
      PropertyKey::Triggered => "triggered",
      PropertyKey::Extended => "extended",
      PropertyKey::PistonType => "type",
      PropertyKey::RailShape => "shape",
      PropertyKey::Disarmed => "disarmed",
      PropertyKey::Touched => "touched",
      PropertyKey::Rotation => "rotation",
      PropertyKey::Attached => "attached",
      PropertyKey::GateCell | PropertyKey::TallyCell => "cell",
      PropertyKey::Bloom => "bloom",
      PropertyKey::Marks => "marks",
    }
  }

  /// Whether the key is a boolean (0 false, 1 true).
  pub fn is_boolean(self) -> bool {
    matches!(
      self,
      PropertyKey::Waterlogged
        | PropertyKey::Snowy
        | PropertyKey::Persistent
        | PropertyKey::Lit
        | PropertyKey::Powered
        | PropertyKey::Waxed
        | PropertyKey::Inverted
        | PropertyKey::Triggered
        | PropertyKey::Extended
        | PropertyKey::Eye
        | PropertyKey::Occupied
        | PropertyKey::Open
        | PropertyKey::InWall
        | PropertyKey::Hanging
        | PropertyKey::North
        | PropertyKey::East
        | PropertyKey::South
        | PropertyKey::West
        | PropertyKey::Up
        | PropertyKey::Down
        | PropertyKey::Slot0Occupied
        | PropertyKey::Slot1Occupied
        | PropertyKey::Slot2Occupied
        | PropertyKey::Slot3Occupied
        | PropertyKey::Slot4Occupied
        | PropertyKey::Slot5Occupied
        | PropertyKey::Disarmed
        | PropertyKey::Touched
        | PropertyKey::Attached
        | PropertyKey::Bloom
    )
  }

  /// Whether the key is an integer whose range each block chooses.
  pub fn is_integer(self) -> bool {
    matches!(
      self,
      PropertyKey::Age
        | PropertyKey::Layers
        | PropertyKey::Distance
        | PropertyKey::Moisture
        | PropertyKey::Level
        | PropertyKey::Stage
        | PropertyKey::Candles
        | PropertyKey::Pickles
        | PropertyKey::Eggs
        | PropertyKey::Hatch
        | PropertyKey::FlowerAmount
        | PropertyKey::SegmentAmount
        | PropertyKey::HoneyLevel
        | PropertyKey::Bites
        | PropertyKey::Charges
        | PropertyKey::Hydration
        | PropertyKey::Power
        | PropertyKey::Delay
        | PropertyKey::Note
        | PropertyKey::Rotation
        | PropertyKey::GateCell
        | PropertyKey::TallyCell
        | PropertyKey::Marks
    )
  }

  /// The widest range a block may give the key (Spec 4.2 (L1520)).
  ///
  /// Boolean and enumerated keys must use exactly this range.
  pub fn bounds(self) -> (u8, u8) {
    match self {
      PropertyKey::Axis => (0, 2),
      PropertyKey::HorizontalAxis => (0, 1),
      PropertyKey::Facing => (0, 5),
      PropertyKey::HorizontalFacing => (0, 3),
      PropertyKey::HopperFacing => (0, 4),
      PropertyKey::Half => (0, 1),
      PropertyKey::SlabType => (0, 2),
      PropertyKey::StairsShape => (0, 4),
      PropertyKey::WallNorth
      | PropertyKey::WallEast
      | PropertyKey::WallSouth
      | PropertyKey::WallWest => (0, 2),
      PropertyKey::BedPart => (0, 1),
      PropertyKey::Hinge => (0, 1),
      PropertyKey::ChestType => (0, 2),
      PropertyKey::DoubleBlockHalf => (0, 1),
      PropertyKey::Age => (0, AGE_MAX),
      PropertyKey::Layers => LAYERS_RANGE,
      PropertyKey::Distance => DISTANCE_RANGE,
      PropertyKey::Moisture => MOISTURE_RANGE,
      PropertyKey::Level => LEVEL_RANGE,
      PropertyKey::Stage => STAGE_RANGE,
      PropertyKey::FlowerAmount
      | PropertyKey::SegmentAmount
      | PropertyKey::Candles
      | PropertyKey::Pickles
      | PropertyKey::Eggs => AMOUNT_RANGE,
      PropertyKey::HoneyLevel => HONEY_LEVEL_RANGE,
      PropertyKey::Hatch => HATCH_RANGE,
      PropertyKey::Bites => BITES_RANGE,
      PropertyKey::Charges => CHARGES_RANGE,
      PropertyKey::Hydration => HYDRATION_RANGE,
      PropertyKey::Power => POWER_RANGE,
      PropertyKey::WireNorth
      | PropertyKey::WireEast
      | PropertyKey::WireSouth
      | PropertyKey::WireWest => (0, 2),
      PropertyKey::SpeleothemThickness => (0, 4),
      PropertyKey::VerticalDirection => (0, 1),
      PropertyKey::AttachFace => (0, 2),
      PropertyKey::Delay => DELAY_RANGE,
      PropertyKey::ComparatorMode => (0, 1),
      PropertyKey::Note => NOTE_RANGE,
      PropertyKey::RailShape => (0, 9),
      PropertyKey::Rotation => ROTATION_RANGE,
      PropertyKey::GateCell => GATE_CELL_RANGE,
      PropertyKey::TallyCell => TALLY_CELL_RANGE,
      PropertyKey::Marks => MARKS_RANGE,
      _ => (0, 1),
    }
  }

  /// The text of value `v`, as `describe` writes it.
  ///
  /// # Panics
  ///
  /// When `v` is outside `bounds`.
  pub fn value_text(self, v: u8) -> String {
    let (lo, hi) = self.bounds();
    assert!(
      (lo..=hi).contains(&v),
      "value {v} is outside {lo}..={hi} for {self:?}"
    );
    if self.is_integer() {
      return v.to_string();
    }
    let i = usize::from(v);
    let name = match self {
      PropertyKey::Axis => AXIS_NAMES[i],
      PropertyKey::HorizontalAxis => HORIZONTAL_AXIS_NAMES[i],
      PropertyKey::Facing => FACING_NAMES[i],
      PropertyKey::HorizontalFacing => HORIZONTAL_NAMES[i],
      PropertyKey::HopperFacing => HOPPER_FACING_NAMES[i],
      PropertyKey::Half => Half::from_index(v).name(),
      PropertyKey::SlabType => SlabType::from_index(v).name(),
      PropertyKey::StairsShape => StairsShape::from_index(v).name(),
      PropertyKey::WallNorth
      | PropertyKey::WallEast
      | PropertyKey::WallSouth
      | PropertyKey::WallWest => WallSide::from_index(v).name(),
      PropertyKey::BedPart => BedPart::from_index(v).name(),
      PropertyKey::Hinge => DoorHinge::from_index(v).name(),
      PropertyKey::ChestType => ChestType::from_index(v).name(),
      PropertyKey::WireNorth
      | PropertyKey::WireEast
      | PropertyKey::WireSouth
      | PropertyKey::WireWest => RedstoneSide::from_index(v).name(),
      PropertyKey::DoubleBlockHalf => DoubleBlockHalf::from_index(v).name(),
      PropertyKey::AttachFace => AttachFace::from_index(v).name(),
      PropertyKey::SpeleothemThickness => THICKNESS_NAMES[i],
      PropertyKey::VerticalDirection => VERTICAL_DIRECTION_NAMES[i],
      PropertyKey::ComparatorMode => COMPARATOR_MODE_NAMES[i],
      PropertyKey::PistonType => PISTON_TYPE_NAMES[i],
      PropertyKey::RailShape => RailShape::from_index(v).name(),
      _ => BOOL_NAMES[i],
    };
    name.to_string()
  }

  /// The value whose text is `text`, the inverse of `value_text`.
  ///
  /// Integer values are checked against `bounds` only; the caller
  /// checks the block's own range.
  ///
  /// # Errors
  ///
  /// `NotAnInteger` when an integer key's text is not a `u8` (the
  /// parse failure is kept as the source), `OutOfBounds` when it lies
  /// outside `bounds`, and `UnknownValue` when no value of a boolean
  /// or enumerated key has the text.
  pub fn parse_value(self, text: &str) -> Result<u8, PropertyValueError> {
    let (lo, hi) = self.bounds();
    if self.is_integer() {
      let v: u8 = match text.parse() {
        Ok(v) => v,
        Err(source) => {
          return Err(PropertyValueError::NotAnInteger {
            key: self,
            text: text.to_string(),
            source,
          });
        }
      };
      if !(lo..=hi).contains(&v) {
        return Err(PropertyValueError::OutOfBounds {
          key: self,
          value: v,
          min: lo,
          max: hi,
        });
      }
      return Ok(v);
    }
    match (lo..=hi).find(|&v| self.value_text(v) == text) {
      Some(v) => Ok(v),
      None => Err(PropertyValueError::UnknownValue {
        key: self,
        text: text.to_string(),
      }),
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
  fn r246_hopper_facing_is_down_or_a_side_and_never_up() {
    let key = PropertyKey::HopperFacing;
    assert!(!key.is_boolean() && !key.is_integer());
    assert_eq!(key.name(), "facing");
    assert_eq!(key.bounds(), (0, 4), "five values, no up");
    assert_eq!(key.value_text(0), "down");
    assert_eq!(key.value_text(4), "east");
    assert_eq!(key.parse_value("west"), Ok(3));
    assert!(key.parse_value("up").is_err(), "a hopper cannot face up");
    for v in 0..=4 {
      let text = key.value_text(v);
      assert_eq!(key.parse_value(&text), Ok(v), "{text}");
    }
  }

  #[test]
  fn r632_the_cell_of_a_gate_is_an_integer_from_0_to_8_named_cell() {
    let key = PropertyKey::GateCell;
    assert!(key.is_integer() && !key.is_boolean());
    assert_eq!((key.name(), key.bounds()), ("cell", (0, 8)));
    assert_eq!(key.parse_value("8"), Ok(8));
    assert!(key.parse_value("9").is_err());
  }

  #[test]
  fn r695_the_cell_and_the_marks_of_a_tally_gate_are_integers() {
    let cell = PropertyKey::TallyCell;
    assert!(cell.is_integer() && !cell.is_boolean());
    assert_eq!((cell.name(), cell.bounds()), ("cell", (0, 11)));
    assert_eq!(cell.parse_value("11"), Ok(11));
    assert!(cell.parse_value("12").is_err());
    let marks = PropertyKey::Marks;
    assert!(marks.is_integer() && !marks.is_boolean());
    assert_eq!((marks.name(), marks.bounds()), ("marks", (1, 5)));
    assert_eq!(marks.value_text(5), "5");
    assert!(marks.parse_value("0").is_err(), "none has no mark");
    assert!(marks.parse_value("6").is_err());
  }

  #[test]
  fn r679_bloom_is_a_boolean_named_bloom() {
    let key = PropertyKey::Bloom;
    assert!(key.is_boolean() && !key.is_integer());
    assert_eq!((key.name(), key.bounds()), ("bloom", (0, 1)));
    assert_eq!(key.parse_value("true"), Ok(1));
    assert_eq!(key.value_text(0), "false");
  }

  #[test]
  fn r235_candles_is_an_integer_from_1_to_4_named_candles() {
    assert!(PropertyKey::Candles.is_integer());
    assert!(!PropertyKey::Candles.is_boolean());
    assert_eq!(PropertyKey::Candles.name(), "candles");
    assert_eq!(PropertyKey::Candles.bounds(), (1, 4));
    assert_eq!(PropertyKey::Candles.parse_value("4"), Ok(4));
    assert!(PropertyKey::Candles.parse_value("0").is_err());
    assert!(PropertyKey::Candles.parse_value("5").is_err());
  }

  #[test]
  fn spec_4_2_enumerated_values_round_trip_through_text() {
    let keys = [
      PropertyKey::Axis,
      PropertyKey::HorizontalAxis,
      PropertyKey::Facing,
      PropertyKey::HorizontalFacing,
      PropertyKey::Half,
      PropertyKey::SlabType,
      PropertyKey::StairsShape,
      PropertyKey::WallNorth,
      PropertyKey::BedPart,
      PropertyKey::ChestType,
      PropertyKey::DoubleBlockHalf,
      PropertyKey::Hinge,
      PropertyKey::Waterlogged,
    ];
    for key in keys {
      let (lo, hi) = key.bounds();
      for v in lo..=hi {
        let text = key.value_text(v);
        assert_eq!(key.parse_value(&text), Ok(v), "{key:?} {text}");
      }
    }
  }

  #[test]
  fn spec_4_2_integer_bounds_follow_the_property_list() {
    assert_eq!(PropertyKey::Layers.bounds(), (1, 8));
    assert_eq!(PropertyKey::Distance.bounds(), (1, 7));
    assert_eq!(PropertyKey::Moisture.bounds(), (0, 7));
    assert_eq!(PropertyKey::Level.bounds(), (0, 15));
    assert_eq!(PropertyKey::Stage.bounds(), (0, 1));
    assert_eq!(PropertyKey::FlowerAmount.bounds(), (1, 4));
    assert_eq!(PropertyKey::SegmentAmount.bounds(), (1, 4));
    assert_eq!(PropertyKey::FlowerAmount.parse_value("4"), Ok(4));
    assert!(PropertyKey::Down.is_boolean());
    assert_eq!(
      PropertyKey::Age.parse_value("26"),
      Err(PropertyValueError::OutOfBounds {
        key: PropertyKey::Age,
        value: 26,
        min: 0,
        max: 25,
      })
    );
    assert_eq!(PropertyKey::Age.parse_value("7"), Ok(7));
  }

  #[test]
  fn r238_pickles_eggs_and_hatch_are_integers_with_spec_ranges() {
    for key in [PropertyKey::Pickles, PropertyKey::Eggs] {
      assert!(key.is_integer(), "{key:?}");
      assert_eq!(key.bounds(), (1, 4), "{key:?}");
    }
    assert!(PropertyKey::Hatch.is_integer());
    assert_eq!(PropertyKey::Hatch.bounds(), (0, 2));
    assert_eq!(PropertyKey::Pickles.name(), "pickles");
    assert_eq!(PropertyKey::Eggs.name(), "eggs");
    assert_eq!(PropertyKey::Hatch.name(), "hatch");
    assert!(PropertyKey::Eggs.parse_value("5").is_err());
    assert_eq!(PropertyKey::Hatch.parse_value("2"), Ok(2));
  }

  #[test]
  fn r229_eye_is_a_boolean_named_eye_with_the_full_range() {
    assert!(PropertyKey::Eye.is_boolean());
    assert!(!PropertyKey::Eye.is_integer());
    assert_eq!(PropertyKey::Eye.name(), "eye");
    assert_eq!(PropertyKey::Eye.bounds(), (0, 1));
    assert_eq!(PropertyKey::Eye.parse_value("true"), Ok(1));
    assert_eq!(PropertyKey::Eye.value_text(0), "false");
  }

  #[test]
  fn r232_honey_level_is_an_integer_from_0_to_5_named_honey_level() {
    assert!(PropertyKey::HoneyLevel.is_integer());
    assert!(!PropertyKey::HoneyLevel.is_boolean());
    assert_eq!(PropertyKey::HoneyLevel.name(), "honey_level");
    assert_eq!(PropertyKey::HoneyLevel.bounds(), (0, 5));
    assert_eq!(PropertyKey::HoneyLevel.parse_value("5"), Ok(5));
    assert!(PropertyKey::HoneyLevel.parse_value("6").is_err());
  }

  #[test]
  fn unknown_value_text_is_rejected() {
    assert_eq!(
      PropertyKey::Facing.parse_value("sideways"),
      Err(PropertyValueError::UnknownValue {
        key: PropertyKey::Facing,
        text: "sideways".to_string(),
      })
    );
    assert!(matches!(
      PropertyKey::Lit.parse_value("1"),
      Err(PropertyValueError::UnknownValue { .. })
    ));
  }

  #[test]
  fn an_integer_parse_failure_is_kept_not_discarded() {
    for text in ["300", "-1", "seven", ""] {
      match PropertyKey::Age.parse_value(text) {
        Err(PropertyValueError::NotAnInteger {
          key,
          text: t,
          source,
        }) => {
          assert_eq!(key, PropertyKey::Age);
          assert_eq!(t, text);
          assert_eq!(Err(source), text.parse::<u8>());
        }
        other => panic!("{text:?} gave {other:?}"),
      }
    }
  }

  #[test]
  fn r239_bites_is_an_integer_from_0_to_6_named_bites() {
    assert!(PropertyKey::Bites.is_integer());
    assert!(!PropertyKey::Bites.is_boolean());
    assert_eq!(PropertyKey::Bites.name(), "bites");
    assert_eq!(PropertyKey::Bites.bounds(), (0, 6));
    assert_eq!(PropertyKey::Bites.parse_value("6"), Ok(6));
    assert!(PropertyKey::Bites.parse_value("7").is_err());
  }

  #[test]
  fn r239_the_six_chiseled_slots_are_booleans_named_by_slot() {
    let slots = [
      PropertyKey::Slot0Occupied,
      PropertyKey::Slot1Occupied,
      PropertyKey::Slot2Occupied,
      PropertyKey::Slot3Occupied,
      PropertyKey::Slot4Occupied,
      PropertyKey::Slot5Occupied,
    ];
    for (i, key) in slots.into_iter().enumerate() {
      assert!(key.is_boolean(), "{key:?}");
      assert!(!key.is_integer(), "{key:?}");
      assert_eq!(key.bounds(), (0, 1), "{key:?}");
      assert_eq!(key.name(), format!("slot_{i}_occupied"));
      assert_eq!(key.parse_value("true"), Ok(1));
    }
  }

  #[test]
  fn r240_powered_is_a_boolean_and_charges_runs_0_to_4() {
    assert!(PropertyKey::Powered.is_boolean());
    assert!(!PropertyKey::Powered.is_integer());
    assert_eq!(PropertyKey::Powered.name(), "powered");
    assert_eq!(PropertyKey::Powered.parse_value("true"), Ok(1));
    assert!(PropertyKey::Charges.is_integer());
    assert!(!PropertyKey::Charges.is_boolean());
    assert_eq!(PropertyKey::Charges.name(), "charges");
    assert_eq!(PropertyKey::Charges.bounds(), (0, 4));
    assert_eq!(PropertyKey::Charges.parse_value("4"), Ok(4));
    assert!(PropertyKey::Charges.parse_value("5").is_err());
  }

  #[test]
  fn r253_hydration_is_an_integer_from_0_to_3_named_hydration() {
    assert!(PropertyKey::Hydration.is_integer());
    assert!(!PropertyKey::Hydration.is_boolean());
    assert_eq!(PropertyKey::Hydration.name(), "hydration");
    assert_eq!(PropertyKey::Hydration.bounds(), (0, 3), "L1520, L1687");
    assert_eq!(PropertyKey::Hydration.parse_value("3"), Ok(3));
    assert!(PropertyKey::Hydration.parse_value("4").is_err());
  }

  #[test]
  fn r250_thickness_has_five_named_values_in_spec_order() {
    let key = PropertyKey::SpeleothemThickness;
    assert_eq!(key.name(), "thickness");
    assert!(!key.is_boolean());
    assert!(!key.is_integer());
    assert_eq!(key.bounds(), (0, 4));
    let names: Vec<String> = (0..=4).map(|v| key.value_text(v)).collect();
    assert_eq!(names, ["tip_merge", "tip", "frustum", "middle", "base"]);
    assert_eq!(key.parse_value("base"), Ok(4));
    assert!(key.parse_value("spike").is_err());
  }

  #[test]
  fn r250_vertical_direction_is_up_or_down() {
    let key = PropertyKey::VerticalDirection;
    assert_eq!(key.name(), "vertical_direction");
    assert!(!key.is_boolean());
    assert_eq!(key.bounds(), (0, 1));
    assert_eq!(key.value_text(0), "up");
    assert_eq!(key.value_text(1), "down");
    assert_eq!(key.parse_value("down"), Ok(1));
  }

  #[test]
  fn r310_rail_shape_is_0_to_9_named_shape_and_reads_its_names() {
    let key = PropertyKey::RailShape;
    assert_eq!(key.name(), "shape");
    assert!(!key.is_boolean() && !key.is_integer());
    assert_eq!(key.bounds(), (0, 9), "L1534");
    assert_eq!(key.value_text(0), "north_south");
    assert_eq!(key.value_text(9), "north_east");
    assert_eq!(key.parse_value("ascending_west"), Ok(3));
    assert!(key.parse_value("diagonal").is_err());
  }

  #[test]
  fn r300_power_is_an_integer_from_0_to_15_named_power() {
    assert!(PropertyKey::Power.is_integer());
    assert!(!PropertyKey::Power.is_boolean());
    assert_eq!(PropertyKey::Power.name(), "power");
    assert_eq!(PropertyKey::Power.bounds(), (0, 15), "L2121");
    assert_eq!(PropertyKey::Power.parse_value("15"), Ok(15));
    assert!(PropertyKey::Power.parse_value("16").is_err());
  }

  #[test]
  fn r300_wire_connections_are_none_side_up_per_side() {
    let keys = [
      PropertyKey::WireNorth,
      PropertyKey::WireEast,
      PropertyKey::WireSouth,
      PropertyKey::WireWest,
    ];
    let names = ["north", "east", "south", "west"];
    for (key, name) in keys.into_iter().zip(names) {
      assert!(!key.is_boolean() && !key.is_integer(), "{key:?}");
      assert_eq!(key.name(), name, "{key:?}");
      assert_eq!(key.bounds(), (0, 2), "{key:?}");
      assert_eq!(key.value_text(0), "none");
      assert_eq!(key.value_text(1), "side");
      assert_eq!(key.value_text(2), "up");
      assert_eq!(key.parse_value("up"), Ok(2), "{key:?}");
    }
  }

  #[test]
  fn r304_delay_is_an_integer_from_1_to_4_named_delay() {
    assert!(PropertyKey::Delay.is_integer());
    assert!(!PropertyKey::Delay.is_boolean());
    assert_eq!(PropertyKey::Delay.name(), "delay");
    assert_eq!(PropertyKey::Delay.bounds(), (1, 4), "L1520, L2198");
    assert_eq!(PropertyKey::Delay.value_text(4), "4");
    assert_eq!(PropertyKey::Delay.parse_value("1"), Ok(1));
    assert!(PropertyKey::Delay.parse_value("0").is_err());
    assert!(PropertyKey::Delay.parse_value("5").is_err());
  }

  #[test]
  fn r306_inverted_is_a_boolean_named_inverted() {
    let key = PropertyKey::Inverted;
    assert!(key.is_boolean() && !key.is_integer());
    assert_eq!(key.name(), "inverted");
    assert_eq!(key.bounds(), (0, 1), "L2205");
    assert_eq!(key.parse_value("true"), Ok(1));
    assert_eq!(key.value_text(0), "false");
  }

  #[test]
  fn r307_triggered_is_a_boolean_named_triggered() {
    let key = PropertyKey::Triggered;
    assert!(key.is_boolean() && !key.is_integer());
    assert_eq!(key.name(), "triggered");
    assert_eq!(key.bounds(), (0, 1), "L2272");
    assert_eq!(key.parse_value("true"), Ok(1));
    assert_eq!(key.value_text(0), "false");
  }

  #[test]
  fn r304_comparator_mode_is_compare_or_subtract() {
    let key = PropertyKey::ComparatorMode;
    assert_eq!(key.name(), "mode");
    assert!(!key.is_boolean() && !key.is_integer());
    assert_eq!(key.bounds(), (0, 1), "L1535");
    assert_eq!(key.value_text(0), "compare");
    assert_eq!(key.value_text(1), "subtract");
    assert_eq!(key.parse_value("subtract"), Ok(1));
    assert!(key.parse_value("add").is_err());
  }

  #[test]
  fn r305_note_is_an_integer_from_0_to_24_named_note() {
    let key = PropertyKey::Note;
    assert!(key.is_integer());
    assert!(!key.is_boolean());
    assert_eq!(key.name(), "note");
    assert_eq!(key.bounds(), (0, 24), "25 pitches (L2163)");
    assert_eq!(key.value_text(24), "24");
    assert_eq!(key.parse_value("0"), Ok(0));
    assert!(key.parse_value("25").is_err());
  }

  #[test]
  fn r309_extended_is_a_boolean_named_extended() {
    let key = PropertyKey::Extended;
    assert!(key.is_boolean());
    assert!(!key.is_integer());
    assert_eq!(key.name(), "extended");
    assert_eq!(key.bounds(), (0, 1));
    assert_eq!(key.value_text(1), "true");
  }

  #[test]
  fn r309_piston_type_is_default_or_sticky_named_type() {
    let key = PropertyKey::PistonType;
    assert!(!key.is_boolean());
    assert!(!key.is_integer());
    assert_eq!(key.name(), "type");
    assert_eq!(key.bounds(), (0, 1), "L1535: default, sticky");
    assert_eq!(key.value_text(0), "default");
    assert_eq!(key.value_text(1), "sticky");
    assert_eq!(key.parse_value("sticky"), Ok(1));
  }
}
