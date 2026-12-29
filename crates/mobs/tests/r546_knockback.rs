//! R546: creatures take knockback (spec 10.4).
//!
//! Each scenario puts a creature on a flat floor, hits it as the session
//! does, and ticks the store while it records where the creature is.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, Biome, BlockKind, Content, DamageSource,
  DamageType, ItemKind, MobKind, RockKind, ThrownKind,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_items::{EquipmentSlot, ItemStack};
use haiku_mobs::{
  Defender, DefenderSpec, EntityKind, EntityStore, MobTickContext,
  SpawnReason,
};
use haiku_player::{BowShot, GameMode, MeleeHit, Player};
use haiku_world::{
  Chunk, Explosion, ExplosionInteraction, ExplosionPlan, SetBlockFlags,
  World,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunk every scenario runs in.
const HOME: ChunkPos = ChunkPos::new(0, 0);

/// The height of the floor's top face.
const FLOOR_Y: f64 = 64.0;

/// Ticks a new creature takes to stand on the floor before the blow.
const SETTLE: usize = 3;

/// Ticks of midnight, so that nothing burns.
const MIDNIGHT: u64 = 18_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where a creature was after each tick: (x, y, z) offsets from where it
/// stood when it was hit.
type Track = Vec<(f64, f64, f64)>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A flat plains chunk with a stone floor whose top face is at y 64.
fn flat_world() -> World {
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
        world
          .set_block(BlockPos::new(x, y, z), stone, SetBlockFlags::DEFAULT)
          .expect("the cell lies in the loaded chunk");
      }
    }
  }
  world.finish_chunk(HOME);
  world.spawn = BlockPos::new(1000, 64, 1000);
  world.clock.set(MIDNIGHT);
  world
}

/// A survival player at (`x`, 64, `z`) that faces +x.
fn player_at(x: f64, z: f64) -> Player {
  let feet = Vec3::new(x, FLOOR_Y, z);
  let mut player = Player::new(feet, GameMode::Survival, Content::get());
  player.body.yaw = -90.0;
  player
}

/// The swing of a player's bare hand or weapon with the knockback
/// `push` that the weapon adds.
fn swing(damage: f32, push: f32, sprint: bool) -> MeleeHit {
  MeleeHit {
    source: DamageSource::new(DamageType::PlayerAttack)
      .by(EntityId::PLAYER, true),
    damage,
    knockback: push,
    critical: false,
    sprint_hit: sprint,
    disables_shield: false,
    strength: 1.0,
    smite: 0,
    bane: 0,
    looting: 0,
    sweep: None,
  }
}

/// One tick of `store`.
fn tick(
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

/// One scenario: a world with a zombie-like creature and a player.
struct Scene {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The creatures.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
}

impl Scene {
  /// A flat world with a player at (`px`, 64, `pz`) facing `yaw`.
  fn new(px: f64, pz: f64, yaw: f32) -> Scene {
    let mut player = player_at(px, pz);
    player.body.yaw = yaw;
    Scene {
      world: flat_world(),
      player,
      store: EntityStore::new(Content::get()),
      rng: Rng::new(546),
    }
  }

  /// A `kind` standing at (`x`, 64, `z`), settled on the floor.
  fn stand(&mut self, kind: MobKind, x: f64, z: f64) -> EntityId {
    let feet = Vec3::new(x, FLOOR_Y, z);
    let id = self
      .store
      .summon(kind, feet, SpawnReason::Command, &self.world, &mut self.rng)
      .expect("the spot is free");
    self.settle();
    id
  }

  /// Lets everything stand on the floor.
  fn settle(&mut self) {
    for _ in 0..SETTLE {
      self.tick();
    }
  }

  /// One tick of the store.
  fn tick(&mut self) {
    tick(
      &mut self.store,
      &mut self.world,
      &mut self.player,
      &mut self.rng,
    );
  }

  /// Hits `id` with `hit` as the session does.
  fn strike(&mut self, id: EntityId, hit: &MeleeHit) {
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut self.rng,
    };
    self.store.melee(id, hit, &mut ctx).expect("the hit lands");
  }

  /// The feet of `id`.
  fn feet(&self, id: EntityId) -> Vec3 {
    self.store.get(id).expect("alive").body.pos
  }

  /// Ticks `ticks` times and returns where `id` was after each tick, as
  /// offsets from where it stood at the start.
  fn follow(&mut self, id: EntityId, ticks: usize) -> Track {
    let from = self.feet(id);
    let mut track = Vec::new();
    for _ in 0..ticks {
      self.tick();
      let at = self.feet(id);
      track.push((at.x - from.x, at.y - from.y, at.z - from.z));
    }
    track
  }
}

