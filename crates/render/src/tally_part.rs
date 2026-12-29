//! TallyPart: one piece of a gate before the challenge rooms, as the files
//! of the art have it (docs/challenge_gates_design.md, 4; R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tally_group::TallyGroup;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A picture with a place in the opening and a thickness. All lengths are
/// texels, 32 to a block.
#[derive(Debug)]
pub(crate) struct TallyPart {
  /// Its name, without the number of its picture.
  pub(crate) name: &'static str,
  /// Which picture of it this is: 0, or the number behind its name.
  pub(crate) picture: usize,
  /// Its left side, from the left side of the opening.
  pub(crate) x: i32,
  /// Its upper side, down from the top of the opening.
  pub(crate) y: i32,
  /// The texels in a row.
  pub(crate) wide: usize,
  /// The rows.
  pub(crate) high: usize,
  /// How far its front stands before the middle of the wall, towards one who
  /// is about to go into the arena.
  pub(crate) front: f32,
  /// The same of its back.
  pub(crate) back: f32,
  /// What it moves with.
  pub(crate) group: TallyGroup,
  /// Whether it lies on another part like paint: it has no edges.
  pub(crate) flat: bool,
  /// The number of the ink of each texel, from 1, row by row; 0 is a hole.
  pub(crate) texels: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyPart {
  /// The place in `TallyArt::inks` of the ink of the texel in `column` and
  /// `row`, or None for a hole and for a place outside of the picture.
  pub(crate) fn ink(&self, column: i32, row: i32) -> Option<usize> {
    let column = usize::try_from(column).ok()?;
    let row = usize::try_from(row).ok()?;
    if column >= self.wide || row >= self.high {
      return None;
    }
    let ink = usize::from(self.texels[row * self.wide + column]);
    ink.checked_sub(1)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_beside_its_picture_a_part_has_no_ink() {
    let part = TallyPart {
      name: "loops",
      picture: 0,
      x: 5,
      y: 6,
      wide: 2,
      high: 2,
      front: 1.0,
      back: -1.0,
      group: TallyGroup::Left,
      flat: false,
      texels: vec![1, 0, 3, 2],
    };
    assert_eq!(part.ink(0, 0), Some(0));
    assert_eq!(part.ink(1, 0), None, "a hole");
    assert_eq!((part.ink(0, 1), part.ink(1, 1)), (Some(2), Some(1)));
    for (column, row) in [(-1, 0), (0, -1), (2, 0), (0, 2)] {
      assert_eq!(part.ink(column, row), None, "{column}, {row}");
    }
  }
}
