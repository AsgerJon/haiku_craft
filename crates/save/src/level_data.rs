//! LevelData: the level settings record (Spec 11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, DimensionId,
  DragonRecord, VersionInfo,
};
use haiku_player::GameMode;
use haiku_world::{Clock, Difficulty, GameRules, Weather, WorldType};

use crate::dream_record::DreamRecord;
use crate::end_record::EndRecord;
use crate::stronghold_record::StrongholdRecord;
use crate::version_entry::VersionEntry;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The byte before the creation time in the record (R550). It differs
/// from the form byte of the stronghold record, which takes its place in
/// a level without a creation time.
const CREATED_TAG: u8 = 0xC7;

/// The byte before the game rules that were added after the first 28
/// (R573). It differs from the tag above and from the form byte of the
/// stronghold record, which takes its place in a level without the field.
const ADDED_RULES_TAG: u8 = 0xC8;

/// The byte before the record of the End ships (R604). It differs from the
/// tags above and from the form byte of the stronghold record, which takes
/// its place in a level without the field.
const END_TAG: u8 = 0xC9;

/// The byte before the record of the dreams (R618; APPROX, our own). It
/// differs from the tags above and from the form byte of the stronghold
/// record, which takes its place in a level without the field.
const DREAM_TAG: u8 = 0xCA;

