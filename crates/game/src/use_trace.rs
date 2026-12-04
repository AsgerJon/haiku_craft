//! UseTrace: when a `USE` line is due, and how the use button stood at
//! it (stage 13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::{Duration, Instant};

use crate::use_edge::UseEdge;
use crate::use_sample::UseSample;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two `USE` lines while the use button stays held.
///
/// APPROX: the game spec gives no logging period. Stage 13 asks for one
/// line every 20 ticks while held, which is one second at 20 ticks a
/// second.
const USE_PERIOD_TICKS: u32 = 20;

/// The shortest wall time between two `USE` lines.
///
/// APPROX: the game spec gives no logging rate. Stage 13 caps the `USE`
/// lines at 10 a second, so a change that comes sooner waits for this
/// gap to pass.
const USE_MIN_GAP: Duration = Duration::from_millis(100);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state that decides when the `USE` lines are written (stage 13).
///
/// It keeps the sample of the last line, the wall time of that line, and
/// the ticks since it. A line is due when a value of the sample changed,
/// or when the button is still held after `USE_PERIOD_TICKS` ticks. A
/// due line that falls inside `USE_MIN_GAP` waits, and the sample stays
/// as it was, so the change is still due on the next tick.
#[derive(Debug, Default)]
pub struct UseTrace {
  /// The sample of the last line written.
  last: Option<UseSample>,
  /// The wall time of the last line written.
  last_line: Option<Instant>,
  /// The ticks observed since the last line written.
  quiet_ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UseTrace {
  /// A trace that has written no line yet.
  pub fn new() -> UseTrace {
    UseTrace::default()
  }

  /// Observes the sample of one tick at `now`. Returns the edge of the
  /// line that is due, or `None` when no line is due on this tick.
  ///
  /// The caller writes the line for the sample it passed in, and the
  /// trace keeps that sample as the last line.
  pub fn observe(
    &mut self,
    sample: &UseSample,
    now: Instant,
  ) -> Option<UseEdge> {
    self.quiet_ticks = self.quiet_ticks.saturating_add(1);
    let changed = match self.last.as_ref() {
      Some(last) => !last.same_state(sample),
      None => true,
    };
    let periodic = sample.held_use && self.quiet_ticks >= USE_PERIOD_TICKS;
    if !changed && !periodic {
      return None;
    }
    let spaced = match self.last_line {
      Some(at) => now.saturating_duration_since(at) >= USE_MIN_GAP,
      None => true,
    };
    if !spaced {
      return None;
    }
    let edge = self.edge_for(sample);
    self.last = Some(*sample);
    self.last_line = Some(now);
    self.quiet_ticks = 0;
    Some(edge)
  }

  /// The edge of `sample` against the last line: a press when the button
  /// went down, a release when it came up, and a hold otherwise.
  fn edge_for(&self, sample: &UseSample) -> UseEdge {
    let was_held = self.last.is_some_and(|last| last.held_use);
    match (was_held, sample.held_use) {
      (false, true) => UseEdge::Press,
      (true, false) => UseEdge::Release,
      _ => UseEdge::Hold,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::ItemUse;

  /// A sample of the use button at `held` and `pressed`, with an item use
  /// of `using_ticks` ticks when it is not zero.
  fn sample(held: bool, pressed: bool, using_ticks: u32) -> UseSample {
    UseSample {
      held_use: held,
      pressed_use: pressed,
      open_screens: 0,
      using: (using_ticks > 0).then_some(ItemUse::Eat),
      using_ticks,
      hand: "bread",
      food_level: 19,
      eat_able: true,
      eat_ticks: 32,
    }
  }

  /// The wall time `ms` milliseconds after `start`.
  fn at(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
  }

  #[test]
  fn the_first_tick_writes_a_line() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    let edge = trace.observe(&sample(false, false, 0), start);
    assert_eq!(edge, Some(UseEdge::Hold));
  }

  #[test]
  fn an_idle_button_with_no_change_writes_nothing() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    trace.observe(&sample(false, false, 0), start);
    for tick in 1..=60 {
      let now = at(start, tick * 50);
      assert_eq!(trace.observe(&sample(false, false, 0), now), None);
    }
  }

  #[test]
  fn a_press_and_a_release_each_write_their_edge() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    trace.observe(&sample(false, false, 0), start);
    let press = trace.observe(&sample(true, true, 0), at(start, 200));
    assert_eq!(press, Some(UseEdge::Press));
    let release = trace.observe(&sample(false, false, 0), at(start, 400));
    assert_eq!(release, Some(UseEdge::Release));
  }

  #[test]
  fn a_held_button_writes_once_every_twenty_ticks() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    let mut written = Vec::new();
    for tick in 0..=40u64 {
      let now = at(start, tick * 50);
      let held = sample(true, tick == 0, 0);
      if trace.observe(&held, now).is_some() {
        written.push(tick);
      }
    }
    assert_eq!(written, vec![0, 20, 40]);
  }

  #[test]
  fn a_change_inside_the_gap_waits_for_it_to_pass() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    trace.observe(&sample(true, true, 0), start);
    let released = sample(false, false, 0);
    assert_eq!(trace.observe(&released, at(start, 50)), None);
    let later = trace.observe(&released, at(start, 100));
    assert_eq!(later, Some(UseEdge::Release));
  }

  #[test]
  fn the_ticks_of_an_item_use_alone_write_nothing() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    trace.observe(&sample(true, true, 1), start);
    for tick in 1..=10u64 {
      let now = at(start, 100 * tick);
      let meal = sample(true, false, tick as u32 + 1);
      assert_eq!(trace.observe(&meal, now), None, "tick {tick}");
    }
  }

  #[test]
  fn the_gap_is_never_shorter_than_one_tenth_of_a_second() {
    let start = Instant::now();
    let mut trace = UseTrace::new();
    trace.observe(&sample(false, false, 0), start);
    let mut written = Vec::new();
    for ms in (0..=1000u64).step_by(10) {
      let flip = sample(ms % 20 == 0, ms % 20 == 0, 0);
      if trace.observe(&flip, at(start, ms)).is_some() {
        written.push(ms);
      }
    }
    for pair in written.windows(2) {
      assert!(pair[1] - pair[0] >= 100, "{pair:?}");
    }
  }
}
