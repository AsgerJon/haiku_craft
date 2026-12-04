//! Facing, Side and the world mapping of a fortress piece.
//!
//! A piece has a local frame. Its x runs from the face at x = 0 to the
//! face at x = W - 1, its z runs from the entrance at z = 0 to the far
//! face at z = L - 1, and its y runs up from the box bottom at 0. Local
//! +x is the fixed right of the spec (Nether Fortress spec 5) for every
//! facing, so `Facing::map_cell` turns the local frame into the world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The world direction that a fortress piece faces.
///
/// The variants name world directions. A north-facing piece travels
/// toward decreasing z, and an east-facing piece toward increasing x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Facing {
  /// Toward decreasing z.
  North,
  /// Toward increasing z.
  South,
  /// Toward increasing x.
  East,
  /// Toward decreasing x.
  West,
}

/// A side of a fortress piece, as an exit names it (Nether Fortress
/// spec 5).
///
/// Left and right are fixed world directions, not the walker's own, so
/// the world direction of a side depends on the facing (`side_dir`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
  /// The far face, at local z = L - 1.
  Ahead,
  /// The face at local x = 0.
  Left,
  /// The face at local x = W - 1.
  Right,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Facing {
  /// The world direction of `side` for a piece that faces `self`.
  ///
  /// Ahead is `self`. For a piece facing north or south, left is west
  /// and right is east. For a piece facing east or west, left is north
  /// and right is south (Nether Fortress spec 5).
  pub(crate) fn side_dir(self, side: Side) -> Facing {
    match (side, self) {
      (Side::Ahead, facing) => facing,
      (Side::Left, Facing::North | Facing::South) => Facing::West,
      (Side::Left, Facing::East | Facing::West) => Facing::North,
      (Side::Right, Facing::North | Facing::South) => Facing::East,
      (Side::Right, Facing::East | Facing::West) => Facing::South,
    }
  }

  /// The unit step of this world direction, as `[dx, dy, dz]`.
  pub(crate) fn step(self) -> [i32; 3] {
    match self {
      Facing::North => [0, 0, -1],
      Facing::South => [0, 0, 1],
      Facing::East => [1, 0, 0],
      Facing::West => [-1, 0, 0],
    }
  }

  /// The world offset of local cell `x`, `y`, `z` of a piece of `size`.
  ///
  /// The offset is measured from the low corner of the piece's world
  /// box, so it lies in `0..world_size(size)` on every axis.
  ///
  /// # Panics
  ///
  /// When the cell lies outside `size`.
  pub(crate) fn map_cell(
    self,
    size: [i32; 3],
    x: i32,
    y: i32,
    z: i32,
  ) -> [i32; 3] {
    assert_cell(size, x, y, z);
    let last = size[2] - 1;
    match self {
      Facing::North => [x, y, last - z],
      Facing::South => [x, y, z],
      Facing::East => [z, y, x],
      Facing::West => [last - z, y, x],
    }
  }

  /// The normalised world box of the local inclusive box from `lo` to
  /// `hi` of a piece of `size`, as its low and high corners.
  ///
  /// # Panics
  ///
  /// When `lo` lies above `hi` on any axis, or when a corner lies
  /// outside `size`.
  pub(crate) fn map_box(
    self,
    size: [i32; 3],
    lo: [i32; 3],
    hi: [i32; 3],
  ) -> ([i32; 3], [i32; 3]) {
    assert!(
      lo.iter().zip(hi.iter()).all(|(a, b)| a <= b),
      "box {lo:?} to {hi:?} is inverted"
    );
    let first = self.map_cell(size, lo[0], lo[1], lo[2]);
    let second = self.map_cell(size, hi[0], hi[1], hi[2]);
    let low = [0_usize, 1, 2].map(|a| first[a].min(second[a]));
    let high = [0_usize, 1, 2].map(|a| first[a].max(second[a]));
    (low, high)
  }

  /// The world size `[dx, dy, dz]` of a piece of `size` that faces
  /// `self`. Width and length swap on the east and west facings.
  pub(crate) fn world_size(self, size: [i32; 3]) -> [i32; 3] {
    match self {
      Facing::North | Facing::South => size,
      Facing::East | Facing::West => [size[2], size[1], size[0]],
    }
  }
}

