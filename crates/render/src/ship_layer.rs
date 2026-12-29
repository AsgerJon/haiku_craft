//! ShipLayer: the terrain of one End ship in view.
//!
//! The blocks of a ship lie in the docks, in coordinates of their own, and
//! a frame draws them where her drift puts them. So her meshes are kept in
//! a grid of her own, whose eye is the eye as the docks have it (the End
//! ship design, 7.8). A new drift moves that eye and no mesh.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{ChunkPos, ChunkRect, ShipSight};
use haiku_world::World;

use crate::terrain_grid::TerrainGrid;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The meshes of one End ship, for as long as she is in view (R603).
#[derive(Debug)]
pub(crate) struct ShipLayer {
  /// The ship, by the id of her site.
  pub(crate) id: ChunkPos,
  /// The dock chunks that hold her blocks.
  pub(crate) chunks: ChunkRect,
  /// Her meshes, in the coordinates of the docks.
  pub(crate) grid: TerrainGrid,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShipLayer {
  /// Makes `layers` those of the ships `sights`, in their order.
  ///
  /// A ship that was in view keeps her layer, wherever she has drifted to.
  /// The layer of one that is out of view goes, and its faces leave the
  /// GPU. A new one starts without a mesh, and `land` gives up what it may
  /// hold of her docks, so that no mesh job is waited for by two grids.
  pub(crate) fn keep(
    layers: &mut Vec<ShipLayer>,
    sights: &[ShipSight],
    land: &mut TerrainGrid,
  ) {
    let mut before = std::mem::take(layers);
    for sight in sights {
      let kept = before.iter().position(|layer| {
        layer.id == sight.id && layer.chunks == sight.chunks
      });
      let layer = match kept {
        Some(place) => before.swap_remove(place),
        None => {
          for pos in sight.chunks.positions() {
            land.forget(pos);
          }
          ShipLayer {
            id: sight.id,
            chunks: sight.chunks,
            grid: TerrainGrid::new(),
          }
        }
      };
      layers.push(layer);
    }
  }

  /// Has the grid look at her chunks in `world` at the second `now`
  /// (`TerrainGrid::follow`), and returns how many of those in range are
  /// `Full`.
  pub(crate) fn follow(&mut self, world: &World, now: f64) -> usize {
    let chunks =
      self.chunks.positions().filter_map(|pos| world.chunk(pos));
    self.grid.follow(world, chunks, now)
  }

  /// Her chunks within the render distance, loaded or not.
  pub(crate) fn chunks_in_range(&self) -> usize {
    let reached = |&pos: &ChunkPos| self.grid.reaches(pos);
    self.chunks.positions().filter(reached).count()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, DimensionHeights, Drift, Rng, Vec3};
  use haiku_world::{Chunk, ChunkStatus};

  /// The ship `id` whose docks are the chunks from (`x`, 0) to (`x` + 1, 1).
  fn sight(id: i32, x: i32) -> ShipSight {
    ShipSight {
      id: ChunkPos::new(id, 0),
      chunks: ChunkRect {
        lo: ChunkPos::new(x, 0),
        hi: ChunkPos::new(x + 1, 1),
      },
      drift: Drift::MOORED,
    }
  }

  /// The ids of `layers`, in their order.
  fn ids(layers: &[ShipLayer]) -> Vec<i32> {
    layers.iter().map(|layer| layer.id.x).collect()
  }

  /// A world with the `Full` chunks from (0, 0) to (`wide` - 1, 1), each
  /// with one stone.
  fn world_of(wide: i32) -> World {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(1, Rng::new(1), content);
    for z in 0..2 {
      for x in 0..wide {
        let pos = ChunkPos::new(x, z);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        chunk.set_raw(0, 70, 0, stone, content);
        chunk.status = ChunkStatus::Full;
        world.insert_chunk(chunk);
      }
    }
    world
  }

  #[test]
  fn r603_a_ship_keeps_her_layer_for_as_long_as_she_is_in_view() {
    let world = world_of(4);
    let heights = world.dimension.heights;
    let mut land = TerrainGrid::new();
    let mut layers = Vec::new();
    ShipLayer::keep(&mut layers, &[sight(1, 0), sight(2, 2)], &mut land);
    assert_eq!(ids(&layers), vec![1, 2]);
    for layer in &mut layers {
      let grid = &mut layer.grid;
      grid.fit(heights.min_section(), heights.section_count());
      grid.place(ChunkPos::new(0, 0), 2);
      layer.follow(&world, 0.0);
    }
    // She has drifted on, and the order of the ships is another one.
    let mut away = sight(1, 0);
    away.drift = Drift::resting(BlockPos::new(300, 6, -9));
    ShipLayer::keep(&mut layers, &[sight(2, 2), away], &mut land);
    assert_eq!(ids(&layers), vec![2, 1]);
    assert!(layers.iter().all(|layer| !layer.grid.is_settled()));
    // One is out of view, and comes back without what she had.
    ShipLayer::keep(&mut layers, &[away], &mut land);
    assert_eq!(ids(&layers), vec![1]);
    ShipLayer::keep(&mut layers, &[away, sight(2, 2)], &mut land);
    assert_eq!(ids(&layers), vec![1, 2]);
    assert!(!layers[0].grid.is_settled(), "her four sections wait");
    assert!(layers[1].grid.is_settled(), "nothing waits in a new layer");
    // The same site with other docks is another ship.
    ShipLayer::keep(&mut layers, &[sight(1, 2)], &mut land);
    assert!(layers[0].grid.is_settled());
    ShipLayer::keep(&mut layers, &[], &mut land);
    assert!(layers.is_empty());
  }

  #[test]
  fn r603_a_layer_looks_at_the_chunks_of_her_docks_alone() {
    let world = world_of(4);
    let heights = world.dimension.heights;
    let mut land = TerrainGrid::new();
    let mut layers = Vec::new();
    ShipLayer::keep(&mut layers, &[sight(1, 0)], &mut land);
    let layer = &mut layers[0];
    layer
      .grid
      .fit(heights.min_section(), heights.section_count());
    layer.grid.place(ChunkPos::new(0, 0), 4);
    assert_eq!(layer.chunks_in_range(), 4);
    assert_eq!(layer.follow(&world, 0.0), 4, "and not all eight");
    layer.grid.order_stale(Vec3::ZERO);
    let mut asked = 0;
    while let Some((at, _)) = layer.grid.next_stale() {
      assert!(layer.chunks.contains(at.chunk()), "{at:?}");
      asked += 1;
    }
    assert_eq!(asked, 4, "one section with a stone in each chunk");
    // Of a long ship only a part may lie in the render distance.
    layer.grid.place(ChunkPos::new(-1, 0), 1);
    assert_eq!(layer.chunks_in_range(), 2);
    assert_eq!(layer.follow(&world, 0.0), 2);
  }

  #[test]
  fn r603_the_land_gives_up_the_docks_of_a_new_ship() {
    // Before the ship was known her chunks were land like any other, and
    // jobs for their meshes are under way.
    let world = world_of(4);
    let heights = world.dimension.heights;
    let mut land = TerrainGrid::new();
    land.fit(heights.min_section(), heights.section_count());
    land.place(ChunkPos::new(0, 0), 1);
    assert_eq!(land.follow(&world, world.loaded_chunks(), 0.0), 4);
    land.order_stale(Vec3::ZERO);
    while let Some((at, lod)) = land.next_stale() {
      land.launch(at, lod, 0);
    }
    assert!(!land.is_settled(), "four jobs are waited for");
    let mut layers = Vec::new();
    ShipLayer::keep(&mut layers, &[sight(1, 0)], &mut land);
    assert!(land.is_settled(), "the land waits for none of them");
  }
}
