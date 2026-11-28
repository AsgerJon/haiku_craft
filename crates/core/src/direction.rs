//! Direction: the six block faces and their offsets.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Axis;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Degrees in a quarter turn of yaw (architecture section 4.4).
const QUARTER_TURN_DEGREES: f64 = 90.0;

/// The horizontal direction faced at yaw 0, 90, 180, and 270 degrees.
///
/// Architecture section 4.4 (R12): yaw 0 faces +Z (South) and yaw 90
/// faces -X (West).
const YAW_FACINGS: [Direction; 4] = [
  Direction::South,
  Direction::West,
  Direction::North,
  Direction::East,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the six faces of a block.
///
/// Orientation follows architecture section 4.4 (R12): +X is east, +Y
/// is up, +Z is south, so North is -Z. The declaration order is the
/// `index` order that block properties store (section 3.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
  /// Towards -Y.
  Down,
  /// Towards +Y.
  Up,
  /// Towards -Z.
  North,
  /// Towards +Z.
  South,
  /// Towards -X.
  West,
  /// Towards +X.
  East,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Direction {
  /// Every direction in `index` order: Down, Up, North, South, West,
  /// East.
  /// Structural table, exempt under R85.
  pub const ALL: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
  ];

  /// The horizontal directions clockwise from North: N, E, S, W.
  /// Structural table, exempt under R85.
  pub const HORIZONTAL: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
  ];

  /// The unit step `(dx, dy, dz)` towards this face.
  pub fn offset(self) -> (i32, i32, i32) {
    match self {
      Direction::Down => (0, -1, 0),
      Direction::Up => (0, 1, 0),
      Direction::North => (0, 0, -1),
      Direction::South => (0, 0, 1),
      Direction::West => (-1, 0, 0),
      Direction::East => (1, 0, 0),
    }
  }

  /// The face pointing the other way.
  pub fn opposite(self) -> Direction {
    match self {
      Direction::Down => Direction::Up,
      Direction::Up => Direction::Down,
      Direction::North => Direction::South,
      Direction::South => Direction::North,
      Direction::West => Direction::East,
      Direction::East => Direction::West,
    }
  }

  /// The axis this direction runs along.
  pub fn axis(self) -> Axis {
    match self {
      Direction::Down | Direction::Up => Axis::Y,
      Direction::North | Direction::South => Axis::Z,
      Direction::West | Direction::East => Axis::X,
    }
  }

  /// The position in `ALL`, which is the stored `Facing` value.
  pub fn index(self) -> usize {
    match self {
      Direction::Down => 0,
      Direction::Up => 1,
      Direction::North => 2,
      Direction::South => 3,
      Direction::West => 4,
      Direction::East => 5,
    }
  }

  /// The direction at position `i` of `ALL`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 6 or more.
  pub fn from_index(i: usize) -> Direction {
    assert!(
      i < Direction::ALL.len(),
      "direction index {i} is outside 0..6"
    );
    Direction::ALL[i]
  }

  /// The horizontal direction a yaw angle in degrees faces.
  ///
  /// Each direction covers the 90 degrees centred on its own yaw
  /// (South 0, West 90, North 180, East 270; section 4.4). Any finite
  /// angle is accepted, including negative and wrapped ones.
  ///
  /// # Panics
  ///
  /// When `yaw_deg` is not finite.
  pub fn from_yaw(yaw_deg: f32) -> Direction {
    assert!(yaw_deg.is_finite(), "yaw {yaw_deg} is not finite");
    let quarters = (f64::from(yaw_deg) / QUARTER_TURN_DEGREES + 0.5)
      .floor()
      .rem_euclid(YAW_FACINGS.len() as f64);
    YAW_FACINGS[quarters as usize]
  }

  /// The next horizontal direction clockwise seen from above.
  ///
  /// North becomes East, East South, South West, and West North.
  ///
  /// # Panics
  ///
  /// When called on `Up` or `Down`.
  pub fn rotate_cw(self) -> Direction {
    match self {
      Direction::North => Direction::East,
      Direction::East => Direction::South,
      Direction::South => Direction::West,
      Direction::West => Direction::North,
      Direction::Up | Direction::Down => {
        panic!("{self:?} has no horizontal rotation")
      }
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
  fn north_is_minus_z_and_east_is_plus_x() {
    assert_eq!(Direction::North.offset(), (0, 0, -1));
    assert_eq!(Direction::South.offset(), (0, 0, 1));
    assert_eq!(Direction::East.offset(), (1, 0, 0));
    assert_eq!(Direction::West.offset(), (-1, 0, 0));
    assert_eq!(Direction::Up.offset(), (0, 1, 0));
    assert_eq!(Direction::Down.offset(), (0, -1, 0));
  }

  #[test]
  fn opposite_negates_offset_and_is_an_involution() {
    for d in Direction::ALL {
      let (x, y, z) = d.offset();
      assert_eq!(d.opposite().offset(), (-x, -y, -z));
      assert_eq!(d.opposite().opposite(), d);
      assert_eq!(d.opposite().axis(), d.axis());
    }
  }

  #[test]
  fn axis_matches_offset() {
    for d in Direction::ALL {
      let (x, y, z) = d.offset();
      let expected = if x != 0 {
        Axis::X
      } else if y != 0 {
        Axis::Y
      } else {
        assert_ne!(z, 0, "{d:?} has a zero offset");
        Axis::Z
      };
      assert_eq!(d.axis(), expected, "{d:?}");
    }
  }

  #[test]
  fn index_follows_all_and_from_index_inverts_it() {
    for (i, d) in Direction::ALL.into_iter().enumerate() {
      assert_eq!(d.index(), i);
      assert_eq!(Direction::from_index(i), d);
    }
    assert_eq!(Direction::Down.index(), 0);
    assert_eq!(Direction::East.index(), 5);
  }

  #[test]
  #[should_panic(expected = "direction index 6")]
  fn from_index_panics_at_6() {
    Direction::from_index(6);
  }

  #[test]
  fn horizontal_is_north_east_south_west() {
    assert_eq!(
      Direction::HORIZONTAL,
      [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West
      ]
    );
  }

  #[test]
  fn from_yaw_follows_section_4_4() {
    assert_eq!(Direction::from_yaw(0.0), Direction::South);
    assert_eq!(Direction::from_yaw(90.0), Direction::West);
    assert_eq!(Direction::from_yaw(180.0), Direction::North);
    assert_eq!(Direction::from_yaw(270.0), Direction::East);
    assert_eq!(Direction::from_yaw(-90.0), Direction::East);
    assert_eq!(Direction::from_yaw(360.0), Direction::South);
    assert_eq!(Direction::from_yaw(44.0), Direction::South);
    assert_eq!(Direction::from_yaw(46.0), Direction::West);
    assert_eq!(Direction::from_yaw(-44.0), Direction::South);
    assert_eq!(Direction::from_yaw(-46.0), Direction::East);
    assert_eq!(Direction::from_yaw(725.0), Direction::South);
  }

  #[test]
  #[should_panic(expected = "not finite")]
  fn from_yaw_panics_on_nan() {
    Direction::from_yaw(f32::NAN);
  }

  #[test]
  fn rotate_cw_walks_horizontal_in_order() {
    for (i, d) in Direction::HORIZONTAL.into_iter().enumerate() {
      let next = Direction::HORIZONTAL[(i + 1) % 4];
      assert_eq!(d.rotate_cw(), next);
    }
  }

  #[test]
  #[should_panic(expected = "no horizontal rotation")]
  fn rotate_cw_panics_on_up() {
    Direction::Up.rotate_cw();
  }
}
