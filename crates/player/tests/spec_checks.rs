//! Spec checks for haiku_player.
//!
//! Written from the spec text alone. Each test names the spec line it
//! checks and uses only the public API of this crate and its direct
//! dependencies.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, EffectCategory, ItemKind,
  RockKind, StatusEffect, ToolKind, ToolMaterial,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_items::{BlockEntities, Hand, ItemStack};
use haiku_player::{
  ActiveEffects, DamageWindow, EffectInstance, EffectPulse, Experience,
  FoodData, GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext,
  SleepRefusal,
};
use haiku_world::{Chunk, Difficulty, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Block y of the stone floor. Its top face is at y = 11. Our own test
/// fixture, R91.
const FLOOR_Y: i32 = 10;

/// Feet height of a player standing on the floor. Our own test fixture,
/// R91.
const FLOOR_TOP: f64 = 11.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Asserts two numbers agree to within 1e-6.
fn assert_near(actual: f64, expected: f64) {
  assert!(
    (actual - expected).abs() < 1e-6,
    "expected {expected}, got {actual}"
  );
}

/// Option<f32> damage result as a number, None counted as 0.
fn dealt(opt: Option<f32>) -> f64 {
  // None means the hit dealt nothing, so it counts as 0.
  match opt {
    Some(points) => points as f64,
    None => 0.0,
  }
}

/// A world with a stone floor at FLOOR_Y across x and z in -20..20.
fn make_world() -> World {
  let content = Content::get();
  let mut w = World::new(0, Rng::new(0), content);
  for cx in -2..=1 {
    for cz in -2..=1 {
      let pos = ChunkPos::new(cx, cz);
      w.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    }
  }
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  for x in -20..20 {
    for z in -20..20 {
      let pos = BlockPos::new(x, FLOOR_Y, z);
      w.set_block(pos, stone, SetBlockFlags::RAW)
        .expect("floor block must be placed");
    }
  }
  w
}

/// Fills the column at (x, z) with water from y0 to y1, inclusive.
fn set_water(w: &mut World, x: i32, z: i32, y0: i32, y1: i32) {
  let water = Content::get().blocks.default_state(BlockKind::Water);
  for y in y0..=y1 {
    let pos = BlockPos::new(x, y, z);
    w.set_block(pos, water, SetBlockFlags::RAW)
      .expect("water must be placed");
  }
}

/// A player with feet at (0.5, feet_y, 0.5) in the given mode.
fn spawn_at(feet_y: f64, mode: GameMode) -> Player {
  Player::new(Vec3::new(0.5, feet_y, 0.5), mode, Content::get())
}

/// Runs one player tick with no input.
fn step(p: &mut Player, w: &mut World) {
  let mut blocks = BlockEntities::new();
  let mut rng = Rng::new(7);
  let mut ctx = PlayerTickContext {
    world: w,
    block_entities: &mut blocks,
    target: None,
    entity_boxes: &[],
    rng: &mut rng,
    enchant_seed: 0,
  };
  p.tick(&PlayerInput::default(), &mut ctx);
}

/// Ticks until the player is on the ground, at most 200 ticks.
fn land(p: &mut Player, w: &mut World) {
  for _ in 0..200 {
    step(p, w);
    if p.body.on_ground {
      return;
    }
  }
  panic!("player did not land within 200 ticks");
}

/// An effect instance at the given amplifier and duration.
fn effect(
  kind: StatusEffect,
  amp: u8,
  duration: Option<u32>,
) -> EffectInstance {
  EffectInstance {
    effect: kind,
    amplifier: amp,
    duration,
    ambient: false,
    show_particles: true,
    show_icon: true,
    hidden: None,
    elapsed: 0,
  }
}

fn heal_of(p: EffectPulse) -> f32 {
  p.heal
}

fn magic_of(p: EffectPulse) -> f32 {
  p.magic_damage
}

/// The 1-based tick on which `pick` first reports more than zero.
fn first_tick_where(
  fx: &mut ActiveEffects,
  undead: bool,
  pick: fn(EffectPulse) -> f32,
) -> u32 {
  for t in 1..=200 {
    if pick(fx.tick(undead)) > 0.0 {
      return t;
    }
  }
  panic!("no pulse within 200 ticks");
}

/// Heal amounts for n food ticks at the given health, on Normal.
fn heals(food: &mut FoodData, n: u32, health: f32, regen: bool) -> Vec<f32> {
  (0..n)
    .map(|_| food.tick(health, 20.0, Difficulty::Normal, regen).heal)
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// Spec 9.1.1, default attributes

#[test]
fn spec_9_1_1_default_max_health() {
  // Spec 9.1.1: maximum health 20 points.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_near(p.max_health() as f64, 20.0);
  assert_near(p.health as f64, 20.0);
}

#[test]
fn spec_9_1_1_default_block_reach() {
  // Spec 9.1.1: block interaction range 4.5 blocks.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_near(p.block_reach(), 4.5);
}

#[test]
fn spec_9_1_1_default_entity_reach() {
  // Spec 9.1.1: entity interaction range 3.0 blocks.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_near(p.entity_reach(), 3.0);
}

#[test]
fn spec_9_1_1_creative_entity_reach_plus_two() {
  // Spec 9.1.1 and 9.10: creative mode adds 2.0 to entity reach.
  let p = spawn_at(FLOOR_TOP, GameMode::Creative);
  assert_near(p.entity_reach(), 5.0);
}

#[test]
fn spec_9_1_1_default_gravity_step_height() {
  // Spec 9.1.1: gravity 0.08 per tick squared, step height 0.6.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_near(p.body.params.gravity, 0.08);
  assert_near(p.body.params.step_height, 0.6);
}

#[test]
fn spec_9_1_1_default_hunger_absorption() {
  // Spec 9.1.1: hunger starts full; maximum absorption is 0, so no
  // absorption is held at spawn.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_eq!(p.food.level, 20);
  assert_near(p.absorption as f64, 0.0);
}

// Spec 9.2.1, regeneration from food

#[test]
fn spec_9_2_1_saturated_heal_every_ten_ticks() {
  // Spec 9.2.1 mode 1: saturation above 0 at hunger 20 heals 1 point
  // every 10 ticks when saturation is 6 or more.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 6.0;
  food.exhaustion = 0.0;
  let h = heals(&mut food, 10, 10.0, true);
  for (i, v) in h.iter().enumerate().take(9) {
    assert!(*v == 0.0, "heal on tick {} was {v}", i + 1);
  }
  assert_near(h[9] as f64, 1.0);
}

#[test]
fn spec_9_2_1_saturated_heal_capped_at_six() {
  // Spec 9.2.1 mode 1: heal is saturation capped at 6, divided by 6,
  // and the same capped amount is added to exhaustion.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 12.0;
  food.exhaustion = 0.0;
  let h = heals(&mut food, 10, 10.0, true);
  assert_near(h[9] as f64, 1.0);
  assert_near(food.exhaustion as f64, 6.0);
}

#[test]
fn spec_9_2_1_saturated_heal_scales_below_six() {
  // Spec 9.2.1 mode 1: saturation 3 gives heal 0.5 and exhaustion 3.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 3.0;
  food.exhaustion = 0.0;
  let h = heals(&mut food, 10, 10.0, true);
  assert_near(h[9] as f64, 0.5);
  assert_near(food.exhaustion as f64, 3.0);
}

#[test]
fn spec_9_2_1_regen_rule_off_blocks_heal() {
  // Spec 9.2.1: natural regeneration needs the rule "Regenerate
  // health" on. With it off, neither mode heals.
  let mut fast = FoodData::new();
  fast.level = 20;
  fast.saturation = 6.0;
  let h = heals(&mut fast, 20, 10.0, false);
  assert!(h.iter().all(|v| *v == 0.0), "fast mode healed: {h:?}");

  let mut slow = FoodData::new();
  slow.level = 18;
  slow.saturation = 0.0;
  let h = heals(&mut slow, 80, 10.0, false);
  assert!(h.iter().all(|v| *v == 0.0), "slow mode healed: {h:?}");
}

#[test]
fn spec_9_2_1_slow_regen_every_80_ticks() {
  // Spec 9.2.1 mode 2: at hunger 18 or more, 1 point every 80 ticks.
  let mut food = FoodData::new();
  food.level = 18;
  food.saturation = 0.0;
  food.exhaustion = 0.0;
  let h = heals(&mut food, 80, 10.0, true);
  assert!(h[..79].iter().all(|v| *v == 0.0), "early heal: {h:?}");
  assert_near(h[79] as f64, 1.0);
}

#[test]
fn spec_9_2_1_slow_regen_needs_hunger_18() {
  // Spec 9.2.1 mode 2: hunger 17 does not trigger slow regeneration.
  let mut food = FoodData::new();
  food.level = 17;
  food.saturation = 0.0;
  food.exhaustion = 0.0;
  let h = heals(&mut food, 80, 10.0, true);
  assert!(h.iter().all(|v| *v == 0.0), "healed at hunger 17: {h:?}");
}

#[test]
fn spec_9_2_1_slow_regen_counter_resets() {
  // Spec 9.2.1 step 4: a tick with no condition met resets the
  // counter. Tick 80 is not hurt, so the 80 counted ticks restart.
  let mut food = FoodData::new();
  food.level = 18;
  food.saturation = 0.0;
  let mut h = Vec::new();
  for tick in 1..=160 {
    let health = if tick == 80 { 20.0 } else { 10.0 };
    h.push(food.tick(health, 20.0, Difficulty::Normal, true).heal);
  }
  assert!(h[..159].iter().all(|v| *v == 0.0), "heal before 160: {h:?}");
  assert_near(h[159] as f64, 1.0);
}

#[test]
fn spec_9_2_1_starvation_counter_80() {
  // Spec 9.2.1 step 3: at hunger 0 the counter runs to 80, and
  // starvation damage applies at that point on Normal.
  let mut food = FoodData::new();
  food.level = 0;
  food.saturation = 0.0;
  food.exhaustion = 0.0;
  let mut starve = Vec::new();
  for _ in 0..80 {
    starve.push(food.tick(10.0, 20.0, Difficulty::Normal, true).starve);
  }
  assert!(starve[..79].iter().all(|v| *v == 0.0), "early: {starve:?}");
  assert!(starve[79] > 0.0, "no starvation at tick 80");
}

// Spec 9.3.2, exhaustion drains saturation, then hunger

#[test]
fn spec_9_3_2_exhaustion_drains_saturation() {
  // Spec 9.3.2: exhaustion above 4.0 loses 4.0 and one saturation.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 5.0;
  food.exhaustion = 4.5;
  food.tick(20.0, 20.0, Difficulty::Normal, false);
  assert_near(food.exhaustion as f64, 0.5);
  assert_near(food.saturation as f64, 4.0);
  assert_eq!(food.level, 20);
}

#[test]
fn spec_9_3_2_exhaustion_at_four_no_drain() {
  // Spec 9.3.2: the drain needs exhaustion to exceed 4.0, so exactly
  // 4.0 does nothing.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 5.0;
  food.exhaustion = 4.0;
  food.tick(20.0, 20.0, Difficulty::Normal, false);
  assert_near(food.exhaustion as f64, 4.0);
  assert_near(food.saturation as f64, 5.0);
}

#[test]
fn spec_9_3_2_one_point_per_tick() {
  // Spec 9.3.2: one drain per tick, even when exhaustion stays above
  // 4.0 afterwards.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 5.0;
  food.exhaustion = 9.0;
  food.tick(20.0, 20.0, Difficulty::Normal, false);
  assert_near(food.exhaustion as f64, 5.0);
  assert_near(food.saturation as f64, 4.0);
}

#[test]
fn spec_9_3_2_hunger_drops_when_saturation_zero() {
  // Spec 9.3.2: with saturation at 0, the drain takes one hunger.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 0.0;
  food.exhaustion = 4.5;
  food.tick(20.0, 20.0, Difficulty::Normal, false);
  assert_eq!(food.level, 19);
  assert_near(food.saturation as f64, 0.0);
  assert_near(food.exhaustion as f64, 0.5);
}

#[test]
fn spec_9_3_2_hunger_not_below_zero() {
  // Spec 9.3.2: hunger does not drop below 0.
  let mut food = FoodData::new();
  food.level = 0;
  food.saturation = 0.0;
  food.exhaustion = 4.5;
  food.tick(20.0, 20.0, Difficulty::Normal, false);
  assert_eq!(food.level, 0);
}

#[test]
fn spec_9_3_2_peaceful_no_hunger_drain() {
  // Spec 9.3.2: hunger is not drained at all on Peaceful.
  let mut food = FoodData::new();
  food.level = 20;
  food.saturation = 0.0;
  food.exhaustion = 4.5;
  food.tick(20.0, 20.0, Difficulty::Peaceful, false);
  assert_eq!(food.level, 20);
}

// Spec 9.4, air supply and drowning

#[test]
fn spec_9_4_max_air_is_300() {
  // Spec 9.4: maximum air supply is 300 ticks, full at spawn.
  let p = spawn_at(FLOOR_TOP, GameMode::Survival);
  assert_eq!(p.body.air, 300);
}

#[test]
fn spec_9_4_air_rises_four_per_tick() {
  // Spec 9.4: out of water, air rises 4 per tick and reaches 300 after
  // 75 ticks from 0.
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  p.body.air = 0;
  step(&mut p, &mut w);
  assert_eq!(p.body.air, 4);
  for _ in 0..74 {
    step(&mut p, &mut w);
  }
  assert_eq!(p.body.air, 300);
}

#[test]
fn spec_9_4_air_drops_one_per_tick_submerged() {
  // Spec 9.4: with eyes in water and no breathing aid, air drops 1 per
  // tick. The eyes at y 12.6 sit inside the water column.
  let mut w = make_world();
  set_water(&mut w, 0, 0, 11, 13);
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  step(&mut p, &mut w);
  assert_eq!(p.body.air, 299);
}

#[test]
fn spec_9_4_drowning_two_points_every_20_ticks() {
  // Spec 9.4: 20 ticks after air hits 0, air resets to 0 and the
  // player takes 2 points of drowning damage.
  let mut w = make_world();
  set_water(&mut w, 0, 0, 11, 13);
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  p.body.air = 0;
  for _ in 0..19 {
    step(&mut p, &mut w);
  }
  assert_eq!(p.body.air, -19);
  assert_near(p.health as f64, 20.0);
  step(&mut p, &mut w);
  assert_eq!(p.body.air, 0);
  assert_near(p.health as f64, 18.0);
}

// Spec 9.5, falling

#[test]
fn spec_9_5_fall_of_four_costs_one_point() {
  // Spec 9.5: a 4 block fall costs 1 point (safe distance 3).
  let mut w = make_world();
  let mut p = spawn_at(15.0, GameMode::Survival);
  land(&mut p, &mut w);
  assert_near(p.health as f64, 19.0);
}

#[test]
fn spec_9_5_fall_of_three_is_free() {
  // Spec 9.1.1 and 9.5: the safe fall distance is 3 blocks.
  let mut w = make_world();
  let mut p = spawn_at(14.0, GameMode::Survival);
  land(&mut p, &mut w);
  assert_near(p.health as f64, 20.0);
}

#[test]
fn spec_9_5_fall_of_23_costs_20_points() {
  // Spec 9.5: a 23 block fall costs 20 points, which is lethal from
  // full health.
  let mut w = make_world();
  let mut p = spawn_at(34.0, GameMode::Survival);
  land(&mut p, &mut w);
  assert_near(p.health as f64, 0.0);
}

#[test]
fn spec_9_5_creative_fall_no_damage() {
  // Spec 9.5 and 9.10: falling does no damage in creative mode.
  let mut w = make_world();
  let mut p = spawn_at(34.0, GameMode::Creative);
  land(&mut p, &mut w);
  assert_near(p.health as f64, 20.0);
}

#[test]
fn spec_9_5_flight_no_fall_damage() {
  // Spec 9.5: players who may fly (spectator here) take no fall damage.
  let mut w = make_world();
  let mut p = spawn_at(34.0, GameMode::Spectator);
  for _ in 0..200 {
    step(&mut p, &mut w);
  }
  assert_near(p.health as f64, 20.0);
  assert!(!p.dead, "spectator died");
}

// Spec 9.7.1, levels and points

#[test]
fn spec_9_7_1_points_needed_table() {
  // Spec 9.7.1: 7 + 2L for L 0 to 14; 37 + 5(L-15) for 15 to 29;
  // 112 + 9(L-30) from 30.
  assert_eq!(Experience::needed(0), 7);
  assert_eq!(Experience::needed(1), 9);
  assert_eq!(Experience::needed(14), 35);
  assert_eq!(Experience::needed(15), 37);
  assert_eq!(Experience::needed(29), 107);
  assert_eq!(Experience::needed(30), 112);
  assert_eq!(Experience::needed(31), 121);
}

#[test]
fn spec_9_7_1_progress_is_points_over_need() {
  // Spec 9.7.1: 3 points at level 0 give progress 3/7.
  let mut e = Experience::default();
  e.add_points(3);
  assert_eq!(e.level, 0);
  assert_near(e.progress as f64, 3.0 / 7.0);
}

#[test]
fn spec_9_7_1_level_1_at_7_points() {
  // Spec 9.7.1: reaching level 1 takes 7 points.
  let mut e = Experience::default();
  e.add_points(6);
  assert_eq!(e.level, 0);
  e.add_points(1);
  assert_eq!(e.level, 1);
  assert_eq!(e.total, 7);
}

#[test]
fn spec_9_7_1_level_15_at_315_points() {
  // Spec 9.7.1: reaching level 15 takes 315 cumulative points.
  let mut e = Experience::default();
  e.add_points(314);
  assert_eq!(e.level, 14);
  e.add_points(1);
  assert_eq!(e.level, 15);
  assert_eq!(e.total, 315);
}

#[test]
fn spec_9_7_1_level_30_at_1395_points() {
  // Spec 9.7.1: reaching level 30 takes 1,395 cumulative points.
  let mut e = Experience::default();
  e.add_points(1394);
  assert_eq!(e.level, 29);
  e.add_points(1);
  assert_eq!(e.level, 30);
  assert_eq!(e.total, 1395);
}

#[test]
fn spec_9_7_1_leftover_progress_rescaled() {
  // Spec 9.7.1: 10 points give level 1 and 3 leftover points, which is
  // progress 3/9 on the level 1 requirement of 9.
  let mut e = Experience::default();
  e.add_points(10);
  assert_eq!(e.level, 1);
  assert_near(e.progress as f64, 1.0 / 3.0);
}

#[test]
fn spec_9_7_1_total_capped_near_2_1_billion() {
  // Spec 9.7.1: total points are capped at about 2.1 billion.
  let mut e = Experience::default();
  e.add_points(u32::MAX);
  assert!(
    e.total >= 2_100_000_000 && e.total <= 2_200_000_000,
    "total was {}",
    e.total
  );
}

#[test]
fn spec_9_7_1_negative_levels_clamp_to_zero() {
  // Spec 9.7.1: removing levels below 0 clamps to 0 and clears
  // progress and total points.
  let mut e = Experience::default();
  e.add_points(20);
  assert_eq!(e.level, 2);
  e.add_levels(-5);
  assert_eq!(e.level, 0);
  assert_eq!(e.total, 0);
  assert_near(e.progress as f64, 0.0);
}

// Spec 9.8.2, refusal texts

#[test]
fn spec_9_8_2_night_only_message() {
  // Spec 9.8.2: the daytime bed rule message.
  assert_eq!(
    SleepRefusal::NotPossibleNow.message(),
    "You can sleep only at night or during thunderstorms"
  );
}

#[test]
fn spec_9_8_2_monsters_nearby_message() {
  // Spec 9.8.2: the hostile-mob message.
  assert_eq!(
    SleepRefusal::NotSafe.message(),
    "You may not rest now; there are monsters nearby"
  );
}

#[test]
fn spec_9_8_2_refusal_event_carries_message() {
  // Spec 9.8.2: a refused attempt shows the message to the player.
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  let ev = p.refuse_sleep(SleepRefusal::NotSafe);
  assert_eq!(
    ev,
    PlayerEvent::Message(
      "You may not rest now; there are monsters nearby".to_string()
    )
  );
}

// Spec 9.10, game modes

#[test]
fn spec_9_10_mode_ids() {
  // Spec 9.10: numbered 0 survival, 1 creative, 2 adventure,
  // 3 spectator.
  assert_eq!(GameMode::Survival.id(), 0);
  assert_eq!(GameMode::Creative.id(), 1);
  assert_eq!(GameMode::Adventure.id(), 2);
  assert_eq!(GameMode::Spectator.id(), 3);
  assert_eq!(GameMode::from_id(3), Some(GameMode::Spectator));
  assert_eq!(GameMode::from_id(4), None);
}

#[test]
fn spec_9_10_survival_abilities() {
  // Spec 9.10 table, survival column.
  let a = GameMode::Survival.abilities();
  assert!(!a.may_fly, "may_fly");
  assert!(!a.instabuild, "instabuild");
  assert!(!a.invulnerable, "invulnerable");
  assert!(a.may_build, "may_build");
  assert!(!a.infinite_materials, "infinite_materials");
}

#[test]
fn spec_9_10_creative_abilities() {
  // Spec 9.10 table, creative column.
  let a = GameMode::Creative.abilities();
  assert!(a.may_fly, "may_fly");
  assert!(a.instabuild, "instabuild");
  assert!(a.invulnerable, "invulnerable");
  assert!(a.may_build, "may_build");
  assert!(a.infinite_materials, "infinite_materials");
}

#[test]
fn spec_9_10_adventure_abilities() {
  // Spec 9.10 table, adventure column.
  let a = GameMode::Adventure.abilities();
  assert!(!a.may_fly, "may_fly");
  assert!(!a.instabuild, "instabuild");
  assert!(!a.invulnerable, "invulnerable");
  assert!(!a.may_build, "may_build");
  assert!(!a.infinite_materials, "infinite_materials");
}

#[test]
fn spec_9_10_spectator_abilities() {
  // Spec 9.10 table, spectator column; spectators start flying.
  let a = GameMode::Spectator.abilities();
  assert!(a.may_fly, "may_fly");
  assert!(a.flying, "flying at start");
  assert!(!a.instabuild, "instabuild");
  assert!(a.invulnerable, "invulnerable");
  assert!(!a.may_build, "may_build");
  assert!(!a.infinite_materials, "infinite_materials");
}

#[test]
fn spec_9_10_default_mode_applies() {
  // Spec 9.10: the default game mode applies to new players.
  let p = spawn_at(FLOOR_TOP, GameMode::Adventure);
  assert_eq!(p.game_mode, GameMode::Adventure);
}

#[test]
fn spec_9_10_mode_change_remembers_previous() {
  // Spec 9.10: a mode change remembers the previous mode and applies
  // the new mode's abilities.
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  p.set_game_mode(GameMode::Creative);
  assert_eq!(p.game_mode, GameMode::Creative);
  assert_eq!(p.previous_game_mode, Some(GameMode::Survival));
  assert!(p.abilities.instabuild, "instabuild after change");
  assert!(p.abilities.may_fly, "may_fly after change");
}

#[test]
fn spec_9_10_spectator_cannot_be_hurt() {
  // Spec 9.10: spectators cannot be hurt.
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Spectator);
  let out = p.hurt(
    &DamageSource::new(DamageType::Generic),
    5.0,
    &mut w,
    &mut haiku_core::Rng::new(0),
  );
  assert_near(out.dealt as f64, 0.0);
  assert_near(p.health as f64, 20.0);
}

// Spec 10.2.2, invulnerability window

#[test]
fn spec_10_2_2_hit_starts_twenty_tick_window() {
  // Spec 10.2.2: a hit makes the creature invulnerable for 20 ticks.
  let mut dw = DamageWindow::default();
  assert_near(dealt(dw.admit(5.0, false)), 5.0);
  assert_eq!(dw.invul_ticks, 20);
}

#[test]
fn spec_10_2_2_hurt_flash_lasts_ten_ticks() {
  // Spec 10.2.2: the visual hurt flash lasts 10 ticks.
  let mut dw = DamageWindow::default();
  dw.admit(5.0, false);
  for _ in 0..9 {
    dw.tick();
  }
  assert_eq!(dw.hurt_flash, 1);
  dw.tick();
  assert_eq!(dw.hurt_flash, 0);
}

#[test]
fn spec_10_2_2_weaker_or_equal_hit_does_nothing() {
  // Spec 10.2.2: in the first half, a weaker or equal hit deals
  // nothing.
  let mut dw = DamageWindow::default();
  dw.admit(5.0, false);
  assert_near(dealt(dw.admit(3.0, false)), 0.0);
  assert_near(dealt(dw.admit(5.0, false)), 0.0);
}

#[test]
fn spec_10_2_2_stronger_hit_deals_excess_in_first_half() {
  // Spec 10.2.2: in the first half, a stronger hit deals only the
  // excess over the previous hit, and does not restart the window.
  let mut dw = DamageWindow::default();
  dw.admit(5.0, false);
  for _ in 0..5 {
    dw.tick();
  }
  assert_near(dealt(dw.admit(8.0, false)), 3.0);
  assert_eq!(dw.invul_ticks, 15);
}

#[test]
fn spec_10_2_2_full_hit_at_ten_or_below() {
  // Spec 10.2.2: at countdown 10 or below, a hit applies in full and
  // restarts the 20 tick window.
  let mut dw = DamageWindow::default();
  dw.admit(5.0, false);
  for _ in 0..10 {
    dw.tick();
  }
  assert_eq!(dw.invul_ticks, 10);
  assert_near(dealt(dw.admit(3.0, false)), 3.0);
  assert_eq!(dw.invul_ticks, 20);
}

#[test]
fn spec_10_2_2_bypass_hit_applies_in_full() {
  // Spec 10.2.2: a bypass type ignores the window and applies in full.
  let mut dw = DamageWindow::default();
  dw.admit(5.0, false);
  assert_near(dealt(dw.admit(2.0, true)), 2.0);
}

#[test]
fn spec_10_2_2_creative_takes_no_generic_damage() {
  // Spec 10.2.2: creative players take no damage except from bypass
  // types.
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Creative);
  let out = p.hurt(
    &DamageSource::new(DamageType::Generic),
    5.0,
    &mut w,
    &mut haiku_core::Rng::new(0),
  );
  assert_near(out.dealt as f64, 0.0);
  assert_near(p.health as f64, 20.0);
}

