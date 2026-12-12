//! GameRules: the world settings of Spec 9.12 that v1 features use.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{GameRuleError, GameRuleKey, GameRuleValue};
use haiku_core::{BinReader, BinWriter, Codec, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Random ticks per section per tick (Spec 1.1.3 (L76), (L4257)).
const DEFAULT_RANDOM_TICK_SPEED: i32 = 3;

/// Percentage of players that must sleep (Spec 9.12.1 (L4216)).
const DEFAULT_SLEEP_PERCENTAGE: i32 = 100;

/// Maximum snow layers from snowfall (Spec 1.5.5 (L254), (L4256)).
const DEFAULT_SNOW_ACCUMULATION_HEIGHT: i32 = 1;

/// Respawn location radius in blocks (Spec 1.1.3 (L77), (L4218)).
const DEFAULT_RESPAWN_RADIUS: i32 = 10;

/// Fire spread radius around a player in blocks (Spec 5.1 (L1833)).
const DEFAULT_FIRE_SPREAD_RADIUS: i32 = 128;

/// Entity cramming threshold (Spec 5.1 (L1844), (L4226)).
const DEFAULT_MAX_ENTITY_CRAMMING: i32 = 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The v1 game rules with their Spec 9.12 defaults (5.1, 1.10.5).
#[derive(Clone, Debug, PartialEq)]
pub struct GameRules {
  /// The day cycle runs (on).
  pub advance_time: bool,
  /// The weather cycle runs (on).
  pub update_weather: bool,
  /// Random ticks per section per tick (3).
  pub random_tick_speed: i32,
  /// Percentage of players that must sleep (100).
  pub sleep_percentage: i32,
  /// Maximum snow layers from snowfall, 0 to 8 (1).
  pub snow_accumulation_height: i32,
  /// Respawn location radius in blocks (10).
  pub respawn_radius: i32,
  /// Master switch for natural spawning (on).
  pub spawn_mobs: bool,
  /// Monsters spawn (on).
  pub spawn_monsters: bool,
  /// Fire spreads only within this distance of a player; -1 means
  /// no limit (128).
  pub fire_spread_radius: i32,
  /// Drowning hurts (on).
  pub drowning_damage: bool,
  /// Falling hurts (on).
  pub fall_damage: bool,
  /// Burning hurts (on).
  pub fire_damage: bool,
  /// Powder snow freezing hurts (on).
  pub freeze_damage: bool,
  /// Mobs may change blocks (on).
  pub mob_griefing: bool,
  /// Keep items and experience after death (off).
  pub keep_inventory: bool,
  /// Skip the death screen (off).
  pub immediate_respawn: bool,
  /// Natural regeneration (on).
  pub natural_regeneration: bool,
  /// Blocks drop loot and experience (on).
  pub block_drops: bool,
  /// Mobs drop loot and experience (on).
  pub mob_loot: bool,
  /// Drops from mob explosions decay (on).
  pub mob_explosion_decay: bool,
  /// Drops from TNT explosions decay (off).
  pub tnt_explosion_decay: bool,
  /// TNT can be primed and explode (on).
  pub tnt_explodes: bool,
  /// Flowing water between two sources becomes a source (on).
  pub water_source_conversion: bool,
  /// Flowing lava between two sources becomes a source (off).
  pub lava_source_conversion: bool,
  /// Commands report their results (on).
  pub command_feedback: bool,
  /// Deaths are announced in chat (on).
  pub death_messages: bool,
  /// Spectators load new chunks (on).
  pub spectators_generate_chunks: bool,
  /// Crowded entities before crush damage, 0 disables (24).
  pub max_entity_cramming: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GameRules {
  /// Every rule at its default (Spec 9.12, 5.1, 1.10.5).
  pub fn new() -> GameRules {
    GameRules {
      advance_time: true,
      update_weather: true,
      random_tick_speed: DEFAULT_RANDOM_TICK_SPEED,
      sleep_percentage: DEFAULT_SLEEP_PERCENTAGE,
      snow_accumulation_height: DEFAULT_SNOW_ACCUMULATION_HEIGHT,
      respawn_radius: DEFAULT_RESPAWN_RADIUS,
      spawn_mobs: true,
      spawn_monsters: true,
      fire_spread_radius: DEFAULT_FIRE_SPREAD_RADIUS,
      drowning_damage: true,
      fall_damage: true,
      fire_damage: true,
      freeze_damage: true,
      mob_griefing: true,
      keep_inventory: false,
      immediate_respawn: false,
      natural_regeneration: true,
      block_drops: true,
      mob_loot: true,
      mob_explosion_decay: true,
      tnt_explosion_decay: false,
      tnt_explodes: true,
      water_source_conversion: true,
      lava_source_conversion: false,
      command_feedback: true,
      death_messages: true,
      spectators_generate_chunks: true,
      max_entity_cramming: DEFAULT_MAX_ENTITY_CRAMMING,
    }
  }

  /// The current value of rule `k`.
  pub fn get(&self, k: GameRuleKey) -> GameRuleValue {
    use GameRuleValue::{Bool, Int};
    match k {
      GameRuleKey::AdvanceTime => Bool(self.advance_time),
      GameRuleKey::UpdateWeather => Bool(self.update_weather),
      GameRuleKey::RandomTickSpeed => Int(self.random_tick_speed),
      GameRuleKey::SleepPercentage => Int(self.sleep_percentage),
      GameRuleKey::SnowAccumulationHeight => {
        Int(self.snow_accumulation_height)
      }
      GameRuleKey::RespawnRadius => Int(self.respawn_radius),
      GameRuleKey::SpawnMobs => Bool(self.spawn_mobs),
      GameRuleKey::SpawnMonsters => Bool(self.spawn_monsters),
      GameRuleKey::FireSpreadRadius => Int(self.fire_spread_radius),
      GameRuleKey::DrowningDamage => Bool(self.drowning_damage),
      GameRuleKey::FallDamage => Bool(self.fall_damage),
      GameRuleKey::FireDamage => Bool(self.fire_damage),
      GameRuleKey::FreezeDamage => Bool(self.freeze_damage),
      GameRuleKey::MobGriefing => Bool(self.mob_griefing),
      GameRuleKey::KeepInventory => Bool(self.keep_inventory),
      GameRuleKey::ImmediateRespawn => Bool(self.immediate_respawn),
      GameRuleKey::NaturalRegeneration => Bool(self.natural_regeneration),
      GameRuleKey::BlockDrops => Bool(self.block_drops),
      GameRuleKey::MobLoot => Bool(self.mob_loot),
      GameRuleKey::MobExplosionDecay => Bool(self.mob_explosion_decay),
      GameRuleKey::TntExplosionDecay => Bool(self.tnt_explosion_decay),
      GameRuleKey::TntExplodes => Bool(self.tnt_explodes),
      GameRuleKey::WaterSourceConversion => {
        Bool(self.water_source_conversion)
      }
      GameRuleKey::LavaSourceConversion => Bool(self.lava_source_conversion),
      GameRuleKey::CommandFeedback => Bool(self.command_feedback),
      GameRuleKey::DeathMessages => Bool(self.death_messages),
      GameRuleKey::SpectatorsGenerateChunks => {
        Bool(self.spectators_generate_chunks)
      }
      GameRuleKey::MaxEntityCramming => Int(self.max_entity_cramming),
    }
  }

  /// The rules whose value is not the default, in key order (R550).
  pub fn changed(&self) -> Vec<(GameRuleKey, GameRuleValue)> {
    let defaults = GameRules::new();
    GameRuleKey::ALL
      .into_iter()
      .map(|k| (k, self.get(k)))
      .filter(|&(k, v)| v != defaults.get(k))
      .collect()
  }

  /// Sets rule `k` to `v`.
  ///
  /// # Errors
  ///
  /// `WrongType` when `v` is not the rule's kind of value,
  /// `OutOfRange` when a number lies outside `GameRuleKey::bounds`.
  pub fn set(
    &mut self,
    k: GameRuleKey,
    v: GameRuleValue,
  ) -> Result<(), GameRuleError> {
    match (k.bounds(), v) {
      (None, GameRuleValue::Bool(b)) => {
        *self.flag_mut(k) = b;
        Ok(())
      }
      (Some((min, max)), GameRuleValue::Int(value)) => {
        if value < min || value > max {
          return Err(GameRuleError::OutOfRange {
            rule: k,
            value,
            min,
            max,
          });
        }
        *self.number_mut(k) = value;
        Ok(())
      }
      _ => Err(GameRuleError::WrongType { rule: k }),
    }
  }

  /// The field of on/off rule `k`.
  ///
  /// # Panics
  ///
  /// When `k` is a whole-number rule.
  fn flag_mut(&mut self, k: GameRuleKey) -> &mut bool {
    match k {
      GameRuleKey::AdvanceTime => &mut self.advance_time,
      GameRuleKey::UpdateWeather => &mut self.update_weather,
      GameRuleKey::SpawnMobs => &mut self.spawn_mobs,
      GameRuleKey::SpawnMonsters => &mut self.spawn_monsters,
      GameRuleKey::DrowningDamage => &mut self.drowning_damage,
      GameRuleKey::FallDamage => &mut self.fall_damage,
      GameRuleKey::FireDamage => &mut self.fire_damage,
      GameRuleKey::FreezeDamage => &mut self.freeze_damage,
      GameRuleKey::MobGriefing => &mut self.mob_griefing,
      GameRuleKey::KeepInventory => &mut self.keep_inventory,
      GameRuleKey::ImmediateRespawn => &mut self.immediate_respawn,
      GameRuleKey::NaturalRegeneration => &mut self.natural_regeneration,
      GameRuleKey::BlockDrops => &mut self.block_drops,
      GameRuleKey::MobLoot => &mut self.mob_loot,
      GameRuleKey::MobExplosionDecay => &mut self.mob_explosion_decay,
      GameRuleKey::TntExplosionDecay => &mut self.tnt_explosion_decay,
      GameRuleKey::TntExplodes => &mut self.tnt_explodes,
      GameRuleKey::WaterSourceConversion => {
        &mut self.water_source_conversion
      }
      GameRuleKey::LavaSourceConversion => &mut self.lava_source_conversion,
      GameRuleKey::CommandFeedback => &mut self.command_feedback,
      GameRuleKey::DeathMessages => &mut self.death_messages,
      GameRuleKey::SpectatorsGenerateChunks => {
        &mut self.spectators_generate_chunks
      }
      _ => panic!("game rule {} is not an on/off rule", k.name()),
    }
  }

  /// The field of whole-number rule `k`.
  ///
  /// # Panics
  ///
  /// When `k` is an on/off rule.
  fn number_mut(&mut self, k: GameRuleKey) -> &mut i32 {
    match k {
      GameRuleKey::RandomTickSpeed => &mut self.random_tick_speed,
      GameRuleKey::SleepPercentage => &mut self.sleep_percentage,
      GameRuleKey::SnowAccumulationHeight => {
        &mut self.snow_accumulation_height
      }
      GameRuleKey::RespawnRadius => &mut self.respawn_radius,
      GameRuleKey::FireSpreadRadius => &mut self.fire_spread_radius,
      GameRuleKey::MaxEntityCramming => &mut self.max_entity_cramming,
      _ => panic!("game rule {} is not a whole-number rule", k.name()),
    }
  }
}

impl Default for GameRules {
  fn default() -> GameRules {
    GameRules::new()
  }
}

/// Every rule in `GameRuleKey::ALL` order: a bool byte or an `i32`.
impl Codec for GameRules {
  fn encode(&self, w: &mut BinWriter) {
    for k in GameRuleKey::ALL {
      match self.get(k) {
        GameRuleValue::Bool(b) => w.bool(b),
        GameRuleValue::Int(i) => w.i32(i),
      }
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<GameRules, CodecError> {
    let mut rules = GameRules::new();
    for k in GameRuleKey::ALL {
      let v = match k.bounds() {
        None => GameRuleValue::Bool(r.bool()?),
        Some(_) => GameRuleValue::Int(r.i32()?),
      };
      if let Err(e) = rules.set(k, v) {
        let value = match e {
          GameRuleError::OutOfRange { value, .. } => value,
          GameRuleError::WrongType { .. } => {
            unreachable!("the decoded kind follows the key's bounds")
          }
        };
        return Err(CodecError::InvalidValue {
          what: k.name(),
          value: u64::from(value as u32),
        });
      }
    }
    Ok(rules)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_9_12_defaults() {
    let r = GameRules::new();
    assert!(r.advance_time && r.update_weather);
    assert_eq!(r.random_tick_speed, 3);
    assert_eq!(r.sleep_percentage, 100);
    assert_eq!(r.snow_accumulation_height, 1);
    assert_eq!(r.respawn_radius, 10);
    assert!(r.spawn_mobs && r.spawn_monsters);
    assert_eq!(r.fire_spread_radius, 128);
    assert!(r.drowning_damage && r.fall_damage);
    assert!(r.fire_damage && r.freeze_damage);
    assert!(r.mob_griefing);
    assert!(!r.keep_inventory && !r.immediate_respawn);
    assert!(r.natural_regeneration && r.block_drops && r.mob_loot);
    assert!(r.command_feedback && r.death_messages);
    assert!(r.spectators_generate_chunks);
    assert_eq!(r.max_entity_cramming, 24);
    assert_eq!(GameRules::default(), r);
  }

  #[test]
  fn spec_1_1_3_three_random_ticks_per_section_by_default() {
    assert_eq!(GameRules::new().random_tick_speed, 3);
    assert_eq!(GameRules::new().respawn_radius, 10);
  }

  #[test]
  fn spec_5_1_fluid_and_explosion_rule_defaults() {
    let r = GameRules::new();
    assert!(r.water_source_conversion);
    assert!(!r.lava_source_conversion);
    assert!(r.mob_explosion_decay);
    assert!(!r.tnt_explosion_decay);
    assert!(r.tnt_explodes);
  }

  #[test]
  fn get_and_set_follow_each_key() {
    let mut r = GameRules::new();
    for k in GameRuleKey::ALL {
      let v = match r.get(k) {
        GameRuleValue::Bool(b) => GameRuleValue::Bool(!b),
        GameRuleValue::Int(_) => GameRuleValue::Int(0),
      };
      r.set(k, v).expect("a value of the right kind in range");
      assert_eq!(r.get(k), v);
    }
  }

  #[test]
  fn set_rejects_wrong_types_and_ranges() {
    let mut r = GameRules::new();
    assert_eq!(
      r.set(GameRuleKey::KeepInventory, GameRuleValue::Int(1)),
      Err(GameRuleError::WrongType {
        rule: GameRuleKey::KeepInventory
      })
    );
    assert_eq!(
      r.set(GameRuleKey::SnowAccumulationHeight, GameRuleValue::Int(9)),
      Err(GameRuleError::OutOfRange {
        rule: GameRuleKey::SnowAccumulationHeight,
        value: 9,
        min: 0,
        max: 8,
      })
    );
    assert!(r
      .set(GameRuleKey::FireSpreadRadius, GameRuleValue::Int(-1))
      .is_ok());
    assert!(r
      .set(GameRuleKey::FireSpreadRadius, GameRuleValue::Int(-2))
      .is_err());
    assert!(r
      .set(GameRuleKey::RandomTickSpeed, GameRuleValue::Int(-1))
      .is_err());
  }

  #[test]
  fn codec_round_trip() {
    let mut r = GameRules::new();
    r.keep_inventory = true;
    r.random_tick_speed = 20;
    r.fire_spread_radius = -1;
    let mut w = BinWriter::new();
    r.encode(&mut w);
    let bytes = w.into_bytes();
    let mut rd = BinReader::new(&bytes);
    assert_eq!(GameRules::decode(&mut rd), Ok(r));
    assert_eq!(rd.finish(), Ok(()));
  }

  #[test]
  fn codec_rejects_out_of_range_numbers() {
    let mut r = GameRules::new();
    r.snow_accumulation_height = 9;
    let mut w = BinWriter::new();
    r.encode(&mut w);
    let bytes = w.into_bytes();
    let mut rd = BinReader::new(&bytes);
    assert!(matches!(
      GameRules::decode(&mut rd),
      Err(CodecError::InvalidValue {
        what: "snow_accumulation_height",
        value: 9
      })
    ));
  }

  #[test]
  fn r550_changed_names_only_the_rules_off_their_defaults() {
    let mut rules = GameRules::new();
    assert!(rules.changed().is_empty());
    rules
      .set(GameRuleKey::SpawnMobs, GameRuleValue::Bool(false))
      .expect("an on/off rule");
    rules
      .set(GameRuleKey::RandomTickSpeed, GameRuleValue::Int(9))
      .expect("a number rule");
    assert_eq!(
      rules.changed(),
      [
        (GameRuleKey::RandomTickSpeed, GameRuleValue::Int(9)),
        (GameRuleKey::SpawnMobs, GameRuleValue::Bool(false)),
      ]
    );
  }
}
