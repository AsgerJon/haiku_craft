//! HeightmapKind: which blocks a heightmap tracks (architecture 4.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{StateFlags, StateInfo};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The three heightmaps of a chunk; each holds the top tracked block's
/// y + 1, or the lowest layer for a column without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeightmapKind {
  /// The top non-air block.
  WorldSurface,
  /// The top motion-blocking or fluid block; rain and sky exposure
  /// stop here (Spec 1.5.5 (L251)).
  MotionBlocking,
  /// The top motion-blocking block, fluids not counted.
  OceanFloor,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HeightmapKind {
  /// Every kind in storage order.
  /// Variant table, exempt from C7 (R85).
  pub(crate) const ALL: [HeightmapKind; 3] = [
    HeightmapKind::WorldSurface,
    HeightmapKind::MotionBlocking,
    HeightmapKind::OceanFloor,
  ];

  /// The storage slot of this kind.
  pub(crate) fn index(self) -> usize {
    match self {
      HeightmapKind::WorldSurface => 0,
      HeightmapKind::MotionBlocking => 1,
      HeightmapKind::OceanFloor => 2,
    }
  }

  /// Whether a state counts toward this heightmap.
  pub(crate) fn matches(self, info: &StateInfo) -> bool {
    let blocks = info.flags.contains(StateFlags::MOTION_BLOCKING);
    match self {
      HeightmapKind::WorldSurface => !info.flags.contains(StateFlags::AIR),
      HeightmapKind::MotionBlocking => blocks || info.fluid.is_some(),
      HeightmapKind::OceanFloor => blocks,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, BlockStateId, Content};

  #[test]
  fn water_counts_for_motion_blocking_but_not_ocean_floor() {
    let c = Content::get();
    let water = c.blocks.info(c.blocks.default_state(BlockKind::Water));
    assert!(HeightmapKind::WorldSurface.matches(water));
    assert!(HeightmapKind::MotionBlocking.matches(water));
    assert!(!HeightmapKind::OceanFloor.matches(water));
    let air = c.blocks.info(BlockStateId::AIR);
    assert!(!HeightmapKind::WorldSurface.matches(air));
  }

  #[test]
  fn indices_follow_all() {
    for (i, k) in HeightmapKind::ALL.iter().enumerate() {
      assert_eq!(k.index(), i);
    }
  }
}
