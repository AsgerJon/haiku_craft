//! Clock: the Overworld clock and its day timelines (Spec 1.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::moon_phase::CYCLE_DAYS;
use crate::{MoonPhase, TimeMarker};
use haiku_core::{
  BinReader, BinWriter, Codec, CodecError, Rgb, TICKS_PER_DAY,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The full sky light level (Spec 1.7.1 (L289)).
pub(crate) const FULL_SKY: f64 = 15.0;

/// The deep-night sky light level, 0.2667 of 15 (Spec 1.4.3 (L200),
/// R10: the night factor is 4/15).
pub(crate) const NIGHT_SKY: f64 = 4.0;

/// Sky light level keyframes: (tick in day, level) (Spec 1.4.3
/// (L200)); 133 of the next day closes the dawn ramp.
const SKY_LEVEL_FRAMES: [(f64, f64); 4] = [
  (133.0, FULL_SKY),
  (11_867.0, FULL_SKY),
  (13_670.0, NIGHT_SKY),
  (22_330.0, NIGHT_SKY),
];

/// Sky colour multiplier: white by day, black by night, on the sky
/// light keyframe times (Spec 1.4.3 (L201)).
const SKY_COLOR_FRAMES: [(f64, f64); 4] = [
  (133.0, 1.0),
  (11_867.0, 1.0),
  (13_670.0, 0.0),
  (22_330.0, 0.0),
];

/// Sky-light tint keyframes as a night weight from 0 (white, factor
/// 1.0) to 1 (the night tint) (Spec 1.4.3 (L204)).
const TINT_FRAMES: [(f64, f64); 4] = [
  (730.0, 0.0),
  (11_270.0, 0.0),
  (13_140.0, 1.0),
  (22_860.0, 1.0),
];

/// The daytime sky-light tint: full white (Spec 1.4.3 (L204)).
const DAY_TINT: Rgb = Rgb::from_hex(0xFF_FFFF);

/// The night sky-light tint, rgb 7a7aff (Spec 1.4.3 (L204)).
pub(crate) const NIGHT_TINT: Rgb = Rgb::from_hex(0x7A_7AFF);

/// The daytime sky-light factor (Spec 1.4.3 (L204)).
const DAY_TINT_FACTOR: f32 = 1.0;

/// The night sky-light factor (Spec 1.4.3 (L204)).
pub(crate) const NIGHT_TINT_FACTOR: f32 = 0.24;

/// Star brightness keyframes (Spec 1.4.3 (L206)); tick 92 belongs to
/// the morning fade of the previous night.
const STAR_FRAMES: [(f64, f64); 12] = [
  (92.0, 0.037),
  (627.0, 0.0),
  (11_373.0, 0.0),
  (11_732.0, 0.016),
  (11_959.0, 0.044),
  (12_399.0, 0.143),
  (12_729.0, 0.258),
  (13_228.0, 0.5),
  (22_772.0, 0.5),
  (23_032.0, 0.364),
  (23_356.0, 0.225),
  (23_758.0, 0.101),
];

/// The sun easing parameters (Spec 1.4.3 (L207)), read as the control
/// points (x1, y1, x2, y2) of a cubic Bezier applied to each half day
/// (APPROX: the spec names the numbers, not the curve).
const SUN_EASING: (f64, f64, f64, f64) = (0.362, 0.241, 0.638, 0.759);

/// Degrees the sun travels in half a day.
/// Unit helper, exempt from C7 (R85).
const HALF_TURN: f64 = 180.0;

/// Bisection steps when inverting the easing curve. Our own tunable
/// (R84): Spec 1.4.3 (L207) gives the easing numbers, not a step count.
const EASING_STEPS: u32 = 40;

/// Monsters burn from this tick on (Spec 1.4.3 (L208)).
const BURN_FROM: u64 = 23_460;

/// Monsters burn until this tick (Spec 1.4.3 (L208)).
const BURN_UNTIL: u64 = 12_542;

/// Horizon glow alpha keyframes (Spec 1.4.3 (L205)): the windows
/// 11,270 to 14,192 and 21,807 to 24,071, strongest near 71 and from
/// 11,929 to 13,252. The alpha values and the fall-off after 71 are
/// APPROX ("low opacity").
const GLOW_FRAMES: [(f64, f64); 8] = [
  (71.0, GLOW_PEAK),
  (600.0, 0.0),
  (11_270.0, 0.0),
  (11_929.0, GLOW_PEAK),
  (13_252.0, GLOW_PEAK),
  (14_192.0, 0.0),
  (21_807.0, 0.0),
  (23_400.0, 0.3),
];

/// The strongest horizon glow alpha (APPROX, "low opacity", Spec 1.4.3
/// (L205)).
const GLOW_PEAK: f64 = 0.4;

/// Glow colour at the window edges, yellow (APPROX, Spec 1.4.3 (L205)).
const GLOW_EDGE: Rgb = Rgb::from_hex(0xFF_D24D);

/// Glow colour at full strength, orange (APPROX, Spec 1.4.3 (L205)).
const GLOW_CORE: Rgb = Rgb::from_hex(0xFF_8A33);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The Overworld clock (Spec 1.4.1 (L178)): total ticks, a fractional
/// partial tick, a speed rate, and a paused flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
  /// Whole clock ticks since the world began (0 for a new world).
  pub total_ticks: u64,
  /// The fraction of a tick accumulated by a non-integer rate, 0..1.
  pub partial: f64,
  /// Clock ticks per game tick (1.0 normally).
  pub rate: f64,
  /// Whether the clock is stopped by the time command.
  pub paused: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Clock {
  /// The fastest rate a command may set, in clock ticks per game tick
  /// (R572). APPROX: the spec gives the rate no bound (L180); this one is
  /// about 41 days per game tick. A faster saved rate is read as this one.
  pub const MAX_RATE: f64 = 1_000_000.0;

  /// The largest total a command may move the clock to (R572). APPROX:
  /// our own bound, half of what a `u64` holds. From here the clock runs
  /// for more than 10,000 years at `MAX_RATE` before `add` would panic. A
  /// larger saved total starts again in the first moon cycle (`decode`).
  pub const MAX_TOTAL: u64 = u64::MAX / 2;

  /// A clock at tick 0, rate 1.0, running (Spec 1.4.1, 1.10.5).
  pub fn new() -> Clock {
    Clock {
      total_ticks: 0,
      partial: 0.0,
      rate: 1.0,
      paused: false,
    }
  }

  /// One game tick: adds `rate` unless paused or `rule_on` (advance
  /// time of day) is false (Spec 1.4.1 (L180)).
  ///
  /// # Panics
  ///
  /// When `rate` is negative or not finite.
  pub fn advance(&mut self, rule_on: bool) {
    assert!(
      self.rate.is_finite() && self.rate >= 0.0,
      "clock rate {} is not a finite non-negative number",
      self.rate
    );
    if !rule_on || self.paused {
      return;
    }
    self.partial += self.rate;
    let whole = self.partial.floor();
    self.partial -= whole;
    self.add(whole as u64);
  }

  /// The tick within the current day, 0..24,000 (Spec 1.4.2).
  pub fn day_time(&self) -> u64 {
    self.total_ticks % TICKS_PER_DAY
  }

  /// Whole days since the world began.
  pub fn day(&self) -> u64 {
    self.total_ticks / TICKS_PER_DAY
  }

  /// Sets the clock to `total` ticks and drops any partial tick.
  pub fn set(&mut self, total: u64) {
    self.total_ticks = total;
    self.partial = 0.0;
  }

  /// The total `ticks` later, or `None` when that would pass
  /// `MAX_TOTAL` (R572).
  pub fn total_after(&self, ticks: u64) -> Option<u64> {
    self
      .total_ticks
      .checked_add(ticks)
      .filter(|&total| total <= Clock::MAX_TOTAL)
  }

  /// Moves the clock forward by `ticks`.
  ///
  /// # Panics
  ///
  /// When the total would exceed `u64::MAX`.
  pub fn add(&mut self, ticks: u64) {
    self.total_ticks = self
      .total_ticks
      .checked_add(ticks)
      .expect("the clock total overflows u64");
  }

  /// The first total tick after now that falls on marker `m`.
  ///
  /// Sleeping uses `WakeUp`: tick 0 of the next day (Spec 1.4.1
  /// (L181), 1.6.2).
  pub fn next_marker(&self, m: TimeMarker) -> u64 {
    let start = self.total_ticks - self.day_time();
    let today = start + m.ticks();
    if today > self.total_ticks {
      today
    } else {
      today + TICKS_PER_DAY
    }
  }

  /// The moon phase of the current day (Spec 1.8.2).
  pub fn moon_phase(&self) -> MoonPhase {
    MoonPhase::from_day(self.day())
  }

  /// The sky light multiplier, 1.0 by day and 4/15 at night, before
  /// weather (Spec 1.4.3 (L200)).
  pub fn sky_light_factor(&self) -> f32 {
    (self.sky_level() / FULL_SKY) as f32
  }

  /// The sky light level 4..=15 before weather (Spec 1.4.3 (L200)).
  pub(crate) fn sky_level(&self) -> f64 {
    keyframe(self.time(), &SKY_LEVEL_FRAMES)
  }

  /// The sky colour multiplier, 1.0 white by day and 0.0 black at
  /// night (Spec 1.4.3 (L201)); fog and clouds use the same times.
  pub fn sky_color_factor(&self) -> f32 {
    keyframe(self.time(), &SKY_COLOR_FRAMES) as f32
  }

  /// Star brightness before weather, 0 by day and 0.5 at night (Spec
  /// 1.4.3 (L206)); rain forces 0, which the renderer applies.
  pub fn star_brightness(&self) -> f32 {
    keyframe(self.time(), &STAR_FRAMES) as f32
  }

  /// The sky-light tint and factor before weather: white and 1.0 by
  /// day, 7a7aff and 0.24 at night (Spec 1.4.3 (L204)).
  pub fn light_tint(&self) -> (Rgb, f32) {
    let night = keyframe(self.time(), &TINT_FRAMES) as f32;
    let factor =
      DAY_TINT_FACTOR + (NIGHT_TINT_FACTOR - DAY_TINT_FACTOR) * night;
    (DAY_TINT.lerp(NIGHT_TINT, night), factor)
  }

  /// The sun's angle in degrees: 0 rising at the horizon at tick 0,
  /// 90 overhead at noon, 180 setting, 270 below at midnight (when the
  /// moon is overhead) (Spec 1.4.3 (L207)).
  ///
  /// `partial` is the render fraction of the next tick. Each half day
  /// follows the easing curve, so the sun lingers near the horizon.
  ///
  /// # Panics
  ///
  /// When `partial` is outside [0, 1].
  pub fn sun_angle(&self, partial: f32) -> f32 {
    assert!(
      (0.0..=1.0).contains(&partial),
      "partial tick {partial} is outside [0, 1]"
    );
    let t = (self.time() + f64::from(partial)) / TICKS_PER_DAY as f64;
    let halves = (t * 2.0) % 2.0;
    let base = halves.floor();
    let eased = ease(halves - base);
    ((base + eased) * HALF_TURN) as f32
  }

  /// The sunrise or sunset band colour and alpha, `None` outside the
  /// dusk and dawn windows (Spec 1.4.3 (L205), APPROX values).
  pub fn horizon_glow(&self) -> Option<(Rgb, f32)> {
    let alpha = keyframe(self.time(), &GLOW_FRAMES);
    if alpha <= 0.0 {
      return None;
    }
    let strength = (alpha / GLOW_PEAK) as f32;
    Some((GLOW_EDGE.lerp(GLOW_CORE, strength), alpha as f32))
  }

  /// Whether daylight-burning monsters burn: from tick 23,460 through
  /// the day to 12,542 (Spec 1.4.3 (L208)).
  pub fn monsters_burn(&self) -> bool {
    let t = self.day_time();
    !(BURN_UNTIL..BURN_FROM).contains(&t)
  }

  /// The time of day in ticks with the partial tick, 0..24,000.
  fn time(&self) -> f64 {
    self.day_time() as f64 + self.partial
  }
}

impl Default for Clock {
  fn default() -> Clock {
    Clock::new()
  }
}

/// Total ticks `u64`, partial `f64`, rate `f64`, paused `bool`.
///
/// Builds before R572 let a command set any total and any rate, and a save
/// may hold them. `decode` brings both into the range that `advance` can
/// run from, since such a world would panic within seconds of each load.
impl Codec for Clock {
  fn encode(&self, w: &mut BinWriter) {
    w.u64(self.total_ticks);
    w.f64(self.partial);
    w.f64(self.rate);
    w.bool(self.paused);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Clock, CodecError> {
    let total_ticks = r.u64()?;
    let partial = r.f64()?;
    if !(0.0..1.0).contains(&partial) {
      return Err(CodecError::InvalidValue {
        what: "clock partial tick",
        value: partial.to_bits(),
      });
    }
    let rate = r.f64()?;
    if !rate.is_finite() || rate < 0.0 {
      return Err(CodecError::InvalidValue {
        what: "clock rate",
        value: rate.to_bits(),
      });
    }
    let paused = r.bool()?;
    // APPROX: only the count of days is lost. The time of day and the moon
    // phase stay, and the clock runs on from there after later loads too.
    let total_ticks = if total_ticks > Clock::MAX_TOTAL {
      total_ticks % (CYCLE_DAYS * TICKS_PER_DAY)
    } else {
      total_ticks
    };
    Ok(Clock {
      total_ticks,
      partial,
      rate: rate.min(Clock::MAX_RATE),
      paused,
    })
  }
}

/// Linear interpolation through keyframes that repeat every day.
///
/// `frames` holds (tick in day, value) pairs sorted by tick inside
/// 0..24,000; the last frame joins the first one of the next day.
fn keyframe(t: f64, frames: &[(f64, f64)]) -> f64 {
  let day = TICKS_PER_DAY as f64;
  let n = frames.len();
  let last = frames[n - 1];
  let first = frames[0];
  if t < first.0 {
    return lerp((last.0 - day, last.1), first, t);
  }
  for i in 0..n {
    let a = frames[i];
    let b = if i + 1 < n {
      frames[i + 1]
    } else {
      (first.0 + day, first.1)
    };
    if t < b.0 {
      return lerp(a, b, t);
    }
  }
  unreachable!("t {t} lies before the first frame of the next day")
}

/// The value at `t` on the segment from `a` to `b` (tick, value).
fn lerp(a: (f64, f64), b: (f64, f64), t: f64) -> f64 {
  let f = (t - a.0) / (b.0 - a.0);
  a.1 + (b.1 - a.1) * f
}

/// The eased fraction of a half day: the Bezier `SUN_EASING` at x.
fn ease(x: f64) -> f64 {
  let (x1, y1, x2, y2) = SUN_EASING;
  let bezier = |p1: f64, p2: f64, s: f64| -> f64 {
    let u = 1.0 - s;
    3.0 * u * u * s * p1 + 3.0 * u * s * s * p2 + s * s * s
  };
  let (mut lo, mut hi) = (0.0, 1.0);
  for _ in 0..EASING_STEPS {
    let mid = (lo + hi) * 0.5;
    if bezier(x1, x2, mid) < x {
      lo = mid;
    } else {
      hi = mid;
    }
  }
  bezier(y1, y2, (lo + hi) * 0.5)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn at(day_time: u64) -> Clock {
    let mut c = Clock::new();
    c.set(day_time);
    c
  }

  fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
  }

  #[test]
  fn spec_1_4_1_new_clock_is_at_zero_with_rate_one() {
    let c = Clock::new();
    assert_eq!(c.total_ticks, 0);
    assert_eq!(c.rate, 1.0);
    assert!(!c.paused);
    assert_eq!(Clock::default(), c);
  }

  #[test]
  fn spec_1_4_1_rate_scales_clock_ticks() {
    let mut c = Clock::new();
    c.rate = 2.0;
    c.advance(true);
    assert_eq!(c.total_ticks, 2);
    c.rate = 0.5;
    c.advance(true);
    assert_eq!(c.total_ticks, 2);
    c.advance(true);
    assert_eq!(c.total_ticks, 3);
  }

  #[test]
  fn spec_1_4_1_paused_or_rule_off_stops_the_clock() {
    let mut c = Clock::new();
    c.advance(false);
    assert_eq!(c.total_ticks, 0);
    c.paused = true;
    c.advance(true);
    assert_eq!(c.total_ticks, 0);
    c.paused = false;
    c.advance(true);
    assert_eq!(c.total_ticks, 1);
  }

  #[test]
  fn spec_1_4_2_day_cycle_repeats_every_24000_ticks() {
    let c = at(24_000 * 3 + 6_000);
    assert_eq!(c.day(), 3);
    assert_eq!(c.day_time(), 6_000);
  }

  #[test]
  fn spec_1_4_1_sleeping_moves_to_the_next_wake_up_marker() {
    let c = at(24_000 + 14_000);
    assert_eq!(c.next_marker(TimeMarker::WakeUp), 48_000);
    assert_eq!(c.next_marker(TimeMarker::Midnight), 24_000 + 18_000);
    assert_eq!(at(0).next_marker(TimeMarker::WakeUp), 24_000);
  }

  #[test]
  fn spec_1_4_3_full_daylight_between_133_and_11867() {
    for t in [133, 1_000, 6_000, 11_867] {
      assert_eq!(at(t).sky_level(), 15.0, "tick {t}");
      assert_eq!(at(t).sky_light_factor(), 1.0);
    }
  }

  #[test]
  fn spec_1_4_3_deep_night_is_4_of_15_from_13670_to_22330() {
    for t in [13_670, 18_000, 22_330] {
      assert_eq!(at(t).sky_level(), 4.0, "tick {t}");
      assert!(close(at(t).sky_light_factor(), 0.2667));
    }
  }

  #[test]
  fn spec_1_4_3_dusk_and_dawn_are_linear() {
    let mid_dusk = (11_867 + 13_670) / 2;
    assert!((at(mid_dusk).sky_level() - 9.5).abs() < 0.01);
    // Dawn runs from 22,330 to 24,133, i.e. tick 133 of the next day.
    let mid_dawn = (22_330 + 24_133) / 2;
    assert!((at(mid_dawn).sky_level() - 9.5).abs() < 0.01);
    assert!(at(0).sky_level() > 14.0 && at(0).sky_level() < 15.0);
  }

  #[test]
  fn spec_1_4_3_sky_colour_white_by_day_black_by_night() {
    assert_eq!(at(6_000).sky_color_factor(), 1.0);
    assert_eq!(at(18_000).sky_color_factor(), 0.0);
  }

  #[test]
  fn spec_1_4_3_light_tint_7a7aff_and_0_24_at_night() {
    assert_eq!(at(6_000).light_tint(), (Rgb::from_hex(0xFFFFFF), 1.0));
    let (tint, factor) = at(18_000).light_tint();
    assert_eq!(tint, Rgb::from_hex(0x7A7AFF));
    assert!(close(factor, 0.24));
    assert_eq!(at(730).light_tint().1, 1.0);
    assert_eq!(at(11_270).light_tint().1, 1.0);
    assert!(close(at(13_140).light_tint().1, 0.24));
  }

  #[test]
  fn spec_1_4_3_star_keyframes() {
    assert_eq!(at(6_000).star_brightness(), 0.0);
    assert!(close(at(11_732).star_brightness(), 0.016));
    assert!(close(at(12_399).star_brightness(), 0.143));
    assert!(close(at(13_228).star_brightness(), 0.5));
    assert!(close(at(18_000).star_brightness(), 0.5));
    assert!(close(at(23_356).star_brightness(), 0.225));
    assert!(close(at(92).star_brightness(), 0.037));
    assert_eq!(at(627).star_brightness(), 0.0);
  }

  #[test]
  fn spec_1_4_3_sun_overhead_at_noon_moon_at_midnight() {
    assert!(close(at(6_000).sun_angle(0.0), 90.0));
    assert!(close(at(18_000).sun_angle(0.0), 270.0));
    assert!(close(at(0).sun_angle(0.0), 0.0));
    assert!(close(at(12_000).sun_angle(0.0), 180.0));
    // Slower near the horizon: an hour after dawn the sun has covered
    // less than the linear 15 degrees.
    assert!(at(1_000).sun_angle(0.0) < 15.0);
  }

  #[test]
  fn spec_1_4_3_monsters_burn_from_23460_to_12542() {
    assert!(at(23_460).monsters_burn());
    assert!(at(6_000).monsters_burn());
    assert!(at(12_541).monsters_burn());
    assert!(!at(12_542).monsters_burn());
    assert!(!at(18_000).monsters_burn());
    assert!(!at(23_459).monsters_burn());
  }

  #[test]
  fn spec_1_4_3_horizon_glow_only_at_dusk_and_dawn() {
    assert_eq!(at(6_000).horizon_glow(), None);
    assert_eq!(at(18_000).horizon_glow(), None);
    assert!(at(12_500).horizon_glow().is_some());
    assert!(at(23_800).horizon_glow().is_some());
    let (_, alpha) = at(71).horizon_glow().expect("dawn glow");
    assert!(close(alpha, 0.4));
  }

  #[test]
  fn spec_1_8_2_moon_phase_follows_the_day() {
    assert_eq!(at(0).moon_phase(), MoonPhase::FullMoon);
    assert_eq!(at(24_000 * 4).moon_phase(), MoonPhase::NewMoon);
    assert_eq!(at(192_000).moon_phase(), MoonPhase::FullMoon);
  }

  #[test]
  fn codec_round_trip_and_validation() {
    let c = Clock {
      total_ticks: 123_456,
      partial: 0.25,
      rate: 2.5,
      paused: true,
    };
    let mut w = BinWriter::new();
    c.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(Clock::decode(&mut r), Ok(c));
    let bad = Clock { partial: 1.5, ..c };
    let mut w = BinWriter::new();
    bad.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert!(Clock::decode(&mut r).is_err());
  }

  #[test]
  fn r572_a_total_past_the_largest_is_refused() {
    let c = at(1);
    assert_eq!(c.total_after(10), Some(11));
    let most = Clock::MAX_TOTAL;
    assert_eq!(c.total_after(most - 1), Some(most), "the last one");
    assert_eq!(c.total_after(most), None, "one too many");
    assert_eq!(c.total_after(u64::MAX), None, "the sum overflows");
  }

  #[test]
  fn r572_the_fastest_clock_runs_on_from_the_largest_total() {
    let mut c = at(Clock::MAX_TOTAL);
    c.rate = Clock::MAX_RATE;
    for _ in 0..1_000 {
      c.advance(true);
    }
    assert_eq!(c.total_ticks, Clock::MAX_TOTAL + 1_000_000_000);
  }

  /// `c` after it was saved and loaded again (R572).
  fn reloaded(c: Clock) -> Clock {
    let mut w = BinWriter::new();
    c.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    Clock::decode(&mut r).expect("a clock that a save can hold")
  }

  #[test]
  fn r572_a_wild_clock_of_an_older_save_runs_on() {
    // Tick 6,000 of day 5 in one of the last moon cycles of a `u64`.
    let into_cycle = 5 * 24_000 + 6_000;
    let cycles = u64::MAX / 192_000 - 1;
    let wild = Clock {
      total_ticks: cycles * 192_000 + into_cycle,
      partial: 0.5,
      rate: 1e30,
      paused: true,
    };
    let mut c = reloaded(wild);
    assert_eq!(c.total_ticks, into_cycle);
    assert_eq!(c.moon_phase(), wild.moon_phase());
    assert_eq!((c.partial, c.paused), (0.5, true));
    c.paused = false;
    c.advance(true);
    assert_eq!(c.total_ticks, into_cycle + 1_000_000);
  }

  #[test]
  fn r572_a_clock_that_commands_can_set_is_loaded_as_it_was() {
    let mut c = at(Clock::MAX_TOTAL);
    c.rate = Clock::MAX_RATE;
    assert_eq!(reloaded(c), c);
  }
}
