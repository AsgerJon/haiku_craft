//! RedstoneGuard: the per-cascade limit on redstone wire writes (R312).
//!
//! A cascade is one drain of the neighbour update queue
//! (`World::run_updates`). Inside a cascade the guard keeps the level each
//! wire was last computed at (the visited record), so a repeat computation
//! at a level already held costs nothing. A wire that must change is
//! charged against a budget of writes; when the budget is spent the wire
//! is not dropped and not panicked on: it is scheduled for the next game
//! tick (`World::schedule_tick`) and the deferral is counted.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;
use std::collections::{HashMap, HashSet};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most wire writes one cascade may make before the rest wait for the
/// next game tick (APPROX, R312). Spec 5.7.1 gives no limit; the value is
/// our own. A 128 by 128 dust grid changed at once fills in one cascade
/// (24,383 writes measured), and a full cascade keeps its queue takes well
/// under the update cap of `World` (5.2 to 8.8 takes per write measured,
/// in `redstone.rs`).
pub(crate) const WIRE_BUDGET: usize = 1 << 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of the wire guard: the budget of the running cascade, the
/// visited record, and the deferral count.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RedstoneGuard {
  /// The budget of each cascade.
  budget: usize,
  /// Writes still allowed in the running cascade.
  left: usize,
  /// The level each wire was last computed at in the running cascade.
  visited: HashMap<BlockPos, u8>,
  /// Wire cells queued and not yet taken from the queue (R312).
  queued: HashSet<BlockPos>,
  /// Writes made by the running cascade.
  writes: usize,
  /// The most writes made by one cascade since the world began.
  peak: usize,
  /// Wire updates deferred to the next game tick since the world began.
  deferred: u64,
  /// The most queue takes that one cascade has made since the world began.
  peak_pops: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RedstoneGuard {
  /// A guard with the production budget and nothing recorded.
  pub(crate) fn new() -> RedstoneGuard {
    RedstoneGuard {
      budget: WIRE_BUDGET,
      left: WIRE_BUDGET,
      visited: HashMap::new(),
      queued: HashSet::new(),
      writes: 0,
      peak: 0,
      deferred: 0,
      peak_pops: 0,
    }
  }

  /// Starts a new cascade: the budget is restored and the visited record
  /// is emptied.
  pub(crate) fn begin(&mut self) {
    self.left = self.budget;
    self.visited.clear();
    self.writes = 0;
  }

  /// Whether the wire at `pos` is already queued in the running cascade
  /// (R312). A queued cell reads the newest state when it is taken, so a
  /// second queue entry would repeat the same read.
  pub(crate) fn is_queued(&self, pos: BlockPos) -> bool {
    self.queued.contains(&pos)
  }

  /// Marks the wire at `pos` as queued (R312).
  pub(crate) fn mark_queued(&mut self, pos: BlockPos) {
    self.queued.insert(pos);
  }

  /// Marks the cell at `pos` as taken from the queue (R312).
  pub(crate) fn mark_taken(&mut self, pos: BlockPos) {
    self.queued.remove(&pos);
  }

  /// Records that the wire at `pos` was computed at `level` in this
  /// cascade. Returns whether `level` differs from the stored `stored`,
  /// which is the only case that needs a write. A repeat at the level the
  /// cell already holds is free (R312).
  pub(crate) fn visit(
    &mut self,
    pos: BlockPos,
    level: u8,
    stored: u8,
  ) -> bool {
    self.visited.insert(pos, level);
    level != stored
  }

  /// Takes one write from the running cascade. Returns `false` when the
  /// budget is spent, and the caller defers the wire (R312).
  pub(crate) fn charge(&mut self) -> bool {
    if self.left == 0 {
      return false;
    }
    self.left -= 1;
    self.writes += 1;
    self.peak = self.peak.max(self.writes);
    true
  }

  /// Records that a cascade took `pops` cells from the queue (R312).
  pub(crate) fn end(&mut self, pops: usize) {
    self.peak_pops = self.peak_pops.max(pops);
  }

  /// Counts one wire update deferred to the next game tick (R312).
  pub(crate) fn defer(&mut self) {
    self.deferred += 1;
  }

  /// The wire updates deferred since the world began (R312).
  pub(crate) fn deferred(&self) -> u64 {
    self.deferred
  }

  /// Sets the budget of each cascade, for tests that need a network
  /// larger than the production budget (R312).
  #[cfg(test)]
  pub(crate) fn set_budget(&mut self, budget: usize) {
    self.budget = budget;
    self.left = budget;
  }

  /// The most writes one cascade has made since the world began (R312).
  #[cfg(test)]
  pub(crate) fn peak(&self) -> usize {
    self.peak
  }

  /// The most queue takes one cascade has made since the world began
  /// (R312).
  #[cfg(test)]
  pub(crate) fn peak_pops(&self) -> usize {
    self.peak_pops
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r312_a_new_guard_holds_the_production_budget() {
    let g = RedstoneGuard::new();
    assert_eq!(g.budget, WIRE_BUDGET);
    assert_eq!(g.left, WIRE_BUDGET);
    assert_eq!(g.deferred(), 0);
  }

  #[test]
  fn r312_charge_stops_at_the_budget_and_begin_restores_it() {
    let mut g = RedstoneGuard::new();
    g.set_budget(2);
    assert!(g.charge());
    assert!(g.charge());
    assert!(!g.charge(), "the third write waits");
    g.begin();
    assert!(g.charge(), "a new cascade has its budget again");
    assert_eq!(g.peak(), 2);
  }

  #[test]
  fn r312_a_repeat_at_the_held_level_needs_no_write() {
    let mut g = RedstoneGuard::new();
    let p = BlockPos::new(0, 64, 0);
    assert!(g.visit(p, 7, 3), "a new level differs from the stored one");
    assert!(!g.visit(p, 7, 7), "the held level needs no write");
  }
}
