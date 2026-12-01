//! RedstoneSide: how Redstone Wire joins one side (Spec 4.2, R300).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The connection of a wire toward one horizontal side (L1533).
///
/// The spec names the values "up, side, none". The stored index puts
/// `None` first so that the default state has no connections (APPROX,
/// R300: the index order is ours).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RedstoneSide {
  /// No connection toward this side.
  None,
  /// A flat connection, to a wire or source beside it or one step down.
  Side,
  /// The wire climbs one block toward this side.
  Up,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RedstoneSide {
  /// Every member in `index` order.
  pub const ALL: [RedstoneSide; 3] =
    [RedstoneSide::None, RedstoneSide::Side, RedstoneSide::Up];

  /// The stored property value (None 0, Side 1, Up 2).
  pub fn index(self) -> u8 {
    match self {
      RedstoneSide::None => 0,
      RedstoneSide::Side => 1,
      RedstoneSide::Up => 2,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 3 or more.
  pub fn from_index(i: u8) -> RedstoneSide {
    match i {
      0 => RedstoneSide::None,
      1 => RedstoneSide::Side,
      2 => RedstoneSide::Up,
      _ => panic!("redstone_side index {i} is outside 0..=2"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      RedstoneSide::None => "none",
      RedstoneSide::Side => "side",
      RedstoneSide::Up => "up",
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
  fn r300_from_index_inverts_index() {
    for v in RedstoneSide::ALL {
      assert_eq!(RedstoneSide::from_index(v.index()), v);
    }
  }

  #[test]
  fn r300_names_are_none_side_up() {
    let names: Vec<&str> =
      RedstoneSide::ALL.iter().map(|v| v.name()).collect();
    assert_eq!(names, ["none", "side", "up"]);
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn r300_from_index_panics_past_the_end() {
    RedstoneSide::from_index(3);
  }
}
