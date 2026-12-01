//! TickQueue: scheduled block updates in due order.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ScheduledTick;
use haiku_content::BlockId;
use haiku_core::{BlockPos, ChunkPos};
use std::collections::{BTreeMap, HashMap};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Scheduled ticks ordered by due tick, then insertion order
/// (architecture 3.3); one entry per cell and block at a time.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TickQueue {
  entries: BTreeMap<(u64, u64), ScheduledTick>,
  keys: HashMap<(BlockPos, BlockId), (u64, u64)>,
  next_seq: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TickQueue {
  /// An empty queue.
  pub(crate) fn new() -> TickQueue {
    TickQueue {
      entries: BTreeMap::new(),
      keys: HashMap::new(),
      next_seq: 0,
    }
  }

  /// Adds `t` unless the same cell and block already wait; returns
  /// whether it was added.
  pub(crate) fn schedule(&mut self, t: ScheduledTick) -> bool {
    let key = (t.pos, t.block);
    if self.keys.contains_key(&key) {
      return false;
    }
    let order = (t.due, self.next_seq);
    self.next_seq += 1;
    self.entries.insert(order, t);
    self.keys.insert(key, order);
    true
  }

  /// Removes and returns up to `max` ticks due at or before `now` whose
  /// chunk passes `ticking`, in due and insertion order.
  pub(crate) fn pop_due(
    &mut self,
    now: u64,
    max: usize,
    ticking: impl Fn(ChunkPos) -> bool,
  ) -> Vec<ScheduledTick> {
    let picked: Vec<(u64, u64)> = self
      .entries
      .range(..=(now, u64::MAX))
      .filter(|(_, t)| ticking(t.pos.chunk()))
      .take(max)
      .map(|(k, _)| *k)
      .collect();
    picked.into_iter().map(|k| self.remove(k)).collect()
  }

  /// Removes the tick waiting for `block` at `pos`, if one waits, and
  /// returns whether one did (R301: a button that leaves its cell takes
  /// its release tick with it).
  pub(crate) fn cancel(&mut self, pos: BlockPos, block: BlockId) -> bool {
    match self.keys.get(&(pos, block)).copied() {
      Some(key) => {
        self.remove(key);
        true
      }
      None => false,
    }
  }

  /// Copies of the ticks in chunk `pos`, in order.
  pub(crate) fn in_chunk(&self, pos: ChunkPos) -> Vec<ScheduledTick> {
    self
      .entries
      .values()
      .filter(|t| t.pos.chunk() == pos)
      .copied()
      .collect()
  }

  /// Removes and returns the ticks in chunk `pos`, in order.
  pub(crate) fn take_chunk(&mut self, pos: ChunkPos) -> Vec<ScheduledTick> {
    let picked: Vec<(u64, u64)> = self
      .entries
      .iter()
      .filter(|(_, t)| t.pos.chunk() == pos)
      .map(|(k, _)| *k)
      .collect();
    picked.into_iter().map(|k| self.remove(k)).collect()
  }

  /// The number of waiting ticks.
  #[cfg(test)]
  pub(crate) fn len(&self) -> usize {
    self.entries.len()
  }

  /// Removes the entry at `key`.
  fn remove(&mut self, key: (u64, u64)) -> ScheduledTick {
    let t = self.entries.remove(&key).expect("the key was just listed");
    self.keys.remove(&(t.pos, t.block));
    t
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn tick(x: i32, due: u64) -> ScheduledTick {
    ScheduledTick {
      pos: BlockPos::new(x, 64, 0),
      block: BlockId(1),
      due,
    }
  }

  #[test]
  fn due_order_then_insertion_order() {
    let mut q = TickQueue::new();
    q.schedule(tick(1, 5));
    q.schedule(tick(2, 3));
    q.schedule(tick(3, 5));
    q.schedule(tick(4, 9));
    let due = q.pop_due(5, usize::MAX, |_| true);
    let xs: Vec<i32> = due.iter().map(|t| t.pos.x).collect();
    assert_eq!(xs, vec![2, 1, 3]);
    assert_eq!(q.len(), 1);
  }

  #[test]
  fn one_entry_per_cell_and_block() {
    let mut q = TickQueue::new();
    assert!(q.schedule(tick(1, 5)));
    assert!(!q.schedule(tick(1, 2)));
    assert_eq!(q.len(), 1);
    q.pop_due(5, usize::MAX, |_| true);
    assert!(q.schedule(tick(1, 8)));
  }

  #[test]
  fn chunks_filter_and_take() {
    let mut q = TickQueue::new();
    q.schedule(tick(1, 1));
    q.schedule(tick(20, 1));
    assert!(q.pop_due(1, usize::MAX, |c| c.x == 5).is_empty());
    assert_eq!(q.in_chunk(ChunkPos::new(1, 0)).len(), 1);
    assert_eq!(q.take_chunk(ChunkPos::new(0, 0)).len(), 1);
    assert_eq!(q.len(), 1);
    assert_eq!(q.pop_due(1, 1, |_| true).len(), 1);
  }
}
