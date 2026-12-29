//! Weather: rain and thunder flags, countdowns, and fades (Spec 1.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{SkyLevels, WeatherKind};
use haiku_core::{BinReader, BinWriter, Codec, CodecError, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The clear delay before the next rain, in ticks (Spec 1.5.3 (L236)).
const CLEAR_DELAY: (i32, i32) = (12_000, 180_000);

/// How long rain lasts once started, in ticks (Spec 1.5.3 (L236)).
const RAIN_DURATION: (i32, i32) = (12_000, 24_000);

/// The delay before the next thunder, in ticks (Spec 1.5.3 (L237)).
const THUNDER_DELAY: (i32, i32) = (12_000, 180_000);

/// How long thunder lasts once started, in ticks (Spec 1.5.3 (L237)).
const THUNDER_DURATION: (i32, i32) = (3_600, 15_600);

/// Change of the displayed rain and thunder levels per tick, so a full
/// fade takes 100 ticks (Spec 1.5.3 (L239)).
const FADE_STEP: f32 = 0.01;

/// The share of the land under rain clouds that `Weather::set` asks for:
/// more than all, so that it rains at every place (APPROX, R710;
/// docs/sky_design.md, 7.1).
const EVERYWHERE: f32 = 1.15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The weather state (Spec 1.5.2, 1.5.3).
///
/// Rain and thunder each have a flag and a countdown to the next flip;
/// a countdown of 0 or less draws a fresh one for the current state on
/// the next tick. While `clear_time` is above zero it counts down and
/// holds both flags off. The levels fade 0.01 per tick toward their
/// flag. The `Codec` stores flags and countdowns only; decoding sets
/// each level and its previous value to 1.0 when its flag is on and
/// 0.0 otherwise, so loaded weather is at full intensity (L242).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
  /// It is raining (or snowing).
  pub raining: bool,
  /// The thunder flag; it counts only while raining (Spec 1.5.2).
  pub thundering: bool,
  /// Ticks until the rain flag flips.
  pub rain_time: i32,
  /// Ticks until the thunder flag flips.
  pub thunder_time: i32,
  /// Ticks of forced clear weather left.
  pub clear_time: i32,
  /// Displayed rain level, 0..=1.
  pub rain_level: f32,
  /// Displayed thunder level, 0..=1.
  pub thunder_level: f32,
  /// `rain_level` one tick ago, for render interpolation.
  pub prev_rain_level: f32,
  /// `thunder_level` one tick ago, for render interpolation.
  pub prev_thunder_level: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Weather {
  /// Clear weather with fresh rain and thunder delays.
  pub fn new(rng: &mut Rng) -> Weather {
    Weather {
      raining: false,
      thundering: false,
      rain_time: draw(rng, CLEAR_DELAY),
      thunder_time: draw(rng, THUNDER_DELAY),
      clear_time: 0,
      rain_level: 0.0,
      thunder_level: 0.0,
      prev_rain_level: 0.0,
      prev_thunder_level: 0.0,
    }
  }

  /// One weather tick: countdowns, flips, and fades (Spec 1.5.3).
  ///
  /// Returns `Some(raining)` when the rain flag flipped this tick.
  pub fn tick(&mut self, rng: &mut Rng) -> Option<bool> {
    let was_raining = self.raining;
    if self.clear_time > 0 {
      self.clear_time -= 1;
      self.raining = false;
      self.thundering = false;
      self.rain_time = 0;
      self.thunder_time = 0;
    } else {
      step(
        &mut self.thunder_time,
        &mut self.thundering,
        THUNDER_DURATION,
        THUNDER_DELAY,
        rng,
      );
      step(
        &mut self.rain_time,
        &mut self.raining,
        RAIN_DURATION,
        CLEAR_DELAY,
        rng,
      );
    }
    self.fade();
    if self.raining != was_raining {
      Some(self.raining)
    } else {
      None
    }
  }

  /// Moves the levels one step toward their flags (Spec 1.5.3
  /// (L239)); runs every tick, also with the weather rule off.
  pub(crate) fn fade(&mut self) {
    self.prev_rain_level = self.rain_level;
    self.prev_thunder_level = self.thunder_level;
    self.rain_level = toward(self.rain_level, self.raining);
    self.thunder_level = toward(self.thunder_level, self.thundering);
  }

  /// The weather command (Spec 1.5.3 (L240), 9.13.2): sets `kind` for
  /// `duration` ticks, or for a fresh draw from the kind's range.
  ///
  /// # Panics
  ///
  /// When `duration` exceeds `i32::MAX`.
  pub fn set(
    &mut self,
    kind: WeatherKind,
    duration: Option<u32>,
    rng: &mut Rng,
  ) {
    let ticks = |range: (i32, i32), rng: &mut Rng| -> i32 {
      match duration {
        Some(d) => i32::try_from(d)
          .unwrap_or_else(|_| panic!("weather duration {d} is too long")),
        None => draw(rng, range),
      }
    };
    match kind {
      WeatherKind::Clear => {
        self.clear_time = ticks(CLEAR_DELAY, rng);
        self.raining = false;
        self.thundering = false;
        self.rain_time = 0;
        self.thunder_time = 0;
      }
      WeatherKind::Rain => {
        let t = ticks(RAIN_DURATION, rng);
        self.clear_time = 0;
        self.raining = true;
        self.thundering = false;
        self.rain_time = t;
        self.thunder_time = t;
      }
      WeatherKind::Thunder => {
        let t = ticks(THUNDER_DURATION, rng);
        self.clear_time = 0;
        self.raining = true;
        self.thundering = true;
        self.rain_time = t;
        self.thunder_time = t;
      }
    }
  }

  /// Resets the whole cycle to clear, as a skipped night does when it
  /// rains (Spec 1.5.3 (L241), 1.6.2): both flags off, fresh
  /// countdowns on the next tick, no forced clear time.
  pub fn clear_now(&mut self) {
    self.raining = false;
    self.thundering = false;
    self.rain_time = 0;
    self.thunder_time = 0;
    self.clear_time = 0;
  }

  /// The current state; thunder needs rain (Spec 1.5.2 (L232)).
  pub fn kind(&self) -> WeatherKind {
    match (self.raining, self.thundering) {
      (false, _) => WeatherKind::Clear,
      (true, false) => WeatherKind::Rain,
      (true, true) => WeatherKind::Thunder,
    }
  }

  /// The rain level between the last two ticks at fraction `partial`.
  pub fn rain(&self, partial: f32) -> f32 {
    mix(self.prev_rain_level, self.rain_level, partial)
  }

  /// The thunder level at `partial`, scaled by the rain level, since
  /// thunder counts only while it rains (Spec 1.5.2 (L232)).
  pub fn thunder(&self, partial: f32) -> f32 {
    mix(self.prev_thunder_level, self.thunder_level, partial)
      * self.rain(partial)
  }

  /// What the picture takes of the weather between the last two ticks at
  /// fraction `partial` (R710; docs/sky_design.md, 5.3).
  ///
  /// The rules know no showers yet: it rains at every place or at none, and
  /// the clouds have gathered as far as it rains.
  pub fn shown(&self, partial: f32) -> SkyLevels {
    let (rain, thunder) = (self.rain(partial), self.thunder(partial));
    SkyLevels {
      rain,
      thunder,
      gather: rain,
      tower: thunder,
      cover: EVERYWHERE,
      trace: 0.0,
    }
  }
}

/// Flags, countdowns: raining, thundering, rain_time, thunder_time,
/// clear_time.
impl Codec for Weather {
  fn encode(&self, w: &mut BinWriter) {
    w.bool(self.raining);
    w.bool(self.thundering);
    w.i32(self.rain_time);
    w.i32(self.thunder_time);
    w.i32(self.clear_time);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Weather, CodecError> {
    let raining = r.bool()?;
    let thundering = r.bool()?;
    let rain_time = r.i32()?;
    let thunder_time = r.i32()?;
    let clear_time = r.i32()?;
    let full = |on: bool| -> f32 {
      if on {
        1.0
      } else {
        0.0
      }
    };
    Ok(Weather {
      raining,
      thundering,
      rain_time,
      thunder_time,
      clear_time,
      rain_level: full(raining),
      thunder_level: full(thundering),
      prev_rain_level: full(raining),
      prev_thunder_level: full(thundering),
    })
  }
}

/// One countdown step: a fresh draw at 0 or less, else a decrement
/// that flips `flag` and draws anew on reaching 0 (Spec 1.5.3 (L235)).
fn step(
  timer: &mut i32,
  flag: &mut bool,
  on: (i32, i32),
  off: (i32, i32),
  rng: &mut Rng,
) {
  let fresh = |flag: bool, rng: &mut Rng| -> i32 {
    draw(rng, if flag { on } else { off })
  };
  if *timer <= 0 {
    *timer = fresh(*flag, rng);
    return;
  }
  *timer -= 1;
  if *timer == 0 {
    *flag = !*flag;
    *timer = fresh(*flag, rng);
  }
}

/// A uniform whole number in the inclusive `range`.
fn draw(rng: &mut Rng, range: (i32, i32)) -> i32 {
  rng.range_i32(range.0, range.1)
}

/// `level` moved one fade step toward 1 when `on`, else toward 0.
fn toward(level: f32, on: bool) -> f32 {
  if on {
    (level + FADE_STEP).min(1.0)
  } else {
    (level - FADE_STEP).max(0.0)
  }
}

/// Linear interpolation from `a` to `b` at `t`.
fn mix(a: f32, b: f32, t: f32) -> f32 {
  a + (b - a) * t
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn rng() -> Rng {
    Rng::new(7)
  }

  /// Ticks until the rain flag flips, at most `limit`.
  fn until_flip(w: &mut Weather, rng: &mut Rng, limit: u32) -> u32 {
    for i in 1..=limit {
      if w.tick(rng).is_some() {
        return i;
      }
    }
    panic!("no flip within {limit} ticks");
  }

  #[test]
  fn spec_1_5_3_new_world_is_clear_with_delays_in_range() {
    let mut r = rng();
    for _ in 0..100 {
      let w = Weather::new(&mut r);
      assert_eq!(w.kind(), WeatherKind::Clear);
      assert!((12_000..=180_000).contains(&w.rain_time));
      assert!((12_000..=180_000).contains(&w.thunder_time));
    }
  }

  #[test]
  fn spec_1_5_3_rain_starts_when_its_countdown_reaches_zero() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.rain_time = 3;
    assert_eq!(w.tick(&mut r), None);
    assert_eq!(w.tick(&mut r), None);
    assert_eq!(w.tick(&mut r), Some(true));
    assert!(w.raining);
    assert!((12_000..=24_000).contains(&w.rain_time));
  }

  #[test]
  fn spec_1_5_3_rain_lasts_12000_to_24000_then_clears() {
    let mut r = rng();
    for _ in 0..20 {
      let mut w = Weather::new(&mut r);
      w.rain_time = 1;
      assert_eq!(w.tick(&mut r), Some(true));
      let lasted = until_flip(&mut w, &mut r, 24_001);
      assert!((12_000..=24_000).contains(&lasted), "{lasted}");
      assert!(!w.raining);
      assert!((12_000..=180_000).contains(&w.rain_time));
    }
  }

  #[test]
  fn spec_1_5_3_thunder_lasts_3600_to_15600() {
    let mut r = rng();
    for _ in 0..50 {
      let mut w = Weather::new(&mut r);
      w.thunder_time = 1;
      w.tick(&mut r);
      assert!(w.thundering);
      assert!((3_600..=15_600).contains(&w.thunder_time));
    }
  }

  #[test]
  fn spec_1_5_2_thunder_counts_only_while_raining() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.thundering = true;
    w.thunder_level = 1.0;
    w.prev_thunder_level = 1.0;
    assert_eq!(w.kind(), WeatherKind::Clear);
    assert_eq!(w.thunder(1.0), 0.0);
    w.raining = true;
    assert_eq!(w.kind(), WeatherKind::Thunder);
  }

  #[test]
  fn spec_1_5_3_fade_is_0_01_per_tick_and_100_ticks_in_all() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.set(WeatherKind::Rain, Some(1_000), &mut r);
    w.tick(&mut r);
    assert!((w.rain_level - 0.01).abs() < 1e-6);
    for _ in 1..99 {
      w.tick(&mut r);
    }
    assert!(w.rain_level < 1.0);
    w.tick(&mut r);
    assert!((w.rain_level - 1.0).abs() < 1e-4);
    assert!((w.rain(0.5) - 0.995).abs() < 1e-3);
  }

  #[test]
  fn spec_1_5_3_clear_timer_holds_rain_and_thunder_off() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.set(WeatherKind::Clear, Some(10), &mut r);
    w.rain_time = 1;
    for _ in 0..10 {
      w.tick(&mut r);
      assert!(!w.raining && !w.thundering);
    }
    assert_eq!(w.clear_time, 0);
    w.tick(&mut r);
    assert!((12_000..=180_000).contains(&w.rain_time));
  }

  #[test]
  fn spec_1_5_3_weather_command_durations() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.set(WeatherKind::Thunder, None, &mut r);
    assert_eq!(w.kind(), WeatherKind::Thunder);
    assert!((3_600..=15_600).contains(&w.rain_time));
    w.set(WeatherKind::Rain, Some(500), &mut r);
    assert_eq!(w.kind(), WeatherKind::Rain);
    assert_eq!(w.rain_time, 500);
    w.set(WeatherKind::Clear, None, &mut r);
    assert_eq!(w.kind(), WeatherKind::Clear);
    assert!((12_000..=180_000).contains(&w.clear_time));
  }

  #[test]
  fn spec_1_5_3_night_skip_resets_the_cycle_to_clear() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.set(WeatherKind::Thunder, Some(9_000), &mut r);
    w.clear_now();
    assert_eq!(w.kind(), WeatherKind::Clear);
    assert_eq!((w.rain_time, w.thunder_time, w.clear_time), (0, 0, 0));
  }

  #[test]
  fn spec_1_5_3_loaded_weather_is_at_full_intensity() {
    let mut r = rng();
    let mut w = Weather::new(&mut r);
    w.set(WeatherKind::Thunder, Some(4_000), &mut r);
    let mut bw = BinWriter::new();
    w.encode(&mut bw);
    let bytes = bw.into_bytes();
    let mut br = BinReader::new(&bytes);
    let d = Weather::decode(&mut br).expect("round trip");
    assert_eq!(d.kind(), WeatherKind::Thunder);
    assert_eq!((d.rain_time, d.thunder_time), (4_000, 4_000));
    assert_eq!(d.rain(0.0), 1.0);
    assert_eq!(d.thunder(0.0), 1.0);
    assert_eq!(br.finish(), Ok(()));
  }
}
