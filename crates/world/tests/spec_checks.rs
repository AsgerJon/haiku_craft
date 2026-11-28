//! Spec checks for haiku_world, written against the public API only.
//!
//! One test per numbered rule. A test collects every mismatch and then
//! panics with all of them, naming the wanted and the actual values.
//!
//! Numbers with no public API are left out: the Village siege marker,
//! fog and cloud colours, the bee, creaking, cat, turtle and pillager
//! rules of 1.4.3, the sleeping player count of 1.6.2, lightning rods
//! and entity targets of 1.5.6, the Nether fluid attribute and the lava
//! slow-down of 5.2.2, and the ray count and damage formula of 5.6.2.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, FluidKind,
  PropertyKey, RockKind, StateFlags,
};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, DimensionType, Rng, Vec3, TICKS_PER_DAY,
  TICKS_PER_MINUTE, TICKS_PER_SECOND,
};
use haiku_world::{
  Chunk, Clock, Explosion, ExplosionInteraction, GameRuleKey, GameRuleValue,
  GameRules, LightLayer, NibbleArray, SetBlockFlags, TimeMarker, Weather,
  WeatherKind, World, WorldEvent,
};
use std::cmp::Ordering;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tolerance for values the spec gives to four decimal places.
const TOL: f64 = 1.0e-3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Records a mismatch unless `got` equals `want`.
fn expect_eq<T>(fails: &mut Vec<String>, what: &str, got: T, want: T)
where
  T: PartialEq + std::fmt::Debug,
{
  if got != want {
    fails.push(format!("{what}: want {want:?}, got {got:?}"));
  }
}

/// Records a mismatch unless `got` lies within `tol` of `want`.
fn expect_near(
  fails: &mut Vec<String>,
  what: &str,
  got: f64,
  want: f64,
  tol: f64,
) {
  let within = matches!(
    (got - want).abs().partial_cmp(&tol),
    Some(Ordering::Less | Ordering::Equal)
  );
  if !within {
    fails.push(format!("{what}: want {want}, got {got}"));
  }
}

/// Records a mismatch unless the run lengths lie in `lo..=hi`.
fn range_check(
  fails: &mut Vec<String>,
  what: &str,
  runs: &[u64],
  lo: u64,
  hi: u64,
) {
  let bad = runs.iter().filter(|&&r| r < lo || r > hi).count();
  let min = runs
    .iter()
    .copied()
    .min()
    .expect("a range check has at least one run");
  let max = runs
    .iter()
    .copied()
    .max()
    .expect("a range check has at least one run");
  if runs.len() < 20 || bad > 0 {
    fails.push(format!(
      "{what}: want {lo}..={hi} over {} runs, got min {min} max {max} \
       with {bad} outside",
      runs.len()
    ));
  }
}

/// Panics with every recorded mismatch, if there are any.
fn report(id: &str, fails: &[String]) {
  if !fails.is_empty() {
    panic!("{id}: {}", fails.join(" ; "));
  }
}

/// Linear interpolation of `t` between keyframes `t0` and `t1`.
fn lerp_at(t: f64, t0: f64, t1: f64, v0: f64, v1: f64) -> f64 {
  v0 + (t - t0) / (t1 - t0) * (v1 - v0)
}

/// A clock at `total` ticks.
fn clock_at(total: u64) -> Clock {
  let mut clock = Clock::new();
  clock.set(total);
  clock
}

/// The default state of a block kind.
fn state(kind: BlockKind) -> BlockStateId {
  Content::get().blocks.default_state(kind)
}

/// Whether a state fills its whole cube, so it supports fire.
fn is_full(s: BlockStateId) -> bool {
  (Content::get().blocks.info(s).flags.0 & StateFlags::FULL_CUBE.0) != 0
}

/// Runs light work until the queue is empty.
fn settle_light(world: &mut World) {
  for _ in 0..10_000 {
    if world.process_light(4_096) == 0 {
      return;
    }
  }
  panic!("light queue did not drain");
}

/// The nine chunks around the origin.
fn nine_chunks() -> Vec<ChunkPos> {
  let mut out = Vec::new();
  for x in -1..=1 {
    for z in -1..=1 {
      out.push(ChunkPos::new(x, z));
    }
  }
  out
}

/// An Overworld with `chunks` loaded, finished, and lit.
fn loaded_world(seed: u64, chunks: &[ChunkPos]) -> World {
  let heights = DimensionType::OVERWORLD.heights;
  let mut world = World::new(seed as i64, Rng::new(seed), Content::get());
  for &pos in chunks {
    world.insert_chunk(Chunk::new(pos, heights));
  }
  for &pos in chunks {
    world.finish_chunk(pos);
  }
  settle_light(&mut world);
  world
}

/// Writes `s` into every cell of the box `lo..=hi`.
///
/// With `raw` set no neighbour or light work is queued.
fn fill_with(
  world: &mut World,
  lo: BlockPos,
  hi: BlockPos,
  s: BlockStateId,
  raw: bool,
) {
  let flags = if raw {
    SetBlockFlags::RAW
  } else {
    SetBlockFlags::DEFAULT
  };
  for x in lo.x..=hi.x {
    for y in lo.y..=hi.y {
      for z in lo.z..=hi.z {
        let pos = BlockPos::new(x, y, z);
        if world.set_block(pos, s, flags).is_err() {
          panic!("could not write a block at {pos:?}");
        }
      }
    }
  }
}

