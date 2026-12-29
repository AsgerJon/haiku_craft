//! CatalystIndex: where the sculk catalysts of the loaded chunks stand
//! (R679).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos, PosMap, PosSet, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sculk catalysts by chunk (R679), so that a death asks the one to four
/// chunks round it and looks at no block. Kept as the places of the
/// villagers are (`PlaceIndex`): on each write, on each load of a chunk, and
/// when a chunk is finished. It is not saved, because the blocks are.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CatalystIndex {
  /// The cells of each loaded chunk that holds a catalyst.
  by_chunk: PosMap<ChunkPos, PosSet<BlockPos>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CatalystIndex {
  /// Sets the catalysts of `chunk` to `cells`, whatever was known of it.
  pub(crate) fn replace(&mut self, chunk: ChunkPos, cells: Vec<BlockPos>) {
    if cells.is_empty() {
      self.by_chunk.remove(&chunk);
    } else {
      self.by_chunk.insert(chunk, cells.into_iter().collect());
    }
  }

  /// Drops the catalysts of `chunk`, which leaves the world.
  pub(crate) fn forget(&mut self, chunk: ChunkPos) {
    self.by_chunk.remove(&chunk);
  }

  /// Notes that a catalyst stands at `at`.
  pub(crate) fn add(&mut self, at: BlockPos) {
    self.by_chunk.entry(at.chunk()).or_default().insert(at);
  }

  /// Notes that no catalyst stands at `at` any more.
  pub(crate) fn remove(&mut self, at: BlockPos) {
    let chunk = at.chunk();
    if let Some(cells) = self.by_chunk.get_mut(&chunk) {
      cells.remove(&at);
      if cells.is_empty() {
        self.by_chunk.remove(&chunk);
      }
    }
  }

  /// Drops the catalysts of `chunk` for which `goes` holds.
  pub(crate) fn remove_where(
    &mut self,
    chunk: ChunkPos,
    goes: impl Fn(BlockPos) -> bool,
  ) {
    if let Some(cells) = self.by_chunk.get_mut(&chunk) {
      cells.retain(|at| !goes(*at));
      if cells.is_empty() {
        self.by_chunk.remove(&chunk);
      }
    }
  }

  /// The catalyst whose middle lies nearest to `from` and no more than
  /// `range` blocks away. Of two that are equally near it is the one with
  /// the least x, then y, then z, since the order of a map is no order.
  pub(crate) fn nearest(&self, from: Vec3, range: f64) -> Option<BlockPos> {
    let reach = Vec3::new(range, 0.0, range);
    let low = BlockPos::containing(from - reach).chunk();
    let high = BlockPos::containing(from + reach).chunk();
    let mut best: Option<(f64, BlockPos)> = None;
    for x in low.x..=high.x {
      for z in low.z..=high.z {
        let Some(cells) = self.by_chunk.get(&ChunkPos::new(x, z)) else {
          continue;
        };
        for &at in cells {
          let away = (at.center() - from).length();
          let nearer = best.is_none_or(|(least, held)| {
            (away, at.x, at.y, at.z) < (least, held.x, held.y, held.z)
          });
          if away <= range && nearer {
            best = Some((away, at));
          }
        }
      }
    }
    best.map(|(_, at)| at)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r679_only_the_nearest_catalyst_within_the_range_is_found() {
    let mut index = CatalystIndex::default();
    let near = BlockPos::new(-3, 64, 0);
    let far = BlockPos::new(5, 64, 0);
    index.add(far);
    index.add(near);
    let from = Vec3::new(0.5, 64.5, 0.5);
    assert_eq!(index.nearest(from, 8.0), Some(near), "over the border");
    assert_eq!(index.nearest(from, 2.9), None);
    assert_eq!(index.nearest(from, 3.0), Some(near), "3 is within 3");
    index.remove(near);
    assert_eq!(index.nearest(from, 8.0), Some(far));
    let deep = Vec3::new(5.5, 56.0, 0.5);
    assert_eq!(index.nearest(deep, 8.0), None, "8.5 blocks over it");
  }

  #[test]
  fn r679_of_two_that_are_equally_near_it_is_always_the_same_one() {
    let from = Vec3::new(0.5, 64.5, 0.5);
    let pair = [BlockPos::new(-2, 64, 0), BlockPos::new(2, 64, 0)];
    for cells in [pair, [pair[1], pair[0]]] {
      let mut index = CatalystIndex::default();
      for at in cells {
        index.add(at);
      }
      assert_eq!(index.nearest(from, 8.0), Some(pair[0]));
    }
  }

  #[test]
  fn r679_a_chunk_without_a_catalyst_leaves_nothing_behind() {
    let mut index = CatalystIndex::default();
    let at = BlockPos::new(17, 40, 2);
    index.replace(at.chunk(), vec![at]);
    index.replace(at.chunk(), Vec::new());
    assert_eq!(index, CatalystIndex::default());
    index.add(at);
    index.remove_where(at.chunk(), |cell| cell == at);
    assert_eq!(index, CatalystIndex::default());
    index.add(at);
    index.forget(at.chunk());
    assert_eq!(index, CatalystIndex::default());
    index.add(at);
    index.remove(at);
    assert_eq!(index, CatalystIndex::default());
  }
}
