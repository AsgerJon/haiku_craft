//! FramePace: how fast the frames of the window follow one another, from
//! the options and the screen (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// One second, which a frame rate divides.
const SECOND: Duration = Duration::from_secs(1);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pace of the frames (L5769, L5770).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePace {
  /// The time from the start of a frame to that of the next one that the
  /// app waits for by itself. Zero when it waits for nothing, or when the
  /// screen does the waiting.
  pub interval: Duration,
  /// The time that the screen shows each frame for, or None when the
  /// screen does not keep the pace: without VSync, or when the window
  /// system does not tell the refresh of the screen. None too when the app
  /// waits for more than one refresh by itself (`interval`). Nothing waits
  /// in the queue of the surface then, and each frame is shown at the
  /// first refresh after it is done, as without VSync.
  pub period: Option<Duration>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FramePace {
  /// The pace for VSync on or off, at most `limit` frames a second, and a
  /// screen that is drawn anew every `refresh`.
  ///
  /// APPROX: the documents give the two options and not how they work
  /// together. With VSync a frame can only be shown for whole refreshes,
  /// so a limit that is no part of the refresh rate would show some frames
  /// for longer than others, and the picture would shake: 120 frames a
  /// second on a screen of 144 show every fifth frame twice as long. So
  /// the limit is brought to the nearest whole number of refreshes. That
  /// may pass the limit: 144 frames for a limit of 120, 72 for one of 60.
  /// The app does not wait at all when a frame is shown for one refresh,
  /// since the surface does.
  pub fn of(
    vsync: bool,
    limit: Option<u32>,
    refresh: Option<Duration>,
  ) -> FramePace {
    let least = limit.map_or(Duration::ZERO, |rate| SECOND / rate);
    let Some(refresh) = refresh.filter(|_| vsync) else {
      return FramePace {
        interval: least,
        period: None,
      };
    };
    let refreshes = least.as_secs_f64() / refresh.as_secs_f64();
    let shown = (refreshes.round() as u32).max(1);
    if shown == 1 {
      return FramePace {
        interval: Duration::ZERO,
        period: Some(refresh),
      };
    }
    FramePace {
      interval: refresh * shown,
      period: None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The time between two refreshes of a screen of `rate` a second.
  fn refresh(rate: u32) -> Option<Duration> {
    Some(SECOND / rate)
  }

  #[test]
  fn r586_without_vsync_the_limit_alone_sets_the_pace() {
    let pace = FramePace::of(false, Some(100), refresh(60));
    assert_eq!(pace.interval, Duration::from_millis(10));
    assert_eq!(pace.period, None);
    let free = FramePace::of(false, None, refresh(60));
    assert_eq!(free.interval, Duration::ZERO, "260 is Unlimited");
  }

  #[test]
  fn r586_with_vsync_a_limit_above_the_screen_waits_for_nothing_more() {
    for (limit, rate) in
      [(Some(120), 60), (Some(120), 144), (None, 60), (Some(60), 60)]
    {
      let pace = FramePace::of(true, limit, refresh(rate));
      assert_eq!(pace.interval, Duration::ZERO, "{limit:?} at {rate}");
      assert_eq!(pace.period, refresh(rate));
    }
  }

  #[test]
  fn r586_with_vsync_a_lower_limit_is_a_whole_number_of_refreshes() {
    for (limit, rate, shown) in
      [(30, 60, 2), (60, 144, 2), (120, 240, 2), (10, 60, 6), (50, 60, 1)]
    {
      let pace = FramePace::of(true, Some(limit), refresh(rate));
      if shown == 1 {
        assert_eq!(pace.interval, Duration::ZERO, "the surface waits");
        assert_eq!(pace.period, refresh(rate), "{limit} at {rate}");
      } else {
        let interval = (SECOND / rate) * shown;
        assert_eq!(pace.interval, interval, "{limit} at {rate}");
        assert_eq!(pace.period, None, "nothing waits in the queue");
      }
    }
  }

  #[test]
  fn r586_a_screen_that_tells_no_refresh_leaves_the_limit() {
    let pace = FramePace::of(true, Some(50), None);
    assert_eq!(pace.interval, Duration::from_millis(20));
    assert_eq!(pace.period, None);
  }
}