/// Places a fire with no side work and queues its first update.
fn light_fire(world: &mut World, pos: BlockPos, delay: u32) {
  let blocks = &Content::get().blocks;
  let fire = blocks.default_state(BlockKind::Fire);
  fill_with(world, pos, pos, fire, true);
  world.schedule_tick(pos, blocks.block_of(fire), delay);
}

/// The age of the fire at `pos`, or `None` where there is no fire.
fn fire_age(world: &World, pos: BlockPos) -> Option<u8> {
  let blocks = &Content::get().blocks;
  let s = world.block(pos)?;
  if blocks.kind_of(s) != BlockKind::Fire {
    return None;
  }
  blocks.value(s, PropertyKey::Age)
}

/// The due tick of the queued fire update at `pos`, if there is one.
fn fire_due(world: &World, c: ChunkPos, pos: BlockPos) -> Option<u64> {
  let id = Content::get().blocks.block_of(state(BlockKind::Fire));
  world
    .scheduled_in(c)
    .iter()
    .find(|t| t.pos == pos && t.block == id)
    .map(|t| t.due)
}

/// Counts the lightning strike attempts in an event list.
fn lightning_count(events: &[WorldEvent]) -> usize {
  events
    .iter()
    .filter(|e| matches!(e, WorldEvent::LightningCandidate { .. }))
    .count()
}

/// Ticks the blocks of `chunks` `calls` times, counting strike attempts.
fn count_strikes(
  world: &mut World,
  chunks: &[ChunkPos],
  calls: usize,
) -> usize {
  let mut strikes = 0;
  for i in 0..calls {
    world.tick_blocks(chunks, &[]);
    if i % 8_192 == 8_191 {
      strikes += lightning_count(&world.drain_events());
    }
  }
  strikes + lightning_count(&world.drain_events())
}

/// Advances one fade. `dir` is 1 rising, -1 falling, 0 idle. A finished
/// fade pushes its direction and step count into `done`.
fn track_fade(
  dir: &mut i8,
  steps: &mut u32,
  done: &mut Vec<(i8, u32)>,
  flip: Option<bool>,
  level: f32,
  prev: f32,
  errs: &mut u32,
) {
  if let Some(on) = flip {
    *dir = if on { 1 } else { -1 };
    *steps = 0;
  }
  let delta = level - prev;
  if *dir != 0 && delta != 0.0 {
    *steps += 1;
    let rising = delta > 0.0;
    if rising != (*dir > 0) || (delta.abs() - 0.01).abs() > 1.0e-4 {
      *errs += 1;
    }
  }
  let full = if *dir > 0 {
    level >= 1.0 - 1.0e-6
  } else {
    level <= 1.0e-6
  };
  if *dir != 0 && full {
    done.push((*dir, *steps));
    *dir = 0;
  }
}

/// An explosion of power `radius` at `center` with no entity side.
fn blast(
  center: Vec3,
  radius: f32,
  fire: bool,
  mode: ExplosionInteraction,
) -> Explosion {
  Explosion {
    center,
    radius,
    fire,
    interaction: mode,
    source: DamageSource::new(DamageType::Explosion),
  }
}

/// The block positions sorted by (x, y, z).
fn sorted(mut v: Vec<BlockPos>) -> Vec<BlockPos> {
  v.sort_by_key(|p| (p.x, p.y, p.z));
  v
}

