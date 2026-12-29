//! BlockEntities: block entities by position.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use haiku_core::{BlockPos, ChunkPos};

use crate::BlockEntity;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every loaded block entity, grouped by chunk (architecture 4.10).
///
/// Entries are ordered by chunk (x, z), then by block (x, y, z), so
/// every listing is deterministic.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockEntities {
  entries: BTreeMap<[i32; 5], BlockEntity>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockEntities {
  /// An empty store.
  pub fn new() -> BlockEntities {
    BlockEntities {
      entries: BTreeMap::new(),
    }
  }

  /// Every position holding an entry, chunk by chunk.
  pub fn positions(&self) -> Vec<BlockPos> {
    self.entries.keys().map(|&k| pos_of(k)).collect()
  }

  /// The positions of the entries that `wanted` picks, in the order of
  /// `positions`.
  ///
  /// It goes over the store once. To list every position and ask for each
  /// entry costs a search of the store for each, which the steps of a tick
  /// cannot afford with thousands of generated chests loaded (R584).
  pub fn positions_where(
    &self,
    wanted: impl Fn(&BlockEntity) -> bool,
  ) -> Vec<BlockPos> {
    self
      .entries
      .iter()
      .filter(|(_, e)| wanted(e))
      .map(|(&k, _)| pos_of(k))
      .collect()
  }

  /// The positions of the spawners, in the order of `positions` (R540).
  pub fn spawner_positions(&self) -> Vec<BlockPos> {
    self.positions_where(|e| matches!(e, BlockEntity::Spawner(_)))
  }

  /// The entry at `p`.
  pub fn get(&self, p: BlockPos) -> Option<&BlockEntity> {
    self.entries.get(&key(p))
  }

  /// The entry at `p` for writing.
  pub fn get_mut(&mut self, p: BlockPos) -> Option<&mut BlockEntity> {
    self.entries.get_mut(&key(p))
  }

  /// Adds `e` at `p`.
  ///
  /// # Panics
  ///
  /// When `p` already has an entry (architecture 4.10, R48).
  pub fn insert(&mut self, p: BlockPos, e: BlockEntity) {
    let old = self.entries.insert(key(p), e);
    assert!(old.is_none(), "a block entity already exists at {p:?}");
  }

  /// Removes and returns the entry at `p`.
  pub fn remove(&mut self, p: BlockPos) -> Option<BlockEntity> {
    self.entries.remove(&key(p))
  }

  /// The entries of chunk `c`, ordered by (x, y, z).
  pub fn in_chunk(&self, c: ChunkPos) -> Vec<(BlockPos, &BlockEntity)> {
    self
      .entries
      .range(chunk_range(c))
      .map(|(&k, e)| (pos_of(k), e))
      .collect()
  }

  /// Removes and returns the entries of chunk `c` (unloading,
  /// architecture section 5 step 2).
  ///
  /// # Panics
  ///
  /// Never. Each key is listed from this map and removed once, so the
  /// `expect` cannot fail.
  pub fn take_chunk(&mut self, c: ChunkPos) -> Vec<(BlockPos, BlockEntity)> {
    let keys: Vec<[i32; 5]> = self
      .entries
      .range(chunk_range(c))
      .map(|(&k, _)| k)
      .collect();
    keys
      .into_iter()
      .map(|k| {
        let e = self.entries.remove(&k).expect("the key was just listed");
        (pos_of(k), e)
      })
      .collect()
  }
}

impl Default for BlockEntities {
  fn default() -> BlockEntities {
    BlockEntities::new()
  }
}

/// The map key of block `p`: its chunk, then its coordinates.
fn key(p: BlockPos) -> [i32; 5] {
  let c = p.chunk();
  [c.x, c.z, p.x, p.y, p.z]
}

/// Every key of chunk `c`.
fn chunk_range(c: ChunkPos) -> RangeInclusive<[i32; 5]> {
  [c.x, c.z, i32::MIN, i32::MIN, i32::MIN]
    ..=[c.x, c.z, i32::MAX, i32::MAX, i32::MAX]
}

