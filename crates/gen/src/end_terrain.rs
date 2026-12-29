//! EndTerrain: the End's islands of End Stone, the central island at the
//! origin and the outer islands of their cells (Spec 1.2.3, 2.12, 2.13,
//! R391).
//!
//! The spec gives the frame: End Stone, no liquid, sea level 0, a set of
//! floating islands with a large central island, and an End noise height
//! of 128 (L109, L911). The edge noise and the island shapes are our own
//! (APPROX, R391). No mobs, features, or End biomes are placed here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, RockKind};
use haiku_core::{
  ChunkPos, DimensionHeights, OctaveNoise, Rng, CHUNK_WIDTH,
  DOCKS_FROM_CHUNK,
};
use haiku_world::Chunk;

use crate::end_causeway::EndCauseway;
use crate::end_exit::EndExit;
use crate::end_island::{EndIsland, CELL_WIDTH};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the End's edge noise stream (APPROX, R391).
const END_NOISE_SALT: u64 = 0x454E_4453_4E4F;

/// The End's noise height in layers (Spec 2.13 (L911)). No island block
/// is placed at or above it, so the layers from there up stay air (APPROX
/// reading, R391).
const NOISE_HEIGHT: i32 = 128;

/// Wavelength of the edge noise's first octave in blocks (APPROX, R391).
const EDGE_WAVELENGTH: f64 = 16.0;

/// Amplitudes of the edge noise's octaves (APPROX, R391).
const EDGE_AMPLITUDES: [f64; 2] = [1.0, 0.5];

/// Blocks of edge wobble per unit of edge noise. The noise lies in
/// [-1.5, 1.5] for these amplitudes, so the wobble is at most 4.5 blocks
/// (APPROX, R391).
const EDGE_WOBBLE: f64 = 3.0;

