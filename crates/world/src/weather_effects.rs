//! Weather on light, temperature, ice, snow, and lightning (Spec 1.5.4
//! to 1.5.6); free functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::clock::NIGHT_SKY;
use crate::{HeightmapKind, Weather, World, WorldEvent};
use haiku_content::{
  Biome, BlockKind, BlockStateId, FluidKind, Precipitation, PropertyKey,
  TemperatureModifier,
};
use haiku_core::{BlockPos, ChunkPos, Direction, CHUNK_WIDTH};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Rain blends the sky light level toward 4 by this (Spec 1.5.4
/// (L245)).
pub(crate) const RAIN_BLEND: f64 = 0.3125;

/// Thunder blends the sky light level toward 4 by this (Spec 1.5.4
/// (L245)).
pub(crate) const THUNDER_BLEND: f64 = 0.52734375;

/// Temperature drops above sea level plus this (Spec 1.5.5 (L250)).
const LAPSE_START: i32 = 17;

/// Temperature drop per lapse unit: 0.05 / 40 (Spec 1.5.5 (L250)).
const LAPSE_PER_UNIT: f32 = 0.05 / 40.0;

/// The noise term of the lapse is the noise value times 8 (Spec 1.5.5
/// (L250)).
const LAPSE_NOISE_SCALE: f32 = 8.0;

/// Blocks per unit of the lapse noise. Our own tunable (R84): the spec
/// says only "a smooth noise value".
const LAPSE_NOISE_WAVELENGTH: f64 = 8.0;

/// Frozen biomes have warm patches of about 0.2 (Spec 2.6 (L613),
/// inferred there).
const FROZEN_PATCH_TEMPERATURE: f32 = 0.2;

/// Patch noise above this makes a warm patch. Our own tunable (R84).
const FROZEN_PATCH_THRESHOLD: f64 = 0.4;

/// Blocks per unit of the patch noise. Our own tunable (R84).
const FROZEN_PATCH_WAVELENGTH: f64 = 24.0;

/// Offset that keeps the patch noise apart from the lapse noise. Our
/// own tunable (R84).
const FROZEN_PATCH_OFFSET: f64 = 1_000.0;

/// Water freezes below this temperature (Spec 1.5.5 (L253)).
const FREEZE_BELOW: f32 = 0.15;

/// Ice and snow form only below this block light (Spec 1.5.5 (L253),
/// 1.7.2 (L303)).
const FORM_LIGHT_BELOW: u8 = 10;

/// Chance 1 in 48 per chunk per tick of an ice and snow roll (Spec
/// 1.5.5 (L252)).
const ICE_SNOW_ROLL: u32 = 48;

/// Chance 1 in 100,000 per chunk per tick of a lightning attempt
/// during a storm (Spec 1.5.6 (L260)).
const LIGHTNING_ROLL: u32 = 100_000;

/// A Lightning Rod within this many blocks takes the strike (Spec
/// 1.5.6 (L261)).
const ROD_RANGE: i64 = 128;

/// The most snow layers in one cell (Spec 1.5.5 (L254)).
const MAX_SNOW_LAYERS: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The sky light level after weather: blended toward 4 by 0.3125
/// times the rain level, or 0.52734375 times the thunder level when
/// that is stronger (Spec 1.5.4 (L245)).
pub(crate) fn sky_level(clock_level: f64, weather: &Weather) -> f64 {
  let rain = f64::from(weather.rain(1.0));
  let thunder = f64::from(weather.thunder(1.0));
  let blend = (RAIN_BLEND * rain).max(THUNDER_BLEND * thunder);
  clock_level + (NIGHT_SKY - clock_level) * blend
}

/// The temperature at `pos` in `biome` (Spec 1.5.5 (L250)).
pub(crate) fn temperature(w: &World, biome: Biome, pos: BlockPos) -> f32 {
  let def = w.content().biome(biome);
  let mut t = def.temperature;
  let (x, z) = (f64::from(pos.x), f64::from(pos.z));
  if def.temperature_modifier == TemperatureModifier::Frozen {
    let n = w.climate().sample2(
      x / FROZEN_PATCH_WAVELENGTH + FROZEN_PATCH_OFFSET,
      z / FROZEN_PATCH_WAVELENGTH + FROZEN_PATCH_OFFSET,
    );
    if n > FROZEN_PATCH_THRESHOLD {
      t = FROZEN_PATCH_TEMPERATURE;
    }
  }
  let start = w.dimension.sea_level + LAPSE_START;
  if pos.y > start {
    let noise = w
      .climate()
      .sample2(x / LAPSE_NOISE_WAVELENGTH, z / LAPSE_NOISE_WAVELENGTH)
      as f32;
    let above = (pos.y - start) as f32;
    t -= (noise * LAPSE_NOISE_SCALE + above) * LAPSE_PER_UNIT;
  }
  t
}

/// The per-chunk weather rolls of section 5 step 6: lightning, then
/// ice and snow (Spec 1.5.5 (L252), 1.5.6 (L260)).
pub(crate) fn chunk_weather(w: &mut World, pos: ChunkPos) {
  if !w.dimension.has_weather {
    return;
  }
  let storm = w.weather.raining && w.weather.thundering;
  if storm && w.rng().below(LIGHTNING_ROLL) == 0 {
    let surface = random_surface(w, pos);
    let target = strike_target(w, surface);
    w.emit(WorldEvent::LightningCandidate { pos: target });
  }
  if w.rng().below(ICE_SNOW_ROLL) == 0 {
    let surface = random_surface(w, pos);
    freeze(w, surface.offset(Direction::Down));
    snow(w, surface);
  }
}

/// The air cell on top of a random column of chunk `pos`.
fn random_surface(w: &mut World, pos: ChunkPos) -> BlockPos {
  let x = pos.min_block_x() + w.rng().below(CHUNK_WIDTH as u32) as i32;
  let z = pos.min_block_z() + w.rng().below(CHUNK_WIDTH as u32) as i32;
  let top = w
    .height(HeightmapKind::MotionBlocking, x, z)
    .expect("ticking chunks are loaded");
  BlockPos::new(x, top, z)
}

/// The strike point for a surface position: just above the closest
/// Lightning Rod within 128 blocks, else the surface (Spec 1.5.6
/// (L261)).
pub(crate) fn strike_target(w: &World, surface: BlockPos) -> BlockPos {
  match w.closest_rod(surface, ROD_RANGE) {
    Some(rod) => rod.offset(Direction::Up),
    None => surface,
  }
}

/// Still water at an edge freezes in a cold, dark enough spot (Spec
/// 1.5.5 step 1 (L253)).
pub(crate) fn freeze(w: &mut World, pos: BlockPos) {
  if !w.is_loaded(pos) {
    return;
  }
  let s = w.block(pos).expect("loaded");
  let still = w.kind_of(s) == BlockKind::Water
    && w.fluid(pos).is_some_and(|f| f.is_source());
  if !still {
    return;
  }
  let cold = w.temperature(pos).is_some_and(|t| t < FREEZE_BELOW);
  let dark = w.block_light(pos).is_some_and(|l| l < FORM_LIGHT_BELOW);
  let edge = Direction::HORIZONTAL.iter().any(|&d| {
    let n = pos.offset(d);
    w.is_loaded(n) && !w.fluid(n).is_some_and(|f| f.kind == FluidKind::Water)
  });
  if cold && dark && edge {
    let ice = w.state_of(BlockKind::Ice);
    w.put(pos, ice);
  }
}

/// Snowfall adds a layer on the surface, up to the snow accumulation
/// rule and 8 (Spec 1.5.5 step 2 (L254)).
pub(crate) fn snow(w: &mut World, pos: BlockPos) {
  let rule = w.rules.snow_accumulation_height.min(MAX_SNOW_LAYERS);
  if rule <= 0 || !w.weather.raining || !w.is_loaded(pos) {
    return;
  }
  if w.precipitation(pos) != Some(Precipitation::Snow) {
    return;
  }
  // A thin layer does not block motion, so the column top may be the
  // layer itself or the cell above it.
  for cell in [pos, pos.offset(Direction::Down)] {
    if w.kind_at(cell) == Some(BlockKind::SnowLayer) {
      let s = w.block(cell).expect("loaded");
      let layers = i32::from(w.value(s, PropertyKey::Layers));
      if layers < rule {
        w.put(cell, w.with(s, PropertyKey::Layers, layers as u8 + 1));
      }
      return;
    }
  }
  if w.block(pos) != Some(BlockStateId::AIR) {
    return;
  }
  let layer = w.state_of(BlockKind::SnowLayer);
  let dark = w.block_light(pos).is_some_and(|l| l < FORM_LIGHT_BELOW);
  if dark && w.can_survive(layer, pos) {
    w.put(pos, layer);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use crate::{GameRuleKey, GameRuleValue, WeatherKind};
  use haiku_content::CopperStage;
  use haiku_core::Rng;

  fn make_cold(w: &mut World) {
    for pos in w.chunk_positions() {
      let chunk = w.chunk_mut(pos).expect("loaded");
      for cz in 0..4 {
        for cx in 0..4 {
          chunk.set_biome(cx, cz, Biome::SnowyPlains);
        }
      }
    }
  }

  fn raining(w: &mut World) {
    let mut rng = Rng::new(5);
    w.weather.set(WeatherKind::Rain, Some(100_000), &mut rng);
  }

  #[test]
  fn spec_1_5_4_rain_and_thunder_blend_toward_4() {
    let mut rng = Rng::new(1);
    let mut w = Weather::new(&mut rng);
    assert_eq!(sky_level(15.0, &w), 15.0);
    w.set(WeatherKind::Rain, Some(10), &mut rng);
    w.rain_level = 1.0;
    assert_eq!(sky_level(15.0, &w), 15.0 - 11.0 * 0.3125);
    w.set(WeatherKind::Thunder, Some(10), &mut rng);
    w.thunder_level = 1.0;
    assert_eq!(sky_level(15.0, &w), 15.0 - 11.0 * 0.52734375);
    assert_eq!(sky_level(4.0, &w), 4.0);
    // Thunder equals two rain blends in a row: 1 - (1 - 0.3125)^2.
    assert_eq!(1.0 - (1.0 - RAIN_BLEND).powi(2), THUNDER_BLEND);
  }

  #[test]
  fn spec_1_5_5_temperature_drops_above_sea_level_plus_17() {
    let w = flat_world();
    let base = w.content().biome(Biome::Plains).temperature;
    let low = w.temperature(BlockPos::new(5, 80, 5)).expect("loaded");
    assert_eq!(low, base);
    let high = w.temperature(BlockPos::new(5, 120, 5)).expect("loaded");
    // 40 blocks above the start: 0.05 to 0.06 colder with the noise
    // term of at most 8 units.
    let drop = base - high;
    assert!((0.04..=0.061).contains(&drop), "{drop}");
  }

  #[test]
  fn spec_1_5_5_snow_below_0_15() {
    let mut w = flat_world();
    let p = BlockPos::new(3, SURFACE + 1, 3);
    assert_eq!(w.precipitation(p), Some(Precipitation::Rain));
    make_cold(&mut w);
    assert_eq!(w.precipitation(p), Some(Precipitation::Snow));
  }

  #[test]
  fn spec_1_5_5_edge_water_freezes_when_cold_and_dark() {
    let mut w = flat_world();
    make_cold(&mut w);
    let p = BlockPos::new(3, SURFACE, 3);
    put_kind(&mut w, p, BlockKind::Water);
    freeze(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::Ice));
  }

  #[test]
  fn spec_1_5_5_inner_water_and_warm_water_stay_liquid() {
    let mut w = flat_world();
    let p = BlockPos::new(3, SURFACE, 3);
    put_kind(&mut w, p, BlockKind::Water);
    freeze(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::Water));
    make_cold(&mut w);
    for d in Direction::HORIZONTAL {
      put_kind(&mut w, p.offset(d), BlockKind::Water);
    }
    freeze(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::Water));
  }

  #[test]
  fn spec_1_5_5_snow_builds_to_the_accumulation_rule() {
    let mut w = flat_world();
    make_cold(&mut w);
    raining(&mut w);
    let p = BlockPos::new(3, SURFACE + 1, 3);
    snow(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::SnowLayer));
    snow(&mut w, p);
    let s = w.block(p).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Layers), 1, "default rule is 1");
    w.rules
      .set(GameRuleKey::SnowAccumulationHeight, GameRuleValue::Int(3))
      .expect("in range");
    for _ in 0..5 {
      let top = w
        .height(HeightmapKind::MotionBlocking, p.x, p.z)
        .expect("loaded");
      snow(&mut w, BlockPos::new(p.x, top, p.z));
    }
    let s = w.block(p).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Layers), 3);
  }

  #[test]
  fn spec_1_5_5_rule_0_disables_snow() {
    let mut w = flat_world();
    make_cold(&mut w);
    raining(&mut w);
    w.rules.snow_accumulation_height = 0;
    let p = BlockPos::new(3, SURFACE + 1, 3);
    snow(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
  }

  #[test]
  fn spec_1_5_6_a_rod_within_128_takes_the_strike() {
    let mut w = flat_world();
    let surface = BlockPos::new(0, SURFACE + 1, 0);
    assert_eq!(strike_target(&w, surface), surface);
    let rod = BlockPos::new(20, SURFACE + 1, 20);
    put_kind(
      &mut w,
      rod,
      BlockKind::LightningRod(CopperStage::Unaffected),
    );
    assert_eq!(strike_target(&w, surface), rod.offset(Direction::Up));
    let far = BlockPos::new(500, SURFACE + 1, 0);
    assert_eq!(strike_target(&w, far), far);
  }

  #[test]
  fn spec_1_5_6_lightning_only_in_storms_at_1_in_100000() {
    assert_eq!(LIGHTNING_ROLL, 100_000);
    assert_eq!(ICE_SNOW_ROLL, 48);
    let mut w = flat_world();
    let chunk = ChunkPos::new(0, 0);
    for _ in 0..10_000 {
      chunk_weather(&mut w, chunk);
    }
    assert!(!w
      .drain_events()
      .iter()
      .any(|e| matches!(e, WorldEvent::LightningCandidate { .. })));
  }
}
