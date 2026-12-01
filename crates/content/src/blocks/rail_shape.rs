//! RailShape: the shape of a rail, which its neighbours decide (Spec 5.12.1,
//! L1534; R310).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The shape of a rail (L1534): two straight shapes along each axis, four
/// ascending shapes, and four corners (curves).
///
/// The spec names the shapes "north-south, east-west, four ascending, and
/// four corner shapes" and gives no order. The stored index puts the flat
/// north-south shape first, so the default state is straight (APPROX,
/// R310: the index order is ours).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RailShape {
  /// A straight rail along the north and south (the default).
  NorthSouth,
  /// A straight rail along the east and west.
  EastWest,
  /// A rail that rises toward the east.
  AscendingEast,
  /// A rail that rises toward the west.
  AscendingWest,
  /// A rail that rises toward the north.
  AscendingNorth,
  /// A rail that rises toward the south.
  AscendingSouth,
  /// A curve that joins the south and the east.
  SouthEast,
  /// A curve that joins the south and the west.
  SouthWest,
  /// A curve that joins the north and the west.
  NorthWest,
  /// A curve that joins the north and the east.
  NorthEast,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RailShape {
  /// Every member in `index` order.
  pub const ALL: [RailShape; 10] = [
    RailShape::NorthSouth,
    RailShape::EastWest,
    RailShape::AscendingEast,
    RailShape::AscendingWest,
    RailShape::AscendingNorth,
    RailShape::AscendingSouth,
    RailShape::SouthEast,
    RailShape::SouthWest,
    RailShape::NorthWest,
    RailShape::NorthEast,
  ];

  /// The stored property value (north-south 0, east-west 1, ascending
  /// east 2, west 3, north 4, south 5, curves south-east 6, south-west 7,
  /// north-west 8, north-east 9).
  pub fn index(self) -> u8 {
    match self {
      RailShape::NorthSouth => 0,
      RailShape::EastWest => 1,
      RailShape::AscendingEast => 2,
      RailShape::AscendingWest => 3,
      RailShape::AscendingNorth => 4,
      RailShape::AscendingSouth => 5,
      RailShape::SouthEast => 6,
      RailShape::SouthWest => 7,
      RailShape::NorthWest => 8,
      RailShape::NorthEast => 9,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 10 or more.
  pub fn from_index(i: u8) -> RailShape {
    match i {
      0 => RailShape::NorthSouth,
      1 => RailShape::EastWest,
      2 => RailShape::AscendingEast,
      3 => RailShape::AscendingWest,
      4 => RailShape::AscendingNorth,
      5 => RailShape::AscendingSouth,
      6 => RailShape::SouthEast,
      7 => RailShape::SouthWest,
      8 => RailShape::NorthWest,
      9 => RailShape::NorthEast,
      _ => panic!("rail_shape index {i} is outside 0..=9"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      RailShape::NorthSouth => "north_south",
      RailShape::EastWest => "east_west",
      RailShape::AscendingEast => "ascending_east",
      RailShape::AscendingWest => "ascending_west",
      RailShape::AscendingNorth => "ascending_north",
      RailShape::AscendingSouth => "ascending_south",
      RailShape::SouthEast => "south_east",
      RailShape::SouthWest => "south_west",
      RailShape::NorthWest => "north_west",
      RailShape::NorthEast => "north_east",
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
  fn r310_from_index_inverts_index() {
    for v in RailShape::ALL {
      assert_eq!(RailShape::from_index(v.index()), v);
    }
  }

  #[test]
  fn r310_there_are_ten_shapes_in_index_order() {
    for (i, v) in RailShape::ALL.iter().enumerate() {
      assert_eq!(usize::from(v.index()), i, "{v:?}");
    }
    assert_eq!(RailShape::ALL.len(), 10, "L1534");
  }

  #[test]
  fn r310_names_follow_the_spec_shapes() {
    let names: Vec<&str> =
      RailShape::ALL.iter().map(|v| v.name()).collect();
    assert_eq!(
      names,
      [
        "north_south",
        "east_west",
        "ascending_east",
        "ascending_west",
        "ascending_north",
        "ascending_south",
        "south_east",
        "south_west",
        "north_west",
        "north_east",
      ]
    );
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn r310_from_index_panics_past_the_end() {
    RailShape::from_index(10);
  }
}
