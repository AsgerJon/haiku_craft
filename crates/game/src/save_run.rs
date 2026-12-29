//! SaveRun: one save of the world that is spread over ticks (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

use haiku_core::{BlockPos, ChunkPos};
use haiku_items::BlockEntity;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most chunks that the closing step of a save copies in one tick, as
/// long as rounds are left (R585). APPROX, our own tunable: at some 30
/// microseconds a copy 64 chunks take 2 ms.
pub(crate) const CLOSING_CHUNKS: usize = 64;

/// The most rounds of copies before the closing step, which then takes
/// whatever is left (R585). APPROX, our own tunable: each round leaves
/// only what changed while it ran, some tenth of the round before it.
const MAX_ROUNDS: u32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One save that is under way (Spec 11.5.3, R585).
///
/// The chunks that changed are copied over several ticks. What changes
/// again after its copy is copied again: first in further rounds, while
/// that is much, and then in the closing step, which runs in one tick and
/// takes the level and the player along. So the save is one picture of the
/// world, that of its closing step, and an item that went from one chunk
/// to another, or to the player, is in it once.
///
/// The save thread writes nothing of it before the closing step, so a
/// crash until then finds the files of the save before.
#[derive(Debug, Default)]
pub(crate) struct SaveRun {
  /// The chunks that this round still has to copy; the last one is next.
  todo: Vec<ChunkPos>,
  /// The rounds begun so far.
  rounds: u32,
  /// Every chunk copied so far. They count as unchanged since, and as
  /// changed again when the save is refused.
  copied: BTreeSet<ChunkPos>,
  /// The block entities of the copied chunks that hold some, as they were
  /// copied. A menu or a hopper changes them and marks no chunk.
  stores: BTreeMap<ChunkPos, Vec<(BlockPos, BlockEntity)>>,
  /// Whether the closing step is done, so that only the answers of the
  /// save thread are missing.
  closed: bool,
  /// Whether another save has to follow, since one was asked for after
  /// the closing step.
  again: bool,
  /// Whether the session ends with this save, and nothing changes the
  /// world any more.
  last: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SaveRun {
  /// A save that has copied nothing yet. Its first round takes all that
  /// has changed.
  pub(crate) fn new() -> SaveRun {
    SaveRun::default()
  }

  /// A save whose closing step is done, of a world without land: the one
  /// that he has just left (R653). Only the answers of the save thread are
  /// missing.
  pub(crate) fn closed() -> SaveRun {
    SaveRun {
      closed: true,
      ..SaveRun::default()
    }
  }

  /// The save that follows this one, when one was asked for since the
  /// closing step.
  pub(crate) fn follower(&self) -> Option<SaveRun> {
    self.again.then(|| SaveRun {
      last: self.last,
      ..SaveRun::default()
    })
  }

  /// Whether a round is worth it with `changed` chunks to copy. If not,
  /// the closing step takes them.
  pub(crate) fn wants_round(&self, changed: usize) -> bool {
    changed > CLOSING_CHUNKS && self.rounds < MAX_ROUNDS
  }

  /// Starts a round that copies `todo`, the last one first.
  pub(crate) fn begin_round(&mut self, todo: Vec<ChunkPos>) {
    self.todo = todo;
    self.rounds += 1;
  }

  /// The chunk that this round copies next.
  pub(crate) fn upcoming(&self) -> Option<ChunkPos> {
    self.todo.last().copied()
  }

  /// Takes the chunk of `upcoming` off the round.
  pub(crate) fn pass(&mut self) {
    self.todo.pop();
  }

  /// Notes the copy of the chunk at `pos` with its block entities `store`.
  pub(crate) fn note_copy(
    &mut self,
    pos: ChunkPos,
    store: Vec<(BlockPos, BlockEntity)>,
  ) {
    self.copied.insert(pos);
    if store.is_empty() {
      self.stores.remove(&pos);
    } else {
      self.stores.insert(pos, store);
    }
  }

  /// Every chunk copied so far.
  pub(crate) fn copied_chunks(&self) -> impl Iterator<Item = ChunkPos> + '_ {
    self.copied.iter().copied()
  }

