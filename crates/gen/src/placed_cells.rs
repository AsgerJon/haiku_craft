//! PlacedCells: blocks of the stage in their places, chunk by chunk
//! (docs/dragon_design.md, 14.3; R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::collections::HashMap;

use haiku_content::BlockStateId;
use haiku_core::{BlockPos, ChunkPos};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Blocks by chunk, in each chunk from above. Their places and their chunks
/// are counted from the middle of the stage, the layers from the bottom of
/// the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PlacedCells {
  /// The blocks of each chunk that has one, sorted by `from_above`.
  chunks: HashMap<ChunkPos, Vec<(BlockPos, BlockStateId)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The order of cells from the highest layer down, then from north to south,
/// then from west to east.
pub(crate) fn from_above(at: BlockPos) -> (Reverse<i32>, i32, i32) {
  (Reverse(at.y), at.z, at.x)
}

impl PlacedCells {
  /// These blocks, each in its chunk. No cell may come twice.
  pub(crate) fn of(
    cells: impl IntoIterator<Item = (BlockPos, BlockStateId)>,
  ) -> PlacedCells {
    let mut out = PlacedCells::default();
    for (at, state) in cells {
      out.chunks.entry(at.chunk()).or_default().push((at, state));
    }
    for cells in out.chunks.values_mut() {
      cells.sort_by_key(|&(at, _)| from_above(at));
    }
    out
  }

  /// The blocks in `chunk`, from above; none for a chunk without any.
  pub(crate) fn in_chunk(
    &self,
    chunk: ChunkPos,
  ) -> &[(BlockPos, BlockStateId)] {
    let cells = self.chunks.get(&chunk);
    cells.map_or(&[][..], |cells| cells.as_slice())
  }

  /// The block in `cell`, if there is one.
  pub(crate) fn at(&self, cell: BlockPos) -> Option<BlockStateId> {
    let cells = self.in_chunk(cell.chunk());
    let place = cells
      .binary_search_by_key(&from_above(cell), |&(at, _)| from_above(at))
      .ok()?;
    Some(cells[place].1)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r643_cells_are_found_and_listed_from_above() {
    let at = |x, y, z| BlockPos::new(x, y, z);
    let state = BlockStateId;
    let cells = PlacedCells::of([
      (at(1, 200, 1), state(1)),
      (at(0, 203, 2), state(2)),
      (at(-1, 200, 0), state(3)),
      (at(0, 200, 1), state(4)),
    ]);
    let order: Vec<u16> = cells
      .in_chunk(ChunkPos::new(0, 0))
      .iter()
      .map(|(_, state)| state.0)
      .collect();
    assert_eq!(order, [2, 4, 1]);
    assert_eq!(cells.at(at(1, 200, 1)), Some(state(1)));
    assert_eq!(cells.at(at(-1, 200, 0)), Some(state(3)));
    assert_eq!(cells.at(at(1, 201, 1)), None);
    assert!(cells.in_chunk(ChunkPos::new(5, 5)).is_empty());
  }
}
