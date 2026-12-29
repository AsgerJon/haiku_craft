//! GameRuleKey: the names of the v1 game rules (Spec 9.12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Rules with only a lower limit in the spec take any value up to this.
/// Sentinel, exempt from C7 (R85).
const NO_UPPER_LIMIT: i32 = i32::MAX;

/// Random tick speed: minimum 0 (Spec 1.1.3 (L76)).
const RANDOM_TICK_SPEED_BOUNDS: (i32, i32) = (0, NO_UPPER_LIMIT);

/// Sleep percentage: 0 or more; above 100 never skips (Spec 9.8.3
/// (L4120-L4122)).
const SLEEP_PERCENTAGE_BOUNDS: (i32, i32) = (0, NO_UPPER_LIMIT);

/// Snow accumulation height: 0 to 8 (Spec 1.5.5 (L254), (L4256)).
const SNOW_ACCUMULATION_BOUNDS: (i32, i32) = (0, 8);

/// Respawn location radius: 0 or more (APPROX, the spec gives only the
/// default, Spec 9.12.1 (L4218)).
const RESPAWN_RADIUS_BOUNDS: (i32, i32) = (0, NO_UPPER_LIMIT);

/// Fire spread radius: minimum -1, which means unlimited (Spec 9.12.5
/// (L4253)).
const FIRE_SPREAD_RADIUS_BOUNDS: (i32, i32) = (-1, NO_UPPER_LIMIT);

