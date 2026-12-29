//! FrameClock: the moment of the world that each frame shows, at the pace
//! at which the screen shows the frames (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::{Duration, Instant};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The longest time from one frame to the next that the clock follows
/// evenly. After a longer one, as when a world is saved, it goes on from
/// the start of the frame, and keeps what it knows of the pace. APPROX:
/// our own value, two ticks.
const LONGEST_STEP: Duration = Duration::from_millis(100);

/// The share of what a frame came too early or too late that its moment
/// takes over, while the screen keeps the pace. APPROX: our own value. The
/// clock is with the frames again after about ten of them.
const STEP_SHARE: f64 = 0.1;

/// The share of a frame in the mean time between two frames, which says
/// whether the screen keeps the pace. APPROX: our own value, half a second
/// at 60 frames a second.
const MEAN_SHARE: f64 = 1.0 / 32.0;

/// By how much of a period the mean time between two frames passes the
/// period when the frames begin to miss their refresh, and how much more
/// it is when the screen no longer keeps the pace at all. APPROX: our own
/// values, from a calculation of the loop with ticks of 15 ms.
const MISSED: (f64, f64) = (0.03, 0.12);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clock that the ticks and the view of the frames follow.
///
/// With VSync a finished frame waits in a queue and is shown for a whole
/// refresh, so the frames are shown evenly although they begin unevenly:
/// one with a tick of 15 ms in it is followed by one that begins later.
/// A frame that shows the world as it is when the frame begins, or when
/// its ticks have run (R582), shows a moment that the screen does not show
/// evenly, and what the player flies past shakes. This clock goes on by an
/// even step and only drifts toward the starts of the frames.
///
/// When the frames take longer than the screen gives them, nothing waits
/// in the queue, and each frame is shown as soon as it is done. The moment
/// after the ticks is the right one then, as it is without VSync. The
/// clock goes over from one to the other as the mean time between two
/// frames passes the period.
#[derive(Clone, Copy, Debug)]
pub struct FrameClock {
  /// When the last frame began, or None before the first one.
  began: Option<Instant>,
  /// The moment of the last frame.
  moment: Instant,
  /// The even step from frame to frame and the mean time between two
  /// frames, in seconds, or None while there is no pace to follow.
  steps: Option<(f64, f64)>,
  /// How much the frames are late: 0 while the screen keeps the pace, and
  /// 1 when each frame is shown as soon as it is done.
  late: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FrameClock {
  /// A clock at `now` that has seen no frame.
  pub fn new(now: Instant) -> FrameClock {
    FrameClock {
      began: None,
      moment: now,
      steps: None,
      late: 1.0,
    }
  }

  /// The moment that the ticks of the frame that begins at `start` run up
  /// to. `period` is the time that the screen shows each frame for, or
  /// None when the screen does not keep the pace (`FramePace::period`).
  pub fn begin(
    &mut self,
    start: Instant,
    period: Option<Duration>,
  ) -> Instant {
    let since = self
      .began
      .map(|last| start.saturating_duration_since(last))
      .filter(|since| *since <= LONGEST_STEP);
    self.began = Some(start);
    let Some(period) = period else {
      self.moment = start;
      self.steps = None;
      self.late = 1.0;
      return start;
    };
    let Some(since) = since else {
      // One long frame does not tell the pace. Frames that missed their
      // refresh before a save miss it after the save too.
      self.moment = start;
      if self.steps.is_none() {
        self.late = 0.0;
      }
      return start;
    };
    let (since, period) = (since.as_secs_f64(), period.as_secs_f64());
    let (step, mean) = self.steps.unwrap_or((period, period));
    // A slow frame says little about the pace, so it counts for two at
    // most.
    let mean = mean + (since.min(2.0 * period) - mean) * MEAN_SHARE;
    let step = step + (since - step) * STEP_SHARE;
    self.steps = Some((step, mean));
    let (first, span) = MISSED;
    self.late = ((mean / period - 1.0 - first) / span).clamp(0.0, 1.0);
    let share = STEP_SHARE + (1.0 - STEP_SHARE) * self.late;
    let even = self.moment + Duration::from_secs_f64(step);
    let moment = if start >= even {
      even + (start - even).mul_f64(share)
    } else {
      even - (even - start).mul_f64(share)
    };
    // The world never goes back.
    self.moment = moment.max(self.moment);
    self.moment
  }

  /// The moment that the view of the frame shows, when its ticks have run
  /// at `now`: that of the ticks while the screen keeps the pace, and as
  /// much later as the ticks took when it does not (R582).
  pub fn shown_at(&self, now: Instant) -> Instant {
    let ran = self
      .began
      .map_or(Duration::ZERO, |began| now.saturating_duration_since(began));
    self.moment + ran.mul_f64(self.late)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The period of a screen of 50 refreshes a second.
  const PERIOD: Duration = Duration::from_millis(20);

  /// The steps between the moments that the frames show which begin at
  /// `starts` and take `ran` milliseconds for their ticks, in milliseconds.
  fn shown_steps(
    frames: &[(u64, u64)],
    period: Option<Duration>,
  ) -> Vec<f64> {
    let zero = Instant::now();
    let at = |ms: u64| zero + Duration::from_millis(ms);
    let mut clock = FrameClock::new(zero);
    let shown: Vec<Instant> = frames
      .iter()
      .map(|&(start, ran)| {
        clock.begin(at(start), period);
        clock.shown_at(at(start + ran))
      })
      .collect();
    shown
      .windows(2)
      .map(|pair| (pair[1] - pair[0]).as_secs_f64() * 1000.0)
      .collect()
  }

  #[test]
  fn r586_frames_that_begin_unevenly_show_an_even_course() {
    // Every other frame has ticks of 15 ms and makes the next one begin
    // 6 ms late. The screen shows each of them for 20 ms.
    let frames: Vec<(u64, u64)> = (0..200)
      .map(|i| if i % 2 == 0 { (20 * i, 15) } else { (20 * i + 6, 0) })
      .collect();
    let steps = shown_steps(&frames, Some(PERIOD));
    for step in &steps[20..] {
      assert!((step - 20.0).abs() < 1.5, "a step of {step} ms");
    }
    // By the starts of the frames the steps are 26 and 14 ms, and by the
    // ends of the ticks 11 and 29.
    let as_before = shown_steps(&frames, None);
    assert!(as_before.iter().any(|step| (step - 11.0).abs() < 1e-3));
    assert!(as_before.iter().any(|step| (step - 29.0).abs() < 1e-3));
  }

  #[test]
  fn r586_the_clock_keeps_the_time_of_the_wall() {
    let zero = Instant::now();
    let mut clock = FrameClock::new(zero);
    let mut start = zero;
    for frame in 0..1_000_u32 {
      start += Duration::from_millis(if frame % 3 == 0 { 26 } else { 17 });
      let moment = clock.begin(start, Some(PERIOD));
      let off = start.max(moment) - start.min(moment);
      assert!(off < Duration::from_millis(12), "frame {frame}: {off:?}");
    }
  }

  #[test]
  fn r586_frames_that_miss_their_refresh_show_the_end_of_their_ticks() {
    // Frames of 30 ms on a screen of 20: nothing waits to be shown.
    let zero = Instant::now();
    let at = |ms: u64| zero + Duration::from_millis(ms);
    let mut clock = FrameClock::new(zero);
    for frame in 0..100 {
      clock.begin(at(30 * frame), Some(PERIOD));
    }
    let last = at(30 * 99);
    let after = last + Duration::from_millis(15);
    assert_eq!(clock.shown_at(last), last);
    assert_eq!(clock.shown_at(after), after);
  }

  #[test]
  fn r586_the_clock_goes_on_from_the_start_after_a_long_frame() {
    let zero = Instant::now();
    let at = |ms: u64| zero + Duration::from_millis(ms);
    let mut clock = FrameClock::new(zero);
    assert_eq!(clock.begin(at(5), Some(PERIOD)), at(5));
    clock.begin(at(25), Some(PERIOD));
    assert_eq!(clock.begin(at(1_000), Some(PERIOD)), at(1_000));
    assert_eq!(clock.shown_at(at(1_015)), at(1_000), "the screen paces");
    assert_eq!(clock.begin(at(1_010), None), at(1_010));
    assert_eq!(clock.shown_at(at(1_025)), at(1_025), "nothing does");
  }

  #[test]
  fn r586_a_long_frame_does_not_make_slow_frames_look_even() {
    // Frames of 30 ms on a screen of 20, and then a save of 200 ms.
    let zero = Instant::now();
    let at = |ms: u64| zero + Duration::from_millis(ms);
    let mut clock = FrameClock::new(zero);
    for frame in 0..100 {
      clock.begin(at(30 * frame), Some(PERIOD));
    }
    let mut start = 30 * 99 + 200;
    for _ in 0..10 {
      clock.begin(at(start), Some(PERIOD));
      let after = at(start + 15);
      assert_eq!(clock.shown_at(after), after, "at {start} ms");
      start += 30;
    }
  }
}
