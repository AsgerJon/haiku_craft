//! FramePacer: when the next frame of the window is due (R586).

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

/// The plan of the frames.
///
/// The next frame is planned from the moment that the last one was planned
/// for, not from the one it began at or ended at. A wait that ends a little
/// late, or a frame that took longer, so does not push back every frame
/// after it, and the frames keep an even pace.
#[derive(Clone, Copy, Debug)]
pub struct FramePacer {
  /// The moment that the last frame was planned for.
  planned: Instant,
  /// The moment that the next frame is due.
  next: Instant,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FramePacer {
  /// A plan whose first frame is due at `now`.
  pub fn new(now: Instant) -> FramePacer {
    FramePacer {
      planned: now,
      next: now,
    }
  }

  /// The moment that the next frame is due.
  pub fn next_due(&self) -> Instant {
    self.next
  }

  /// Whether a frame is due at `now`.
  pub fn is_due(&self, now: Instant) -> bool {
    now >= self.next
  }

  /// Begins the frame that is due, at `now`. Until `shown` plans the next
  /// one, that is due `idle` later: a frame that cannot be shown, as in a
  /// minimised window, waits for no screen, and without this wait the app
  /// would draw such frames as fast as it can.
  pub fn begin(&mut self, now: Instant, idle: Duration) {
    self.planned = self.next;
    self.next = now + idle;
  }

  /// Plans the next frame once a frame was shown, at `now`: `interval`
  /// after the moment the frame was planned for. A plan that has fallen
  /// more than an interval behind starts again at `now`, so that the lost
  /// frames are not made up for.
  pub fn shown(&mut self, now: Instant, interval: Duration) {
    let next = self.planned + interval;
    self.next = if next + interval < now { now } else { next };
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The time of a frame at 100 a second.
  const INTERVAL: Duration = Duration::from_millis(10);

  /// The wait after a frame that was not shown.
  const IDLE: Duration = Duration::from_millis(16);

  #[test]
  fn r586_late_wakes_and_long_frames_do_not_push_the_plan_back() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut pacer = FramePacer::new(start);
    // Each frame begins (1, 2, 0) milliseconds late and takes a while.
    for (begins, ends, due) in [(1, 5, 10), (12, 19, 20), (20, 21, 30)] {
      assert!(pacer.is_due(at(begins)));
      pacer.begin(at(begins), IDLE);
      pacer.shown(at(ends), INTERVAL);
      assert_eq!(pacer.next_due(), at(due));
      assert!(!pacer.is_due(at(due - 1)));
    }
    // A frame that ends after the next one was due is followed at once,
    // and the one after it is on the old plan again.
    pacer.begin(at(30), IDLE);
    pacer.shown(at(47), INTERVAL);
    assert!(pacer.is_due(at(47)));
    pacer.begin(at(47), IDLE);
    pacer.shown(at(49), INTERVAL);
    assert_eq!(pacer.next_due(), at(50));
  }

  #[test]
  fn r586_a_plan_far_behind_starts_again_and_makes_up_for_nothing() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut pacer = FramePacer::new(start);
    pacer.begin(at(0), IDLE);
    pacer.shown(at(500), INTERVAL);
    assert_eq!(pacer.next_due(), at(500));
    pacer.begin(at(500), IDLE);
    pacer.shown(at(503), INTERVAL);
    assert_eq!(pacer.next_due(), at(510));
  }

  #[test]
  fn r586_a_frame_that_is_not_shown_waits_and_does_not_spin() {
    let start = Instant::now();
    let mut pacer = FramePacer::new(start);
    pacer.begin(start, IDLE);
    assert_eq!(pacer.next_due(), start + IDLE);
  }

  #[test]
  fn r586_without_an_interval_the_next_frame_is_due_at_once() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut pacer = FramePacer::new(start);
    pacer.begin(at(0), IDLE);
    pacer.shown(at(16), Duration::ZERO);
    assert_eq!(pacer.next_due(), at(16));
  }
}
