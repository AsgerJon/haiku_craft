//! RegionPos: a 32 by 32 chunk region (Spec 11.5.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks along one side of a region, 32 (L5263).
pub const REGION_SIDE: i32 = 32;

/// The extension of a region file, "hcr" (architecture section 7).
pub const REGION_EXTENSION: &str = "hcr";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The position of a region: a 32 by 32 block of chunks (L5263).
///
/// Region coordinates are chunk coordinates divided by 32, rounded
/// down, so region `-1` holds chunks `-32` to `-1`. Derives `Clone,
/// Copy, Debug, PartialEq, Eq, Hash`: two integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegionPos {
  /// The region column, the chunk x divided by 32, rounded down.
  pub x: i32,
  /// The region row, the chunk z divided by 32, rounded down.
  pub z: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RegionPos {
  /// The region at coordinates `x` and `z`.
  pub const fn new(x: i32, z: i32) -> RegionPos {
    RegionPos { x, z }
  }

  /// The region that holds chunk `c` (L5263).
  pub fn of(c: ChunkPos) -> RegionPos {
    RegionPos {
      x: c.x.div_euclid(REGION_SIDE),
      z: c.z.div_euclid(REGION_SIDE),
    }
  }

  /// The region file name, `r.<x>.<z>.hcr` (architecture section 7).
  pub fn file_name(self) -> String {
    format!("r.{}.{}.{REGION_EXTENSION}", self.x, self.z)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_11_5_2_a_region_holds_32_by_32_chunks() {
    assert_eq!(RegionPos::of(ChunkPos::new(0, 0)), RegionPos::new(0, 0));
    assert_eq!(RegionPos::of(ChunkPos::new(31, 31)), RegionPos::new(0, 0));
    assert_eq!(RegionPos::of(ChunkPos::new(32, 0)), RegionPos::new(1, 0));
  }

  #[test]
  fn spec_11_5_2_negative_chunks_round_down_to_their_region() {
    assert_eq!(
      RegionPos::of(ChunkPos::new(-1, -32)),
      RegionPos::new(-1, -1)
    );
    assert_eq!(RegionPos::of(ChunkPos::new(-33, 0)), RegionPos::new(-2, 0));
  }

  #[test]
  fn file_name_is_r_x_z_hcr() {
    assert_eq!(RegionPos::new(-1, 2).file_name(), "r.-1.2.hcr");
    assert_eq!(RegionPos::new(0, 0).file_name(), "r.0.0.hcr");
  }
}