/// Hits a `kind` at (6.5, 64, 8.5) with `hit` from a player at
/// (3.5, 64, 8.5) who faces +x, and returns its track over `ticks` ticks.
fn hit_track(kind: MobKind, hit: &MeleeHit, ticks: usize) -> Track {
  let mut scene = Scene::new(3.5, 8.5, -90.0);
  let id = scene.stand(kind, 6.5, 8.5);
  scene.strike(id, hit);
  scene.follow(id, ticks)
}

/// The highest the creature rose over the track.
fn top(track: &Track) -> f64 {
  track.iter().fold(0.0_f64, |m, t| m.max(t.1))
}

/// The index of the tick on which the creature is back on the floor.
fn landing(track: &Track) -> usize {
  let peak = track
    .iter()
    .position(|t| t.1 > 0.0)
    .expect("the creature left the floor");
  peak
    + track[peak..]
      .iter()
      .position(|t| t.1 <= 0.0)
      .expect("the creature came down")
}

/// The farthest the creature got along +x over the track.
fn reach(track: &Track) -> f64 {
  track.iter().fold(f64::MIN, |m, t| m.max(t.0))
}

/// A blast of `radius` at `centre`, planned in `world`.
fn blast(
  world: &mut World,
  centre: Vec3,
  radius: f32,
) -> ExplosionPlan {
  let source = DamageSource::new(DamageType::Explosion)
    .by(EntityId(900), false)
    .at(centre);
  world.plan_explosion(Explosion {
    center: centre,
    radius,
    fire: false,
    interaction: ExplosionInteraction::Keep,
    source,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r546_a_plain_blow_lifts_the_creature_and_throws_it_back() {
  // Measured after the fix, with the zombie hunting the player: it
  // rises 0.96 blocks, lands on tick 10, and is 1.68 blocks from where
  // it stood, since it reels and does not walk while it is thrown. The
  // sword does the same as the hand: the damage does not enter the push.
  // This is the default knockback the owner asked for (2026-12-06):
  // right for a fight, chosen as if no enchantment existed.
  for hit in [swing(1.0, 0.0, false), swing(6.0, 0.0, false)] {
    let track = hit_track(MobKind::Zombie, &hit, 30);
    let height = top(&track);
    assert!((0.8..1.2).contains(&height), "it rose {height}");
    let down = landing(&track);
    assert!((6..=14).contains(&down), "it landed on tick {}", down + 1);
    let thrown = track[down].0;
    assert!((1.4..2.0).contains(&thrown), "it landed {thrown} away");
    assert!(
      track[..down].iter().all(|t| t.0 > 0.0),
      "away from the player the whole flight: {track:?}"
    );
  }
}

#[test]
fn r546_the_hostile_step_does_not_erase_the_push_on_the_next_tick() {
  // The zombie hunts the player at its back, and still gains ground
  // away from the player on each of the first five ticks.
  let track = hit_track(MobKind::Zombie, &swing(6.0, 0.0, false), 6);
  for pair in track.windows(2).take(4) {
    assert!(pair[1].0 > pair[0].0, "the push held: {track:?}");
  }
  assert!(track[0].0 > 0.25, "tick 1 moved {} away", track[0].0);
}

#[test]
fn r546_sprint_and_knockback_two_push_further_in_that_order() {
  // Measured after the fix, in blocks from where the zombie stood, at
  // the farthest point: hand 1.71, Knockback I 4.21 (a sprinting blow
  // the same), Knockback II 6.72. The owner (2026-12-06): the default
  // is right for a fight, Knockback II is "useless in a fight, but
  // funny", and Knockback I lies between.
  let hand = hit_track(MobKind::Zombie, &swing(6.0, 0.0, false), 14);
  let sprint = hit_track(MobKind::Zombie, &swing(6.0, 0.5, true), 14);
  let two = hit_track(MobKind::Zombie, &swing(6.0, 1.0, false), 14);
  let one = hit_track(MobKind::Zombie, &swing(6.0, 0.5, false), 14);
  let (h, s, k) = (reach(&hand), reach(&sprint), reach(&two));
  let o = reach(&one);
  assert!((1.4..2.0).contains(&h), "hand {h}");
  assert!((3.7..4.7).contains(&s), "sprint {s}");
  assert!((3.7..4.7).contains(&o), "Knockback I {o}");
  assert!((6.0..7.5).contains(&k), "Knockback II {k}");
  assert!(h < o && o < k && h < s, "{h} {o} {s} {k}");
  // Knockback I is at least twice the default and II at least three
  // times, so the three are clearly apart.
  assert!(o > 2.0 * h && k > 3.0 * h, "{h} {o} {k}");
  for track in [&sprint, &two] {
    assert!(top(track) > 1.0, "a hard blow still rises");
  }
}

#[test]
fn r546_the_push_is_away_from_the_attacker_whichever_side_he_stands() {
  // The hit with no weapon strength is pushed along the line from the
  // player to the creature, on every side.
  let around = [
    (9.5, 8.5, -1.0, 0.0),
    (3.5, 8.5, 1.0, 0.0),
    (6.5, 5.5, 0.0, 1.0),
    (6.5, 11.5, 0.0, -1.0),
  ];
  for (px, pz, sx, sz) in around {
    let mut scene = Scene::new(px, pz, 0.0);
    let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
    scene.strike(id, &swing(1.0, 0.0, false));
    scene.tick();
    let v = scene.store.get(id).expect("alive").body.velocity;
    assert!(v.x * sx + v.z * sz > 0.1, "({px}, {pz}): {v:?}");
  }
}

#[test]
fn r546_the_weapon_part_goes_along_the_way_the_player_faces() {
  // The player stands at -x and faces +z: the Knockback part pushes
  // along +z while the hurt part still pushes along +x.
  let mut scene = Scene::new(3.5, 8.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  scene.strike(id, &swing(6.0, 1.0, false));
  let v = scene.store.get(id).expect("alive").body.velocity;
  assert!((v.z - 1.0).abs() < 0.05, "along the facing: {v:?}");
  assert!(v.x > 0.3, "and away from the player: {v:?}");
}

/// The health of the creature `id`.
fn health(scene: &Scene, id: EntityId) -> f32 {
  match &scene.store.get(id).expect("in the store").kind {
    EntityKind::Mob(mob) => mob.health,
    other => panic!("no creature: {other:?}"),
  }
}

/// A full draw from the eye of the player of `scene`, along +x.
fn full_draw(scene: &Scene) -> BowShot {
  let eye = scene.player.eye_pos();
  BowShot {
    pos: eye,
    velocity: Vec3::new(3.0, 0.0, 0.0),
    critical: true,
    power: 0,
    punch: 0,
    flame: false,
    pickup: true,
  }
}

#[test]
fn r553_a_full_bow_shot_hurts_for_6_to_10_and_flame_burns() {
  // A critical arrow at speed 3 deals 6 plus 0 to 4 (L2604, L4754). It
  // loses a little speed on the way, and the damage rounds up.
  for flame in [false, true] {
    let mut scene = Scene::new(2.5, 8.5, -90.0);
    let id = scene.stand(MobKind::Pig, 9.5, 8.5);
    let before = health(&scene, id);
    let mut shot = full_draw(&scene);
    shot.pos.y = FLOOR_Y + 0.6;
    shot.flame = flame;
    let arrow = scene.store.shoot_bow(&shot, &mut scene.rng);
    let mut dealt = 0.0;
    for _ in 0..6 {
      scene.tick();
      dealt = before - health(&scene, id);
      if dealt > 0.0 {
        break;
      }
    }
    assert!((5.0..=10.0).contains(&dealt), "it dealt {dealt}");
    assert!(scene.store.get(arrow).is_none(), "the arrow is used up");
    let alight = scene.store.get(id).expect("a pig").body.fire_ticks > 0;
    assert_eq!(alight, flame);
  }
}

#[test]
fn r553_an_arrow_leaves_the_eye_and_strays_by_a_degree_at_most() {
  let mut scene = Scene::new(2.5, 8.5, -90.0);
  let shot = full_draw(&scene);
  let mut widest: f64 = 0.0;
  for _ in 0..200 {
    let id = scene.store.shoot_bow(&shot, &mut scene.rng);
    let body = &scene.store.get(id).expect("the arrow flies").body;
    let middle = body.aabb().center();
    assert!((middle - shot.pos).length() < 1e-9, "it starts at the eye");
    assert!((body.velocity.length() - 3.0).abs() < 1e-9);
    let cos = body.velocity.normalized().x.clamp(-1.0, 1.0);
    widest = widest.max(cos.acos().to_degrees());
  }
  assert!(widest > 0.5 && widest <= 1.0 + 1e-6, "{widest} degrees");
}

#[test]
fn r546_an_arrow_pushes_along_its_path_and_punch_adds() {
  // An arrow flying along +x at a standing zombie. Punch II adds one
  // block per tick (two halves).
  let mut reached = Vec::new();
  for punch in [0_u8, 2] {
    let mut scene = Scene::new(2.5, 12.5, 0.0);
    let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
    let from = Vec3::new(3.5, 65.0, 8.5);
    let flight = Vec3::new(3.0, 0.0, 0.0);
    scene.store.shoot_punched_arrow(
      from,
      flight,
      Some(EntityId::PLAYER),
      punch,
    );
    let track = scene.follow(id, 14);
    assert!(top(&track) > 0.5, "the arrow lifts it");
    reached.push(reach(&track));
  }
  assert!(reached[0] > 0.5, "a plain arrow: {}", reached[0]);
  assert!(reached[1] > reached[0] + 1.5, "Punch II: {reached:?}");
}

#[test]
fn r546_a_blast_pushes_a_creature_away_from_its_centre() {
  // A blast of radius 1 at 1.5 blocks: the zombie lives, and flies away
  // along +x, and so does the player standing beside it.
  let mut scene = Scene::new(6.5, 10.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  let centre = Vec3::new(5.0, 64.5, 8.5);
  let plan = blast(&mut scene.world, centre, 1.0);
  {
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world: &mut scene.world,
      player: &mut scene.player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut scene.rng,
    };
    scene.store.explode_entities(&plan, &mut ctx);
  }
  let v = scene.store.get(id).expect("alive").body.velocity;
  assert!(v.x > 0.1, "away from the centre: {v:?}");
  assert!(v.z.abs() < 1e-6, "and along the line: {v:?}");
}

#[test]
fn r546_a_blast_pushes_the_player_away_too() {
  // The player's own push points toward the source, so that its sign
  // was turned around by R546: a player east of a blast flies east.
  let mut scene = Scene::new(6.5, 8.5, 0.0);
  scene.player.health = 200.0;
  let centre = Vec3::new(5.0, 64.9, 8.5);
  let plan = blast(&mut scene.world, centre, 1.0);
  let ticking = [HOME];
  let mut ctx = MobTickContext {
    world: &mut scene.world,
    player: &mut scene.player,
    ticking: &ticking[..],
    live: &ticking[..],
    rng: &mut scene.rng,
  };
  scene.store.explode_entities(&plan, &mut ctx);
  assert!(scene.player.body.velocity.x > 0.05);
}

#[test]
fn r546_a_snowball_pushes_a_creature_along_its_flight() {
  let mut scene = Scene::new(2.5, 12.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  let from = Vec3::new(3.5, 65.0, 8.5);
  scene
    .store
    .shoot_thrown(ThrownKind::Snowball, from, Vec3::new(1.5, 0.0, 0.0));
  let track = scene.follow(id, 14);
  assert!(top(&track) > 0.5, "it rises");
  assert!(reach(&track) > 0.5, "along +x: {track:?}");
}

#[test]
fn r546_an_egg_pushes_a_creature_along_its_flight() {
  let mut scene = Scene::new(2.5, 12.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  let from = Vec3::new(3.5, 65.0, 8.5);
  scene
    .store
    .shoot_thrown(ThrownKind::Egg, from, Vec3::new(1.5, 0.0, 0.0));
  let track = scene.follow(id, 14);
  assert!(top(&track) > 0.5, "it rises");
  assert!(reach(&track) > 0.5, "along +x: {track:?}");
}

/// Hurts the zombie `id` once by `kind` from the place `from`.
fn hurt_from(
  scene: &mut Scene,
  id: EntityId,
  kind: DamageType,
  from: Vec3,
) {
  let src = DamageSource::new(kind).at(from);
  let ticking = [HOME];
  let mut ctx = MobTickContext {
    world: &mut scene.world,
    player: &mut scene.player,
    ticking: &ticking[..],
    live: &ticking[..],
    rng: &mut scene.rng,
  };
  scene.store.hurt(id, &src, 1.0, &mut ctx).expect("the hurt lands");
}

#[test]
fn r546_a_hurt_with_a_place_pushes_away_from_it() {
  let mut scene = Scene::new(2.5, 12.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  hurt_from(
    &mut scene,
    id,
    DamageType::MobAttack,
    Vec3::new(3.5, 64.0, 8.5),
  );
  let track = scene.follow(id, 14);
  assert!(top(&track) > 0.3, "it rises: {track:?}");
  assert!(reach(&track) > 0.3, "away along +x: {track:?}");
  // A type in the no-knockback group pushes nothing, place or not.
  let mut cactus = Scene::new(2.5, 12.5, 0.0);
  let id = cactus.stand(MobKind::Zombie, 6.5, 8.5);
  hurt_from(&mut cactus, id, DamageType::Cactus, Vec3::new(3.5, 64.0, 8.5));
  let still = cactus.follow(id, 14);
  assert!(reach(&still) < 0.1, "a cactus does not push: {still:?}");
  assert!(top(&still) < 0.1, "nor lift: {still:?}");
}

#[test]
fn r546_a_wind_charge_pushes_a_creature_and_a_player_beside_it() {
  let mut scene = Scene::new(6.5, 9.7, 0.0);
  scene.player.health = 200.0;
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  let from = Vec3::new(3.5, 65.0, 8.5);
  scene.store.shoot_thrown(
    ThrownKind::WindCharge,
    from,
    Vec3::new(1.0, 0.0, 0.0),
  );
  let track = scene.follow(id, 4);
  assert!(track.iter().any(|t| t.1 > 0.1), "it rises: {track:?}");
  assert!(scene.player.body.velocity.z > 0.05, "the player flies +z");
}

/// Dresses the zombie `id` in four pieces of netherite, which give it
/// 0.4 knockback resistance (0.1 each).
fn wear_netherite(scene: &mut Scene, id: EntityId) {
  let content = Content::get();
  let pieces = [
    (EquipmentSlot::Head, ArmorPiece::Helmet),
    (EquipmentSlot::Chest, ArmorPiece::Chestplate),
    (EquipmentSlot::Legs, ArmorPiece::Leggings),
    (EquipmentSlot::Feet, ArmorPiece::Boots),
  ];
  let entity = scene.store.get_mut(id).expect("alive");
  let EntityKind::Mob(mob) = &mut entity.kind else {
    panic!("a zombie is a mob");
  };
  for (slot, piece) in pieces {
    let item = ItemKind::Armor(piece, ArmorMaterial::Netherite);
    mob.equip(slot, Some(ItemStack::of(item, 1, content)), content);
  }
  assert!((mob.knockback_resistance(content) - 0.4).abs() < 1e-6);
}

#[test]
fn r546_resistance_cuts_the_push() {
  // A zombie in four pieces of netherite has 0.4 resistance (0.1 each).
  let bare = hit_track(MobKind::Zombie, &swing(6.0, 1.0, false), 14);
  let mut scene = Scene::new(3.5, 8.5, -90.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  wear_netherite(&mut scene, id);
  scene.strike(id, &swing(6.0, 1.0, false));
  let worn = scene.follow(id, 14);
  let (full, cut) = (reach(&bare), reach(&worn));
  assert!(cut < full * 0.8, "cut {cut} of {full}");
  assert!(cut > full * 0.4, "cut {cut} of {full}");
}

/// The zombie's velocity right after a blast of radius 1 at 1.5 blocks
/// from it, bare or in four pieces of netherite.
fn blast_velocity(armoured: bool) -> Vec3 {
  let mut scene = Scene::new(6.5, 10.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  if armoured {
    wear_netherite(&mut scene, id);
  }
  let centre = Vec3::new(5.0, 64.5, 8.5);
  let plan = blast(&mut scene.world, centre, 1.0);
  let ticking = [HOME];
  let mut ctx = MobTickContext {
    world: &mut scene.world,
    player: &mut scene.player,
    ticking: &ticking[..],
    live: &ticking[..],
    rng: &mut scene.rng,
  };
  scene.store.explode_entities(&plan, &mut ctx);
  scene.store.get(id).expect("alive").body.velocity
}

#[test]
fn r546_resistance_cuts_a_blast_push_to_six_tenths() {
  // The blast push is one scale of the resistance (spec 10.4): the same
  // blast gives a netherite zombie 0.6 of the bare zombie's push.
  let bare = blast_velocity(false);
  let worn = blast_velocity(true);
  assert!(bare.x > 0.1, "a bare zombie flies: {bare:?}");
  let ratio = worn.x / bare.x;
  assert!((ratio - 0.6).abs() < 0.02, "ratio {ratio}: {bare:?} {worn:?}");
}

/// The farthest along +x a zombie gets within 4 ticks of a wind charge
/// bursting beside it, bare or in four pieces of netherite.
fn wind_reach(armoured: bool) -> f64 {
  let mut scene = Scene::new(6.5, 9.7, 0.0);
  scene.player.health = 200.0;
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  if armoured {
    wear_netherite(&mut scene, id);
  }
  let from = Vec3::new(3.5, 65.0, 8.5);
  scene.store.shoot_thrown(
    ThrownKind::WindCharge,
    from,
    Vec3::new(1.0, 0.0, 0.0),
  );
  reach(&scene.follow(id, 4))
}

#[test]
fn r546_resistance_cuts_a_wind_charge_push() {
  let bare = wind_reach(false);
  let worn = wind_reach(true);
  assert!(bare > 0.1, "a bare zombie is pushed: {bare}");
  assert!(worn < bare * 0.8, "worn {worn} of bare {bare}");
  assert!(worn > bare * 0.3, "worn {worn} of bare {bare}");
}

#[test]
fn r546_an_arrow_hit_pushes_exactly_once() {
  // An arrow carries no place in its damage source, so only the arrow
  // path pushes: one hit gives 0.4 once, and the push is not doubled by
  // the positioned-source rule of `EntityStore::hurt`.
  let mut scene = Scene::new(2.5, 12.5, 0.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  scene.store.shoot_punched_arrow(
    Vec3::new(3.5, 65.0, 8.5),
    Vec3::new(3.0, 0.0, 0.0),
    Some(EntityId::PLAYER),
    0,
  );
  let mut peak = 0.0_f64;
  for _ in 0..3 {
    scene.tick();
    peak = peak.max(scene.store.get(id).expect("alive").body.velocity.x);
  }
  // The zombie stood still, so one push of 0.4 gives about 0.4 and two
  // would give about 0.8.
  assert!(peak > 0.2 && peak < 0.6, "one push of about 0.4: {peak}");
}

#[test]
fn r546_a_dying_vex_keeps_flying_and_does_not_fall() {
  // A vex has no gravity: its corpse is moved by the flight step with no
  // wish, so the blow throws it back and it never drops.
  let mut scene = Scene::new(3.5, 8.5, -90.0);
  let id = scene.stand(MobKind::Vex, 6.5, 8.5);
  let start = scene.feet(id).y;
  scene.strike(id, &swing(100.0, 0.5, true));
  let track = scene.follow(id, 12);
  assert!(reach(&track) > 0.5, "the corpse is thrown: {track:?}");
  assert!(
    track.iter().all(|t| t.1 > -1e-9 && start + t.1 >= FLOOR_Y),
    "and does not fall: {track:?}"
  );
}

#[test]
fn r546_a_dead_creatures_last_blow_still_throws_it_back() {
  let mut scene = Scene::new(3.5, 8.5, -90.0);
  let id = scene.stand(MobKind::Zombie, 6.5, 8.5);
  scene.strike(id, &swing(100.0, 0.5, true));
  let track = scene.follow(id, 12);
  assert!(top(&track) > 0.8, "the corpse rises: {top:?}", top = top(&track));
  assert!(reach(&track) > 2.0, "and flies: {}", reach(&track));
}

/// The defender spec of a zombie held to the cells from `lo` to `hi`.
fn arena_zombie(lo: [i32; 3], hi: [i32; 3]) -> DefenderSpec {
  DefenderSpec {
    kind: MobKind::Zombie,
    tag: Defender::new((0, 1, 0), lo, hi),
    max_health: Some(40.0),
    gear: Vec::new(),
    protection: 0,
  }
}

/// Hits a defender in an arena from the player and returns where it
/// stood when hit along x, and its track.
fn defender_track(hi_x: i32, hit: &MeleeHit) -> (f64, Track) {
  let mut scene = Scene::new(3.5, 8.5, -90.0);
  let spec = arena_zombie([2, 64, 4], [hi_x, 70, 13]);
  let feet = Vec3::new(6.5, FLOOR_Y, 8.5);
  let id = scene
    .store
    .summon_defender(&spec, feet, &scene.world, &mut scene.rng)
    .expect("the spot is free");
  scene.settle();
  scene.strike(id, hit);
  (scene.feet(id).x, scene.follow(id, 16))
}

#[test]
fn r546_a_defender_is_pushed_inside_its_arena_and_stopped_at_the_wall() {
  // A wide arena: the leash does not cancel the push in the middle, and
  // the defender goes as far as a free creature does.
  let hit = swing(6.0, 0.5, true);
  let (_, wide) = defender_track(14, &hit);
  let free = hit_track(MobKind::Zombie, &hit, 16);
  assert!(
    (reach(&wide) - reach(&free)).abs() < 0.3,
    "{} against {}",
    reach(&wide),
    reach(&free)
  );
  for pair in wide.windows(2).take(4) {
    assert!(pair[1].0 > pair[0].0, "no cancelling: {wide:?}");
  }
  // A short arena: its east wall is the plane x = 9. The defender stops
  // at it, half its width inside.
  let (start, short) = defender_track(8, &hit);
  let wall = 9.0 - 0.3;
  let end = start + reach(&short);
  assert!(end <= wall + 1e-6, "went through the wall: {end}");
  assert!(end > wall - 0.5, "reached the wall: {end}");
}