/// Largest horizontal distance from an island centre at which it may make
/// a block solid: the central radius of 60 and the wobble of at most 4.5,
/// with headroom (APPROX, R391). It bounds the cells searched for a chunk.
const MAX_REACH: i32 = 72;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The seeded noise and islands of the End (Spec 2.13, R391).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EndTerrain {
  /// The world seed, which keys the outer islands.
  seed: i64,
  /// The 2D edge noise that wobbles each island's edge.
  edge: OctaveNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndTerrain {
  /// The End's noise of the world with `seed` (R391).
  pub(crate) fn new(seed: i64) -> EndTerrain {
    let mut rng = Rng::new(seed as u64 ^ END_NOISE_SALT);
    EndTerrain {
      seed,
      edge: OctaveNoise::new(&mut rng, EDGE_WAVELENGTH, &EDGE_AMPLITUDES),
    }
  }

  /// The End Stone of chunk `pos` (Spec 2.13, R391).
  ///
  /// The chunk has the End's height, 320 layers from 0 (R640), and holds End
  /// Stone only, in the layers below `NOISE_HEIGHT`. No liquid, bedrock
  /// floor, or feature is placed (gaps, R391), but the exit portal of the
  /// central island (R538) and the causeway from the arrival platform
  /// (R549). The biome cells keep the chunk's default biome, since the
  /// End biomes are not built (gap, R391).
  ///
  /// From `DOCKS_FROM_CHUNK` on lie the docks, where no land is made: such
  /// a chunk is empty, and the decoration writes the great End ships into
  /// it (R600).
  ///
  /// # Panics
  ///
  /// When the catalog lacks End Stone, which `Content::build` rules out.
  pub(crate) fn generate(&self, pos: ChunkPos, c: &Content) -> Chunk {
    let mut chunk = Chunk::new(pos, DimensionHeights::END);
    if pos.x >= DOCKS_FROM_CHUNK {
      return chunk;
    }
    let end_stone =
      c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let islands = self.islands_near(pos);
    for lz in 0..CHUNK_WIDTH {
      for lx in 0..CHUNK_WIDTH {
        let x = pos.min_block_x() + lx;
        let z = pos.min_block_z() + lz;
        let edge = self.edge.sample2(f64::from(x), f64::from(z));
        let wobble = EDGE_WOBBLE * edge;
        for y in 0..NOISE_HEIGHT {
          if islands.iter().any(|i| i.is_solid(x, y, z, wobble)) {
            chunk.set_raw(lx as u8, y, lz as u8, end_stone, c);
          }
        }
      }
    }
    // R538: the way out of the End, on the central island.
    EndExit::write(&mut chunk, c);
    // R549: the way on foot from the arrival platform to the island.
    // APPROX: the generator writes it, as it does the exit, so that a
    // new chunk holds its part before it is loaded.
    EndCauseway::write(&mut chunk, c);
    chunk
  }

  /// The islands that can reach chunk `pos`: the central island first,
  /// then the outer islands of the cells within `MAX_REACH` of the chunk.
  fn islands_near(&self, pos: ChunkPos) -> Vec<EndIsland> {
    let mut islands = vec![EndIsland::CENTRAL];
    let x0 = (pos.min_block_x() - MAX_REACH).div_euclid(CELL_WIDTH);
    let x1 = (pos.min_block_x() + CHUNK_WIDTH - 1 + MAX_REACH)
      .div_euclid(CELL_WIDTH);
    let z0 = (pos.min_block_z() - MAX_REACH).div_euclid(CELL_WIDTH);
    let z1 = (pos.min_block_z() + CHUNK_WIDTH - 1 + MAX_REACH)
      .div_euclid(CELL_WIDTH);
    for gz in z0..=z1 {
      for gx in x0..=x1 {
        if let Some(island) = EndIsland::in_cell(self.seed, gx, gz) {
          islands.push(island);
        }
      }
    }
    islands
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::end_island::CENTRAL_TOP;
  use haiku_content::BlockStateId;

  /// The End Stone state of the catalog.
  fn end_stone(c: &Content) -> BlockStateId {
    c.blocks.default_state(BlockKind::Rock(RockKind::EndStone))
  }

  #[test]
  fn r391_the_central_island_stands_at_the_origin() {
    let c = Content::get();
    let chunk = EndTerrain::new(1234).generate(ChunkPos::new(0, 0), c);
    let stone = end_stone(c);
    // R538, R673: in the middle of the top layer lies the exit portal, with
    // bedrock under it; the rest of the layer is stone.
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    assert_eq!(chunk.block(0, CENTRAL_TOP - 1, 0), bedrock);
    assert_eq!(chunk.block(0, CENTRAL_TOP, 0), portal);
    assert_eq!(chunk.block(0, CENTRAL_TOP + 1, 0), BlockStateId::AIR);
    assert_eq!(chunk.block(8, CENTRAL_TOP, 8), stone);
    assert_eq!(chunk.block(15, CENTRAL_TOP, 15), stone);
    assert_eq!(chunk.block(0, 30, 0), stone);
    assert_eq!(chunk.block(8, CENTRAL_TOP + 1, 8), BlockStateId::AIR);
    assert_eq!(chunk.block(0, 4, 0), BlockStateId::AIR);
  }

  #[test]
  fn r391_every_island_block_is_end_stone_but_the_exit() {
    // R538: the cells of the exit portal are bedrock and End Portal.
    let c = Content::get();
    let exit = [
      c.blocks.default_state(BlockKind::Bedrock),
      c.blocks.default_state(BlockKind::EndPortal),
    ];
    let terrain = EndTerrain::new(1234);
    let stone = end_stone(c);
    let mut solid = 0;
    for cz in -1..=1 {
      for cx in -1..=1 {
        let chunk = terrain.generate(ChunkPos::new(cx, cz), c);
        for y in 0..256 {
          for lz in 0..16 {
            for lx in 0..16 {
              let b = chunk.block(lx, y, lz);
              if b != BlockStateId::AIR && !exit.contains(&b) {
                assert_eq!(b, stone, "block at {lx}, {y}, {lz}");
                solid += 1;
              }
            }
          }
        }
      }
    }
    assert!(solid > 0, "no island block in nine chunks");
  }

  #[test]
  fn r391_nothing_is_built_at_or_above_the_noise_height() {
    let c = Content::get();
    let terrain = EndTerrain::new(1234);
    for pos in [ChunkPos::new(0, 0), ChunkPos::new(-3, 2)] {
      let chunk = terrain.generate(pos, c);
      for y in NOISE_HEIGHT..256 {
        for lz in 0..16 {
          for lx in 0..16 {
            assert_eq!(chunk.block(lx, y, lz), BlockStateId::AIR);
          }
        }
      }
    }
  }

  #[test]
  fn r600_no_land_is_made_in_the_docks() {
    let c = Content::get();
    let terrain = EndTerrain::new(1234);
    let stone = end_stone(c);
    let is_land = |pos: ChunkPos| {
      let chunk = terrain.generate(pos, c);
      (0..NOISE_HEIGHT).any(|y| {
        (0..256_i32).any(|i| {
          chunk.block((i % 16) as u8, y, (i / 16) as u8) == stone
        })
      })
    };
    // Whether one of 24 by 24 chunks from column `from` on holds stone.
    let holds_stone = |from: i32| {
      (from..from + 24)
        .flat_map(|x| (0..24).map(move |z| ChunkPos::new(x, z)))
        .any(is_land)
    };
    assert!(!holds_stone(DOCKS_FROM_CHUNK), "the first chunks of the docks");
    assert!(holds_stone(DOCKS_FROM_CHUNK - 24), "the last ones of the land");
  }

  #[test]
  fn r391_the_same_seed_gives_the_same_terrain() {
    let c = Content::get();
    let positions = [
      ChunkPos::new(0, 0),
      ChunkPos::new(5, -3),
      ChunkPos::new(-7, 11),
    ];
    for pos in positions {
      let first = EndTerrain::new(99).generate(pos, c);
      assert_eq!(first, EndTerrain::new(99).generate(pos, c));
    }
  }

  #[test]
  fn r391_the_seed_shapes_the_central_edge() {
    let c = Content::get();
    let pos = ChunkPos::new(3, 0);
    let one = EndTerrain::new(1).generate(pos, c);
    assert_ne!(one, EndTerrain::new(2).generate(pos, c));
  }

  #[test]
  fn r391_an_outer_island_is_built_in_its_own_cell() {
    let c = Content::get();
    let seed: i64 = 1234;
    let island = (-6..=6)
      .flat_map(|gz| (-6..=6).map(move |gx| (gx, gz)))
      .find_map(|(gx, gz)| EndIsland::in_cell(seed, gx, gz))
      .expect("no outer island in 13 by 13 cells");
    let pos = ChunkPos::new(
      island.centre_x.div_euclid(16),
      island.centre_z.div_euclid(16),
    );
    let chunk = EndTerrain::new(seed).generate(pos, c);
    let lx = island.centre_x.rem_euclid(16) as u8;
    let lz = island.centre_z.rem_euclid(16) as u8;
    assert_eq!(chunk.block(lx, island.top, lz), end_stone(c));
    assert_eq!(chunk.block(lx, island.top + 1, lz), BlockStateId::AIR);
  }
}