  /// The copied chunks that held block entities.
  pub(crate) fn store_chunks(&self) -> impl Iterator<Item = ChunkPos> + '_ {
    self.stores.keys().copied()
  }

  /// Whether the chunk at `pos` was copied with the block entities `now`.
  pub(crate) fn has_store(
    &self,
    pos: ChunkPos,
    now: &[(BlockPos, &BlockEntity)],
  ) -> bool {
    self.stores.get(&pos).is_some_and(|kept| {
      kept.len() == now.len()
        && kept.iter().zip(now).all(|(k, n)| k.0 == n.0 && k.1 == *n.1)
    })
  }

  /// Notes that the closing step is done.
  pub(crate) fn close(&mut self) {
    self.closed = true;
  }

  /// Whether the closing step is done.
  pub(crate) fn is_closed(&self) -> bool {
    self.closed
  }

  /// Takes in that a save is asked for while this one is under way. Before
  /// the closing step it is this one, and after it another has to follow.
  pub(crate) fn ask_again(&mut self) {
    self.again = self.closed;
  }

  /// Makes this the save that the session ends with. The rounds count from
  /// here, since every chunk was just marked as changed for it.
  pub(crate) fn make_last(&mut self) {
    self.last = true;
    self.rounds = 0;
  }

  /// Makes this a save among others again, since the world moves on.
  pub(crate) fn go_on(&mut self) {
    self.last = false;
  }

  /// Whether the session ends with this save.
  pub(crate) fn is_last(&self) -> bool {
    self.last
  }

  /// The share of the chunks that is copied and encoded, from 0 to 1, when
  /// the save thread has not answered `backlog` jobs.
  pub(crate) fn share(&self, backlog: usize) -> f32 {
    let all = self.copied.len() + self.todo.len();
    if all == 0 {
      return 0.0;
    }
    self.copied.len().saturating_sub(backlog) as f32 / all as f32
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_items::Container;

  /// The chunk `x` of one row.
  fn at(x: i32) -> ChunkPos {
    ChunkPos::new(x, 0)
  }

  #[test]
  fn r585_a_run_goes_round_while_much_changes_and_then_closes() {
    let mut run = SaveRun::new();
    assert!(!run.wants_round(CLOSING_CHUNKS), "the closing step takes it");
    for _ in 0..MAX_ROUNDS {
      assert!(run.wants_round(CLOSING_CHUNKS + 1));
      run.begin_round(vec![at(1), at(2)]);
    }
    assert!(!run.wants_round(9_000), "it ends in a world that never rests");
    assert_eq!(run.upcoming(), Some(at(2)));
    run.pass();
    assert_eq!(run.upcoming(), Some(at(1)));
    run.pass();
    assert_eq!(run.upcoming(), None);
  }

  #[test]
  fn r585_a_run_knows_the_block_entities_it_copied() {
    let cell = BlockPos::new(3, 64, 3);
    let chest = BlockEntity::Chest(Container::new(27));
    let other = BlockEntity::Dispenser(Container::new(9));
    let mut run = SaveRun::new();
    assert!(!run.has_store(at(0), &[(cell, &chest)]), "nothing is copied");
    run.note_copy(at(0), vec![(cell, chest.clone())]);
    run.note_copy(at(1), Vec::new());
    assert!(run.has_store(at(0), &[(cell, &chest)]));
    assert!(!run.has_store(at(0), &[(cell, &other)]), "other contents");
    assert!(!run.has_store(at(0), &[]), "it is gone");
    let copied: Vec<ChunkPos> = run.copied_chunks().collect();
    assert_eq!(copied, vec![at(0), at(1)]);
    assert_eq!(run.store_chunks().collect::<Vec<_>>(), vec![at(0)]);
    // A later copy without them forgets them.
    run.note_copy(at(0), Vec::new());
    assert_eq!(run.store_chunks().count(), 0);
  }

  #[test]
  fn r585_a_save_asked_for_after_the_closing_step_follows() {
    let mut run = SaveRun::new();
    run.ask_again();
    assert!(run.follower().is_none(), "this save will hold it");
    run.close();
    assert!(run.is_closed() && run.follower().is_none());
    run.ask_again();
    run.make_last();
    let next = run.follower().expect("another save follows");
    assert!(next.is_last() && !next.is_closed());
    run.go_on();
    assert!(run.follower().is_some_and(|next| !next.is_last()));
  }

  #[test]
  fn r585_the_share_of_a_run_grows_with_the_answers() {
    let mut run = SaveRun::new();
    assert_eq!(run.share(0), 0.0, "nothing is known yet");
    run.begin_round(vec![at(0), at(1), at(2), at(3)]);
    run.pass();
    run.note_copy(at(3), Vec::new());
    run.pass();
    run.note_copy(at(2), Vec::new());
    assert_eq!(run.share(1), 0.25, "one of the two is encoded");
    assert_eq!(run.share(0), 0.5);
    assert_eq!(run.share(9), 0.0);
  }
}
