//! Scenario tests M1, M3, M5, M11, M12 and M13 of the four-creatures
//! spec (section 9), run through the public API of the mobs crate (R530).
//! M5 has the pace of the owner's document on the skeleton's bow, which is
//! the newer one (R689), and B14 of that document is here too.
//!
//! Each scenario builds a small world, puts creatures and a player in it,
//! and ticks them as the session does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

use haiku_content::{
  Biome, BlockKind, Content, DamageSource, DamageType, ItemKind, MobKind,
  RockKind,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_items::{BlockEntities, EquipmentSlot, ItemStack};
use haiku_mobs::{
  EntityKind, EntityStore, Mob, MobBrain, MobTickContext, NaturalSpawner,
  SpawnReason,
};
use haiku_player::{
  Body, GameMode, MeleeHit, Player, PlayerInput, PlayerTickContext,
};
use haiku_world::{Chunk, Difficulty, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunk every scenario runs in.
const HOME: ChunkPos = ChunkPos::new(0, 0);

/// Ticks of noon on the world clock (spec 5.4).
const NOON: u64 = 6_000;

/// Ticks of midnight on the world clock.
const MIDNIGHT: u64 = 18_000;

/// Ticks of natural spawning in a scenario. A pack starts at a random
/// height between the bottom of the world and the surface (R572), so many
/// ticks pass before one starts in the room.
const TICKS: u32 = 20_000;

/// The world position of the floor's top face: creatures stand at it.
const FLOOR_Y: f64 = 64.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// One loaded plains chunk with a stone base at y 62 and a stone floor at
/// y 63. A `roof` height above 0 adds a stone ceiling over the whole
/// chunk at that y. The clock is set to `time`.
fn world_with(roof: i32, time: u64) -> World {
  let content = Content::get();
  let mut world = World::new(1, Rng::new(1), content);
  let mut chunk = Chunk::new(HOME, DimensionHeights::OVERWORLD);
  for cz in 0..4 {
    for cx in 0..4 {
      chunk.set_biome(cx, cz, Biome::Plains);
    }
  }
  world.insert_chunk(chunk);
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  for z in 0..CHUNK_WIDTH {
    for x in 0..CHUNK_WIDTH {
      for y in [62, 63] {
        put(&mut world, BlockPos::new(x, y, z), stone);
      }
      if roof > 0 {
        put(&mut world, BlockPos::new(x, roof, z), stone);
      }
    }
  }
  world.finish_chunk(HOME);
  world.spawn = BlockPos::new(1000, 64, 1000);
  world.clock.set(time);
  world
}

/// Puts `state` at `pos`.
fn put(
  world: &mut World,
  pos: BlockPos,
  state: haiku_content::BlockStateId,
) {
  world
    .set_block(pos, state, SetBlockFlags::DEFAULT)
    .expect("the cell lies in the loaded chunk");
}

/// A survival player with feet at (`x`, 64, `z`).
fn player_at(x: f64, z: f64) -> Player {
  let feet = Vec3::new(x, FLOOR_Y, z);
  Player::new(feet, GameMode::Survival, Content::get())
}

/// One tick of `store` with `ticking` as the ticking and live set.
fn tick_store(
  store: &mut EntityStore,
  world: &mut World,
  player: &mut Player,
  rng: &mut Rng,
) {
  let ticking = [HOME];
  let mut ctx = MobTickContext {
    world,
    player,
    ticking: &ticking[..],
    live: &ticking[..],
    rng,
  };
  store.tick(&mut ctx);
}

/// The kind of mob `id` is in `store`.
fn kind_of(store: &EntityStore, id: EntityId) -> Option<MobKind> {
  match store.get(id).map(|entity| &entity.kind) {
    Some(EntityKind::Mob(mob)) => Some(mob.kind),
    _ => None,
  }
}

/// The mobs of `store` as (kind, feet) pairs.
fn mobs_of(store: &EntityStore) -> Vec<(MobKind, Vec3)> {
  store
    .ids()
    .into_iter()
    .filter_map(|id| {
      let kind = kind_of(store, id)?;
      Some((kind, store.get(id)?.body.pos))
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// M1: a sealed room, lit and dark

/// A world with a stone ceiling over the chunk, so that every cell at
/// y 64 has no sky light. `torches` places a torch at each cell given.
fn sealed_room(torches: &[(i32, i32)]) -> World {
  let mut world = world_with(70, NOON);
  let content = Content::get();
  let torch = content.blocks.default_state(BlockKind::Torch);
  for &(x, z) in torches {
    put(&mut world, BlockPos::new(x, 64, z), torch);
  }
  world.process_light(1_000_000);
  world
}

/// Ticks the natural spawner of `world` for `ticks` ticks, with the
/// player 25 blocks past the east edge, and returns the final store and
/// the most mobs one tick spawned.
fn run_spawner(
  world: &World,
  seed: u64,
  ticks: u32,
) -> (EntityStore, u32) {
  let content = Content::get();
  let player = player_at(40.5, 8.5);
  let mut store = EntityStore::new(content);
  let mut spawner = NaturalSpawner::new();
  let mut rng = Rng::new(seed);
  let mut most = 0;
  for _ in 0..ticks {
    let spawned =
      spawner.tick(&mut store, world, &player, &[HOME], &mut rng);
    most = most.max(spawned);
  }
  (store, most)
}

#[test]
fn r530_m1_a_room_lit_at_every_cell_spawns_nothing() {
  // Five torches, at the middle and the corners, light every cell of the
  // chunk at y 64 to level 1 or more. Level 1 is already too bright.
  let torches = [(8, 8), (0, 0), (15, 0), (0, 15), (15, 15)];
  let world = sealed_room(&torches);
  for x in 0..CHUNK_WIDTH {
    for z in 0..CHUNK_WIDTH {
      let light = world.block_light(BlockPos::new(x, 64, z));
      assert!(light.is_some_and(|l| l >= 1), "({x}, {z}): {light:?}");
    }
  }
  for seed in 0..3 {
    let (store, _) = run_spawner(&world, seed, TICKS);
    assert!(store.is_empty(), "seed {seed}: {:?}", mobs_of(&store));
  }
}

#[test]
fn r530_m1_in_the_dark_room_three_kinds_come_in_packs_of_up_to_4() {
  let world = sealed_room(&[]);
  let mut kinds = BTreeSet::new();
  let mut biggest_tick = 0;
  for seed in 0..3 {
    let (store, most) = run_spawner(&world, seed, TICKS);
    assert!(!store.is_empty(), "seed {seed}: nothing appeared");
    biggest_tick = biggest_tick.max(most);
    for (kind, _) in mobs_of(&store) {
      kinds.insert(format!("{kind:?}"));
    }
  }
  assert!(kinds.contains("Zombie"), "{kinds:?}");
  assert!(kinds.contains("Skeleton"), "{kinds:?}");
  assert!(kinds.contains("Creeper"), "{kinds:?}");
  // One tick makes up to 3 packs, of at most 4 each.
  assert!(biggest_tick <= 12, "a tick spawned {biggest_tick}");
  assert!(biggest_tick >= 2, "packs hold more than one: {biggest_tick}");
}

#[test]
fn r530_m1_one_torch_leaves_exactly_the_dark_cells_to_the_spawner() {
  // One torch in the corner lights 13 cells of reach: the cells at
  // distance 13 have level 1 and the cells beyond have 0. Everything that
  // spawns stands at level 0, and the far half of the room does fill up.
  let world = sealed_room(&[(0, 0)]);
  let lit = BlockPos::new(13, 64, 0);
  assert_eq!(world.block_light(lit), Some(1), "a cell at level 1");
  let mut spawned = 0;
  for seed in 0..4 {
    let (store, _) = run_spawner(&world, seed, TICKS);
    for (kind, feet) in mobs_of(&store) {
      let cell = BlockPos::containing(feet);
      let light = world.block_light(cell);
      assert_eq!(light, Some(0), "{kind:?} stands at {cell:?}");
      spawned += 1;
    }
  }
  assert!(spawned > 100, "the dark cells do spawn: {spawned}");
}

// M3: daylight

/// The burn counter that a `kind` mob at (8.5, 64, 8.5) of `world` has
/// after `ticks` ticks, the largest it reached, with the player far away
/// and `in_water` set on its body. `helmet` puts an iron helmet on its
/// head. The second value is the wear of the helmet at the end.
fn burn_run(
  kind: MobKind,
  world: &mut World,
  in_water: bool,
  helmet: bool,
  ticks: u32,
) -> (i32, u16) {
  let content = Content::get();
  let far = Vec3::new(200.5, FLOOR_Y, 200.5);
  let mut player = Player::new(far, GameMode::Survival, content);
  let mut rng = Rng::new(54);
  let mut mob = Mob::new(kind, content, &mut rng);
  mob.growth = 0;
  mob.brain = MobBrain::Idle { cooldown: 100_000 };
  if helmet {
    let iron = ItemKind::Armor(
      haiku_content::ArmorPiece::Helmet,
      haiku_content::ArmorMaterial::Iron,
    );
    let stack = ItemStack::of(iron, 1, content);
    mob.equip(EquipmentSlot::Head, Some(stack), content);
  }
  let params = Mob::body_params(content.mob(kind), false);
  let mut body = Body::new(Vec3::new(8.5, FLOOR_Y, 8.5), params);
  let mut burning = 0;
  for _ in 0..ticks {
    body.in_water = in_water;
    let mut ctx = MobTickContext {
      world: &mut *world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    mob.tick(EntityId(1), &mut body, &mut ctx, None);
    // The mob is hurt by its own fire through the store only, so its
    // health does not matter here: keep it alive.
    mob.health = 20.0;
    burning = burning.max(body.fire_ticks);
  }
  let wear = mob
    .equipped(EquipmentSlot::Head)
    .map_or(0, |stack| stack.damage);
  (burning, wear)
}

#[test]
fn r530_m3_the_zombie_and_the_skeleton_burn_at_noon_in_the_open() {
  for kind in [MobKind::Zombie, MobKind::Skeleton] {
    let mut world = world_with(0, NOON);
    let (burning, _) = burn_run(kind, &mut world, false, false, 3);
    assert!(burning > 0, "{kind:?} burns at noon under open sky");
    let mut night = world_with(0, MIDNIGHT);
    let (burning, _) = burn_run(kind, &mut night, false, false, 3);
    assert_eq!(burning, 0, "{kind:?} does not burn at night");
  }
}

#[test]
fn r530_m3_the_creeper_and_the_wither_skeleton_never_burn() {
  for kind in [MobKind::Creeper, MobKind::WitherSkeleton] {
    let mut world = world_with(0, NOON);
    let (burning, _) = burn_run(kind, &mut world, false, false, 40);
    assert_eq!(burning, 0, "{kind:?} does not burn at noon");
  }
}

#[test]
fn r530_m3_a_roof_or_water_stops_the_burning() {
  for kind in [MobKind::Zombie, MobKind::Skeleton] {
    let mut roofed = world_with(70, NOON);
    let (burning, _) = burn_run(kind, &mut roofed, false, false, 40);
    assert_eq!(burning, 0, "{kind:?} under a roof");
    let mut open = world_with(0, NOON);
    let (burning, _) = burn_run(kind, &mut open, true, false, 40);
    assert_eq!(burning, 0, "{kind:?} standing in water");
  }
}

#[test]
fn r530_m3_a_helmet_stops_the_burning_and_wears() {
  for kind in [MobKind::Zombie, MobKind::Skeleton] {
    let mut world = world_with(0, NOON);
    let (burning, wear) = burn_run(kind, &mut world, false, true, 150);
    assert_eq!(burning, 0, "{kind:?} wears a helmet");
    assert!(wear > 0, "{kind:?}: the helmet wears in the sun");
  }
}

// M5: a skeleton ten cells off

/// The ticks at which a new arrow appears, and the points each arrow
/// hit took from the player, in `ticks` ticks of a skeleton with a plain bow
/// at (3.5, 64, 8.5) and a survival player at (13.5, 64, 8.5), on
/// `difficulty`.
fn skeleton_duel(
  difficulty: Difficulty,
  ticks: u32,
) -> (Vec<u32>, Vec<f32>) {
  let content = Content::get();
  let mut world = world_with(0, MIDNIGHT);
  world.difficulty = difficulty;
  let mut player = player_at(13.5, 8.5);
  let mut store = EntityStore::new(content);
  let mut rng = Rng::new(9);
  let feet = Vec3::new(3.5, FLOOR_Y, 8.5);
  let id = store
    .summon(MobKind::Skeleton, feet, SpawnReason::Command, &world, &mut rng)
    .expect("the spot is free");
  // Its bow may have come enchanted (R691).
  if let Some(EntityKind::Mob(mob)) = store.get_mut(id).map(|e| &mut e.kind)
  {
    let bow = ItemStack::of(ItemKind::Bow, 1, content);
    mob.equip(EquipmentSlot::Mainhand, Some(bow), content);
  }
  let mut seen: BTreeSet<EntityId> = BTreeSet::new();
  let mut shots = Vec::new();
  let mut hits = Vec::new();
  for tick in 1..=ticks {
    player.health = 20.0;
    player.damage_window.tick();
    tick_store(&mut store, &mut world, &mut player, &mut rng);
    for id in store.ids() {
      let is_arrow =
        matches!(store.get(id).map(|e| &e.kind), Some(EntityKind::Arrow(_)));
      if is_arrow && seen.insert(id) {
        shots.push(tick);
      }
    }
    if player.health < 20.0 {
      hits.push(20.0 - player.health);
    }
  }
  (shots, hits)
}

#[test]
fn r530_m5_a_skeleton_shoots_every_3_seconds_on_normal() {
  // The newer document has 3 seconds here and 2 on Hard (R689), and the
  // older one had 2 and 1.
  let (shots, hits) = skeleton_duel(Difficulty::Normal, 900);
  assert_eq!(shots.len(), 15, "shots at {shots:?}");
  for pair in shots.windows(2) {
    assert_eq!(pair[1] - pair[0], 60, "shots at {shots:?}");
  }
  assert!(hits.len() >= 3, "{} hits in {} shots", hits.len(), shots.len());
  for hit in &hits {
    assert!((3.0..=5.0).contains(hit), "a hit of {hit} on Normal");
  }
}

#[test]
fn r530_m5_a_skeleton_shoots_every_2_seconds_on_hard() {
  // R689 and R690, in place of the 35 ticks and the 8 to 13 points of R687.
  let (shots, hits) = skeleton_duel(Difficulty::Hard, 3_000);
  assert_eq!(shots.len(), 75, "shots at {shots:?}");
  for pair in shots.windows(2) {
    assert_eq!(pair[1] - pair[0], 40, "shots at {shots:?}");
  }
  // Nearly every arrow hits a player who stands still.
  assert!(hits.len() >= 70, "{} hits in {} shots", hits.len(), shots.len());
  for hit in &hits {
    assert!((4.0..=8.0).contains(hit), "a hit of {hit} on Hard");
  }
  let best = hits.iter().copied().fold(0.0_f32, f32::max);
  let worst = hits.iter().copied().fold(99.0_f32, f32::min);
  assert!(best > worst, "the hits differ: {hits:?}");
}

// M11: one hit of a wither skeleton

#[test]
fn r530_m11_a_wither_blow_takes_8_at_once_and_5_over_10_seconds() {
  let content = Content::get();
  let mut world = world_with(0, MIDNIGHT);
  world.rules.natural_regeneration = false;
  let mut player = player_at(8.5, 8.5);
  let mut rng = Rng::new(3);
  let mut wither = Mob::new(MobKind::WitherSkeleton, content, &mut rng);
  let params = Mob::body_params(content.mob(MobKind::WitherSkeleton), false);
  let mut body = Body::new(Vec3::new(7.5, FLOOR_Y, 8.5), params);
  let mut ctx = MobTickContext {
    world: &mut world,
    player: &mut player,
    ticking: &[],
    live: &[],
    rng: &mut rng,
  };
  wither.tick(EntityId(1), &mut body, &mut ctx, None);
  assert_eq!(player.health, 12.0, "8 points at once");
  assert!(player.is_withered());
  // Ten seconds on: one point every two seconds, five in all.
  let mut blocks = BlockEntities::new();
  let mut drops: Vec<u32> = Vec::new();
  let mut last = player.health;
  for tick in 1..=220 {
    let mut ctx = PlayerTickContext {
      world: &mut world,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    player.tick(&PlayerInput::default(), &mut ctx);
    if player.health < last {
      assert_eq!(last - player.health, 1.0, "one point at a time");
      drops.push(tick);
    }
    last = player.health;
  }
  assert_eq!(drops.len(), 5, "five points over ten seconds: {drops:?}");
  for pair in drops.windows(2) {
    assert_eq!(pair[1] - pair[0], 40, "one every 2 seconds: {drops:?}");
  }
  assert_eq!(player.health, 7.0, "12 less 5");
  assert!(!player.is_withered(), "the withering is over");
}

// M12: openings 2 and 3 cells high

/// A night world with a wall across x 8 from z 0 to 15, with a gap
/// `gap` cells high at z 8, on the floor, and a ceiling-high wall over it.
fn wall_world(gap: i32) -> World {
  let mut world = world_with(0, MIDNIGHT);
  let content = Content::get();
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  for z in 0..CHUNK_WIDTH {
    for y in 64..76 {
      if z == 8 && y < 64 + gap {
        continue;
      }
      put(&mut world, BlockPos::new(8, y, z), stone);
    }
  }
  world
}

/// The x that a `kind` mob has after `ticks` ticks of walking at a player
/// behind the wall: the mob starts at x 3.5 and the player stands at
/// x 13.5, both at z 8.5, in a world whose gap is `gap` cells high.
fn x_behind_wall(kind: MobKind, gap: i32, ticks: u32) -> f64 {
  let content = Content::get();
  let mut world = wall_world(gap);
  let mut player = player_at(13.5, 8.5);
  let mut rng = Rng::new(12);
  let mut mob = Mob::new(kind, content, &mut rng);
  mob.growth = 0;
  let params = Mob::body_params(content.mob(kind), false);
  let mut body = Body::new(Vec3::new(3.5, FLOOR_Y, 8.5), params);
  for _ in 0..ticks {
    player.health = 20.0;
    player.damage_window.tick();
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    mob.tick(EntityId(1), &mut body, &mut ctx, None);
    mob.health = 20.0;
  }
  body.pos.x
}

#[test]
fn r530_m12_a_zombie_passes_openings_2_and_3_cells_high() {
  for gap in [2, 3] {
    let x = x_behind_wall(MobKind::Zombie, gap, 400);
    assert!(x > 9.0, "the zombie passed a gap of {gap}: x {x}");
  }
}

#[test]
fn r530_m12_a_wither_skeleton_passes_only_the_3_cell_opening() {
  let blocked = x_behind_wall(MobKind::WitherSkeleton, 2, 400);
  assert!(blocked < 8.0, "stopped by the 2-cell gap at x {blocked}");
  let passed = x_behind_wall(MobKind::WitherSkeleton, 3, 400);
  assert!(passed > 9.0, "through the 3-cell gap, x {passed}");
}

// M13: a thousand kills by hand

/// The totals of every item dropped by `kills` kills of `kind`, each by one
/// hit of the player's bare hand without Looting, on Normal.
fn drops_of(kind: MobKind, kills: u32) -> BTreeMap<String, u32> {
  let content = Content::get();
  let mut world = world_with(70, MIDNIGHT);
  let mut player = player_at(200.5, 200.5);
  let mut store = EntityStore::new(content);
  let mut rng = Rng::new(1_300 + u64::from(kills));
  let mut totals = BTreeMap::new();
  let hit = MeleeHit {
    source: DamageSource::new(DamageType::PlayerAttack)
      .by(EntityId::PLAYER, true),
    damage: 100.0,
    knockback: 0.0,
    critical: false,
    sprint_hit: false,
    disables_shield: false,
    strength: 1.0,
    smite: 0,
    bane: 0,
    looting: 0,
    sweep: None,
  };
  for _ in 0..kills {
    let feet = Vec3::new(8.5, FLOOR_Y, 8.5);
    let id = store
      .summon(kind, feet, SpawnReason::Command, &world, &mut rng)
      .expect("the spot is free");
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut rng,
    };
    let outcome = store.melee(id, &hit, &mut ctx).expect("the hit lands");
    assert!(outcome.killed);
    for other in store.ids() {
      if let Some(EntityKind::Item(item)) =
        store.get(other).map(|entity| &entity.kind)
      {
        let name = item.stack.def(content).name.to_string();
        *totals.entry(name).or_insert(0) += u32::from(item.stack.count);
      }
      store.remove(other);
    }
  }
  totals
}

/// The average of `item` per kill in `totals` over `kills` kills.
fn average(totals: &BTreeMap<String, u32>, item: &str, kills: u32) -> f64 {
  f64::from(totals.get(item).map_or(0, |count| *count)) / f64::from(kills)
}

#[test]
fn r530_m13_a_thousand_kills_of_each_give_the_average_drops() {
  let kills = 1_000;
  let cases: [(MobKind, &[(&str, f64)]); 4] = [
    (MobKind::Zombie, &[("rotten_flesh", 1.0)]),
    (MobKind::Skeleton, &[("bone", 1.0), ("arrow", 1.0)]),
    (MobKind::Creeper, &[("gunpowder", 1.0)]),
    (
      MobKind::WitherSkeleton,
      &[("coal", 1.0 / 3.0), ("bone", 1.0)],
    ),
  ];
  for (kind, expected) in cases {
    let totals = drops_of(kind, kills);
    for (item, want) in expected {
      let got = average(&totals, item, kills);
      assert!(
        (got - want).abs() < 0.1,
        "{kind:?}: {item} averages {got}, the spec has {want}"
      );
    }
  }
}

#[test]
fn r691_b14_between_67_and_103_bows_in_a_thousand_skeletons() {
  // Bow document, 13, B14, ten times over, so that chance counts for less.
  let totals = drops_of(MobKind::Skeleton, 10_000);
  let bows = totals.get("bow").map_or(0, |n| *n);
  assert!((670..=1_030).contains(&bows), "{bows} bows in 10,000 kills");
}

#[test]
fn r530_m13_about_25_skulls_in_a_thousand_wither_skeletons() {
  let totals = drops_of(MobKind::WitherSkeleton, 1_000);
  let skulls = totals.get("wither_skeleton_skull").map_or(0, |n| *n);
  assert!((10..=45).contains(&skulls), "{skulls} skulls in 1000 kills");
  // The other three have no skull by hand.
  for kind in [MobKind::Zombie, MobKind::Skeleton, MobKind::Creeper] {
    let totals = drops_of(kind, 200);
    let heads = totals.keys().filter(|name| name.ends_with("head")).count();
    let skull = totals.keys().filter(|n| n.ends_with("skull")).count();
    assert_eq!(heads + skull, 0, "{kind:?} drops no head by hand");
  }
}
