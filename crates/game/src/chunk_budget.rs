//! ChunkBudget: the limit on the main-thread chunk work of one tick (lag
//! stage 24).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::{Duration, Instant};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The limit on the main-thread chunk work of one tick (lag stage 24).
///
/// The chunk work of a tick runs in steps (taking in what the workers have
/// finished, decorating, finishing, reading from the save, unloading), and
/// each step works item by item. A step calls `begin_step` before its loop,
/// and `allows` once before each item.
///
/// A budget with no limit allows every item. A budget with a limit allows
/// the first item of every step, so that each step moves on in every tick,
/// and after that only while the time used is under the limit. The time
/// used is counted from the moment the budget was made, over all steps.
///
/// The time comes from a clock that the maker hands in, so a test sets the
/// time itself and never waits.
pub struct ChunkBudget {
  /// The time the chunk work of the tick may use, or `None` for no limit.
  limit: Option<Duration>,
  /// The time used since the budget was made. A budget with no limit
  /// never reads it.
  clock: Box<dyn Fn() -> Duration>,
  /// Whether the current step has started its first item.
  started: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkBudget {
  /// A budget with no limit: every item of every step is allowed.
  pub fn unlimited() -> ChunkBudget {
    ChunkBudget {
      limit: None,
      clock: Box::new(|| Duration::ZERO),
      started: false,
    }
  }

  /// A budget of `limit` wall time, counted from this call.
  pub fn timed(limit: Duration) -> ChunkBudget {
    let made = Instant::now();
    ChunkBudget::with_clock(limit, Box::new(move || made.elapsed()))
  }

  /// A budget of `limit`, whose time used is what `clock` returns each
  /// time it is asked. `timed` hands in the wall clock, and a test hands
  /// in a time that it sets itself.
  pub fn with_clock(
    limit: Duration,
    clock: Box<dyn Fn() -> Duration>,
  ) -> ChunkBudget {
    ChunkBudget {
      limit: Some(limit),
      clock,
      started: false,
    }
  }

  /// Whether this budget has a limit. A step sorts its items nearest
  /// first only then, since a step with no limit works through all of
  /// them in the tick.
  pub fn is_limited(&self) -> bool {
    self.limit.is_some()
  }

  /// Starts a step: its first item is allowed whatever time was used. A
  /// new budget is at the start of a step already.
  pub fn begin_step(&mut self) {
    self.started = false;
  }

  /// Whether the current step may start another item.
  ///
  /// The caller asks once before each item and starts the item when the
  /// answer is true, since the first true answer of a step is the one
  /// item that the step is always given.
  pub fn allows(&mut self) -> bool {
    let Some(limit) = self.limit else {
      return true;
    };
    if !self.started {
      self.started = true;
      return true;
    }
    (self.clock)() < limit
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::cell::Cell;
  use std::rc::Rc;

  /// A duration of `n` milliseconds.
  fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
  }

  /// A budget of `limit`, and the handle that sets the time it has used.
  fn budget_of(limit: Duration) -> (ChunkBudget, Rc<Cell<Duration>>) {
    let used = Rc::new(Cell::new(Duration::ZERO));
    let read = Rc::clone(&used);
    let clock = Box::new(move || read.get());
    (ChunkBudget::with_clock(limit, clock), used)
  }

  #[test]
  fn no_limit_always_allows() {
    let mut budget = ChunkBudget::unlimited();
    assert!(!budget.is_limited());
    for _ in 0..3 {
      budget.begin_step();
      for _ in 0..100 {
        assert!(budget.allows());
      }
    }
  }

  #[test]
  fn a_spent_limit_still_allows_the_first_item_of_every_step() {
    let (mut budget, used) = budget_of(ms(4));
    assert!(budget.is_limited());
    used.set(ms(60));
    for step in 0..4 {
      budget.begin_step();
      assert!(budget.allows(), "the first item of step {step}");
      assert!(!budget.allows(), "the second item of step {step}");
      assert!(!budget.allows(), "the third item of step {step}");
    }
  }

  #[test]
  fn a_limit_stops_a_step_once_the_time_has_passed() {
    let (mut budget, used) = budget_of(ms(4));
    budget.begin_step();
    assert!(budget.allows(), "the first item");
    used.set(ms(1));
    assert!(budget.allows(), "1 ms is under the limit");
    used.set(Duration::from_micros(3_999));
    assert!(budget.allows(), "3.999 ms is under the limit");
    used.set(ms(4));
    assert!(!budget.allows(), "the limit itself is not under the limit");
    used.set(ms(9));
    assert!(!budget.allows(), "9 ms is over the limit");
  }

  #[test]
  fn begin_step_renews_the_first_item() {
    let (mut budget, used) = budget_of(ms(4));
    budget.begin_step();
    assert!(budget.allows());
    used.set(ms(5));
    assert!(!budget.allows(), "the step is over");
    budget.begin_step();
    assert!(budget.allows(), "the next step gets its first item");
    assert!(!budget.allows(), "and no second one");
  }

  #[test]
  fn a_new_budget_is_at_the_start_of_a_step() {
    let (mut budget, used) = budget_of(ms(4));
    used.set(ms(5));
    assert!(budget.allows(), "the first item, with no begin_step");
    assert!(!budget.allows());
  }

  #[test]
  fn the_time_used_carries_over_from_one_step_to_the_next() {
    let (mut budget, used) = budget_of(ms(4));
    budget.begin_step();
    assert!(budget.allows());
    used.set(ms(3));
    assert!(budget.allows(), "3 ms is under the limit");
    budget.begin_step();
    assert!(budget.allows(), "the first item of the second step");
    assert!(budget.allows(), "3 ms is still under the limit");
    used.set(ms(4));
    assert!(!budget.allows(), "the first step's time counts here too");
  }

  #[test]
  fn a_wall_clock_limit_of_zero_is_always_spent() {
    // No time is under a limit of zero, so the answers do not depend on
    // how fast the test runs.
    let mut budget = ChunkBudget::timed(Duration::ZERO);
    for _ in 0..3 {
      budget.begin_step();
      assert!(budget.allows(), "the first item");
      assert!(!budget.allows(), "nothing after it");
    }
  }
}
