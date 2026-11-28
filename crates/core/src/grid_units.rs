//! Grid constants: chunk width, section size (Spec 1.1.3), and the
//! horizontal world limit (Spec 1.1.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Width of a chunk column in blocks, along X and along Z.
///
/// Spec 1.1.3: chunks are columns of 16 by 16 blocks.
pub const CHUNK_WIDTH: i32 = 16;

/// Edge length of a cubic chunk section in blocks (Spec 1.1.3).
pub const SECTION_SIZE: i32 = 16;

/// Blocks in one 16 by 16 by 16 section (Spec 1.1.3).
pub const SECTION_VOLUME: usize = 4_096;

/// Largest horizontal distance from the origin in blocks.
///
/// Spec 1.1.1: positions are limited to 30,000,000 blocks in every
/// horizontal direction, a playable square 60,000,000 blocks across.
pub const HORIZONTAL_LIMIT: i32 = 30_000_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_1_3_chunk_is_16_by_16_blocks() {
    assert_eq!(CHUNK_WIDTH, 16);
  }

  #[test]
  fn spec_1_1_3_section_is_16_cubed_or_4096_blocks() {
    assert_eq!(SECTION_SIZE, 16);
    assert_eq!(SECTION_VOLUME, 4_096);
    let cube: i32 = SECTION_SIZE * SECTION_SIZE * SECTION_SIZE;
    assert_eq!(usize::try_from(cube).expect("positive"), SECTION_VOLUME);
  }

  #[test]
  fn spec_1_1_3_section_is_as_wide_as_a_chunk() {
    assert_eq!(SECTION_SIZE, CHUNK_WIDTH);
  }

  #[test]
  fn spec_1_1_1_horizontal_limit_is_30_million() {
    assert_eq!(HORIZONTAL_LIMIT, 30_000_000);
  }

  #[test]
  fn spec_1_1_1_playable_square_is_60_million_across() {
    assert_eq!(2 * i64::from(HORIZONTAL_LIMIT), 60_000_000);
  }
}
