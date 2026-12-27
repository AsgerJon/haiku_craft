//! Interval: the timings and counts of one span between two summaries
//! (stage 10a).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

use crate::perf_counter::{Counter, COUNTER_COUNT};
use crate::perf_phase::{Phase, PHASE_COUNT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The timings and counts of one span, as `PerfCounters::take_interval`
/// returns them (stage 10a).
///
/// The totals, the longest times, and the counts are kept per `Phase`,
/// and the counters per `Counter`. The frame gaps are the wall times
/// between frames, which give the frame rates of the span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interval {
  /// The total time of each phase, by `Phase::index`.
  totals: [Duration; PHASE_COUNT],
  /// The longest single time of each phase, by `Phase::index`.
  longest: [Duration; PHASE_COUNT],
  /// The number of times each phase was recorded, by `Phase::index`.
  counts: [u64; PHASE_COUNT],
  /// The value of each counter, by `Counter::index`.
  counters: [u64; COUNTER_COUNT],
  /// The sum of the wall times between frames.
  gap_total: Duration,
  /// The longest wall time between two frames.
  gap_max: Duration,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for Interval {
  /// The empty span. It is written out, since the standard library gives an
  /// array of more than 32 entries no default (R577).
  fn default() -> Interval {
    Interval {
      totals: [Duration::ZERO; PHASE_COUNT],
      longest: [Duration::ZERO; PHASE_COUNT],
      counts: [0; PHASE_COUNT],
      counters: [0; COUNTER_COUNT],
      gap_total: Duration::ZERO,
      gap_max: Duration::ZERO,
    }
  }
}

impl Interval {
  /// The total time recorded for `phase`.
  pub fn total(&self, phase: Phase) -> Duration {
    self.totals[phase.index()]
  }

  /// The longest single time recorded for `phase`.
  pub fn longest(&self, phase: Phase) -> Duration {
    self.longest[phase.index()]
  }

  /// The number of times `phase` was recorded.
  pub fn count(&self, phase: Phase) -> u64 {
    self.counts[phase.index()]
  }

  /// The value of `counter` over the span.
  pub fn counter(&self, counter: Counter) -> u64 {
    self.counters[counter.index()]
  }

  /// The sum of the wall times between the frames of the span.
  pub fn frame_gap_total(&self) -> Duration {
    self.gap_total
  }

  /// The longest wall time between two frames of the span.
  pub fn frame_gap_max(&self) -> Duration {
    self.gap_max
  }

  /// Adds the span `other` to this one: totals, counts, and counters add,
  /// and the longest times keep the larger value.
  pub fn absorb(&mut self, other: &Interval) {
    let pairs = self.totals.iter_mut().zip(other.totals.iter());
    for (mine, theirs) in pairs {
      *mine += *theirs;
    }
    let pairs = self.longest.iter_mut().zip(other.longest.iter());
    for (mine, theirs) in pairs {
      *mine = (*mine).max(*theirs);
    }
    let pairs = self.counts.iter_mut().zip(other.counts.iter());
    for (mine, theirs) in pairs {
      *mine += *theirs;
    }
    let pairs = self.counters.iter_mut().zip(other.counters.iter());
    for (mine, theirs) in pairs {
      *mine += *theirs;
    }
    self.gap_total += other.gap_total;
    self.gap_max = self.gap_max.max(other.gap_max);
  }

  /// Adds one recorded time of `phase`.
  pub(crate) fn add_phase(&mut self, phase: Phase, elapsed: Duration) {
    let i = phase.index();
    self.totals[i] += elapsed;
    self.longest[i] = self.longest[i].max(elapsed);
    self.counts[i] += 1;
  }

  /// Adds `n` to `counter`.
  pub(crate) fn add_counter(&mut self, counter: Counter, n: u64) {
    self.counters[counter.index()] += n;
  }

  /// Adds the wall time between two frames.
  pub(crate) fn note_gap(&mut self, gap: Duration) {
    self.gap_total += gap;
    self.gap_max = self.gap_max.max(gap);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn absorb_adds_totals_and_counters_and_keeps_the_longest() {
    let mut a = Interval::default();
    a.add_phase(Phase::Spawner, Duration::from_millis(2));
    a.add_counter(Counter::MobsSpawned, 1);
    let mut b = Interval::default();
    b.add_phase(Phase::Spawner, Duration::from_millis(5));
    b.add_counter(Counter::MobsSpawned, 2);
    a.absorb(&b);
    assert_eq!(a.total(Phase::Spawner), Duration::from_millis(7));
    assert_eq!(a.longest(Phase::Spawner), Duration::from_millis(5));
    assert_eq!(a.count(Phase::Spawner), 2);
    assert_eq!(a.counter(Counter::MobsSpawned), 3);
  }

  #[test]
  fn frame_gaps_sum_and_keep_the_longest() {
    let mut a = Interval::default();
    a.note_gap(Duration::from_millis(16));
    a.note_gap(Duration::from_millis(40));
    assert_eq!(a.frame_gap_total(), Duration::from_millis(56));
    assert_eq!(a.frame_gap_max(), Duration::from_millis(40));
  }
}
