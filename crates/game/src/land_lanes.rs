//! LandLanes: the jobs that wait for a terrain worker, in their order
//! (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;

use haiku_world::ChunkRegion;

use crate::land_job::LandJob;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Two lanes of waiting jobs. The regions to decorate go before the
/// chunks that were asked for, new or saved, since what is decorated is
/// what the player sees first. The regions cannot shut the others out:
/// each one needs nine chunks that have come before. Within a lane the
/// first in is the first out, so what was asked for nearest first is also
/// made so. The session keeps both lanes short, so that the order of what
/// has not begun still follows the player.
#[derive(Debug, Default)]
pub(crate) struct LandLanes {
  /// The regions to decorate.
  regions: VecDeque<ChunkRegion>,
  /// The chunks that are asked for: terrain to make and saved chunks to
  /// decode.
  asked: VecDeque<LandJob>,
  /// Whether the workers are to stop.
  closed: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandLanes {
  /// Adds `job` to the end of its lane.
  pub(crate) fn push(&mut self, job: LandJob) {
    match job {
      LandJob::Decorate(region) => self.regions.push_back(region),
      other => self.asked.push_back(other),
    }
  }

  /// Takes the next job out, `None` when none waits.
  pub(crate) fn pop(&mut self) -> Option<LandJob> {
    match self.regions.pop_front() {
      Some(region) => Some(LandJob::Decorate(region)),
      None => self.asked.pop_front(),
    }
  }

  /// Takes back every region that waits, in order. The rest stays.
  pub(crate) fn take_regions(&mut self) -> Vec<ChunkRegion> {
    self.regions.drain(..).collect()
  }

  /// Tells the workers to stop, whatever still waits.
  pub(crate) fn close(&mut self) {
    self.closed = true;
  }

  /// Whether the workers are to stop.
  pub(crate) fn is_closed(&self) -> bool {
    self.closed
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, World};

  /// The region of nine empty chunks around `centre`.
  fn region_at(centre: ChunkPos) -> ChunkRegion {
    let mut world = World::new(1, Rng::new(1), Content::get());
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = ChunkPos::new(centre.x + x, centre.z + z);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    world.take_region(centre).expect("the nine chunks are loaded")
  }

  /// The place that the next job is about, and whether it decorates.
  fn next(lanes: &mut LandLanes) -> Option<(bool, ChunkPos)> {
    lanes.pop().map(|job| match job {
      LandJob::Decorate(region) => (true, region.center()),
      LandJob::Terrain(pos) => (false, pos),
      LandJob::Decode { stored, .. } => (false, stored.pos()),
    })
  }

  #[test]
  fn r584_regions_go_before_terrain_and_each_lane_keeps_its_order() {
    let at = |x: i32| ChunkPos::new(x, 0);
    let mut lanes = LandLanes::default();
    lanes.push(LandJob::Terrain(at(1)));
    lanes.push(LandJob::Terrain(at(2)));
    lanes.push(LandJob::Decorate(region_at(at(10))));
    lanes.push(LandJob::Decorate(region_at(at(20))));
    assert_eq!(next(&mut lanes), Some((true, at(10))));
    assert_eq!(next(&mut lanes), Some((true, at(20))));
    assert_eq!(next(&mut lanes), Some((false, at(1))));
    assert_eq!(next(&mut lanes), Some((false, at(2))));
    assert_eq!(next(&mut lanes), None);
  }

  #[test]
  fn r584_the_regions_that_wait_are_taken_back_and_the_terrain_stays() {
    let at = |x: i32| ChunkPos::new(x, 0);
    let mut lanes = LandLanes::default();
    lanes.push(LandJob::Decorate(region_at(at(10))));
    lanes.push(LandJob::Terrain(at(1)));
    lanes.push(LandJob::Decorate(region_at(at(20))));
    let back: Vec<ChunkPos> =
      lanes.take_regions().iter().map(ChunkRegion::center).collect();
    assert_eq!(back, vec![at(10), at(20)]);
    assert_eq!(next(&mut lanes), Some((false, at(1))));
    assert_eq!(next(&mut lanes), None);
    assert!(!lanes.is_closed());
    lanes.close();
    assert!(lanes.is_closed());
  }
}
