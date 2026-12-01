//! AttachFace: the face a lever or button is mounted on (Spec 4.2, R301).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The face a lever or button is mounted on (L1529).
///
/// The spec names the values "floor, wall, ceiling" (L1529). The stored
/// index follows that order (APPROX, R301: the index order is ours).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttachFace {
  /// On the top face of the block below.
  Floor,
  /// Against a wall; the `HorizontalFacing` state points away from it.
  Wall,
  /// On the bottom face of the block above.
  Ceiling,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AttachFace {
  /// Every member in `index` order.
  pub const ALL: [AttachFace; 3] =
    [AttachFace::Floor, AttachFace::Wall, AttachFace::Ceiling];

  /// The stored property value (Floor 0, Wall 1, Ceiling 2).
  pub fn index(self) -> u8 {
    match self {
      AttachFace::Floor => 0,
      AttachFace::Wall => 1,
      AttachFace::Ceiling => 2,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 3 or more.
  pub fn from_index(i: u8) -> AttachFace {
    match i {
      0 => AttachFace::Floor,
      1 => AttachFace::Wall,
      2 => AttachFace::Ceiling,
      _ => panic!("attach_face index {i} is outside 0..=2"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      AttachFace::Floor => "floor",
      AttachFace::Wall => "wall",
      AttachFace::Ceiling => "ceiling",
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
  fn r301_attach_face_indexes_floor_wall_ceiling() {
    assert_eq!(AttachFace::Floor.index(), 0);
    assert_eq!(AttachFace::Wall.index(), 1);
    assert_eq!(AttachFace::Ceiling.index(), 2);
  }

  #[test]
  fn r301_attach_face_round_trips_through_its_index() {
    for face in AttachFace::ALL {
      assert_eq!(AttachFace::from_index(face.index()), face);
    }
  }

  #[test]
  fn r301_attach_face_names_are_the_spec_values() {
    assert_eq!(AttachFace::Floor.name(), "floor");
    assert_eq!(AttachFace::Wall.name(), "wall");
    assert_eq!(AttachFace::Ceiling.name(), "ceiling");
  }

  #[test]
  #[should_panic(expected = "outside 0..=2")]
  fn r301_attach_face_rejects_index_3() {
    AttachFace::from_index(3);
  }
}
