//! PropertyKey: the named block state properties (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BedPart, ChestType, DoubleBlockHalf, Half, PropertyValueError, SlabType,
  StairsShape, WallSide,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Value names of `Facing`, in `Direction::index` order (section 3.0).
const FACING_NAMES: [&str; 6] =
  ["down", "up", "north", "south", "west", "east"];

/// Value names of `HorizontalFacing`, in `Direction::HORIZONTAL` order.
const HORIZONTAL_NAMES: [&str; 4] = ["north", "east", "south", "west"];

/// Value names of `Axis`, in `Axis::index` order (section 3.0).
const AXIS_NAMES: [&str; 3] = ["x", "y", "z"];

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

/// Flower amount and segment amount run from 1 to 4 (L1520).
const AMOUNT_RANGE: (u8, u8) = (1, 4);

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
  /// Six-way facing, `Direction::index` (L1524).
  Facing,
  /// Four-way facing, position in `Direction::HORIZONTAL` (L1524).
  HorizontalFacing,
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
  /// Covers the bottom face (huge mushroom blocks) (L1518).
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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PropertyKey {
  /// The key name in state text, as in `oak_stairs[facing=north]`.
  ///
  /// Keys that never share a block share a name (`HorizontalFacing`
  /// and `Facing` are both "facing").
  pub fn name(self) -> &'static str {
    match self {
      PropertyKey::Axis => "axis",
      PropertyKey::Facing | PropertyKey::HorizontalFacing => "facing",
      PropertyKey::Half | PropertyKey::DoubleBlockHalf => "half",
      PropertyKey::SlabType | PropertyKey::ChestType => "type",
      PropertyKey::StairsShape => "shape",
      PropertyKey::Waterlogged => "waterlogged",
      PropertyKey::Snowy => "snowy",
      PropertyKey::Persistent => "persistent",
      PropertyKey::Lit => "lit",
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
      PropertyKey::Age => "age",
      PropertyKey::Layers => "layers",
      PropertyKey::Distance => "distance",
      PropertyKey::Moisture => "moisture",
      PropertyKey::Level => "level",
      PropertyKey::Stage => "stage",
      PropertyKey::FlowerAmount => "flower_amount",
      PropertyKey::SegmentAmount => "segment_amount",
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
        | PropertyKey::FlowerAmount
        | PropertyKey::SegmentAmount
    )
  }

  /// The widest range a block may give the key (Spec 4.2 (L1520)).
  ///
  /// Boolean and enumerated keys must use exactly this range.
  pub fn bounds(self) -> (u8, u8) {
    match self {
      PropertyKey::Axis => (0, 2),
      PropertyKey::Facing => (0, 5),
      PropertyKey::HorizontalFacing => (0, 3),
      PropertyKey::Half => (0, 1),
      PropertyKey::SlabType => (0, 2),
      PropertyKey::StairsShape => (0, 4),
      PropertyKey::WallNorth
      | PropertyKey::WallEast
      | PropertyKey::WallSouth
      | PropertyKey::WallWest => (0, 2),
      PropertyKey::BedPart => (0, 1),
      PropertyKey::ChestType => (0, 2),
      PropertyKey::DoubleBlockHalf => (0, 1),
      PropertyKey::Age => (0, AGE_MAX),
      PropertyKey::Layers => LAYERS_RANGE,
      PropertyKey::Distance => DISTANCE_RANGE,
      PropertyKey::Moisture => MOISTURE_RANGE,
      PropertyKey::Level => LEVEL_RANGE,
      PropertyKey::Stage => STAGE_RANGE,
      PropertyKey::FlowerAmount | PropertyKey::SegmentAmount => AMOUNT_RANGE,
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
      PropertyKey::Facing => FACING_NAMES[i],
      PropertyKey::HorizontalFacing => HORIZONTAL_NAMES[i],
      PropertyKey::Half => Half::from_index(v).name(),
      PropertyKey::SlabType => SlabType::from_index(v).name(),
      PropertyKey::StairsShape => StairsShape::from_index(v).name(),
      PropertyKey::WallNorth
      | PropertyKey::WallEast
      | PropertyKey::WallSouth
      | PropertyKey::WallWest => WallSide::from_index(v).name(),
      PropertyKey::BedPart => BedPart::from_index(v).name(),
      PropertyKey::ChestType => ChestType::from_index(v).name(),
      PropertyKey::DoubleBlockHalf => DoubleBlockHalf::from_index(v).name(),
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
  fn spec_4_2_enumerated_values_round_trip_through_text() {
    let keys = [
      PropertyKey::Axis,
      PropertyKey::Facing,
      PropertyKey::HorizontalFacing,
      PropertyKey::Half,
      PropertyKey::SlabType,
      PropertyKey::StairsShape,
      PropertyKey::WallNorth,
      PropertyKey::BedPart,
      PropertyKey::ChestType,
      PropertyKey::DoubleBlockHalf,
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
}
