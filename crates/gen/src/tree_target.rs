//! TreeTarget: where TreeKind and PlantPatch read and write (Spec 4.4.6,
//! 2.10.2).
//!
//! A chunk region serves while decorating and the world while growing a
//! sapling. Callers check every cell with `block` before the first
//! `set`, so a write never fails (R52).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::BlockPos;
use haiku_world::{ChunkRegion, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells a tree or plant reads and writes (architecture 3.4, R52).
pub(crate) trait TreeTarget {
  /// The state at `pos`, or `None` when the cell cannot hold a block.
  ///
  /// A cell is `None` when its chunk is not loaded or when it lies
  /// outside the height range.
  fn block(&self, pos: BlockPos) -> Option<BlockStateId>;

  /// Writes `s` at `pos`. Callers check the cell with `block` first.
  ///
  /// The world implementation panics when its write fails.
  fn set(&mut self, pos: BlockPos, s: BlockStateId);
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TreeTarget for ChunkRegion {
  fn block(&self, pos: BlockPos) -> Option<BlockStateId> {
    if self.contains(pos) {
      Some(ChunkRegion::block(self, pos))
    } else {
      None
    }
  }

  fn set(&mut self, pos: BlockPos, s: BlockStateId) {
    ChunkRegion::set_block(self, pos, s);
  }
}

impl TreeTarget for World {
  fn block(&self, pos: BlockPos) -> Option<BlockStateId> {
    if !self.dimension.heights.contains_y(pos.y) {
      return None;
    }
    World::block(self, pos)
  }

  fn set(&mut self, pos: BlockPos, s: BlockStateId) {
    if let Err(e) = World::set_block(self, pos, s, SetBlockFlags::DEFAULT) {
      panic!("tree write at {pos:?} failed after its check: {e:?}");
    }
  }
}

#[cfg(test)]
impl TreeTarget for std::collections::HashMap<BlockPos, BlockStateId> {
  fn block(&self, pos: BlockPos) -> Option<BlockStateId> {
    self.get(&pos).copied()
  }

  fn set(&mut self, pos: BlockPos, s: BlockStateId) {
    self.insert(pos, s);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
