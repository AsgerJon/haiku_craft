//! Counter: the event counts of the lag log (stages 10a and 10b, and the
//! chunk work counts of lag stage 24).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of counters, which sizes the per-counter array.
pub const COUNTER_COUNT: usize = Counter::ALL.len();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One event count of the lag log (stages 10a and 10b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Counter {
  /// Frames drawn by the frame loop.
  Frames,
  /// Session ticks run by the frame loop.
  Ticks,
  /// Ticks that took longer than `SLOW_TICK`.
  LaggedTicks,
  /// Ticks the frame loop dropped because it fell behind.
  DroppedTicks,
  /// Chunks inserted into the world, from the workers or the save.
  ChunksLoaded,
  /// Chunks decorated, which gives them their features (lag stage 24).
  ChunksDecorated,
  /// Chunks finished, which makes them `Full` (lag stage 24).
  ChunksFinished,
  /// Chunks removed from the world into the save queue.
  ChunksUnloaded,
  /// Chunks written to the save.
  ChunksSaved,
  /// Mobs placed by the natural spawner.
  MobsSpawned,
  /// Chunk section meshes that the mesh workers finished (stage 10b).
  MeshBuilds,
  /// Draw calls of the section layers and the batches, in drawn worlds
  /// (stage 13).
  RenderDraws,
  /// Chunk section meshes drawn, in drawn worlds (stage 13).
  SectionsDrawn,
  /// Meshed chunk sections outside the view frustum, in drawn worlds
  /// (stage 13).
  SectionsCulled,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Counter {
  /// Every counter, in declaration order.
  pub const ALL: [Counter; 14] = [
    Counter::Frames,
    Counter::Ticks,
    Counter::LaggedTicks,
    Counter::DroppedTicks,
    Counter::ChunksLoaded,
    Counter::ChunksDecorated,
    Counter::ChunksFinished,
    Counter::ChunksUnloaded,
    Counter::ChunksSaved,
    Counter::MobsSpawned,
    Counter::MeshBuilds,
    Counter::RenderDraws,
    Counter::SectionsDrawn,
    Counter::SectionsCulled,
  ];

  /// The key that the lag log writes for this counter.
  pub fn name(self) -> &'static str {
    match self {
      Counter::Frames => "frames",
      Counter::Ticks => "ticks",
      Counter::LaggedTicks => "lagged_ticks",
      Counter::DroppedTicks => "dropped_ticks",
      Counter::ChunksLoaded => "chunks_loaded",
      Counter::ChunksDecorated => "chunks_decorated",
      Counter::ChunksFinished => "chunks_finished",
      Counter::ChunksUnloaded => "chunks_unloaded",
      Counter::ChunksSaved => "chunks_saved",
      Counter::MobsSpawned => "mobs_spawned",
      Counter::MeshBuilds => "mesh_builds",
      Counter::RenderDraws => "render_draws",
      Counter::SectionsDrawn => "sections_drawn",
      Counter::SectionsCulled => "sections_culled",
    }
  }

  /// The position of this counter in `ALL`, which indexes the array.
  pub fn index(self) -> usize {
    self as usize
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn all_lists_every_counter_in_index_order() {
    for (i, counter) in Counter::ALL.iter().enumerate() {
      assert_eq!(counter.index(), i);
    }
    assert_eq!(COUNTER_COUNT, 14);
  }

  #[test]
  fn every_variant_is_listed_once_with_a_unique_name() {
    let every = [
      Counter::Frames,
      Counter::Ticks,
      Counter::LaggedTicks,
      Counter::DroppedTicks,
      Counter::ChunksLoaded,
      Counter::ChunksDecorated,
      Counter::ChunksFinished,
      Counter::ChunksUnloaded,
      Counter::ChunksSaved,
      Counter::MobsSpawned,
      Counter::MeshBuilds,
      Counter::RenderDraws,
      Counter::SectionsDrawn,
      Counter::SectionsCulled,
    ];
    assert_eq!(every.len(), COUNTER_COUNT);
    for counter in every {
      assert!(Counter::ALL.contains(&counter), "{}", counter.name());
    }
    let names: HashSet<&str> =
      Counter::ALL.iter().map(|c| c.name()).collect();
    assert_eq!(names.len(), COUNTER_COUNT, "the names are unique");
    assert_eq!(Counter::MeshBuilds.name(), "mesh_builds");
    assert_eq!(Counter::ChunksDecorated.name(), "chunks_decorated");
    assert_eq!(Counter::ChunksFinished.name(), "chunks_finished");
  }
}