#[test]
fn spec_10_2_2_creative_takes_generic_kill() {
  // Spec 10.2.2: Generic Kill bypasses invulnerability, so it still
  // hurts a creative player.
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Creative);
  let src = DamageSource::new(DamageType::GenericKill);
  let out = p.hurt(&src, 5.0, &mut w, &mut haiku_core::Rng::new(0));
  assert!(out.dealt > 0.0, "GenericKill dealt {}", out.dealt);
}

// Spec 10.9.2, effect table

#[test]
fn spec_10_9_2_regeneration_intervals() {
  // Spec 10.9.2: Regeneration heals 1 point each (50 >> amplifier)
  // ticks: 50, 25, 12, 6, 3, 1, and 1 from amplifier 6 on.
  let expected = [50u32, 25, 12, 6, 3, 1, 1];
  for (amp, want) in expected.iter().enumerate() {
    let mut fx = ActiveEffects::new();
    fx.add(effect(StatusEffect::Regeneration, amp as u8, Some(1000)));
    let got = first_tick_where(&mut fx, false, heal_of);
    assert_eq!(got, *want, "regeneration amplifier {amp}");
  }
}

#[test]
fn spec_10_9_2_poison_intervals() {
  // Spec 10.9.2: Poison deals 1 magic damage each (25 >> amplifier)
  // ticks: 25, 12, 6, 3, 1.
  let expected = [25u32, 12, 6, 3, 1];
  for (amp, want) in expected.iter().enumerate() {
    let mut fx = ActiveEffects::new();
    fx.add(effect(StatusEffect::Poison, amp as u8, Some(1000)));
    let got = first_tick_where(&mut fx, false, magic_of);
    assert_eq!(got, *want, "poison amplifier {amp}");
  }
}

