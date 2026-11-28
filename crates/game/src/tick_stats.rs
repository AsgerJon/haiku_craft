//! TickStats: tick timing (Spec 11.2.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The weight of the old average in the smoothed tick time (L5079).
pub const TICK_SMOOTHING: f64 = 0.8;

/// Ticks of lag that make the game overloaded (L5078).
pub const OVERLOAD_LAG_TICKS: u32 = 20;

/// Ticks between two overload warnings while lag lasts (L5078).
pub const OVERLOAD_WARNING_TICKS: u64 = 100;

/// Ticks in one statistics span (L5079).
pub const STATS_SPAN_TICKS: u64 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Timing of the simulation ticks (Spec 11.2.2).
///
/// `record` takes the wall time of one tick in milliseconds. The
/// average is smoothed with `TICK_SMOOTHING`, and the mean of each full
/// span of `STATS_SPAN_TICKS` ticks is kept. Lag counts the ticks the
/// frame loop dropped in a row (architecture section 6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickStats {
  /// The smoothed average tick time, milliseconds.
  average_ms: f64,
  /// The wall time of the last tick, milliseconds.
  last_ms: f64,
  /// Ticks recorded since the session began.
  ticks: u64,
  /// Ticks recorded in the span that is still open.
  span_ticks: u64,
  /// Milliseconds recorded in the span that is still open.
  span_total_ms: f64,
  /// The mean tick time of the last full span, milliseconds.
  span_mean_ms: f64,
  /// Dropped ticks since the last frame that dropped none.
  lag: u32,
  /// The tick count at the last overload warning, if any.
  last_warning: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TickStats {
  /// Empty statistics with no lag.
  pub fn new() -> TickStats {
    TickStats {
      average_ms: 0.0,
      last_ms: 0.0,
      ticks: 0,
      span_ticks: 0,
      span_total_ms: 0.0,
      span_mean_ms: 0.0,
      lag: 0,
      last_warning: None,
    }
  }

  /// Records the wall time of one tick.
  ///
  /// # Panics
  ///
  /// When `ms` is negative or not finite.
  pub fn record(&mut self, ms: f64) {
    assert!(
      ms.is_finite() && ms >= 0.0,
      "a tick takes a finite, non-negative time, got {ms}"
    );
    self.average_ms = if self.ticks == 0 {
      ms
    } else {
      self.average_ms * TICK_SMOOTHING + ms * (1.0 - TICK_SMOOTHING)
    };
    self.last_ms = ms;
    self.ticks += 1;
    self.span_ticks += 1;
    self.span_total_ms += ms;
    if self.span_ticks == STATS_SPAN_TICKS {
      self.span_mean_ms = self.span_total_ms / STATS_SPAN_TICKS as f64;
      self.span_ticks = 0;
      self.span_total_ms = 0.0;
    }
  }

  /// Notes how many ticks one frame dropped.
  ///
  /// Zero clears the lag; any other count adds to it.
  pub fn note_frame(&mut self, dropped: u32) {
    if dropped == 0 {
      self.lag = 0;
    } else {
      self.lag = self.lag.saturating_add(dropped);
    }
  }

  /// Dropped ticks since the last frame that dropped none.
  pub fn lag(&self) -> u32 {
    self.lag
  }

  /// Whether the lag has reached the overload threshold (L5078).
  pub fn overloaded(&self) -> bool {
    self.lag >= OVERLOAD_LAG_TICKS
  }

  /// Whether an overload warning is due now.
  ///
  /// Returns true at most once per `OVERLOAD_WARNING_TICKS` ticks while
  /// the game is overloaded, and records that it did.
  pub fn take_warning(&mut self) -> bool {
    if !self.overloaded() {
      return false;
    }
    let due = match self.last_warning {
      None => true,
      Some(at) => self.ticks - at >= OVERLOAD_WARNING_TICKS,
    };
    if due {
      self.last_warning = Some(self.ticks);
    }
    due
  }

  /// The smoothed average tick time, milliseconds.
  pub fn average_ms(&self) -> f64 {
    self.average_ms
  }

  /// The wall time of the last tick, milliseconds.
  pub fn last_ms(&self) -> f64 {
    self.last_ms
  }

  /// The mean tick time of the last full span, milliseconds.
  pub fn span_mean_ms(&self) -> f64 {
    self.span_mean_ms
  }

  /// Ticks recorded since the session began.
  pub fn ticks(&self) -> u64 {
    self.ticks
  }
}

impl Default for TickStats {
  fn default() -> TickStats {
    TickStats::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn first_sample_sets_the_average() {
    let mut s = TickStats::new();
    s.record(10.0);
    assert_eq!(s.average_ms(), 10.0);
    assert_eq!(s.last_ms(), 10.0);
    assert_eq!(s.ticks(), 1);
  }

  #[test]
  fn average_keeps_eight_tenths_of_the_old_value() {
    let mut s = TickStats::new();
    s.record(10.0);
    s.record(20.0);
    assert!((s.average_ms() - 12.0).abs() < 1e-9);
  }

  #[test]
  fn full_span_reports_its_mean() {
    let mut s = TickStats::new();
    for _ in 0..STATS_SPAN_TICKS {
      s.record(4.0);
    }
    assert!((s.span_mean_ms() - 4.0).abs() < 1e-9);
  }

  #[test]
  fn lag_reaches_overload_and_clears() {
    let mut s = TickStats::new();
    s.note_frame(OVERLOAD_LAG_TICKS - 1);
    assert!(!s.overloaded());
    s.note_frame(1);
    assert!(s.overloaded());
    s.note_frame(0);
    assert_eq!(s.lag(), 0);
    assert!(!s.overloaded());
  }

  #[test]
  fn warning_repeats_after_a_hundred_ticks() {
    let mut s = TickStats::new();
    s.note_frame(OVERLOAD_LAG_TICKS);
    assert!(s.take_warning());
    assert!(!s.take_warning());
    for _ in 0..OVERLOAD_WARNING_TICKS {
      s.record(1.0);
    }
    assert!(s.take_warning());
  }

  #[test]
  fn no_warning_without_overload() {
    let mut s = TickStats::new();
    assert!(!s.take_warning());
  }
}
