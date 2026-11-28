//! SectionPos: the coordinate of a 16 cubed section.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockPos, ChunkPos, Direction, SECTION_SIZE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The position of one 16 by 16 by 16 section (Spec 1.1.3).
///
/// Each coordinate is floor(block / 16); `y` is absolute, so the
/// Overworld runs from -4 to 19 (architecture section 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SectionPos {
  /// Section index along X (equal to the chunk X).
  pub x: i32,
  /// Section index along Y, `block_y >> 4`.
  pub y: i32,
  /// Section index along Z (equal to the chunk Z).
  pub z: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SectionPos {
  /// The chunk column holding this section.
  pub fn chunk(self) -> ChunkPos {
    ChunkPos::new(self.x, self.z)
  }

  /// The block with the smallest coordinates inside this section.
  ///
  /// # Panics
  ///
  /// When a block coordinate leaves the `i32` range.
  pub fn min_block(self) -> BlockPos {
    BlockPos::new(to_block(self.x), to_block(self.y), to_block(self.z))
  }

  /// The neighbouring section one step towards `d`.
  ///
  /// # Panics
  ///
  /// When a coordinate would leave the `i32` range.
  pub fn offset(self, d: Direction) -> SectionPos {
    let (dx, dy, dz) = d.offset();
    SectionPos {
      x: shift(self.x, dx),
      y: shift(self.y, dy),
      z: shift(self.z, dz),
    }
  }
}

/// The first block coordinate of section index `s`.
fn to_block(s: i32) -> i32 {
  s.checked_mul(SECTION_SIZE)
    .unwrap_or_else(|| panic!("section index {s} has no block in i32"))
}

/// One section index moved by `d`, panicking when it leaves `i32`.
fn shift(v: i32, d: i32) -> i32 {
  v.checked_add(d)
    .unwrap_or_else(|| panic!("section index {v} + {d} leaves i32"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_1_3_min_block_is_16_times_the_index() {
    let s = SectionPos { x: -1, y: -4, z: 2 };
    assert_eq!(s.min_block(), BlockPos::new(-16, -64, 32));
    assert_eq!(s.chunk(), ChunkPos::new(-1, 2));
  }

  #[test]
  fn block_section_round_trip() {
    let p = BlockPos::new(-17, 300, 5);
    let s = p.section();
    let min = s.min_block();
    assert_eq!(min.section(), s);
    assert!(min.x <= p.x && p.x < min.x + SECTION_SIZE);
    assert!(min.y <= p.y && p.y < min.y + SECTION_SIZE);
    assert!(min.z <= p.z && p.z < min.z + SECTION_SIZE);
  }

  #[test]
  fn offset_steps_one_section() {
    let s = SectionPos { x: 0, y: 0, z: 0 };
    assert_eq!(s.offset(Direction::Up), SectionPos { x: 0, y: 1, z: 0 });
    assert_eq!(s.offset(Direction::North), SectionPos { x: 0, y: 0, z: -1 });
    assert_eq!(s.offset(Direction::East), SectionPos { x: 1, y: 0, z: 0 });
  }
}