/// Panics unless the local cell `x`, `y`, `z` lies inside `size`.
fn assert_cell(size: [i32; 3], x: i32, y: i32, z: i32) {
  assert!(
    (0..size[0]).contains(&x)
      && (0..size[1]).contains(&y)
      && (0..size[2]).contains(&z),
    "cell ({x}, {y}, {z}) lies outside a piece of {size:?}"
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{Facing, Side};
  use std::collections::HashSet;

  /// Every facing, in the order north, south, east, west.
  fn every_facing() -> [Facing; 4] {
    [Facing::North, Facing::South, Facing::East, Facing::West]
  }

  /// The componentwise difference `a - b`.
  fn diff(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
  }

  #[test]
  fn s5_side_dir_uses_the_fixed_world_directions() {
    assert_eq!(Facing::North.side_dir(Side::Left), Facing::West);
    assert_eq!(Facing::North.side_dir(Side::Right), Facing::East);
    assert_eq!(Facing::South.side_dir(Side::Left), Facing::West);
    assert_eq!(Facing::South.side_dir(Side::Right), Facing::East);
    assert_eq!(Facing::East.side_dir(Side::Left), Facing::North);
    assert_eq!(Facing::East.side_dir(Side::Right), Facing::South);
    assert_eq!(Facing::West.side_dir(Side::Left), Facing::North);
    assert_eq!(Facing::West.side_dir(Side::Right), Facing::South);
  }

  #[test]
  fn s5_ahead_is_the_facing_itself() {
    for facing in every_facing() {
      assert_eq!(facing.side_dir(Side::Ahead), facing);
    }
  }

  #[test]
  fn s5_left_and_right_point_opposite_ways() {
    for facing in every_facing() {
      let left = facing.side_dir(Side::Left).step();
      let right = facing.side_dir(Side::Right).step();
      assert_eq!(
        [left[0] + right[0], left[1] + right[1], left[2] + right[2]],
        [0, 0, 0],
        "{facing:?}"
      );
    }
  }

  #[test]
  fn s5_local_x_runs_from_left_to_right() {
    let size = [5, 10, 19];
    for facing in every_facing() {
      let first = facing.map_cell(size, 0, 0, 0);
      let second = facing.map_cell(size, 1, 0, 0);
      assert_eq!(
        diff(second, first),
        facing.side_dir(Side::Right).step(),
        "{facing:?}"
      );
    }
  }

  #[test]
  fn s5_local_z_runs_from_the_entrance_to_the_far_face() {
    let size = [5, 10, 19];
    for facing in every_facing() {
      let entrance = facing.map_cell(size, 0, 0, 0);
      let far = facing.map_cell(size, 0, 0, 18);
      let step = facing.step();
      let travel = [18 * step[0], 18 * step[1], 18 * step[2]];
      assert_eq!(diff(far, entrance), travel, "{facing:?}");
    }
  }

  #[test]
  fn s6_map_cell_is_a_bijection_onto_the_world_box() {
    let size = [3, 2, 4];
    for facing in every_facing() {
      let world = facing.world_size(size);
      let mut seen = HashSet::new();
      for x in 0..size[0] {
        for y in 0..size[1] {
          for z in 0..size[2] {
            let cell = facing.map_cell(size, x, y, z);
            let inside = cell
              .iter()
              .zip(world.iter())
              .all(|(c, w)| (0..*w).contains(c));
            assert!(inside, "{cell:?} lies outside {world:?}");
            assert!(seen.insert(cell), "{cell:?} is mapped twice");
          }
        }
      }
      assert_eq!(seen.len(), 24, "{facing:?}");
    }
  }

  #[test]
  fn s6_map_box_normalises_the_whole_piece() {
    let size = [5, 10, 19];
    let expected = [
      (Facing::North, [5, 10, 19]),
      (Facing::South, [5, 10, 19]),
      (Facing::East, [19, 10, 5]),
      (Facing::West, [19, 10, 5]),
    ];
    for (facing, world) in expected {
      let (lo, hi) = facing.map_box(size, [0, 0, 0], [4, 9, 18]);
      assert_eq!(lo, [0, 0, 0], "{facing:?}");
      assert_eq!(
        hi,
        [world[0] - 1, world[1] - 1, world[2] - 1],
        "{facing:?}"
      );
      assert_eq!(facing.world_size(size), world, "{facing:?}");
    }
  }

  #[test]
  fn s6_map_box_puts_the_left_and_right_faces_on_their_sides() {
    let size = [5, 10, 19];
    // Facing east, left is north (low z) and right is south (high z).
    let (lo, hi) = Facing::East.map_box(size, [0, 0, 0], [0, 9, 18]);
    assert_eq!(lo, [0, 0, 0]);
    assert_eq!(hi, [18, 9, 0]);
    let (lo, hi) = Facing::East.map_box(size, [4, 0, 0], [4, 9, 18]);
    assert_eq!(lo, [0, 0, 4]);
    assert_eq!(hi, [18, 9, 4]);
    // Facing north, left is west (low x) and right is east (high x).
    let (lo, hi) = Facing::North.map_box(size, [0, 0, 0], [0, 9, 18]);
    assert_eq!(lo, [0, 0, 0]);
    assert_eq!(hi, [0, 9, 18]);
    let (lo, hi) = Facing::North.map_box(size, [4, 0, 0], [4, 9, 18]);
    assert_eq!(lo, [4, 0, 0]);
    assert_eq!(hi, [4, 9, 18]);
  }

  #[test]
  #[should_panic(expected = "is inverted")]
  fn s6_map_box_rejects_inverted_corners() {
    Facing::North.map_box([5, 10, 19], [4, 0, 0], [0, 9, 18]);
  }

  #[test]
  #[should_panic(expected = "lies outside a piece")]
  fn s6_map_cell_rejects_a_cell_outside_the_piece() {
    Facing::South.map_cell([5, 10, 19], 5, 0, 0);
  }
}
