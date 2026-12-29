//! PlaceIndex: where the beds, bells and job sites of the loaded chunks
//! stand (villager document, section 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::PlaceKind;
use haiku_core::{BlockPos, ChunkPos, PosMap};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The places a villager can claim, by chunk and cell (R574). Kept as the
/// hoppers are: on each write and on each chunk load, and once more when a
/// chunk is finished, since its decoration does not write through `World`.
/// It is not saved, because the blocks themselves are.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PlaceIndex {
  /// The places of each loaded chunk that holds one.
  by_chunk: PosMap<ChunkPos, PosMap<BlockPos, PlaceKind>>,
  /// The cells whose place went away since the last `take_lost`.
  lost: Vec<BlockPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlaceIndex {
  /// Sets the places of `chunk` to `places`, whatever was known of it.
  pub(crate) fn replace(
    &mut self,
    chunk: ChunkPos,
    places: Vec<(BlockPos, PlaceKind)>,
  ) {
    if places.is_empty() {
      self.by_chunk.remove(&chunk);
    } else {
      self.by_chunk.insert(chunk, places.into_iter().collect());
    }
  }

  /// Drops the places of `chunk`, which leaves the world. They are not
  /// lost: the blocks still stand in the saved chunk.
  pub(crate) fn forget(&mut self, chunk: ChunkPos) {
    self.by_chunk.remove(&chunk);
  }

  /// Notes that the cell `pos` held `was` and holds `now`. A place that
  /// went away is listed for `take_lost`, also when another one took its
  /// cell. A bed that is only occupied stays the same place.
  pub(crate) fn change(
    &mut self,
    pos: BlockPos,
    was: Option<PlaceKind>,
    now: Option<PlaceKind>,
  ) {
    if was == now {
      return;
    }
    let chunk = pos.chunk();
    if was.is_some() {
      if let Some(places) = self.by_chunk.get_mut(&chunk) {
        places.remove(&pos);
        if places.is_empty() {
          self.by_chunk.remove(&chunk);
        }
      }
      self.lost.push(pos);
    }
    if let Some(kind) = now {
      self.by_chunk.entry(chunk).or_default().insert(pos, kind);
    }
  }

  /// The places of `chunk`, in no fixed order (R644).
  pub(crate) fn in_chunk(
    &self,
    chunk: ChunkPos,
  ) -> Vec<(BlockPos, PlaceKind)> {
    let places = self.by_chunk.get(&chunk).into_iter().flatten();
    places.map(|(pos, kind)| (*pos, *kind)).collect()
  }

  /// The place at `pos`, if one is known there.
  pub(crate) fn at(&self, pos: BlockPos) -> Option<PlaceKind> {
    self.by_chunk.get(&pos.chunk())?.get(&pos).copied()
  }

  /// The places whose cell lies within `range` cells of `centre`, nearest
  /// first, ties by x, y, z. The order is fixed because the order of a map
  /// follows from what was put in and taken out before.
  pub(crate) fn near(
    &self,
    centre: BlockPos,
    range: i32,
  ) -> Vec<(BlockPos, PlaceKind)> {
    let reach = i64::from(range) * i64::from(range);
    let low = centre.add(-range, 0, -range).chunk();
    let high = centre.add(range, 0, range).chunk();
    let mut out: Vec<(BlockPos, PlaceKind)> = Vec::new();
    for x in low.x..=high.x {
      for z in low.z..=high.z {
        let Some(places) = self.by_chunk.get(&ChunkPos::new(x, z)) else {
          continue;
        };
        for (&pos, &kind) in places {
          if pos.distance_sq(centre) <= reach {
            out.push((pos, kind));
          }
        }
      }
    }
    out.sort_by_key(|&(p, _)| (p.distance_sq(centre), p.x, p.y, p.z));
    out
  }

  /// The cells whose place went away since the last call, in the order it
  /// happened.
  pub(crate) fn take_lost(&mut self) -> Vec<BlockPos> {
    std::mem::take(&mut self.lost)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r574_a_replaced_place_is_lost_and_the_new_one_is_known() {
    let mut index = PlaceIndex::default();
    let at = BlockPos::new(-3, 64, 20);
    index.change(at, None, Some(PlaceKind::Bell));
    assert_eq!(index.at(at), Some(PlaceKind::Bell));
    assert!(index.take_lost().is_empty(), "a new place loses nothing");
    index.change(at, Some(PlaceKind::Bell), Some(PlaceKind::Bed));
    assert_eq!(index.at(at), Some(PlaceKind::Bed));
    assert_eq!(index.take_lost(), vec![at]);
    assert!(index.take_lost().is_empty(), "each loss is told once");
    index.change(at, Some(PlaceKind::Bed), Some(PlaceKind::Bed));
    assert!(index.take_lost().is_empty(), "the same place is no loss");
  }

  #[test]
  fn r574_a_chunk_that_leaves_takes_its_places_without_a_loss() {
    let mut index = PlaceIndex::default();
    let at = BlockPos::new(17, 64, 2);
    index.replace(at.chunk(), vec![(at, PlaceKind::Bed)]);
    assert_eq!(index.at(at), Some(PlaceKind::Bed));
    index.forget(at.chunk());
    assert_eq!(index.at(at), None);
    assert!(index.take_lost().is_empty());
    index.replace(at.chunk(), vec![(at, PlaceKind::Bed)]);
    index.replace(at.chunk(), Vec::new());
    assert_eq!(index, PlaceIndex::default(), "no empty lists stay");
  }
}
