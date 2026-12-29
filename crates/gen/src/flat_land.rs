//! FlatLand: the land of a superflat world (the playtest report of
//! 2026-12-28, issue 13; R665).
//!
//! Every column of the Overworld holds the layers of the preset, from the
//! bottom of the world up, and nothing else: no noise is read, and no step
//! of the decoration runs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, CHUNK_WIDTH};
use haiku_world::{Chunk, FlatPreset};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Biome cells along one side of a chunk (architecture section 4.3).
const CELLS_PER_SIDE: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The land that a preset makes, the same in every chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FlatLand {
  /// The layers and the biome.
  preset: FlatPreset,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FlatLand {
  /// The land of `preset`.
  pub(crate) fn new(preset: FlatPreset) -> FlatLand {
    FlatLand { preset }
  }

  /// The chunk at `pos`, with status `Terrain`.
  ///
  /// # Panics
  ///
  /// When the layers are higher than the world, which a test of the presets
  /// rules out.
  pub(crate) fn chunk(&self, pos: ChunkPos, c: &Content) -> Chunk {
    let heights = DimensionHeights::OVERWORLD;
    let mut chunk = Chunk::new(pos, heights);
    for cz in 0..CELLS_PER_SIDE {
      for cx in 0..CELLS_PER_SIDE {
        chunk.set_biome(cx, cz, self.preset.biome);
      }
    }
    let mut bottom = heights.min_y;
    for layer in self.preset.layers {
      let state = c.blocks.default_state(layer.block);
      for y in bottom..bottom + layer.thickness {
        for lz in 0..CHUNK_WIDTH as u8 {
          for lx in 0..CHUNK_WIDTH as u8 {
            chunk.set_raw(lx, y, lz, state, c);
          }
        }
      }
      bottom += layer.thickness;
    }
    chunk
  }

  /// Where a new player stands: on the top layer, over the origin.
  pub(crate) fn spawn(&self) -> BlockPos {
    let feet = DimensionHeights::OVERWORLD.min_y + self.preset.thickness();
    BlockPos::new(0, feet, 0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, BlockStateId, RockKind};

  #[test]
  fn r665_a_chunk_holds_the_layers_and_nothing_else() {
    let c = Content::get();
    for preset in FlatPreset::ALL {
      let land = FlatLand::new(preset);
      let chunk = land.chunk(ChunkPos::new(-3, 9), c);
      let feet = land.spawn().y;
      let column = |lx: u8, lz: u8| -> Vec<BlockStateId> {
        (-64..320).map(|y| chunk.block(lx, y, lz)).collect()
      };
      let first = column(0, 0);
      for lz in 0..16 {
        for lx in 0..16 {
          assert!(column(lx, lz) == first, "{}: {lx}, {lz}", preset.name);
          assert_eq!(chunk.biome(lx, lz), preset.biome);
        }
      }
      let air = first.iter().position(|s| *s == BlockStateId::AIR);
      assert_eq!(air, Some((feet + 64) as usize), "{}", preset.name);
      let over = &first[(feet + 64) as usize..];
      assert!(over.iter().all(|s| *s == BlockStateId::AIR));
    }
  }

  #[test]
  fn r665_the_layers_of_redstone_ready_lie_in_their_order() {
    let c = Content::get();
    let land = FlatLand::new(FlatPreset::REDSTONE_READY);
    let chunk = land.chunk(ChunkPos::new(0, 0), c);
    let kind = |y: i32| c.blocks.kind_of(chunk.block(7, y, 7));
    let stone = BlockKind::Rock(RockKind::Stone);
    let sandstone = BlockKind::Rock(RockKind::Sandstone);
    assert_eq!(kind(-64), BlockKind::Bedrock);
    assert_eq!((kind(-63), kind(-61)), (stone, stone));
    assert_eq!((kind(-60), kind(55)), (sandstone, sandstone));
    assert_eq!(kind(56), BlockKind::Air);
  }
}
