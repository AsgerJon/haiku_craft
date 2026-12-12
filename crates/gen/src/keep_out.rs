//! KeepOut: a chunk region seen by trees and plants with some columns
//! closed to them (design 7.2, 14.3; R531).
//!
//! The plaza of a stronghold has "nothing on it that grows", and no
//! canopy may overhang it. A tree or plant of any chunk, also of a
//! neighbour that is decorated after the plaza's chunk, reads a cell of
//! these columns as a cell that cannot hold a block, so it is refused
//! before its first write (R52).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::BlockPos;
use haiku_world::ChunkRegion;

use crate::cell_box::CellBox;
use crate::tree_target::TreeTarget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A region whose columns inside `columns` (their x and z; the heights
/// of the boxes do not matter) hold no tree and no plant (R531).
pub(crate) struct KeepOut<'a> {
  /// The region that trees and plants write into.
  region: &'a mut ChunkRegion,
  /// The closed columns, as boxes of which only x and z count.
  columns: &'a [CellBox],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> KeepOut<'a> {
  /// `region` with the columns of `columns` closed.
  pub(crate) fn new(
    region: &'a mut ChunkRegion,
    columns: &'a [CellBox],
  ) -> KeepOut<'a> {
    KeepOut { region, columns }
  }

  /// Whether the column of `pos` is closed.
  pub(crate) fn held(columns: &[CellBox], pos: BlockPos) -> bool {
    columns.iter().any(|b| {
      b.lo[0] <= pos.x
        && pos.x <= b.hi[0]
        && b.lo[2] <= pos.z
        && pos.z <= b.hi[2]
    })
  }
}

impl TreeTarget for KeepOut<'_> {
  fn block(&self, pos: BlockPos) -> Option<BlockStateId> {
    if KeepOut::held(self.columns, pos) {
      return None;
    }
    TreeTarget::block(&*self.region, pos)
  }

  fn set(&mut self, pos: BlockPos, s: BlockStateId) {
    assert!(
      !KeepOut::held(self.columns, pos),
      "a tree or plant was written into a closed column at {pos:?}"
    );
    TreeTarget::set(&mut *self.region, pos, s);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::KeepOut;
  use crate::cell_box::CellBox;
  use crate::plant_patch::decorate_plants;
  use crate::tree_kind::decorate_trees;
  use haiku_content::{Biome, BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// A region of dirt with a forest in its centre chunk.
  fn forest() -> ChunkRegion {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    let mut world = World::new(1, Rng::new(1), c);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let mut chunk =
          Chunk::new(ChunkPos::new(dx, dz), DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in 56..=59 {
              chunk.set_raw(lx, y, lz, stone, c);
            }
            chunk.set_raw(lx, 60, lz, dirt, c);
          }
        }
        if dx == 0 && dz == 0 {
          for cz in 0..4 {
            for cx in 0..4 {
              chunk.set_biome(cx, cz, Biome::Forest);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world.take_region(ChunkPos::new(0, 0)).expect("nine chunks")
  }

  /// The wood and plant blocks of the columns of `keep` in `region`.
  fn growth(region: &ChunkRegion, keep: &CellBox) -> usize {
    let c = Content::get();
    keep
      .cells()
      .filter(|&p| region.contains(p) && p.y > 60)
      .filter(|&p| {
        region.block(p) != haiku_content::BlockStateId::AIR
          && c.blocks.kind_of(region.block(p)) != BlockKind::Dirt
      })
      .count()
  }

  #[test]
  fn r531_a_closed_column_holds_no_tree_and_no_plant_of_any_chunk() {
    // The closed columns span x 4 to 11 and every z, so trees of the
    // centre chunk and canopies from beside it must stay out.
    let keep = CellBox::new([4, 61, -16], [11, 90, 31]);
    let (mut free, mut shut) = (0, 0);
    for seed in 1..=12 {
      let mut open = forest();
      decorate_trees(&mut open, &mut Rng::new(seed), &[]);
      decorate_plants(&mut open, 0.0, &mut Rng::new(seed), &[]);
      free += growth(&open, &keep);
      let mut closed = forest();
      decorate_trees(&mut closed, &mut Rng::new(seed), &[keep]);
      decorate_plants(&mut closed, 0.0, &mut Rng::new(seed), &[keep]);
      shut += growth(&closed, &keep);
    }
    assert!(free > 50, "the forest grew only {free} cells in the columns");
    assert_eq!(shut, 0, "{shut} cells grew in the closed columns");
  }

  #[test]
  fn r531_a_column_is_held_whatever_its_height() {
    let boxes = [CellBox::new([0, 0, 0], [4, 1, 4])];
    assert!(KeepOut::held(&boxes, BlockPos::new(2, 200, 3)));
    assert!(KeepOut::held(&boxes, BlockPos::new(4, -40, 0)));
    assert!(!KeepOut::held(&boxes, BlockPos::new(5, 0, 0)));
    assert!(!KeepOut::held(&boxes, BlockPos::new(0, 0, -1)));
    assert!(!KeepOut::held(&[], BlockPos::new(0, 0, 0)));
  }
}
