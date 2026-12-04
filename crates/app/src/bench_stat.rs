//! BenchStat: the mean, least, and greatest of a series of durations.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The milliseconds in one second.
const MILLIS_PER_SECOND: f64 = 1000.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A running summary of the durations of one timed step (lag stage 15).
///
/// It keeps the sum, the least, the greatest, and the count, so that a
/// bench prints the mean and the range without keeping every sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BenchStat {
  /// The sum of the samples.
  total: Duration,
  /// The shortest sample, or zero when there is none.
  least: Duration,
  /// The longest sample, or zero when there is none.
  greatest: Duration,
  /// The number of samples.
  count: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BenchStat {
  /// Adds one sample.
  ///
  /// # Panics
  ///
  /// When the count would pass `u32::MAX`.
  pub fn add(&mut self, sample: Duration) {
    self.least = if self.count == 0 {
      sample
    } else {
      self.least.min(sample)
    };
    self.greatest = self.greatest.max(sample);
    self.total += sample;
    self.count = self
      .count
      .checked_add(1)
      .expect("a bench holds fewer samples than u32::MAX");
  }

  /// The mean of the samples in milliseconds, or zero with no sample.
  pub fn mean_ms(&self) -> f64 {
    if self.count == 0 {
      return 0.0;
    }
    self.total.as_secs_f64() * MILLIS_PER_SECOND / f64::from(self.count)
  }

  /// The shortest sample in milliseconds, or zero with no sample.
  pub fn least_ms(&self) -> f64 {
    self.least.as_secs_f64() * MILLIS_PER_SECOND
  }

  /// The longest sample in milliseconds, or zero with no sample.
  pub fn greatest_ms(&self) -> f64 {
    self.greatest.as_secs_f64() * MILLIS_PER_SECOND
  }

  /// One report line: `name`, then the mean, least, and greatest.
  pub fn line(&self, name: &str) -> String {
    format!(
      "  {name:<14} avg {:>8.3} ms   min {:>8.3}   max {:>8.3}",
      self.mean_ms(),
      self.least_ms(),
      self.greatest_ms()
    )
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
  fn an_empty_stat_reads_zero() {
    let stat = BenchStat::default();
    assert_eq!(stat.mean_ms(), 0.0);
    assert_eq!(stat.least_ms(), 0.0);
    assert_eq!(stat.greatest_ms(), 0.0);
  }

  #[test]
  fn the_mean_and_the_range_follow_the_samples() {
    let mut stat = BenchStat::default();
    stat.add(ms(4));
    stat.add(ms(2));
    stat.add(ms(9));
    assert!((stat.mean_ms() - 5.0).abs() < 1e-9);
    assert!((stat.least_ms() - 2.0).abs() < 1e-9);
    assert!((stat.greatest_ms() - 9.0).abs() < 1e-9);
  }

  #[test]
  fn the_line_names_the_step() {
    let mut stat = BenchStat::default();
    stat.add(ms(3));
    let line = stat.line("readback");
    assert!(line.contains("readback"), "{line}");
    assert!(line.contains("3.000"), "{line}");
  }
}
