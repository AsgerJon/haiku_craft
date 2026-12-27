//! NavView: the world as a way finder reads it (R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::Cell;

use haiku_content::{BlockStateId, PropertyKey};
use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};
use haiku_world::{Chunk, World};

use crate::nav_block::{NavBlock, PX};
use crate::nav_table::NavTable;
use crate::nav_traits::NavTraits;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A reader of `NavBlock` rows by cell. It keeps the chunk it read last,
/// since a search stays in one for many cells and `World::block` looks the
/// chunk up on every call.
pub(crate) struct NavView<'a> {
  /// The world that is read.
  world: &'a World,
  /// The rows of the block states.
  table: &'static NavTable,
  /// The chunk of the last cell.
  last: Cell<Option<(ChunkPos, &'a Chunk)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> NavView<'a> {
  /// A view of `world`.
  pub(crate) fn new(world: &'a World) -> NavView<'a> {
    NavView {
      world,
      table: NavTable::get(),
      last: Cell::new(None),
    }
  }

  /// The world that it reads (R577).
  pub(crate) fn world(&self) -> &'a World {
    self.world
  }

  /// The state at `pos`, `None` in an unloaded chunk and air outside the
  /// height range, as `World::block` has it.
  fn state(&self, pos: BlockPos) -> Option<BlockStateId> {
    let at = pos.chunk();
    let chunk = match self.last.get() {
      Some((kept, chunk)) if kept == at => chunk,
      _ => {
        let chunk = self.world.chunk(at)?;
        self.last.set(Some((at, chunk)));
        chunk
      }
    };
    if !self.world.dimension.heights.contains_y(pos.y) {
      return Some(BlockStateId::AIR);
    }
    let lx = pos.x.rem_euclid(CHUNK_WIDTH) as u8;
    let lz = pos.z.rem_euclid(CHUNK_WIDTH) as u8;
    Some(chunk.block(lx, pos.y, lz))
  }

  /// The row of the block at `pos`, solid in an unloaded chunk.
  pub(crate) fn block(&self, pos: BlockPos) -> NavBlock {
    self.state(pos).map_or(NavBlock::SOLID, |s| self.table.row(s))
  }

  /// The row that the door at `pos` has once it is opened or closed, or
  /// `None` when no villager can do that to the block there.
  pub(crate) fn toggled(&self, pos: BlockPos) -> Option<NavBlock> {
    let s = self.state(pos)?;
    if !self.table.row(s).has(NavTraits::HAND_DOOR) {
      return None;
    }
    let blocks = &self.world.content().blocks;
    let open = blocks
      .value(s, PropertyKey::Open)
      .expect("a door is open or closed");
    let other = blocks.with_value(s, PropertyKey::Open, 1 - open);
    Some(self.table.row(other))
  }

  /// Whether no box stands in the middle of the column (`x`, `z`) between
  /// the heights `band.0` and `band.1`, in pixels.
  ///
  /// The cell under the lower height is asked too, since a fence reaches
  /// half a block into the cell above it (L1555).
  pub(crate) fn is_clear(&self, x: i32, z: i32, band: (i32, i32)) -> bool {
    let (low, high) = (cell_of(band.0) - 1, cell_of(band.1 - 1));
    (low..=high).all(|y| {
      let block = self.block(BlockPos::new(x, y, z));
      let foot = y * PX;
      block.top == 0
        || foot + i32::from(block.top) <= band.0
        || foot + i32::from(block.under) >= band.1
    })
  }

  /// Whether no cell of the column (`x`, `z`) between the heights `band.0`
  /// and `band.1`, in pixels, is shunned.
  pub(crate) fn is_safe(&self, x: i32, z: i32, band: (i32, i32)) -> bool {
    !self.holds(x, z, band, NavTraits::SHUNNED)
  }

  /// Whether a block with any of `traits` is in a cell of the column (`x`,
  /// `z`) between the heights `band.0` and `band.1`, in pixels (R577).
  pub(crate) fn holds(
    &self,
    x: i32,
    z: i32,
    band: (i32, i32),
    traits: NavTraits,
  ) -> bool {
    (cell_of(band.0)..=cell_of(band.1 - 1))
      .any(|y| self.block(BlockPos::new(x, y, z)).has(traits))
  }

  /// Whether the water at `cell` is two cells deep or more, so that a body
  /// swims in it. In one cell of water it walks.
  pub(crate) fn is_deep(&self, cell: BlockPos) -> bool {
    let wet = |at: BlockPos| self.block(at).has(NavTraits::WATER);
    wet(cell) && (wet(cell.add(0, 1, 0)) || wet(cell.add(0, -1, 0)))
  }

  /// Whether something is over the cell `cell`, so that no rain falls into
  /// it.
  pub(crate) fn has_roof(&self, cell: BlockPos) -> bool {
    !self.world.can_see_sky(cell)
  }
}

/// The layer of cells that holds the height `at`, in pixels.
pub(crate) fn cell_of(at: i32) -> i32 {
  at.div_euclid(PX)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