#[test]
fn spec_10_9_2_poison_undead_immune() {
  // Spec 10.9.2: Poison is ignored by undead.
  let mut fx = ActiveEffects::new();
  fx.add(effect(StatusEffect::Poison, 0, Some(1000)));
  for t in 1..=100 {
    let p = fx.tick(true);
    assert_near(p.magic_damage as f64, 0.0);
    assert!(p.magic_damage == 0.0, "undead hit on tick {t}");
  }
}

#[test]
fn spec_10_9_2_poison_never_lowers_health_below_one() {
  // Spec 10.9.2: Poison never lowers health below 1.
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  p.health = 1.0;
  p.effects.add(effect(StatusEffect::Poison, 0, Some(200)));
  for t in 1..=100 {
    step(&mut p, &mut w);
    assert!(
      p.health >= 1.0 && !p.dead,
      "health {} at tick {t}",
      p.health
    );
  }
}

#[test]
fn spec_10_9_2_hunger_exhaustion_per_level() {
  // Spec 10.9.2: Hunger adds 0.005 exhaustion per level each tick,
  // where level is amplifier plus 1.
  let mut fx0 = ActiveEffects::new();
  fx0.add(effect(StatusEffect::Hunger, 0, Some(1000)));
  let e0 = fx0.tick(false).exhaustion as f64;
  assert_near(e0, 0.005);

  let mut fx1 = ActiveEffects::new();
  fx1.add(effect(StatusEffect::Hunger, 1, Some(1000)));
  let e1 = fx1.tick(false).exhaustion as f64;
  assert_near(e1, 0.01);
}

