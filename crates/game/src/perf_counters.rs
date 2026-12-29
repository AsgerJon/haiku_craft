//! PerfCounters: the timers and counters of the session and the frame
//! loop (stage 10a).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

use haiku_core::TICK_MILLIS;

use crate::perf_counter::Counter;
use crate::perf_interval::Interval;
use crate::perf_phase::{Phase, PHASE_COUNT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The time a tick may take before it is lagged: one game tick (stage
/// 10a; TICK_MILLIS, L5075). A tick of exactly this length is not lagged.
pub const SLOW_TICK: Duration = Duration::from_millis(TICK_MILLIS);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The timers and counters of one run, kept per span (stage 10a).
///
/// `record`, `add`, and `end_tick` do no I/O and do not allocate. Between
/// `begin_tick` and `end_tick`, the tick phases that are recorded form the
/// breakdown of the tick, and `end_tick` keeps that breakdown as the last
/// tick, so that a slow tick can be written with its phases. Taking the
/// interval does not reset the last tick.
#[derive(Debug)]
pub struct PerfCounters {
  /// The span since the last `take_interval`.
  interval: Interval,
  /// The tick phases recorded since `begin_tick`, by `Phase::index`.
  pending: [Duration; PHASE_COUNT],
  /// The tick phases of the last tick, by `Phase::index`.
  last_phases: [Duration; PHASE_COUNT],
  /// The whole time of the last tick.
  last_total: Duration,
  /// Whether the last tick was lagged.
  last_lagged: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PerfCounters {
  /// Empty counters, with no tick in progress.
  pub fn new() -> PerfCounters {
    PerfCounters {
      interval: Interval::default(),
      pending: [Duration::ZERO; PHASE_COUNT],
      last_phases: [Duration::ZERO; PHASE_COUNT],
      last_total: Duration::ZERO,
      last_lagged: false,
    }
  }

  /// Starts a tick: the tick phases recorded from now on belong to it.
  pub fn begin_tick(&mut self) {
    self.pending = [Duration::ZERO; PHASE_COUNT];
  }

  /// Records `elapsed` for `phase` in the span, and in the tick in
  /// progress when the phase is part of a tick.
  pub fn record(&mut self, phase: Phase, elapsed: Duration) {
    self.interval.add_phase(phase, elapsed);
    if phase.is_tick() {
      self.pending[phase.index()] += elapsed;
    }
  }

  /// The time that the tick in progress has recorded for `phase` so far.
  pub fn in_tick(&self, phase: Phase) -> Duration {
    self.pending[phase.index()]
  }

  /// Adds `n` to `counter` in the span.
  pub fn add(&mut self, counter: Counter, n: u64) {
    self.interval.add_counter(counter, n);
  }

  /// Notes the wall time since the previous frame.
  pub fn note_frame_gap(&mut self, gap: Duration) {
    self.interval.note_gap(gap);
  }

  /// Ends the tick that `begin_tick` started, whose whole time is `total`.
  ///
  /// `Other` takes the part of `total` that no recorded top-level tick
  /// phase covers, and `TickTotal` records `total`. The nested phases
  /// (`Phase::is_nested`) are inside a top-level phase, so they are not
  /// added again. A tick longer than `SLOW_TICK` is lagged and counts in
  /// `LaggedTicks`. Returns whether it was lagged.
  pub fn end_tick(&mut self, total: Duration) -> bool {
    let covered: Duration = Phase::ALL
      .iter()
      .filter(|p| p.is_tick() && !p.is_nested())
      .map(|p| self.pending[p.index()])
      .sum();
    self.record(Phase::Other, total.saturating_sub(covered));
    self.record(Phase::TickTotal, total);
    let lagged = total > SLOW_TICK;
    if lagged {
      self.add(Counter::LaggedTicks, 1);
    }
    self.last_phases = self.pending;
    self.last_total = total;
    self.last_lagged = lagged;
    self.pending = [Duration::ZERO; PHASE_COUNT];
    lagged
  }

  /// Returns the span since the last call and starts the next one. The
  /// breakdown of the last tick is kept.
  pub fn take_interval(&mut self) -> Interval {
    std::mem::take(&mut self.interval)
  }

  /// Whether the last tick was lagged.
  pub fn last_lagged(&self) -> bool {
    self.last_lagged
  }

  /// The whole time of the last tick.
  pub fn last_total(&self) -> Duration {
    self.last_total
  }

  /// The phases of the last tick in `Phase::ALL` order, the nested ones
  /// (the parts of `EntityTick` and of `ChunkLoad`) included. A phase
  /// that did not run in that tick is listed with zero.
  pub fn last_breakdown(&self) -> Vec<(Phase, Duration)> {
    Phase::ALL
      .iter()
      .copied()
      .filter(|p| p.is_tick())
      .map(|p| (p, self.last_phases[p.index()]))
      .collect()
  }
}

impl Default for PerfCounters {
  fn default() -> PerfCounters {
    PerfCounters::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A duration of `n` milliseconds.
  fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
  }

  #[test]
  fn record_accumulates_total_max_and_count() {
    let mut perf = PerfCounters::new();
    perf.record(Phase::Spawner, ms(2));
    perf.record(Phase::Spawner, ms(5));
    let interval = perf.take_interval();
    assert_eq!(interval.total(Phase::Spawner), ms(7));
    assert_eq!(interval.longest(Phase::Spawner), ms(5));
    assert_eq!(interval.count(Phase::Spawner), 2);
  }

  #[test]
  fn take_interval_returns_the_span_and_resets_it() {
    let mut perf = PerfCounters::new();
    perf.record(Phase::Spawner, ms(2));
    perf.add(Counter::Frames, 4);
    let first = perf.take_interval();
    assert_eq!(first.total(Phase::Spawner), ms(2));
    assert_eq!(first.counter(Counter::Frames), 4);
    let second = perf.take_interval();
    assert_eq!(second.count(Phase::Spawner), 0);
    assert_eq!(second.counter(Counter::Frames), 0);
  }

  #[test]
  fn a_tick_of_exactly_fifty_milliseconds_is_not_lagged() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    assert!(!perf.end_tick(ms(50)));
    assert!(!perf.last_lagged());
    assert_eq!(perf.take_interval().counter(Counter::LaggedTicks), 0);
  }

  #[test]
  fn a_tick_of_fifty_point_one_milliseconds_is_lagged() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    assert!(perf.end_tick(Duration::from_micros(50_100)));
    assert!(perf.last_lagged());
    assert_eq!(perf.take_interval().counter(Counter::LaggedTicks), 1);
  }

  #[test]
  fn the_last_tick_keeps_its_own_phases_and_other() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::EntityTick, ms(3));
    perf.record(Phase::Spawner, ms(1));
    perf.end_tick(ms(10));
    let breakdown = perf.last_breakdown();
    assert!(breakdown.contains(&(Phase::EntityTick, ms(3))));
    assert!(breakdown.contains(&(Phase::Spawner, ms(1))));
    assert!(breakdown.contains(&(Phase::Other, ms(6))));
    assert_eq!(perf.last_total(), ms(10));
    perf.begin_tick();
    perf.end_tick(ms(1));
    let next = perf.last_breakdown();
    assert!(next.contains(&(Phase::EntityTick, Duration::ZERO)));
    assert!(next.contains(&(Phase::Other, ms(1))));
  }

  #[test]
  fn taking_the_interval_keeps_the_last_tick() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::Spawner, ms(1));
    perf.end_tick(ms(2));
    perf.take_interval();
    assert!(perf.last_breakdown().contains(&(Phase::Spawner, ms(1))));
  }

  #[test]
  fn a_tick_records_its_total_and_other_once() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::EntityTick, ms(3));
    perf.end_tick(ms(4));
    let interval = perf.take_interval();
    assert_eq!(interval.count(Phase::TickTotal), 1);
    assert_eq!(interval.total(Phase::TickTotal), ms(4));
    assert_eq!(interval.count(Phase::Other), 1);
    assert_eq!(interval.total(Phase::Other), ms(1));
  }

  #[test]
  fn the_parts_of_entity_tick_do_not_reduce_other() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::EntityTick, ms(4));
    perf.record(Phase::MobTicks, ms(3));
    perf.record(Phase::ItemTicks, ms(1));
    perf.end_tick(ms(10));
    assert!(perf.last_breakdown().contains(&(Phase::MobTicks, ms(3))));
    assert!(perf.last_breakdown().contains(&(Phase::Other, ms(6))));
    let interval = perf.take_interval();
    assert_eq!(interval.total(Phase::Other), ms(6));
    assert_eq!(interval.count(Phase::MobTicks), 1);
  }

  #[test]
  fn the_steps_of_chunk_load_do_not_reduce_other() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::ChunkLoad, ms(5));
    perf.record(Phase::ChunkPoll, ms(1));
    perf.record(Phase::ChunkDecorate, ms(2));
    perf.record(Phase::ChunkFinish, ms(1));
    perf.record(Phase::ChunkRead, ms(1));
    perf.end_tick(ms(9));
    let breakdown = perf.last_breakdown();
    assert!(breakdown.contains(&(Phase::ChunkLoad, ms(5))));
    assert!(breakdown.contains(&(Phase::ChunkDecorate, ms(2))));
    assert!(breakdown.contains(&(Phase::ChunkUnload, Duration::ZERO)));
    assert!(breakdown.contains(&(Phase::Other, ms(4))));
    let interval = perf.take_interval();
    assert_eq!(interval.total(Phase::Other), ms(4));
    assert_eq!(interval.count(Phase::ChunkDecorate), 1);
  }

  #[test]
  fn r720_a_change_of_dimension_is_in_no_other_phase() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    assert_eq!(perf.in_tick(Phase::Travel), Duration::ZERO);
    perf.record(Phase::TravelLand, ms(6));
    perf.record(Phase::Travel, ms(8));
    // It happened as chunks were loaded, which took 9 with it.
    assert_eq!(perf.in_tick(Phase::Travel), ms(8));
    perf.record(Phase::ChunkLoad, ms(9) - perf.in_tick(Phase::Travel));
    perf.end_tick(ms(12));
    let breakdown = perf.last_breakdown();
    assert!(breakdown.contains(&(Phase::Travel, ms(8))));
    assert!(breakdown.contains(&(Phase::ChunkLoad, ms(1))));
    assert!(breakdown.contains(&(Phase::Other, ms(3))));
    perf.begin_tick();
    assert_eq!(perf.in_tick(Phase::Travel), Duration::ZERO);
  }

  #[test]
  fn the_render_parts_are_not_part_of_the_tick() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::RenderWorld, ms(5));
    perf.record(Phase::MeshBuild, ms(2));
    perf.end_tick(ms(3));
    assert!(perf.last_breakdown().contains(&(Phase::Other, ms(3))));
    let interval = perf.take_interval();
    assert_eq!(interval.total(Phase::RenderWorld), ms(5));
    assert_eq!(interval.count(Phase::MeshBuild), 1);
  }
}
