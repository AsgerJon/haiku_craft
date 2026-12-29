//! PointState: what the map of a point says of it (docs/aether_design.md,
//! 10.2; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content};
use haiku_world::LandMap;

use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What is known of a point where the player can wake, out of its map
/// (R619).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointState {
  /// There is no map of it yet. He can wake there all the same.
  Coming,
  /// Its bed or its anchor stands, or it is the spawn of the world.
  Stands,
  /// Something else is there now, or nothing. Nobody wakes there.
  Gone,
  /// The land at the point is missing or damaged in the files, so nobody can
  /// say what is there. Only he himself may pick it.
  Unread,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PointState {
  /// What `map`, the map of the point `at`, says of it. `None` is a map that
  /// has not come yet.
  pub(crate) fn of(
    at: WakeAt,
    map: Option<&LandMap>,
    c: &Content,
  ) -> PointState {
    let Some(map) = map else {
      return PointState::Coming;
    };
    if at == WakeAt::WorldSpawn {
      return PointState::Stands;
    }
    // Land that could not be read says nothing against the point.
    let Some(mark) = map.mark() else {
      return PointState::Unread;
    };
    match c.blocks.kind_of(mark) {
      BlockKind::Bed(_) | BlockKind::RespawnAnchor => PointState::Stands,
      _ => PointState::Gone,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::DyeColor;
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, DimensionId};
  use haiku_world::Chunk;

  /// The state of a point whose chunk was read with `mark` in its cell, or
  /// whose neighbour alone was read.
  fn state(at: WakeAt, mark: Option<BlockKind>) -> PointState {
    let c = Content::get();
    let pos = BlockPos::new(5, 70, 9);
    let mut map = LandMap::new(pos, false);
    let heights = DimensionHeights::OVERWORLD;
    map.take(&Chunk::new(ChunkPos::new(1, 0), heights), c);
    if let Some(kind) = mark {
      let mut chunk = Chunk::new(pos.chunk(), heights);
      chunk.set_raw(5, 70, 9, c.blocks.default_state(kind), c);
      map.take(&chunk, c);
    }
    PointState::of(at, Some(&map), c)
  }

  #[test]
  fn r619_a_map_says_whether_the_bed_or_the_anchor_stands() {
    let home = WakeAt::Home(DimensionId::Overworld, BlockPos::new(5, 70, 9));
    let bed = BlockKind::Bed(DyeColor::Blue);
    assert_eq!(state(home, Some(bed)), PointState::Stands);
    let anchor = BlockKind::RespawnAnchor;
    assert_eq!(state(home, Some(anchor)), PointState::Stands);
    assert_eq!(state(home, Some(BlockKind::Fire)), PointState::Gone);
    assert_eq!(state(home, Some(BlockKind::Air)), PointState::Gone);
    assert_eq!(state(home, None), PointState::Unread, "and not gone");
  }

  #[test]
  fn r619_without_a_map_the_point_is_coming() {
    let c = Content::get();
    let home = WakeAt::Home(DimensionId::Nether, BlockPos::new(5, 70, 9));
    for at in [home, WakeAt::WorldSpawn] {
      assert_eq!(PointState::of(at, None, c), PointState::Coming);
    }
  }

  #[test]
  fn r619_the_spawn_of_the_world_always_stands() {
    let spawn = WakeAt::WorldSpawn;
    for mark in [None, Some(BlockKind::Air), Some(BlockKind::Lava)] {
      assert_eq!(state(spawn, mark), PointState::Stands, "{mark:?}");
    }
  }
}