#[test]
fn spec_10_9_2_resistance_twenty_percent_per_level() {
  // Spec 10.9.2: Resistance removes 20 percent of damage per level,
  // so the factor is 0.8 at amplifier 0 and 0.6 at amplifier 1.
  assert_near(ActiveEffects::new().resistance_factor() as f64, 1.0);

  let mut fx0 = ActiveEffects::new();
  fx0.add(effect(StatusEffect::Resistance, 0, Some(1000)));
  assert_near(fx0.resistance_factor() as f64, 0.8);

  let mut fx1 = ActiveEffects::new();
  fx1.add(effect(StatusEffect::Resistance, 1, Some(1000)));
  assert_near(fx1.resistance_factor() as f64, 0.6);
}

#[test]
fn spec_10_9_2_type_column_listed_effects() {
  // Spec 10.9.2: the Type column for the effects this crate defines.
  assert_eq!(
    StatusEffect::Regeneration.category(),
    EffectCategory::Beneficial
  );
  assert_eq!(
    StatusEffect::Absorption.category(),
    EffectCategory::Beneficial
  );
  assert_eq!(
    StatusEffect::Resistance.category(),
    EffectCategory::Beneficial
  );
  assert_eq!(
    StatusEffect::FireResistance.category(),
    EffectCategory::Beneficial
  );
  assert_eq!(StatusEffect::Poison.category(), EffectCategory::Harmful);
  assert_eq!(StatusEffect::Hunger.category(), EffectCategory::Harmful);
  assert_eq!(StatusEffect::Nausea.category(), EffectCategory::Harmful);
}