/// The block a map key names.
fn pos_of(k: [i32; 5]) -> BlockPos {
  BlockPos::new(k[2], k[3], k[4])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Container, Furnace, SpawnerEntity};
  use haiku_content::{CookingStation, MobKind};

  fn chest() -> BlockEntity {
    BlockEntity::Chest(Container::new(27))
  }

  fn furnace() -> BlockEntity {
    BlockEntity::Furnace(Box::new(Furnace::new(CookingStation::Furnace)))
  }

  #[test]
  fn insert_get_and_remove() {
    let mut e = BlockEntities::new();
    let p = BlockPos::new(3, 64, -2);
    e.insert(p, chest());
    assert_eq!(e.get(p), Some(&chest()));
    assert!(e.get(BlockPos::new(3, 65, -2)).is_none());
    if let Some(BlockEntity::Chest(c)) = e.get_mut(p) {
      assert_eq!(c.len(), 27);
    } else {
      panic!("chest expected");
    }
    assert_eq!(e.remove(p), Some(chest()));
    assert_eq!(e.remove(p), None);
    assert_eq!(e, BlockEntities::default());
  }

  #[test]
  #[should_panic(expected = "a block entity already exists")]
  fn insert_refuses_an_occupied_position() {
    let mut e = BlockEntities::new();
    let p = BlockPos::new(0, 0, 0);
    e.insert(p, chest());
    e.insert(p, furnace());
  }

  #[test]
  fn r540_spawner_positions_list_only_the_spawners() {
    let mut e = BlockEntities::new();
    let a = BlockPos::new(20, 129, 4);
    let b = BlockPos::new(-3, 129, 4);
    e.insert(BlockPos::new(1, 1, 1), chest());
    e.insert(a, BlockEntity::Spawner(SpawnerEntity::new(MobKind::Vex)));
    e.insert(b, BlockEntity::Spawner(SpawnerEntity::new(MobKind::Vex)));
    assert_eq!(e.spawner_positions(), vec![b, a], "chunk order");
    assert!(BlockEntities::new().spawner_positions().is_empty());
  }

  #[test]
  fn r584_positions_where_keeps_the_order_of_positions() {
    let mut e = BlockEntities::new();
    let east = BlockPos::new(20, 5, 1);
    let west = BlockPos::new(-20, 70, 1);
    e.insert(east, chest());
    e.insert(BlockPos::new(1, 1, 1), furnace());
    e.insert(west, chest());
    let chests = e.positions_where(|e| matches!(e, BlockEntity::Chest(_)));
    assert_eq!(chests, vec![west, east]);
    assert!(e.positions_where(|_| false).is_empty());
  }

  #[test]
  fn chunk_queries_see_only_their_chunk() {
    let mut e = BlockEntities::new();
    let a = BlockPos::new(15, 70, 0);
    let b = BlockPos::new(0, -10, 15);
    let other = BlockPos::new(16, 70, 0);
    let negative = BlockPos::new(-1, 70, -1);
    e.insert(a, chest());
    e.insert(b, furnace());
    e.insert(other, chest());
    e.insert(negative, chest());
    let here = ChunkPos::new(0, 0);
    let listed: Vec<BlockPos> =
      e.in_chunk(here).into_iter().map(|(p, _)| p).collect();
    assert_eq!(listed, vec![b, a]);
    assert_eq!(e.in_chunk(ChunkPos::new(-1, -1)).len(), 1);
    assert_eq!(e.in_chunk(ChunkPos::new(5, 5)).len(), 0);
    let taken = e.take_chunk(here);
    assert_eq!(taken, vec![(b, furnace()), (a, chest())]);
    assert!(e.get(a).is_none());
    assert_eq!(e.positions(), vec![negative, other]);
    assert!(e.take_chunk(here).is_empty());
  }
}
