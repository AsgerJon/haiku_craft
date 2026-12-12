//! SketchCell: what one cell of an arena sketch holds (R541).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One cell of the floor plan of an arena interior (design 9.3; R541).
///
/// The sketch works in the arena's own coordinates: `a` along its long
/// side, from gate to gate, and `b` across. A cell stands for the column
/// of cells over the arena floor at that place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SketchCell {
  /// Open floor.
  Free,
  /// A block of the theme standing on the floor, `h` cells high: cover,
  /// a pillar, a kerb, or, when `h` is 1, a ledge to stand on.
  Solid {
    /// The height in cells, 1 to 9.
    h: u8,
    /// Which material of the theme, 0 to 2.
    tone: u8,
  },
  /// A stair step of one cell: the low side lies where a walker goes
  /// down, `(da, db)` steps away along the sketch's axes.
  Ramp {
    /// The step down along `a`, -1, 0 or 1.
    da: i8,
    /// The step down along `b`, -1, 0 or 1.
    db: i8,
  },
  /// A still source of water on the floor.
  Water,
  /// A still source of lava on the floor.
  Lava,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SketchCell {
  /// Whether the cell holds a liquid.
  pub(crate) fn is_liquid(self) -> bool {
    matches!(self, SketchCell::Water | SketchCell::Lava)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::SketchCell;

  #[test]
  fn r541_only_water_and_lava_are_liquids() {
    assert!(SketchCell::Water.is_liquid() && SketchCell::Lava.is_liquid());
    assert!(!SketchCell::Free.is_liquid());
    assert!(!SketchCell::Solid { h: 1, tone: 0 }.is_liquid());
    assert!(!SketchCell::Ramp { da: 1, db: 0 }.is_liquid());
  }
}
