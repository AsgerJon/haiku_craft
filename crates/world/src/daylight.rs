//! Daylight detectors: the sun's level, read every 20 ticks (Spec 5.8.5;
//! R306).
//!
//! The level is the cosine of the sun's angle from noon, times the sky
//! light after weather (L221), rounded and clamped to 0 to 15. So it is 15
//! at noon under full sky, and 0 at night. An inverted detector gives 15
//! minus that level (L2205). The output is kept in the `Power` state, which
//! the neighbours read, as a repeater keeps its output.
//!
//! A detector gives its output as a pressure plate does (R302): weakly to
//! every neighbour that is not a cube, and strongly into the block beneath
//! it (APPROX: the spec gives no strength for it). It is updated by a
//! scheduled tick, `PERIOD_TICKS` after each update (L2206). A use inverts
//! it and refreshes its output at once (APPROX: the spec gives no delay for
//! the toggle).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone::MAX_POWER;
use crate::{weather_effects, World};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two updates of a detector: 20 ticks, 1 s (L2206; R306).
pub(crate) const PERIOD_TICKS: u32 = 20;

/// The sun angle taken as noon, the zero of the cosine (APPROX, R306). The
/// spec gives the cosine of the sun's angle but not where the angle starts,
/// and `Clock::sun_angle` puts noon at 90, where the cosine is 0 by day.
const NOON_ANGLE: f64 = 90.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `pos` holds a daylight detector (R306).
pub(crate) fn is_detector(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::DaylightDetector)
}

/// The block beneath a detector, which takes its strong power (APPROX,
/// R306).
pub(crate) fn mount(pos: BlockPos) -> BlockPos {
  pos.offset(Direction::Down)
}

/// The output of the detector at `pos`, 0 to 15, or 0 for any other cell
/// (L2146; R306).
pub(crate) fn output(w: &World, pos: BlockPos) -> u8 {
  let Some(s) = w.block(pos) else {
    return 0;
  };
  if w.kind_of(s) != BlockKind::DaylightDetector {
    return 0;
  }
  w.value(s, PropertyKey::Power)
}

/// The sun's level before inversion, 0 to 15 (Spec 5.8.5 (L2204); R306).
///
/// It is the cosine of the sun's angle from noon, times the sky light after
/// weather (L221), rounded and clamped to 0 to 15. A dimension with no
/// skylight reads 0, since it has no sun to read (INFERRED from L95).
pub(crate) fn level(w: &World) -> u8 {
  if !w.dimension.has_skylight {
    return 0;
  }
  let from_noon = f64::from(w.clock.sun_angle(0.0)) - NOON_ANGLE;
  let sky = weather_effects::sky_level(w.clock.sky_level(), &w.weather);
  let scaled = sky * from_noon.to_radians().cos();
  scaled.round().clamp(0.0, f64::from(MAX_POWER)) as u8
}

/// The output that a detector in state `s` gives now: the level, or 15
/// minus it when inverted (L2205; R306).
fn reading(w: &World, s: BlockStateId) -> u8 {
  let day = level(w);
  if w.value(s, PropertyKey::Inverted) == 1 {
    MAX_POWER - day
  } else {
    day
  }
}

/// Schedules the first update of the detector just placed at `pos` (L2206;
/// R306). Its output stays 0 until that update (APPROX: the spec gives no
/// first update).
pub(crate) fn placed(w: &mut World, pos: BlockPos) {
  if let Some(s) = w.block(pos) {
    w.schedule_state(pos, s, PERIOD_TICKS);
  }
}

/// Runs the scheduled update of the detector at `pos` (L2206; R306): it
/// refreshes its output and schedules the next update. A cell that holds no
/// detector does nothing.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::DaylightDetector {
    return;
  }
  refresh(w, pos, s);
  w.schedule_state(pos, s, PERIOD_TICKS);
}

/// Writes the output of the detector at `pos` (state `s`) when it differs
/// from the reading now. A change is a write, so its neighbours update.
fn refresh(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let out = reading(w, s);
  if out != w.value(s, PropertyKey::Power) {
    let next = w.with(s, PropertyKey::Power, out);
    w.put(pos, next);
  }
}

