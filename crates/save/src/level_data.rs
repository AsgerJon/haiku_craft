//! LevelData: the level settings record (Spec 11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, DimensionId,
  VersionInfo,
};
use haiku_player::GameMode;
use haiku_world::{Clock, Difficulty, GameRules, Weather};

use crate::version_entry::VersionEntry;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The level settings record of one world (Spec 11.5.1).
///
/// Stored as `level.dat` with a copy of the previous save. Weather is
/// restored at full intensity when decoded (Spec 1.5.2, architecture
/// section 3.8).
#[derive(Clone, Debug, PartialEq)]
pub struct LevelData {
  /// The name shown in the world list.
  pub world_name: String,
  /// The world seed.
  pub seed: i64,
  /// The game time in ticks.
  pub game_time: u64,
  /// The day clock.
  pub clock: Clock,
  /// Rain and thunder state and their countdowns.
  pub weather: Weather,
  /// The world spawn point.
  pub spawn: BlockPos,
  /// The spawn angle in degrees.
  pub spawn_angle: f32,
  /// The mode a new player joins in.
  pub default_game_mode: GameMode,
  /// The difficulty.
  pub difficulty: Difficulty,
  /// Whether the difficulty is locked against changes.
  pub difficulty_locked: bool,
  /// Whether commands are allowed.
  pub commands_allowed: bool,
  /// The game rules.
  pub rules: GameRules,
  /// Unix time in milliseconds when the world was last played.
  pub last_played_ms: u64,
  /// Every version that has opened this world, oldest first.
  pub version_history: Vec<VersionEntry>,
  /// The dimension the player is in (R249). A level written before
  /// R249 has none and reads as the Overworld.
  pub dimension: DimensionId,
  /// The Nether Portals travel knows, by dimension and the corner of
  /// their opening: the game's registered portal markers (Spec 1.3.5
  /// (L157), R249). A level written before R249 reads as none.
  pub portals: Vec<(DimensionId, BlockPos)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LevelData {
  /// Adds this build to the version history unless it is listed.
  ///
  /// Listing is by version id, so each version appears once (Spec 11.1,
  /// 11.9).
  pub fn record_build(&mut self) {
    let build = VersionInfo::CURRENT;
    if self.version_history.iter().any(|e| e.id == build.id) {
      return;
    }
    self.version_history.push(VersionEntry {
      name: build.name.to_string(),
      id: build.id.to_string(),
      series: build.series.to_string(),
      stable: build.stable,
      data_version: build.data_version,
    });
  }
}

impl Codec for LevelData {
  fn encode(&self, w: &mut BinWriter) {
    w.str(&self.world_name);
    w.i64(self.seed);
    w.u64(self.game_time);
    Codec::encode(&self.clock, w);
    Codec::encode(&self.weather, w);
    Codec::encode(&self.spawn, w);
    w.f32(self.spawn_angle);
    w.u8(self.default_game_mode.id());
    Codec::encode(&self.difficulty, w);
    w.bool(self.difficulty_locked);
    w.bool(self.commands_allowed);
    Codec::encode(&self.rules, w);
    w.u64(self.last_played_ms);
    w.u32(count_of(self.version_history.len()));
    for entry in &self.version_history {
      encode_version(entry, w);
    }
    // R249 fields, last so that an older level reads without them.
    Codec::encode(&self.dimension, w);
    w.u32(portal_count(self.portals.len()));
    for (dimension, corner) in &self.portals {
      Codec::encode(dimension, w);
      Codec::encode(corner, w);
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<LevelData, CodecError> {
    let world_name = r.str(r.remaining())?.to_string();
    let seed = r.i64()?;
    let game_time = r.u64()?;
    let clock = <Clock as Codec>::decode(r)?;
    let weather = <Weather as Codec>::decode(r)?;
    let spawn = <BlockPos as Codec>::decode(r)?;
    let spawn_angle = r.f32()?;
    let mode_id = r.u8()?;
    let default_game_mode =
      GameMode::from_id(mode_id).ok_or(CodecError::InvalidValue {
        what: "default game mode",
        value: u64::from(mode_id),
      })?;
    let difficulty = <Difficulty as Codec>::decode(r)?;
    let difficulty_locked = r.bool()?;
    let commands_allowed = r.bool()?;
    let rules = <GameRules as Codec>::decode(r)?;
    let last_played_ms = r.u64()?;
    let mut version_history = Vec::new();
    for _ in 0..r.u32()? {
      version_history.push(decode_version(r)?);
    }
    let mut dimension = DimensionId::Overworld;
    let mut portals = Vec::new();
    if r.remaining() > 0 {
      dimension = <DimensionId as Codec>::decode(r)?;
      for _ in 0..r.u32()? {
        let at = <DimensionId as Codec>::decode(r)?;
        portals.push((at, <BlockPos as Codec>::decode(r)?));
      }
    }
    Ok(LevelData {
      world_name,
      seed,
      game_time,
      clock,
      weather,
      spawn,
      spawn_angle,
      default_game_mode,
      difficulty,
      difficulty_locked,
      commands_allowed,
      rules,
      last_played_ms,
      version_history,
      dimension,
      portals,
    })
  }
}

/// Writes one version history entry.
fn encode_version(entry: &VersionEntry, w: &mut BinWriter) {
  w.str(&entry.name);
  w.str(&entry.id);
  w.str(&entry.series);
  w.bool(entry.stable);
  w.u32(entry.data_version);
}

/// Reads one version history entry written by `encode_version`.
fn decode_version(
  r: &mut BinReader<'_>,
) -> Result<VersionEntry, CodecError> {
  Ok(VersionEntry {
    name: r.str(r.remaining())?.to_string(),
    id: r.str(r.remaining())?.to_string(),
    series: r.str(r.remaining())?.to_string(),
    stable: r.bool()?,
    data_version: r.u32()?,
  })
}

/// A count of portals as the `u32` the record stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn portal_count(n: usize) -> u32 {
  u32::try_from(n).expect("a level knows fewer than 2^32 portals")
}

/// A count of history entries as the `u32` the record stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_of(n: usize) -> u32 {
  u32::try_from(n).expect("a version history holds fewer than 2^32 rows")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rng;