/// Entity cramming threshold: 0 disables it (Spec 9.12.2 (L4226)).
const MAX_ENTITY_CRAMMING_BOUNDS: (i32, i32) = (0, NO_UPPER_LIMIT);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One game rule, in `GameRules` field order (architecture 3.3).
///
/// `name` is the field name, which the gamerule command takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameRuleKey {
  /// Advance time of day (Spec 9.12.5).
  AdvanceTime,
  /// Update weather (Spec 9.12.5).
  UpdateWeather,
  /// Random tick speed (Spec 9.12.5).
  RandomTickSpeed,
  /// Sleep percentage (Spec 9.12.1).
  SleepPercentage,
  /// Snow accumulation height (Spec 9.12.5).
  SnowAccumulationHeight,
  /// Respawn location radius (Spec 9.12.1).
  RespawnRadius,
  /// Spawn mobs (Spec 9.12.3).
  SpawnMobs,
  /// Spawn monsters (Spec 9.12.3).
  SpawnMonsters,
  /// Fire spread radius around a player (Spec 9.12.5).
  FireSpreadRadius,
  /// Deal drowning damage (Spec 9.12.1).
  DrowningDamage,
  /// Deal fall damage (Spec 9.12.1).
  FallDamage,
  /// Deal fire damage (Spec 9.12.1).
  FireDamage,
  /// Deal freeze damage (Spec 9.12.1).
  FreezeDamage,
  /// Allow destructive mob actions (Spec 9.12.2).
  MobGriefing,
  /// Keep inventory after death (Spec 9.12.1).
  KeepInventory,
  /// Respawn immediately (Spec 9.12.1).
  ImmediateRespawn,
  /// Regenerate health (Spec 9.12.1).
  NaturalRegeneration,
  /// Drop blocks (Spec 9.12.4).
  BlockDrops,
  /// Drop mob loot (Spec 9.12.4).
  MobLoot,
  /// Mob explosion drop decay (Spec 9.12.4).
  MobExplosionDecay,
  /// TNT explosion drop decay (Spec 9.12.4).
  TntExplosionDecay,
  /// Allow TNT to be activated and to explode (Spec 9.12.7).
  TntExplodes,
  /// Water converts to source (Spec 9.12.5).
  WaterSourceConversion,
  /// Lava converts to source (Spec 9.12.5).
  LavaSourceConversion,
  /// Send command feedback (Spec 9.12.6).
  CommandFeedback,
  /// Show death messages (Spec 9.12.6).
  DeathMessages,
  /// Allow spectators to generate terrain (Spec 9.12.1).
  SpectatorsGenerateChunks,
  /// Entity cramming threshold (Spec 9.12.2).
  MaxEntityCramming,
  /// Trade rebalance (villager document, section 2; R573).
  TradeRebalance,
  /// Reduced master books (villager document, section 2; R573).
  ReducedMasterBooks,
  /// Smarter villagers (villager document, sections 2 and 16; R573).
  SmarterVillagers,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GameRuleKey {
  /// Every rule in `GameRules` field order. The save format keys the
  /// rules by their place here, so a new rule is appended at the end.
  /// Variant table, exempt from C7 (R85).
  pub const ALL: [GameRuleKey; 31] = [
    GameRuleKey::AdvanceTime,
    GameRuleKey::UpdateWeather,
    GameRuleKey::RandomTickSpeed,
    GameRuleKey::SleepPercentage,
    GameRuleKey::SnowAccumulationHeight,
    GameRuleKey::RespawnRadius,
    GameRuleKey::SpawnMobs,
    GameRuleKey::SpawnMonsters,
    GameRuleKey::FireSpreadRadius,
    GameRuleKey::DrowningDamage,
    GameRuleKey::FallDamage,
    GameRuleKey::FireDamage,
    GameRuleKey::FreezeDamage,
    GameRuleKey::MobGriefing,
    GameRuleKey::KeepInventory,
    GameRuleKey::ImmediateRespawn,
    GameRuleKey::NaturalRegeneration,
    GameRuleKey::BlockDrops,
    GameRuleKey::MobLoot,
    GameRuleKey::MobExplosionDecay,
    GameRuleKey::TntExplosionDecay,
    GameRuleKey::TntExplodes,
    GameRuleKey::WaterSourceConversion,
    GameRuleKey::LavaSourceConversion,
    GameRuleKey::CommandFeedback,
    GameRuleKey::DeathMessages,
    GameRuleKey::SpectatorsGenerateChunks,
    GameRuleKey::MaxEntityCramming,
    GameRuleKey::TradeRebalance,
    GameRuleKey::ReducedMasterBooks,
    GameRuleKey::SmarterVillagers,
  ];

  /// The name that the gamerule command takes, which is that of the
  /// `GameRules` field but for the radius of fire (R659).
  pub fn name(self) -> &'static str {
    match self {
      GameRuleKey::AdvanceTime => "advance_time",
      GameRuleKey::UpdateWeather => "update_weather",
      GameRuleKey::RandomTickSpeed => "random_tick_speed",
      GameRuleKey::SleepPercentage => "sleep_percentage",
      GameRuleKey::SnowAccumulationHeight => "snow_accumulation_height",
      GameRuleKey::RespawnRadius => "respawn_radius",
      GameRuleKey::SpawnMobs => "spawn_mobs",
      GameRuleKey::SpawnMonsters => "spawn_monsters",
      GameRuleKey::FireSpreadRadius => "fire_spread_radius_around_player",
      GameRuleKey::DrowningDamage => "drowning_damage",
      GameRuleKey::FallDamage => "fall_damage",
      GameRuleKey::FireDamage => "fire_damage",
      GameRuleKey::FreezeDamage => "freeze_damage",
      GameRuleKey::MobGriefing => "mob_griefing",
      GameRuleKey::KeepInventory => "keep_inventory",
      GameRuleKey::ImmediateRespawn => "immediate_respawn",
      GameRuleKey::NaturalRegeneration => "natural_regeneration",
      GameRuleKey::BlockDrops => "block_drops",
      GameRuleKey::MobLoot => "mob_loot",
      GameRuleKey::MobExplosionDecay => "mob_explosion_decay",
      GameRuleKey::TntExplosionDecay => "tnt_explosion_decay",
      GameRuleKey::TntExplodes => "tnt_explodes",
      GameRuleKey::WaterSourceConversion => "water_source_conversion",
      GameRuleKey::LavaSourceConversion => "lava_source_conversion",
      GameRuleKey::CommandFeedback => "command_feedback",
      GameRuleKey::DeathMessages => "death_messages",
      GameRuleKey::SpectatorsGenerateChunks => "spectators_generate_chunks",
      GameRuleKey::MaxEntityCramming => "max_entity_cramming",
      GameRuleKey::TradeRebalance => "trade_rebalance",
      GameRuleKey::ReducedMasterBooks => "reduced_master_books",
      GameRuleKey::SmarterVillagers => "smarter_villagers",
    }
  }

  /// The rule named `n`, or `None`.
  pub fn from_name(n: &str) -> Option<GameRuleKey> {
    GameRuleKey::ALL.into_iter().find(|k| k.name() == n)
  }

  /// The inclusive limits of a whole-number rule; `None` for on/off.
  pub fn bounds(self) -> Option<(i32, i32)> {
    match self {
      GameRuleKey::RandomTickSpeed => Some(RANDOM_TICK_SPEED_BOUNDS),
      GameRuleKey::SleepPercentage => Some(SLEEP_PERCENTAGE_BOUNDS),
      GameRuleKey::SnowAccumulationHeight => Some(SNOW_ACCUMULATION_BOUNDS),
      GameRuleKey::RespawnRadius => Some(RESPAWN_RADIUS_BOUNDS),
      GameRuleKey::FireSpreadRadius => Some(FIRE_SPREAD_RADIUS_BOUNDS),
      GameRuleKey::MaxEntityCramming => Some(MAX_ENTITY_CRAMMING_BOUNDS),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn names_are_unique_and_round_trip() {
    let names: HashSet<&str> =
      GameRuleKey::ALL.iter().map(|k| k.name()).collect();
    assert_eq!(names.len(), GameRuleKey::ALL.len());
    for k in GameRuleKey::ALL {
      assert_eq!(GameRuleKey::from_name(k.name()), Some(k));
    }
    assert_eq!(GameRuleKey::from_name("doDaylightCycle"), None);
  }

  #[test]
  fn spec_9_12_5_snow_accumulation_is_0_to_8() {
    assert_eq!(GameRuleKey::SnowAccumulationHeight.bounds(), Some((0, 8)));
  }

  #[test]
  fn spec_9_12_5_fire_spread_radius_minimum_is_minus_1() {
    let (min, _) = GameRuleKey::FireSpreadRadius
      .bounds()
      .expect("a whole-number rule");
    assert_eq!(min, -1);
  }

  #[test]
  fn spec_1_1_3_random_tick_speed_minimum_is_0() {
    let (min, _) = GameRuleKey::RandomTickSpeed
      .bounds()
      .expect("a whole-number rule");
    assert_eq!(min, 0);
  }

  #[test]
  fn on_off_rules_have_no_bounds() {
    assert_eq!(GameRuleKey::KeepInventory.bounds(), None);
    let ints = GameRuleKey::ALL
      .iter()
      .filter(|k| k.bounds().is_some())
      .count();
    assert_eq!(ints, 6);
  }
}