/// Distance from the centre of cell `p` to the point `c`.
fn cell_distance(p: BlockPos, c: Vec3) -> f64 {
  let dx = f64::from(p.x) + 0.5 - c.x;
  let dy = f64::from(p.y) + 0.5 - c.y;
  let dz = f64::from(p.z) + 0.5 - c.z;
  (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Nine chunks with a stone-like block filling the centre chunk.
fn blob_world(seed: u64, s: BlockStateId) -> World {
  let mut world = loaded_world(seed, &nine_chunks());
  let lo = BlockPos::new(0, 60, 0);
  let hi = BlockPos::new(15, 80, 15);
  fill_with(&mut world, lo, hi, s, true);
  world
}

/// Nine chunks with stone at y 63 and dirt at y 64 in the centre chunk.
fn layer_world(seed: u64) -> World {
  let mut world = loaded_world(seed, &nine_chunks());
  let stone = state(BlockKind::Rock(RockKind::Stone));
  let dirt = state(BlockKind::Dirt);
  let floor_lo = BlockPos::new(0, 63, 0);
  let floor_hi = BlockPos::new(15, 63, 15);
  fill_with(&mut world, floor_lo, floor_hi, stone, true);
  let top_lo = BlockPos::new(0, 64, 0);
  let top_hi = BlockPos::new(15, 64, 15);
  fill_with(&mut world, top_lo, top_hi, dirt, true);
  world
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

/// Spec 1.4.2: the day length, the named markers, and the commands.
#[test]
fn spec_1_4_2_day_markers() {
  let mut f = Vec::new();
  expect_eq(&mut f, "day length", TICKS_PER_DAY, 24_000);
  expect_eq(&mut f, "day minutes", TICKS_PER_DAY / TICKS_PER_MINUTE, 20);
  let rows = [
    (TimeMarker::WakeUp, "wake up", 0_u64, 0_u64),
    (TimeMarker::Day, "day", 1_000, 50),
    (TimeMarker::Noon, "noon", 6_000, 300),
    (TimeMarker::Night, "night", 13_000, 650),
    (TimeMarker::Midnight, "midnight", 18_000, 900),
  ];
  let per_second = u64::from(TICKS_PER_SECOND);
  for (marker, name, tick, secs) in rows {
    expect_eq(&mut f, name, marker.ticks(), tick);
    let got = tick / per_second;
    expect_eq(&mut f, &format!("{name} seconds"), got, secs);
  }
  let commands = [
    ("day", TimeMarker::Day),
    ("noon", TimeMarker::Noon),
    ("night", TimeMarker::Night),
    ("midnight", TimeMarker::Midnight),
  ];
  for (text, marker) in commands {
    let parsed = TimeMarker::from_name(text);
    expect_eq(&mut f, &format!("from_name {text}"), parsed, Some(marker));
    let got = match parsed {
      Some(m) => clock_at(m.ticks()).day_time(),
      None => u64::MAX,
    };
    expect_eq(&mut f, &format!("command {text}"), got, marker.ticks());
  }
  let before_dawn = clock_at(5_000);
  let wake = before_dawn.next_marker(TimeMarker::WakeUp);
  expect_eq(&mut f, "wake-up after 5000", wake, 24_000);
  let night = clock_at(13_000);
  let wake = night.next_marker(TimeMarker::WakeUp);
  expect_eq(&mut f, "wake-up after 13000", wake, 24_000);
  let next_day = clock_at(TICKS_PER_DAY);
  expect_eq(&mut f, "day time at 24000", next_day.day_time(), 0);
  expect_eq(&mut f, "day at 24000", next_day.day(), 1);
  report("spec_1_4_2_day_markers", &f);
}

/// Spec 1.4.3: sky, tint, star, burn, glow, and sun keyframes.
#[test]
fn spec_1_4_3_sky_light_keyframes() {
  let mut f = Vec::new();
  let sky: [(u64, f64); 6] = [
    (0, lerp_at(24_000.0, 22_330.0, 24_133.0, 0.2667, 1.0)),
    (133, 1.0),
    (11_867, 1.0),
    (13_670, 0.2667),
    (22_330, 0.2667),
    (24_133, 1.0),
  ];
  for (t, want) in sky {
    let got = f64::from(clock_at(t).sky_light_factor());
    expect_near(&mut f, &format!("sky light at {t}"), got, want, TOL);
  }
  let dusk = lerp_at(12_768.0, 11_867.0, 13_670.0, 1.0, 0.2667);
  let got = f64::from(clock_at(12_768).sky_light_factor());
  expect_near(&mut f, "sky light mid dusk", got, dusk, TOL);
  let dawn = lerp_at(23_232.0, 22_330.0, 24_133.0, 0.2667, 1.0);
  let got = f64::from(clock_at(23_232).sky_light_factor());
  expect_near(&mut f, "sky light mid dawn", got, dawn, TOL);

  let colour: [(u64, f64); 5] = [
    (133, 1.0),
    (11_867, 1.0),
    (13_670, 0.0),
    (22_330, 0.0),
    (24_133, 1.0),
  ];
  for (t, want) in colour {
    let got = f64::from(clock_at(t).sky_color_factor());
    expect_near(&mut f, &format!("sky colour at {t}"), got, want, TOL);
  }

  let white = (255_u8, 255_u8, 255_u8);
  let night_tint = (0x7a_u8, 0x7a_u8, 0xff_u8);
  let tint = [
    (730_u64, white, 1.0),
    (11_270, white, 1.0),
    (13_140, night_tint, 0.24),
    (22_860, night_tint, 0.24),
    (24_730, white, 1.0),
  ];
  for (t, want_rgb, want_factor) in tint {
    let (rgb, factor) = clock_at(t).light_tint();
    let got = (rgb.r, rgb.g, rgb.b);
    expect_eq(&mut f, &format!("sky tint at {t}"), got, want_rgb);
    let got = f64::from(factor);
    expect_near(
      &mut f,
      &format!("tint factor at {t}"),
      got,
      want_factor,
      TOL,
    );
  }

  let stars: [(u64, f64); 12] = [
    (92, 0.037),
    (300, lerp_at(300.0, 92.0, 627.0, 0.037, 0.0)),
    (627, 0.0),
    (11_373, 0.0),
    (11_732, 0.016),
    (11_959, 0.044),
    (12_399, 0.143),
    (12_729, 0.258),
    (13_228, 0.5),
    (22_772, 0.5),
    (23_032, 0.364),
    (23_758, 0.101),
  ];
  for (t, want) in stars {
    let got = f64::from(clock_at(t).star_brightness());
    expect_near(&mut f, &format!("stars at {t}"), got, want, TOL);
  }
  let star_tail = f64::from(clock_at(23_356).star_brightness());
  expect_near(&mut f, "stars at 23356", star_tail, 0.225, TOL);

  let burn = [
    (0_u64, true),
    (5_000, true),
    (12_541, true),
    (12_543, false),
    (18_000, false),
    (23_459, false),
    (23_460, true),
  ];
  for (t, want) in burn {
    let got = clock_at(t).monsters_burn();
    expect_eq(&mut f, &format!("monsters burn at {t}"), got, want);
  }

  let glow = [(6_000_u64, false), (12_500, true), (17_000, false)];
  for (t, want) in glow {
    let got = clock_at(t).horizon_glow().is_some();
    expect_eq(&mut f, &format!("horizon glow at {t}"), got, want);
  }
  let got = clock_at(23_000).horizon_glow().is_some();
  expect_eq(&mut f, "horizon glow at 23000", got, true);

  let sun = |t: u64| f64::from(clock_at(t).sun_angle(0.0));
  let (dawn_angle, noon, dusk_angle, midnight) =
    (sun(0), sun(6_000), sun(12_000), sun(18_000));
  let half = dusk_angle - dawn_angle;
  if half.abs() < 1.0e-6 {
    f.push(format!(
      "sun does not move: dawn {dawn_angle}, dusk {dusk_angle}"
    ));
  }
  let tol = TOL * half.abs();
  expect_near(&mut f, "sun at noon", noon - dawn_angle, half / 2.0, tol);
  expect_near(
    &mut f,
    "sun opposite at midnight",
    midnight - noon,
    half,
    tol,
  );
  report("spec_1_4_3_sky_light_keyframes", &f);
}

/// Spec 1.5.3: countdowns, durations, flips, and fades of the weather.
#[test]
fn spec_1_5_3_weather_timers() {
  let mut f = Vec::new();
  let mut rng = Rng::new(0x153);
  let mut w = Weather::new(&mut rng);
  let (mut last_rain, mut last_thunder) = (0_u64, 0_u64);
  let (mut rain_on, mut rain_off) = (Vec::new(), Vec::new());
  let (mut thunder_on, mut thunder_off) = (Vec::new(), Vec::new());
  let (mut rain_dir, mut rain_steps) = (0_i8, 0_u32);
  let (mut thunder_dir, mut thunder_steps) = (0_i8, 0_u32);
  let (mut rain_done, mut thunder_done) = (Vec::new(), Vec::new());
  let (mut ret_errs, mut count_errs, mut fade_errs) = (0_u32, 0_u32, 0_u32);
  for tick in 1..=12_000_000_u64 {
    let prev = w;
    let ret = w.tick(&mut rng);
    let rain_flip = (w.raining != prev.raining).then_some(w.raining);
    let thunder_flip =
      (w.thundering != prev.thundering).then_some(w.thundering);
    if ret != rain_flip {
      ret_errs += 1;
    }
    if rain_flip.is_none() && prev.rain_time >= 2 {
      count_errs += u32::from(w.rain_time != prev.rain_time - 1);
    }
    if thunder_flip.is_none() && prev.thunder_time >= 2 {
      count_errs += u32::from(w.thunder_time != prev.thunder_time - 1);
    }
    if let Some(on) = rain_flip {
      let run = tick - last_rain;
      if on {
        rain_off.push(run);
      } else {
        rain_on.push(run);
      }
      last_rain = tick;
    }
    if let Some(on) = thunder_flip {
      let run = tick - last_thunder;
      if on {
        thunder_off.push(run);
      } else {
        thunder_on.push(run);
      }
      last_thunder = tick;
    }
    track_fade(
      &mut rain_dir,
      &mut rain_steps,
      &mut rain_done,
      rain_flip,
      w.rain_level,
      prev.rain_level,
      &mut fade_errs,
    );
    track_fade(
      &mut thunder_dir,
      &mut thunder_steps,
      &mut thunder_done,
      thunder_flip,
      w.thunder_level,
      prev.thunder_level,
      &mut fade_errs,
    );
    let in_range = |v: f32| (0.0..=1.0).contains(&v);
    if !in_range(w.rain_level) || !in_range(w.thunder_level) {
      fade_errs += 1;
    }
  }
  range_check(&mut f, "rain on", &rain_on, 12_000, 24_000);
  range_check(&mut f, "rain off", &rain_off, 12_000, 180_000);
  range_check(&mut f, "thunder on", &thunder_on, 3_600, 15_600);
  range_check(&mut f, "thunder off", &thunder_off, 12_000, 180_000);
  expect_eq(&mut f, "flip return values", ret_errs, 0);
  expect_eq(&mut f, "countdown steps", count_errs, 0);
  expect_eq(&mut f, "fade tick errors", fade_errs, 0);
  let bad_fades = rain_done
    .iter()
    .chain(thunder_done.iter())
    .filter(|e| e.1 != 100)
    .count();
  let fades = rain_done.len() + thunder_done.len();
  expect_eq(&mut f, "steps per full fade", bad_fades, 0);
  expect_eq(&mut f, "fades observed", fades >= 40, true);

  let mut commanded = Weather::new(&mut rng);
  commanded.set(WeatherKind::Rain, None, &mut rng);
  expect_eq(&mut f, "rain command starts rain", commanded.raining, true);
  let drawn = (12_000..=24_000).contains(&commanded.rain_time);
  expect_eq(&mut f, "rain command draws 12000..24000", drawn, true);
  report("spec_1_5_3_weather_timers", &f);
}

/// Spec 1.5.6: one strike attempt per chunk in 100,000, only in storms.
#[test]
fn spec_1_5_6_lightning_chance() {
  let mut f = Vec::new();
  let chunks: Vec<ChunkPos> = (0..4)
    .flat_map(|x| (0..2).map(move |z| ChunkPos::new(x, z)))
    .collect();
  let mut world = loaded_world(0x156, &chunks);
  let stone = state(BlockKind::Rock(RockKind::Stone));
  for &c in &chunks {
    let lo = BlockPos::new(c.min_block_x(), 63, c.min_block_z());
    let hi = BlockPos::new(c.min_block_x() + 15, 63, c.min_block_z() + 15);
    fill_with(&mut world, lo, hi, stone, false);
  }
  world.weather.raining = true;
  world.weather.thundering = true;
  let calls: usize = 600_000;
  let strikes = count_strikes(&mut world, &chunks, calls);
  let trials = (calls * chunks.len()) as f64;
  let mean = trials * 1.0e-5;
  let spread = 4.5 * mean.sqrt();
  if (strikes as f64 - mean).abs() > spread {
    f.push(format!(
      "storm strikes: want {mean:.1} +- {spread:.1} over {trials} \
       chunk ticks, got {strikes}"
    ));
  }
  world.weather.raining = false;
  let thunder_only = count_strikes(&mut world, &chunks, 150_000);
  expect_eq(&mut f, "strikes with thunder and no rain", thunder_only, 0);
  world.weather.raining = true;
  world.weather.thundering = false;
  let rain_only = count_strikes(&mut world, &chunks, 150_000);
  expect_eq(&mut f, "strikes with rain and no thunder", rain_only, 0);
  report("spec_1_5_6_lightning_chance", &f);
}

/// Spec 1.6.2: the sleep percentage default and the night skip.
#[test]
fn spec_1_6_2_night_skip() {
  let mut f = Vec::new();
  let rules = GameRules::new();
  expect_eq(&mut f, "sleep percentage", rules.sleep_percentage, 100);
  let rule = rules.get(GameRuleKey::SleepPercentage);
  expect_eq(
    &mut f,
    "sleep percentage value",
    rule,
    GameRuleValue::Int(100),
  );

  let mut world = World::new(6, Rng::new(6), Content::get());
  world.clock.set(13_000);
  world.skip_night();
  let total = world.clock.total_ticks;
  expect_eq(&mut f, "skip from night to next day", total, TICKS_PER_DAY);

  world.clock.set(3 * TICKS_PER_DAY + 13_000);
  world.skip_night();
  let total = world.clock.total_ticks;
  expect_eq(&mut f, "skip from day 3 to day 4", total, 4 * TICKS_PER_DAY);

  world.rules.advance_time = false;
  world.clock.set(13_000);
  world.skip_night();
  let total = world.clock.total_ticks;
  expect_eq(&mut f, "no skip with advance time off", total, 13_000);

  world.rules.advance_time = true;
  world.rules.update_weather = true;
  world.weather.raining = true;
  world.weather.thundering = true;
  world.skip_night();
  let kind = world.weather.kind();
  expect_eq(&mut f, "rain reset to clear", kind, WeatherKind::Clear);

  world.rules.update_weather = false;
  world.weather.raining = true;
  world.skip_night();
  expect_eq(
    &mut f,
    "rain kept with weather off",
    world.weather.raining,
    true,
  );
  report("spec_1_6_2_night_skip", &f);
}

/// Spec 1.7.1: 16 levels, sky light 15 straight down, one loss per block
/// sideways, brightness, and block light falloff from a source.
#[test]
fn spec_1_7_1_light_propagation() {
  let mut f = Vec::new();
  let mut nibbles = NibbleArray([0_u8; 2048]);
  for i in 0..4_096_usize {
    nibbles.set(i, (i % 16) as u8);
  }
  let bad = (0..4_096_usize)
    .filter(|&i| nibbles.get(i) != (i % 16) as u8)
    .count();
  expect_eq(&mut f, "16 levels round trip", bad, 0);
  let uniform = LightLayer::Uniform(15).get(7);
  expect_eq(&mut f, "uniform layer reads 15", uniform, 15);

  let home = ChunkPos::new(0, 0);
  let stone = state(BlockKind::Rock(RockKind::Stone));
  let open = loaded_world(0x171, &[home]);
  let deep = BlockPos::new(3, 50, 7);
  expect_eq(
    &mut f,
    "open sky straight down",
    open.sky_light(deep),
    Some(15),
  );

  // Nine chunks, so the light engine sees Full neighbours.
  let mut roof = loaded_world(0x172, &nine_chunks());
  let lo = BlockPos::new(4, 100, -16);
  let hi = BlockPos::new(11, 100, 31);
  fill_with(&mut roof, lo, hi, stone, false);
  settle_light(&mut roof);
  for x in 3..=12 {
    let shade = if (4..=11).contains(&x) {
      15 - (x - 3).min(12 - x)
    } else {
      15
    };
    let got = roof.sky_light(BlockPos::new(x, 99, 7));
    let want = Some(shade as u8);
    expect_eq(&mut f, &format!("sky light under roof x={x}"), got, want);
  }
  let above = roof.sky_light(BlockPos::new(7, 101, 7));
  expect_eq(&mut f, "sky light above roof", above, Some(15));

  roof.clock.set(18_000);
  let dark = roof.sky_darkening();
  for x in [3, 7, 12] {
    let p = BlockPos::new(x, 99, 7);
    let sky = roof.sky_light(p).expect("the roof column is loaded");
    let block = roof.block_light(p).expect("the roof column is loaded");
    let want = block.max(sky.saturating_sub(dark));
    let got = roof.brightness(p);
    expect_eq(&mut f, &format!("brightness at x={x}"), got, Some(want));
  }

  let mut lamp = loaded_world(0x173, &nine_chunks());
  let lantern = state(BlockKind::Lantern);
  let emit = i32::from(Content::get().blocks.info(lantern).emission);
  expect_eq(&mut f, "lantern emits at least 2", emit >= 2, true);
  // A lantern needs a solid support below, or it is removed on placement.
  let src = BlockPos::new(0, 40, 0);
  let support = BlockPos::new(0, 39, 0);
  fill_with(&mut lamp, support, support, stone, false);
  fill_with(&mut lamp, src, src, lantern, false);
  settle_light(&mut lamp);
  let placed = lamp.block(src);
  expect_eq(
    &mut f,
    "lantern stays on its support",
    placed,
    Some(lantern),
  );
  let got = lamp.block_light(src);
  expect_eq(&mut f, "lantern light at its cell", got, Some(emit as u8));
  for d in 1..=emit.min(15) {
    let got = lamp.block_light(BlockPos::new(d, 40, 0));
    let want = Some((emit - d).max(0) as u8);
    expect_eq(&mut f, &format!("block light {d} cells out"), got, want);
  }
  report("spec_1_7_1_light_propagation", &f);
}

/// One fluid source on a stone floor: queued delay, spread delay, loss.
fn fluid_case(
  f: &mut Vec<String>,
  name: &str,
  kind: BlockKind,
  fluid: FluidKind,
  delay: u64,
  loss: i32,
) {
  let home = ChunkPos::new(0, 0);
  let stone = state(BlockKind::Rock(RockKind::Stone));
  let mut world = loaded_world(0x522, &[home]);
  let lo = BlockPos::new(0, 63, 0);
  let hi = BlockPos::new(15, 63, 15);
  fill_with(&mut world, lo, hi, stone, false);
  let src = BlockPos::new(8, 64, 8);
  fill_with(&mut world, src, src, state(kind), false);
  let source = world.fluid(src).map(|s| (s.kind, s.is_source()));
  let want = Some((fluid, true));
  expect_eq(f, &format!("{name} source placed"), source, want);
  let game_time = world.game_time;
  let queued = world
    .scheduled_in(home)
    .iter()
    .find(|t| t.pos == src)
    .map(|t| t.due - game_time);
  expect_eq(f, &format!("{name} update queued"), queued, Some(delay));

  let probe = BlockPos::new(9, 64, 8);
  let mut first = None;
  for k in 1..=400_u64 {
    world.tick_clock();
    world.tick_blocks(&[home], &[]);
    if first.is_none() && world.fluid(probe).is_some() {
      first = Some(k);
    }
  }
  expect_eq(f, &format!("{name} first spread tick"), first, Some(delay));

  let reach = 7 / loss;
  for d in 1..=reach {
    for x in [8 - d, 8 + d] {
      let at = BlockPos::new(x, 64, 8);
      let got = world.fluid(at).map(|s| (s.kind, s.amount));
      let want = Some((fluid, (8 - loss * d) as u8));
      expect_eq(f, &format!("{name} amount {d} out, x={x}"), got, want);
    }
  }
  for x in [8 - reach - 1, 8 + reach + 1] {
    if (0..=15).contains(&x) {
      let empty = world.fluid(BlockPos::new(x, 64, 8)).is_none();
      expect_eq(f, &format!("{name} stops past reach, x={x}"), empty, true);
    }
  }
}

/// Spec 5.2.2: water and lava tick delays, loss per block, and reach.
#[test]
fn spec_5_2_2_fluid_spread() {
  let mut f = Vec::new();
  let water = (BlockKind::Water, FluidKind::Water);
  fluid_case(&mut f, "water", water.0, water.1, 5, 1);
  let lava = (BlockKind::Lava, FluidKind::Lava);
  fluid_case(&mut f, "lava", lava.0, lava.1, 30, 2);
  report("spec_5_2_2_fluid_spread", &f);
}

/// Spec 5.5.2: the fire update interval, ageing, cap, and removal rules.
#[test]
fn spec_5_5_2_fire_lifecycle() {
  let mut f = Vec::new();
  let home = ChunkPos::new(0, 0);
  let players = [Vec3::new(8.0, 64.0, 8.0)];
  let magma = state(BlockKind::MagmaBlock);
  let stone = state(BlockKind::Rock(RockKind::Stone));
  let probe = BlockPos::new(8, 64, 8);

  // Magma base: fires never burn out, so ageing and the cap are visible.
  let mut infinite = loaded_world(0x552, &[home]);
  let lo = BlockPos::new(0, 63, 0);
  let hi = BlockPos::new(15, 63, 15);
  fill_with(&mut infinite, lo, hi, magma, true);
  let mut cells = Vec::new();
  for x in 0..16 {
    for z in 0..16 {
      cells.push(BlockPos::new(x, 64, z));
    }
  }
  for (i, &p) in cells.iter().enumerate() {
    light_fire(&mut infinite, p, 30 + (i as u32 % 10));
  }
  for _ in 0..40 {
    infinite.tick_clock();
    infinite.tick_blocks(&[home], &players);
  }
  let ages: Vec<Option<u8>> =
    cells.iter().map(|&p| fire_age(&infinite, p)).collect();
  let left = ages.iter().filter(|a| a.is_some()).count();
  expect_eq(&mut f, "fires left after one update", left, 256);
  let other = ages
    .iter()
    .filter(|a| !matches!(a, Some(0) | Some(1)))
    .count();
  expect_eq(&mut f, "ages after one update are 0 or 1", other, 0);
  let aged = ages.iter().filter(|a| **a == Some(1)).count() as f64;
  let mean = 256.0 / 3.0;
  let spread = 4.5 * (256.0 * 2.0 / 9.0_f64).sqrt();
  if (aged - mean).abs() > spread {
    f.push(format!(
      "ageing share: want {mean:.1} +- {spread:.1} of 256, got {aged}"
    ));
  }

  let mut last = fire_due(&infinite, home, probe);
  let mut gaps = Vec::new();
  let mut prev_age = fire_age(&infinite, probe);
  let mut age_errs = 0_u32;
  for _ in 0..6_000 {
    infinite.tick_clock();
    infinite.tick_blocks(&[home], &players);
    let due = fire_due(&infinite, home, probe);
    if due != last {
      if let (Some(new), Some(old)) = (due, last) {
        gaps.push(new - old);
      }
      last = due;
    }
    let age = fire_age(&infinite, probe);
    match (prev_age, age) {
      (Some(p), Some(a)) if a < p || a > p + 1 || a > 15 => age_errs += 1,
      (Some(_), None) => age_errs += 1,
      _ => {}
    }
    prev_age = age;
  }
  expect_eq(&mut f, "update gaps observed", gaps.len() >= 50, true);
  let bad_gaps = gaps.iter().filter(|&&g| !(30..=39).contains(&g)).count();
  expect_eq(&mut f, "gaps between updates in 30..39", bad_gaps, 0);
  let cap = fire_age(&infinite, probe);
  expect_eq(&mut f, "magma fire age cap", cap, Some(15));
  let alive = cells.iter().filter(|&&p| fire_age(&infinite, p).is_some());
  expect_eq(&mut f, "magma fires never burn out", alive.count(), 256);
  expect_eq(&mut f, "age steps of 0 or 1", age_errs, 0);

  // Stone base with no flammable neighbours, and an unsupported cell.
  let mut stony = loaded_world(0x553, &[home]);
  let lo = BlockPos::new(0, 63, 0);
  let hi = BlockPos::new(15, 63, 15);
  fill_with(&mut stony, lo, hi, stone, false);
  let burning = BlockPos::new(2, 64, 2);
  let unsupported = BlockPos::new(12, 70, 12);
  light_fire(&mut stony, burning, 30);
  light_fire(&mut stony, unsupported, 30);
  let mut max_age = 0_u8;
  let mut gone_at = None;
  for t in 1..=3_000_u64 {
    stony.tick_clock();
    stony.tick_blocks(&[home], &players);
    match fire_age(&stony, burning) {
      Some(a) => max_age = max_age.max(a),
      None => {
        gone_at = gone_at.or(Some(t));
      }
    }
    if t == 29 {
      let here = fire_age(&stony, unsupported).is_some();
      expect_eq(&mut f, "unsupported fire before its update", here, true);
    }
    if t == 30 {
      let here = fire_age(&stony, unsupported).is_some();
      expect_eq(&mut f, "unsupported fire at its update", here, false);
    }
  }
  expect_eq(&mut f, "stone fire age while lit <= 3", max_age <= 3, true);
  expect_eq(&mut f, "stone fire burns out", gone_at.is_some(), true);

  // No player near: fire is not processed at all.
  let mut quiet = loaded_world(0x554, &[home]);
  let idle = BlockPos::new(5, 70, 5);
  light_fire(&mut quiet, idle, 30);
  for _ in 0..100 {
    quiet.tick_clock();
    quiet.tick_blocks(&[home], &[]);
  }
  expect_eq(
    &mut f,
    "fire ignored with no player",
    fire_age(&quiet, idle),
    Some(0),
  );

  // Rain on magma fires at age 0: 20 percent go out at their update.
  let mut rainy = loaded_world(0x555, &[home]);
  fill_with(&mut rainy, lo, hi, magma, true);
  for (i, &p) in cells.iter().enumerate() {
    light_fire(&mut rainy, p, 30 + (i as u32 % 10));
  }
  rainy.weather.raining = true;
  let wet = rainy.is_raining_at(probe);
  expect_eq(&mut f, "rain falls on the fire cell", wet, true);
  for _ in 0..40 {
    rainy.tick_clock();
    rainy.tick_blocks(&[home], &players);
  }
  let after: Vec<Option<u8>> =
    cells.iter().map(|&p| fire_age(&rainy, p)).collect();
  let out = after.iter().filter(|a| a.is_none()).count() as f64;
  let mean = 256.0 * 0.2;
  let spread = 4.5 * (256.0 * 0.2 * 0.8_f64).sqrt();
  if (out - mean).abs() > spread {
    f.push(format!(
      "rain extinguish share: want {mean:.1} +- {spread:.1} of 256, \
       got {out}"
    ));
  }
  let too_old = after
    .iter()
    .filter(|a| matches!(a, Some(x) if *x > 1))
    .count();
  expect_eq(&mut f, "survivors aged 0 or 1", too_old, 0);
  report("spec_5_5_2_fire_lifecycle", &f);
}

/// Spec 5.6.2: reach, keep and destroy modes, drop decay, exposure, fire.
#[test]
fn spec_5_6_2_explosion_steps() {
  let mut f = Vec::new();
  let stone = state(BlockKind::Rock(RockKind::Stone));
  let dirt = state(BlockKind::Dirt);
  let centre = Vec3::new(8.5, 70.5, 8.5);
  let centre_cell = BlockPos::new(8, 70, 8);

  // Step 2: no cell beyond 1.3 R rays of 0.3 blocks, 0.225 lost each.
  let mut world = blob_world(0x562, stone);
  let mode = ExplosionInteraction::Destroy;
  let plan = world.plan_explosion(blast(centre, 4.0, false, mode));
  let limit = 1.3 * 4.0 * 0.3 / 0.225 + 0.87;
  let far = plan
    .blocks
    .iter()
    .filter(|&&p| cell_distance(p, centre) > limit)
    .count();
  expect_eq(&mut f, "cells beyond blast reach", far, 0);
  let in_plan = plan.blocks.contains(&centre_cell);
  expect_eq(&mut f, "centre cell in plan", in_plan, true);
  let planned = plan.blocks.clone();
  let outcome = world.apply_explosion(plan);
  let air = planned
    .iter()
    .all(|&p| world.block(p) == Some(BlockStateId::AIR));
  expect_eq(&mut f, "planned cells left as air", air, true);
  let destroyed = sorted(outcome.destroyed.clone());
  expect_eq(&mut f, "destroyed equals plan", destroyed, sorted(planned));

  // Keep lists nothing and changes nothing.
  let mut keep = blob_world(0x563, stone);
  let kept = keep.plan_explosion(blast(
    centre,
    4.0,
    false,
    ExplosionInteraction::Keep,
  ));
  expect_eq(&mut f, "keep plans no cells", kept.blocks.is_empty(), true);
  let kept_out = keep.apply_explosion(kept);
  expect_eq(
    &mut f,
    "keep destroys nothing",
    kept_out.destroyed.is_empty(),
    true,
  );
  let still = keep.block(centre_cell);
  expect_eq(&mut f, "keep leaves stone", still, Some(stone));

  // Step 3: exposure is 1 in open air and 0 behind a full wall.
  let home = ChunkPos::new(0, 0);
  let open = loaded_world(0x564, &[home]);
  let eye = Vec3::new(8.5, 100.5, 8.5);
  let target =
    Aabb::new(Vec3::new(13.0, 100.0, 8.0), Vec3::new(14.0, 101.0, 9.0));
  let exposed = f64::from(open.explosion_exposure(eye, target));
  expect_near(&mut f, "exposure in open air", exposed, 1.0, TOL);
  let mut walled = loaded_world(0x565, &[home]);
  let wall_lo = BlockPos::new(10, 90, 0);
  let wall_hi = BlockPos::new(10, 110, 15);
  fill_with(&mut walled, wall_lo, wall_hi, stone, false);
  let shaded = f64::from(walled.explosion_exposure(eye, target));
  expect_near(&mut f, "exposure behind wall", shaded, 0.0, TOL);

  // Step 4: with drop decay about 1 drop in R is kept (R = 8 here).
  let centre8 = Vec3::new(8.5, 70.5, 8.5);
  let mut full = blob_world(0x566, dirt);
  let mut decay = blob_world(0x566, dirt);
  let fp = full.plan_explosion(blast(centre8, 8.0, false, mode));
  let dmode = ExplosionInteraction::DestroyWithDecay;
  let dp = decay.plan_explosion(blast(centre8, 8.0, false, dmode));
  expect_eq(
    &mut f,
    "same plan in both modes",
    fp.blocks == dp.blocks,
    true,
  );
  let fo = full.apply_explosion(fp);
  let dout = decay.apply_explosion(dp);
  expect_eq(
    &mut f,
    "one drop per dirt cell",
    fo.drops.len(),
    fo.destroyed.len(),
  );
  let drops = fo.drops.len() as f64;
  let kept_drops = dout.drops.len() as f64;
  let mean = drops / 8.0;
  let spread = 4.5 * (drops * (1.0 / 8.0) * (7.0 / 8.0)).sqrt();
  if drops < 200.0 || (kept_drops - mean).abs() > spread {
    f.push(format!(
      "kept drops: want {mean:.1} +- {spread:.1} of {drops}, \
       got {kept_drops}"
    ));
  }

  // Step 5: a destroyed cell over solid ground catches fire 1 in 3.
  let mut layer = layer_world(0x567);
  let source = Vec3::new(8.5, 66.5, 8.5);
  let lp = layer.plan_explosion(blast(source, 8.0, true, mode));
  let lo = layer.apply_explosion(lp);
  let mut eligible = 0_usize;
  let mut lit = 0_usize;
  let mut stray = 0_usize;
  for &p in &lo.destroyed {
    let below = p.add(0, -1, 0);
    let on_solid = layer.block(below).is_some_and(is_full);
    let now = layer.block(p).expect("the destroyed cell is loaded");
    let burning = Content::get().blocks.kind_of(now) == BlockKind::Fire;
    if on_solid {
      eligible += 1;
      if burning {
        lit += 1;
      }
    } else if burning {
      stray += 1;
    }
  }
  expect_eq(&mut f, "fire only over solid cells", stray, 0);
  let mean = eligible as f64 / 3.0;
  let spread = 4.5 * (eligible as f64 * (1.0 / 3.0) * (2.0 / 3.0)).sqrt();
  if eligible < 60 || (lit as f64 - mean).abs() > spread {
    f.push(format!(
      "fire share: want {mean:.1} +- {spread:.1} of {eligible}, got {lit}"
    ));
  }
  report("spec_5_6_2_explosion_steps", &f);
}