/// Takes a use on the detector at `pos` (L2205; R306): it toggles between
/// inverted and not, and its output is refreshed at once (APPROX). Returns
/// `false` for a cell that holds no detector.
pub(crate) fn use_at(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::DaylightDetector {
    return false;
  }
  let inverted = 1 - w.value(s, PropertyKey::Inverted);
  let flipped = w.with(s, PropertyKey::Inverted, inverted);
  let out = reading(w, flipped);
  let next = w.with(flipped, PropertyKey::Power, out);
  w.put(pos, next);
  true
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use crate::WeatherKind;
  use haiku_core::Rng;

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// The output of the detector at `pos`.
  fn out(w: &World, pos: BlockPos) -> u8 {
    output(w, pos)
  }

  #[test]
  fn r306_the_level_is_0_at_midnight() {
    let mut w = flat_world();
    w.clock.set(18_000);
    assert_eq!(level(&w), 0, "the moon is overhead");
  }

  #[test]
  fn r306_the_level_is_15_at_noon_under_full_sky() {
    let mut w = flat_world();
    w.clock.set(6_000);
    assert_eq!(level(&w), 15, "the sun is overhead with full sky light");
  }

  #[test]
  fn r306_the_level_is_0_at_sunrise_and_at_sunset() {
    let mut w = flat_world();
    w.clock.set(0);
    assert_eq!(level(&w), 0, "the sun is on the horizon");
    w.clock.set(12_000);
    assert_eq!(level(&w), 0, "the sun is on the horizon again");
  }

  #[test]
  fn r306_rain_at_noon_scales_the_sky_light_after_weather() {
    let mut w = flat_world();
    let mut rng = Rng::new(5);
    w.weather.set(WeatherKind::Rain, Some(100_000), &mut rng);
    w.weather.rain_level = 1.0;
    w.clock.set(6_000);
    // The sky light is 15 - 11 * 0.3125 = 11.5625 in rain (L245), so the
    // level is that rounded: 12.
    assert_eq!(level(&w), 12);
  }

  #[test]
  fn r306_a_dimension_with_no_skylight_reads_0() {
    let mut w = flat_world();
    w.dimension.has_skylight = false;
    w.clock.set(6_000);
    assert_eq!(level(&w), 0);
  }

  #[test]
  fn r306_the_inverted_output_is_15_minus_the_level() {
    let mut w = flat_world();
    let pos = BlockPos::new(0, 64, 0);
    w.clock.set(6_000);
    put_kind(&mut w, pos, BlockKind::DaylightDetector);
    assert!(use_at(&mut w, pos), "the use is taken");
    assert_eq!(out(&w, pos), 0, "inverted at noon: 15 - 15");
    w.clock.set(18_000);
    assert!(use_at(&mut w, pos), "a second use toggles back");
    assert_eq!(out(&w, pos), 0, "not inverted at midnight");
    assert!(use_at(&mut w, pos));
    assert_eq!(out(&w, pos), 15, "inverted at midnight: 15 - 0");
  }

  #[test]
  fn r306_a_use_on_a_cell_with_no_detector_is_not_taken() {
    let mut w = flat_world();
    assert!(!use_at(&mut w, BlockPos::new(0, 64, 0)));
  }

  #[test]
  fn r306_the_detector_updates_every_20_ticks() {
    let mut w = flat_world();
    let pos = BlockPos::new(0, 64, 0);
    w.clock.set(6_000);
    put_kind(&mut w, pos, BlockKind::DaylightDetector);
    run_ticks(&mut w, 19);
    assert_eq!(out(&w, pos), 0, "no update before 20 ticks");
    run_ticks(&mut w, 1);
    assert_eq!(out(&w, pos), 15, "the first update at tick 20");
    w.clock.set(18_000);
    run_ticks(&mut w, 19);
    assert_eq!(out(&w, pos), 15, "the night waits for tick 40");
    run_ticks(&mut w, 1);
    assert_eq!(out(&w, pos), 0, "the update at tick 40 reads midnight");
  }

  #[test]
  fn r306_placing_a_detector_schedules_its_first_update() {
    let mut w = flat_world();
    let pos = BlockPos::new(0, 64, 0);
    put_kind(&mut w, pos, BlockKind::DaylightDetector);
    assert_eq!(w.scheduled_in(pos.chunk()).len(), 1, "one tick waits");
  }
}