/// The byte before the world type (R665; APPROX, our own). It differs from
/// the tags above and from the form byte of the stronghold record, which
/// takes its place in a level without the field.
const WORLD_TYPE_TAG: u8 = 0xCB;
/// The byte before the record of the dragon (R640; APPROX, our own). It
/// differs from the tags above and from the form byte of the stronghold
/// record, which takes its place in a level without the field.
const DRAGON_TAG: u8 = 0xCC;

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
  /// Unix time in milliseconds when the world was created (R550), or
  /// `None` for a world made before this was kept.
  pub created_ms: Option<u64>,
  /// Every version that has opened this world, oldest first.
  pub version_history: Vec<VersionEntry>,
  /// The dimension the player is in (R249). A level written before
  /// R249 has none and reads as the Overworld.
  pub dimension: DimensionId,
  /// The Nether Portals travel knows, by dimension and the corner of
  /// their opening: the game's registered portal markers (Spec 1.3.5
  /// (L157), R249). A level written before R249 reads as none.
  pub portals: Vec<(DimensionId, BlockPos)>,
  /// What the world remembers of its strongholds: credits, paid
  /// rewards, revealed portals and kits (R532). It is kept across
  /// dimension changes, since the sanctuary is in the Nether and the
  /// levels in the Overworld. A level written before R532 has none and
  /// reads as an empty record.
  pub strongholds: StrongholdRecord,
  /// What the world remembers of its End ships and of their harbour
  /// (R604). A level written before R604, or one that has nothing to
  /// remember, holds no such field and reads as an empty record.
  pub end: EndRecord,
  /// What the world remembers of the dreams of its player (R618). A level
  /// written before R618, or one in which nobody has dreamed, holds no such
  /// field and reads as an empty record.
  pub dream: DreamRecord,
  /// The type that was chosen when the world was created, which never
  /// changes (R665). A level written before R665, and one of the normal
  /// type, holds no such field and reads as a normal world.
  pub world_type: WorldType,
  /// Where the story of the dragon stands (R640). A level written before
  /// R640, or one whose player has not been in the End since, holds no such
  /// field and reads as an untouched record.
  pub dragon: DragonRecord,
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
    // R550 field. A world that has none writes nothing here, so its file
    // keeps the older form.
    if let Some(created) = self.created_ms {
      w.u8(CREATED_TAG);
      w.u64(created);
    }
    // R573 field: the rules that the positional form above does not hold,
    // behind a tag and with a count. An older level has none.
    w.u8(ADDED_RULES_TAG);
    self.rules.encode_added(w);
    // R604 field. A level that has nothing to say of an End ship writes
    // nothing here and keeps its bytes.
    if !self.end.is_empty() {
      w.u8(END_TAG);
      Codec::encode(&self.end, w);
    }
    // R618 field. A level in which nobody has dreamed keeps its bytes too.
    if !self.dream.is_empty() {
      w.u8(DREAM_TAG);
      Codec::encode(&self.dream, w);
    }
    // R665 field. A normal world keeps its bytes, and an older build
    // refuses one of another type, whose land it would not go on with.
    if self.world_type != WorldType::Normal {
      w.u8(WORLD_TYPE_TAG);
      Codec::encode(&self.world_type, w);
    }
    // R640 field. A level whose story has not begun keeps its
    // bytes too.
    if !self.dragon.is_untouched() {
      w.u8(DRAGON_TAG);
      Codec::encode(&self.dragon, w);
    }
    // R532 field, after the R249 ones, so that an older level reads
    // without it. It stays the last field: its decoder reads its tails
    // (R535, R549) from whatever bytes remain.
    Codec::encode(&self.strongholds, w);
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
    let mut rules = <GameRules as Codec>::decode(r)?;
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
    // The stronghold record that may follow starts with its form byte,
    // which is never the tag.
    let mut created_ms = None;
    if r.peek() == Some(CREATED_TAG) {
      r.u8()?;
      created_ms = Some(r.u64()?);
    }
    // A level from before R573 has no such tag, and its added rules stay
    // at their defaults.
    if r.peek() == Some(ADDED_RULES_TAG) {
      r.u8()?;
      rules.decode_added(r)?;
    }
    let mut end = EndRecord::default();
    if r.peek() == Some(END_TAG) {
      r.u8()?;
      end = <EndRecord as Codec>::decode(r)?;
    }
    let mut dream = DreamRecord::default();
    if r.peek() == Some(DREAM_TAG) {
      r.u8()?;
      dream = <DreamRecord as Codec>::decode(r)?;
    }
    let mut world_type = WorldType::Normal;
    if r.peek() == Some(WORLD_TYPE_TAG) {
      r.u8()?;
      world_type = <WorldType as Codec>::decode(r)?;
    }
    let mut dragon = DragonRecord::default();
    if r.peek() == Some(DRAGON_TAG) {
      r.u8()?;
      dragon = <DragonRecord as Codec>::decode(r)?;
    }
    let mut strongholds = StrongholdRecord::new();
    if r.remaining() > 0 {
      strongholds = <StrongholdRecord as Codec>::decode(r)?;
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
      created_ms,
      version_history,
      dimension,
      portals,
      strongholds,
      end,
      dream,
      world_type,
      dragon,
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
  use crate::dream_way::DreamWay;
  use crate::shrine_sinking::ShrineSinking;
  use crate::voyage::{Voyage, VoyageStage};
  use haiku_core::{ChunkPos, DragonAct, Rng, StonePatch, Tower};
  use haiku_world::FlatPreset;

  fn sample() -> LevelData {
    let mut rng = Rng::new(11);
    let mut strongholds = StrongholdRecord::new();
    strongholds.grant(17, 2, 1);
    strongholds.reveal(17);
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
      created_ms: None,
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
      strongholds,
      end: EndRecord::default(),
      dream: DreamRecord::default(),
      world_type: WorldType::Normal,
      dragon: DragonRecord::default(),
    }
  }

  /// The bytes of the added rules in a level: the tag, the count and the
  /// three on/off rules of R573.
  const ADDED_RULES_BYTES: usize = 5;

  #[test]
  fn r249_a_level_without_the_dimension_fields_reads_as_the_overworld() {
    let mut level = sample();
    level.dimension = DimensionId::Overworld;
    level.portals.clear();
    level.strongholds = StrongholdRecord::new();
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let mut bytes = w.into_bytes();
    // An older level ends before the R249 fields: a dimension byte and a
    // zero portal count, before the added rules of R573, and before the
    // empty R532 record of 5 bytes.
    bytes.truncate(bytes.len() - 5 - ADDED_RULES_BYTES - 5);
    let mut r = BinReader::new(&bytes);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, level);
  }

  #[test]
  fn r532_a_level_without_the_stronghold_record_reads_as_empty() {
    let mut level = sample();
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let full = w.into_bytes();
    let mut record = BinWriter::new();
    Codec::encode(&level.strongholds, &mut record);
    // A level of R249 ends right after its portals: cut off the record
    // and the added rules of R573 before it.
    let old = &full[..full.len() - record.len() - ADDED_RULES_BYTES];
    let mut r = BinReader::new(old);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    level.strongholds = StrongholdRecord::new();
    assert_eq!(back, level);
    assert!(back.strongholds.touched_sites().is_empty());
    assert_eq!(back.dimension, DimensionId::Nether);
    assert_eq!(back.portals.len(), 2, "the older fields keep their meaning");
  }

  #[test]
  fn r550_the_creation_time_rides_with_the_level() {
    let mut level = sample();
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let without = w.into_bytes();
    level.created_ms = Some(1_600_000_000_123);
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let with = w.into_bytes();
    // The field is a tag and a u64. A file without it still reads, as a
    // world of unknown age.
    assert_eq!(with.len(), without.len() + 9);
    let mut r = BinReader::new(&with);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, level);
    let mut r = BinReader::new(&without);
    let old = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(old.created_ms, None);
    assert_eq!(old.strongholds, level.strongholds);
  }

  #[test]
  fn r549_a_sinking_is_the_end_of_the_level_and_old_levels_still_read() {
    let mut level = sample();
    level.created_ms = Some(1_600_000_000_123);
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let without = w.into_bytes();
    level.strongholds.set_sinking(Some(ShrineSinking {
      site: 18,
      start: 98_900,
      forced: false,
    }));
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let with = w.into_bytes();
    // The 14 bytes of the sinking are the last of the file, after the
    // creation time and the record.
    assert_eq!(with.len(), without.len() + 14);
    assert_eq!(&with[..without.len()], &without[..]);
    let mut r = BinReader::new(&with);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(back, level);
    let start = back.strongholds.sinking().map(|s| s.start);
    assert_eq!(start, Some(98_900));
    // A level written before R549 reads with no sinking.
    let mut r = BinReader::new(&without);
    let old = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(old.strongholds.sinking(), None);
  }

  #[test]
  fn r550_the_tag_is_no_first_byte_of_a_stronghold_record() {
    let mut w = BinWriter::new();
    Codec::encode(&StrongholdRecord::new(), &mut w);
    let first = w.into_bytes()[0];
    assert_ne!(first, CREATED_TAG);
    assert_ne!(first, ADDED_RULES_TAG, "nor the tag of R573");
    assert_ne!(CREATED_TAG, ADDED_RULES_TAG);
    assert_ne!(first, END_TAG, "nor the tag of R604");
    assert_ne!(END_TAG, CREATED_TAG);
    assert_ne!(END_TAG, ADDED_RULES_TAG);
    assert_ne!(first, DREAM_TAG, "nor the tag of R618");
    for other in [CREATED_TAG, ADDED_RULES_TAG, END_TAG] {
      assert_ne!(DREAM_TAG, other);
    }
    assert_ne!(first, WORLD_TYPE_TAG, "nor the tag of R665");
    for other in [CREATED_TAG, ADDED_RULES_TAG, END_TAG, DREAM_TAG] {
      assert_ne!(WORLD_TYPE_TAG, other);
    }
    assert_ne!(first, DRAGON_TAG, "nor the tag of R640");
    let end = [END_TAG, DREAM_TAG, WORLD_TYPE_TAG];
    for other in [&[CREATED_TAG, ADDED_RULES_TAG][..], &end[..]].concat() {
      assert_ne!(DRAGON_TAG, other);
    }
  }

  #[test]
  fn r573_the_villager_switches_ride_with_the_level() {
    let mut level = sample();
    level.rules.trade_rebalance = false;
    level.rules.reduced_master_books = true;
    level.rules.smarter_villagers = false;
    for created in [None, Some(1_600_000_000_123)] {
      level.created_ms = created;
      let mut w = BinWriter::new();
      Codec::encode(&level, &mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
      r.finish().expect("no trailing bytes");
      assert_eq!(back, level);
    }
  }

  #[test]
  fn r573_a_level_from_before_the_added_rules_reads_their_defaults() {
    // The file of a build with 28 rules: this one without the field, which
    // stands before the stronghold record. The switches are off their
    // defaults here, so that the read shows where they come from.
    let mut level = sample();
    level.rules.keep_inventory = true;
    level.rules.trade_rebalance = false;
    level.created_ms = Some(1_600_000_000_123);
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let full = w.into_bytes();
    let mut record = BinWriter::new();
    Codec::encode(&level.strongholds, &mut record);
    let tail = full.len() - record.len();
    let mut old = full[..tail - ADDED_RULES_BYTES].to_vec();
    old.extend_from_slice(&full[tail..]);
    let mut r = BinReader::new(&old);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert!(back.rules.keep_inventory, "an older rule keeps its value");
    assert!(back.rules.trade_rebalance, "the default of the new rule");
    level.rules.trade_rebalance = true;
    assert_eq!(back, level);
  }

  /// The bytes of `level`.
  fn bytes_of(level: &LevelData) -> Vec<u8> {
    let mut w = BinWriter::new();
    Codec::encode(level, &mut w);
    w.into_bytes()
  }

  /// The level that all of `bytes` hold.
  fn level_of(bytes: &[u8]) -> LevelData {
    let mut r = BinReader::new(bytes);
    let level = <LevelData as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    level
  }

  /// A voyage of the ship (2, -1) in `stage`.
  fn voyage(stage: VoyageStage) -> Voyage {
    Voyage {
      ship: ChunkPos::new(2, -1),
      stage,
      clock: 9_999,
    }
  }

  #[test]
  fn r604_the_end_ships_ride_with_the_level() {
    let mut level = sample();
    let stages = [
      None,
      Some(voyage(VoyageStage::Waking)),
      Some(voyage(VoyageStage::Sailing)),
      Some(voyage(VoyageStage::Docked)),
    ];
    let sites =
      vec![(ChunkPos::new(2, -1), true), (ChunkPos::new(0, 3), false)];
    let harbour = vec![ChunkPos::new(-251, 40), ChunkPos::new(-250, 40)];
    for created in [None, Some(1_600_000_000_123)] {
      level.created_ms = created;
      for away in stages {
        for (sites, harbour) in [
          (Vec::new(), Vec::new()),
          (sites.clone(), Vec::new()),
          (Vec::new(), harbour.clone()),
          (sites.clone(), harbour.clone()),
        ] {
          level.end = EndRecord {
            voyage: away,
            sites,
            harbour,
          };
          assert_eq!(level_of(&bytes_of(&level)), level);
        }
      }
    }
  }

  #[test]
  fn r604_a_level_without_an_end_ship_keeps_its_bytes() {
    // The record lies before that of the strongholds, which stays last.
    let mut level = sample();
    level.created_ms = Some(1_600_000_000_123);
    let without = bytes_of(&level);
    let mut strongholds = BinWriter::new();
    Codec::encode(&level.strongholds, &mut strongholds);
    let at = without.len() - strongholds.len();
    assert_ne!(without[at], END_TAG);
    level.end.voyage = Some(voyage(VoyageStage::Sailing));
    level.end.harbour.push(ChunkPos::new(7, 7));
    let with = bytes_of(&level);
    let mut record = BinWriter::new();
    Codec::encode(&level.end, &mut record);
    let added = 1 + record.len();
    assert_eq!(with.len(), without.len() + added);
    assert_eq!(with[at], END_TAG);
    assert_eq!(with[..at], without[..at]);
    assert_eq!(with[at + added..], without[at..]);
    // So the file of an older build reads, with nothing to remember.
    let old = level_of(&without);
    assert!(old.end.is_empty());
    assert_eq!(old.strongholds, level.strongholds);
    assert_eq!(old.created_ms, level.created_ms);
  }

  #[test]
  fn r618_the_dreams_ride_with_the_level() {
    let mut level = sample();
    let dreams = [
      DreamRecord::default(),
      DreamRecord {
        dreams: 3,
        now: None,
        wings: 0,
      },
      DreamRecord {
        dreams: 0,
        now: Some(DreamWay::Bed),
        wings: 2,
      },
    ];
    let mut end = EndRecord::default();
    end.harbour.push(ChunkPos::new(-250, 40));
    for created in [None, Some(1_600_000_000_123)] {
      level.created_ms = created;
      for end in [EndRecord::default(), end.clone()] {
        level.end = end;
        for dream in dreams {
          level.dream = dream;
          let bytes = bytes_of(&level);
          assert_eq!(level_of(&bytes), level);
          assert_eq!(bytes_of(&level_of(&bytes)), bytes);
        }
      }
    }
  }

  #[test]
  fn r618_a_level_without_a_dream_keeps_its_bytes() {
    // The record lies between that of the End ships and that of the
    // strongholds, which stays last.
    let mut level = sample();
    level.end.voyage = Some(voyage(VoyageStage::Docked));
    let without = bytes_of(&level);
    let mut strongholds = BinWriter::new();
    Codec::encode(&level.strongholds, &mut strongholds);
    let at = without.len() - strongholds.len();
    level.dream.dreams = 1;
    level.dream.now = Some(DreamWay::Ship);
    let with = bytes_of(&level);
    // The tag, the count, the way, and the wings.
    let added = 1 + 4 + 1 + 1;
    assert_eq!(with.len(), without.len() + added);
    assert_eq!(with[at], DREAM_TAG);
    assert_eq!(with[..at], without[..at]);
    assert_eq!(with[at + added..], without[at..]);
    // So the file of an older build reads, with nothing dreamed.
    let old = level_of(&without);
    assert!(old.dream.is_empty());
    assert_eq!(old.end, level.end);
    assert_eq!(old.strongholds, level.strongholds);
  }

  #[test]
  fn r640_the_story_of_the_dragon_rides_with_the_level() {
    let mut level = sample();
    let mut begun = DragonRecord {
      act: DragonAct::Circling,
      old_way: Some(true),
      ..DragonRecord::default()
    };
    begun.towers[2] = Tower::DOWN;
    let raised = StonePatch(StonePatch::RAISED);
    begun.set_patch(ChunkPos::new(-116, 220), raised);
    begun.town.laid.push(ChunkPos::new(-117, 219));
    let asked = DragonRecord {
      old_way: Some(false),
      ..DragonRecord::default()
    };
    let dreamed = DreamRecord {
      dreams: 2,
      now: None,
      wings: 1,
    };
    for created in [None, Some(1_600_000_000_123)] {
      level.created_ms = created;
      for dream in [DreamRecord::default(), dreamed] {
        level.dream = dream;
        for dragon in [DragonRecord::default(), asked.clone(), begun.clone()]
        {
          level.dragon = dragon;
          let bytes = bytes_of(&level);
          assert_eq!(level_of(&bytes), level);
          assert_eq!(bytes_of(&level_of(&bytes)), bytes);
        }
      }
    }
  }

  #[test]
  fn r665_the_world_type_rides_with_the_level() {
    let mut level = sample();
    for preset in FlatPreset::ALL {
      level.world_type = WorldType::Flat(preset);
      for dreams in [0, 2] {
        level.dream.dreams = dreams;
        let bytes = bytes_of(&level);
        assert_eq!(level_of(&bytes), level);
        assert_eq!(bytes_of(&level_of(&bytes)), bytes);
      }
    }
  }

  #[test]
  fn r640_a_level_whose_story_has_not_begun_keeps_its_bytes() {
    // The record lies between that of the dreams and that of the
    // strongholds, which stays last.
    let mut level = sample();
    level.end.voyage = Some(voyage(VoyageStage::Docked));
    level.dream.dreams = 1;
    let without = bytes_of(&level);
    let mut strongholds = BinWriter::new();
    Codec::encode(&level.strongholds, &mut strongholds);
    let at = without.len() - strongholds.len();
    level.dragon.act = DragonAct::Angry;
    let with = bytes_of(&level);
    let mut record = BinWriter::new();
    Codec::encode(&level.dragon, &mut record);
    let added = 1 + record.len();
    assert_eq!(with.len(), without.len() + added);
    assert_eq!(with[at], DRAGON_TAG);
    assert_eq!(with[..at], without[..at]);
    assert_eq!(with[at + added..], without[at..]);
    // So the file of an older build reads, and nobody has met her.
    let old = level_of(&without);
    assert!(old.dragon.is_untouched());
    assert_eq!(old.dream, level.dream);
    assert_eq!(old.strongholds, level.strongholds);
  }

  #[test]
  fn r665_a_normal_world_keeps_its_bytes_and_an_old_one_is_normal() {
    // The type lies between the dreams and the record of the strongholds,
    // which stays last.
    let mut level = sample();
    level.dream.dreams = 1;
    let without = bytes_of(&level);
    let mut strongholds = BinWriter::new();
    Codec::encode(&level.strongholds, &mut strongholds);
    let at = without.len() - strongholds.len();
    level.world_type = WorldType::Flat(FlatPreset::CLASSIC);
    let with = bytes_of(&level);
    assert_eq!(with.len(), without.len() + 2);
    assert_eq!(with[at], WORLD_TYPE_TAG);
    assert_eq!(with[at + 1], FlatPreset::CLASSIC.code());
    assert_eq!(with[..at], without[..at]);
    assert_eq!(with[at + 2..], without[at..]);
    // The file of an older build is the one without the field.
    let old = level_of(&without);
    assert_eq!(old.world_type, WorldType::Normal);
    assert_eq!(old.strongholds, level.strongholds);
  }

  #[test]
  fn r532_the_stronghold_record_rides_with_the_level() {
    let level = sample();
    assert!(level.strongholds.has_credit(17, 2, 1));
    let mut w = BinWriter::new();
    Codec::encode(&level, &mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let back = <LevelData as Codec>::decode(&mut r).expect("decodes");
    assert!(back.strongholds.has_credit(17, 2, 1));
    assert!(back.strongholds.revealed(17));
    assert!(!back.strongholds.revealed(16));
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