  fn sample() -> LevelData {
    let mut rng = Rng::new(11);
    LevelData {
      world_name: "Test World".to_string(),
      seed: -4_242,
      game_time: 99_000,
      clock: Clock::new(),
      weather: Weather::new(&mut rng),
      spawn: BlockPos::new(8, 70, -12),
      spawn_angle: 45.5,
      default_game_mode: GameMode::Creative,
      difficulty: Difficulty::Hard,
      difficulty_locked: true,
      commands_allowed: true,
      rules: GameRules::new(),
      last_played_ms: 1_700_000_000_000,
      version_history: vec![VersionEntry {
        name: "26.3".to_string(),
        id: "26.3".to_string(),
        series: "main".to_string(),
        stable: true,
        data_version: 5_023,
      }],
      dimension: DimensionId::Nether,
      portals: vec![
        (DimensionId::Overworld, BlockPos::new(1, 70, 2)),
        (DimensionId::Nether, BlockPos::new(0, 40, 0)),
      ],
    }
  }

  #[test]
  fn r249_a_level_without_the_dimension_fields_reads_as_the_overworld() {
    let mut level = sample();
    level.dimension = DimensionId::Overworld;
    level.portals.clear();
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let mut bytes = w.into_bytes();
    // An older level ends before the R249 fields: a dimension byte and a
    // zero portal count.
    bytes.truncate(bytes.len() - 5);
    let mut r = BinReader::new(&bytes);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, level);
  }

  #[test]
  fn spec_11_5_1_level_round_trips() {
    let level = sample();
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, level);
  }

  #[test]
  fn spec_11_5_1_weather_is_restored_at_full_intensity() {
    let mut level = sample();
    level.weather.raining = true;
    level.weather.rain_level = 0.25;
    level.weather.prev_rain_level = 0.25;
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    assert!(back.weather.raining);
    assert_eq!(back.weather.rain_level, 1.0);
    assert_eq!(back.weather.prev_rain_level, 1.0);
  }

  #[test]
  fn spec_11_5_1_unknown_game_mode_is_refused() {
    let mut w = BinWriter::new();
    w.str("world");
    w.i64(0);
    w.u64(0);
    Codec::encode(&Clock::new(), &mut w);
    Codec::encode(&Weather::new(&mut Rng::new(1)), &mut w);
    Codec::encode(&BlockPos::new(0, 0, 0), &mut w);
    w.f32(0.0);
    w.u8(9);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(
      <LevelData as Codec>::decode(&mut r),
      Err(CodecError::InvalidValue {
        what: "default game mode",
        value: 9,
      })
    );
  }

  #[test]
  fn record_build_lists_this_build_once() {
    let mut level = sample();
    level.version_history.clear();
    level.record_build();
    level.record_build();
    assert_eq!(level.version_history.len(), 1);
    assert_eq!(level.version_history[0].id, VersionInfo::CURRENT.id);
    assert_eq!(level.version_history[0].data_version, 5_024);
  }
}
