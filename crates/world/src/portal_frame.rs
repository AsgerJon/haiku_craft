//! PortalFrame: the opening of a Nether Portal (Spec 1.3.2, R249).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The opening of a Nether Portal: the cells inside its Obsidian frame
/// (Spec 1.3.2 (L136, L137)).
///
/// `corner` is the interior cell with the lowest coordinates. The opening
/// runs `width` cells along `axis` (X or Z) and `height` cells up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PortalFrame {
  /// The interior cell with the lowest coordinates.
  pub corner: BlockPos,
  /// The horizontal axis the opening runs along: X or Z.
  pub axis: Axis,
  /// Interior cells along `axis`, 2 to 21.
  pub width: i32,
  /// Interior cells up, 3 to 21.
  pub height: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PortalFrame {
  /// The direction the opening runs along: east for X, south for Z.
  ///
  /// # Panics
  ///
  /// When `axis` is Y, which no portal has.
  pub fn along(&self) -> Direction {
    along_of(self.axis)
  }

  /// Every interior cell, bottom row first.
  pub fn cells(&self) -> Vec<BlockPos> {
    let along = self.along();
    let mut out = Vec::new();
    for up in 0..self.height {
      for i in 0..self.width {
        let at = offset(self.corner, along, i);
        out.push(offset(at, Direction::Up, up));
      }
    }
    out
  }

  /// The feet position of an entity arriving through the portal: the
  /// middle of the bottom row, centred in the thin direction (Spec 1.3.5
  /// (L159); the proportional entry offset is not kept, APPROX R249).
  pub fn arrival_feet(&self) -> Vec3 {
    let half = f64::from(self.width) / 2.0;
    let base = Vec3::new(
      f64::from(self.corner.x),
      f64::from(self.corner.y),
      f64::from(self.corner.z),
    );
    match self.axis {
      Axis::X => base + Vec3::new(half, 0.0, 0.5),
      _ => base + Vec3::new(0.5, 0.0, half),
    }
  }

  /// The property value of the portal's blocks: 0 for X, 1 for Z.
  pub fn axis_value(&self) -> u8 {
    match self.axis {
      Axis::X => 0,
      _ => 1,
    }
  }
}

/// The direction a portal along `axis` runs: east for X, south for Z.
///
/// # Panics
///
/// When `axis` is Y.
pub(crate) fn along_of(axis: Axis) -> Direction {
  match axis {
    Axis::X => Direction::East,
    Axis::Z => Direction::South,
    Axis::Y => panic!("a portal never runs along the Y axis"),
  }
}

/// `pos` moved `n` cells toward `d`.
pub(crate) fn offset(pos: BlockPos, d: Direction, n: i32) -> BlockPos {
  let (dx, dy, dz) = d.offset();
  BlockPos::new(pos.x + dx * n, pos.y + dy * n, pos.z + dz * n)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r249_cells_cover_the_opening_bottom_row_first() {
    let frame = PortalFrame {
      corner: BlockPos::new(4, 70, -2),
      axis: Axis::Z,
      width: 2,
      height: 3,
    };
    let cells = frame.cells();
    assert_eq!(cells.len(), 6);
    assert_eq!(cells[0], BlockPos::new(4, 70, -2));
    assert_eq!(cells[1], BlockPos::new(4, 70, -1));
    assert_eq!(cells[5], BlockPos::new(4, 72, -1));
  }

  #[test]
  fn r249_an_arrival_stands_in_the_middle_of_the_bottom_row() {
    let frame = PortalFrame {
      corner: BlockPos::new(10, 64, 20),
      axis: Axis::X,
      width: 2,
      height: 3,
    };
    assert_eq!(frame.arrival_feet(), Vec3::new(11.0, 64.0, 20.5));
    assert_eq!(frame.axis_value(), 0);
  }
}
