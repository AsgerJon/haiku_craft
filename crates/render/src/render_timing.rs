//! RenderTiming: the wall time of the parts of one drawn world (stage
//! 10b).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

use crate::render_counts::RenderCounts;
use crate::render_parts::RenderParts;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The wall time of the parts of one drawn world (stage 10b).
///
/// `Renderer::draw_world` returns it. The three times are disjoint parts
/// of that call, so `world`, `entities`, and `mesh_build` add up to at
/// most the whole call. It is plain data: it holds no handle and does no
/// I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderTiming {
  /// The sky, fog, terrain, and player: the drawing of the world without
  /// the entities and the mesh build.
  pub world: Duration,
  /// The entity models, and the hitboxes when they are shown.
  pub entities: Duration,
  /// The main thread's share of the chunk meshes: the finished meshes it
  /// stored and the new ones it sent to the workers. The workers build
  /// the meshes on their own threads, so that work is not in this time.
  pub mesh_build: Duration,
  /// The chunk section meshes the workers finished during the call.
  pub meshes_built: u64,
  /// The draw, section, and mesh counts of the call (stage 13).
  pub counts: RenderCounts,
  /// The steps inside `world` (lag stage 15). The steps of the composite
  /// are zero as `Renderer::draw_world` returns it, since
  /// `Renderer::compose` runs them later and returns them itself.
  pub parts: RenderParts,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RenderTiming {
  /// The timing of a world drawn in `total`, whose entities and mesh build
  /// took `entities` and `mesh_build`. The world part is what those two
  /// leave of `total`, and it is never below zero.
  pub fn new(
    total: Duration,
    entities: Duration,
    mesh_build: Duration,
    meshes_built: u64,
  ) -> RenderTiming {
    let world = total.saturating_sub(entities + mesh_build);
    RenderTiming {
      world,
      entities,
      mesh_build,
      meshes_built,
      counts: RenderCounts::default(),
      parts: RenderParts::default(),
    }
  }

  /// The same timing, with `counts` as the counts of the call (stage 13).
  pub fn with_counts(self, counts: RenderCounts) -> RenderTiming {
    RenderTiming { counts, ..self }
  }

  /// The same timing, with `parts` as the steps inside the world's
  /// drawing (lag stage 15).
  pub fn with_parts(self, parts: RenderParts) -> RenderTiming {
    RenderTiming { parts, ..self }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A duration of `n` milliseconds.
  fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
  }

  #[test]
  fn the_world_is_what_the_entities_and_the_mesh_build_leave() {
    let timing = RenderTiming::new(ms(10), ms(3), ms(2), 4);
    assert_eq!(timing.world, ms(5));
    assert_eq!(timing.entities, ms(3));
    assert_eq!(timing.mesh_build, ms(2));
    assert_eq!(timing.meshes_built, 4);
  }

  #[test]
  fn the_world_never_goes_below_zero() {
    let timing = RenderTiming::new(ms(1), ms(3), ms(2), 0);
    assert_eq!(timing.world, Duration::ZERO);
  }

  #[test]
  fn the_counts_ride_with_the_timing() {
    let counts = RenderCounts::new(9, 4, 2, 6);
    let timing =
      RenderTiming::new(ms(10), ms(3), ms(2), 4).with_counts(counts);
    assert_eq!(timing.counts, counts);
    assert_eq!(timing.world, ms(5));
    assert_eq!(timing.meshes_built, 4);
  }

  #[test]
  fn the_parts_ride_with_the_timing() {
    let parts = RenderParts {
      upload: ms(2),
      batch_bytes: 48,
      ..RenderParts::default()
    };
    let timing =
      RenderTiming::new(ms(10), ms(3), ms(2), 4).with_parts(parts);
    assert_eq!(timing.parts, parts);
    assert_eq!(timing.world, ms(5));
  }

  #[test]
  fn a_new_timing_counts_nothing() {
    let timing = RenderTiming::new(ms(10), ms(3), ms(2), 4);
    assert_eq!(timing.counts, RenderCounts::default());
    assert_eq!(timing.parts, RenderParts::default());
  }
}