/// Spec 4.1.1: mining runs while the attack button is held, so a block in
/// view breaks after enough ticks with the button down.
#[test]
fn spec_4_1_1_holding_attack_breaks_the_block_in_view() {
  let mut w = make_world();
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  land(&mut p, &mut w);
  let floor = BlockPos::new(0, FLOOR_Y, 0);
  let held = PlayerInput {
    pitch: 90.0,
    mine: true,
    ..PlayerInput::default()
  };
  let mut blocks = BlockEntities::new();
  let mut rng = Rng::new(7);
  for _ in 0..400 {
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    p.tick(&held, &mut ctx);
  }
  let state = w.block(floor).expect("the floor cell is loaded");
  assert_eq!(
    Content::get().blocks.block_of(state),
    Content::get()
      .blocks
      .block_of(Content::get().blocks.default_state(BlockKind::Air)),
    "the floor block must be gone after holding attack"
  );
}


/// Block breaking spec, test T3, through the whole player tick: a plain
/// diamond pickaxe held on a column of four stone blocks over the head.
/// The break starts on the first tick with the button down, each block
/// takes 6 ticks of progress, and 6 more ticks pass before the next
/// break starts.
#[test]
fn block_breaking_t3_six_ticks_a_block_and_six_between() {
  let content = Content::get();
  let mut w = make_world();
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  let column: Vec<BlockPos> = (3..7)
    .map(|above| BlockPos::new(0, FLOOR_Y + above, 0))
    .collect();
  for &pos in &column {
    w.set_block(pos, stone, SetBlockFlags::RAW)
      .expect("the column lies in a loaded chunk");
  }
  let mut p = spawn_at(FLOOR_TOP, GameMode::Survival);
  land(&mut p, &mut w);
  let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
  *p.inventory.hand_mut(Hand::Main) =
    Some(ItemStack::new(content.items.id(pick), 1, content));
  let held = PlayerInput {
    pitch: -90.0,
    mine: true,
    ..PlayerInput::default()
  };
  let mut blocks = BlockEntities::new();
  let mut rng = Rng::new(7);
  let mut broke = Vec::new();
  for tick in 1..=50_u32 {
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    p.tick(&held, &mut ctx);
    let gone = column
      .iter()
      .filter(|&&pos| w.block(pos) != Some(stone))
      .count();
    if gone > broke.len() {
      broke.push(tick);
    }
  }
  assert_eq!(broke, vec![7, 19, 31, 43], "ticks of the four breaks");
  let worn = p.inventory.hand(Hand::Main).map(|s| s.damage);
  assert_eq!(worn, Some(4), "one durability a block");
}
