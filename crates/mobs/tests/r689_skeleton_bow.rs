//! The acceptance tests of the owner's document on the skeleton's bow, as
//! far as they need no window (section 13; R689, R690, R691). B6, B7 and B8
//! are in `mob/archery.rs`, B11 is in `entity_store.rs`, B14 in
//! `r530_creature_scenarios.rs`. B15 needs creatures that this game does not
//! have.
//!
//! Each one puts a skeleton with a plain bow and a player on a flat field at
//! night, and ticks the store as the session does. The player does not tick,
//! so he stays where he is put.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, Content, ItemKind, ItemUse, MobKind, RockKind,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3};
use haiku_items::{EquipmentSlot, Hand, ItemStack};
use haiku_mobs::{
  BowStage, Entity, EntityKind, EntityStore, Mob, MobShot, MobTickContext,
  SpawnReason,
};
use haiku_player::{DamageWindow, GameMode, ItemUseState, Player};
use haiku_world::{Chunk, Difficulty, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks along each side of the field.
const SIDE: i32 = 3;

/// The height of the floor's top face.
const FLOOR_Y: f64 = 64.0;

/// Ticks of midnight, so that no skeleton burns.
const MIDNIGHT: u64 = 18_000;

/// Where the skeleton begins.
const ARCHER: Vec3 = Vec3::new(19.5, FLOOR_Y, 24.5);

/// Ten blocks east of it.
const OPEN: Vec3 = Vec3::new(29.5, FLOOR_Y, 24.5);

/// The way of a walking player in a tick, 4.3 blocks a second (Spec 9.6.1).
const WALK: f64 = 0.215;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A skeleton, a player and the field between them.
struct Duel {
  /// The field.
  world: World,
  /// The player.
  player: Player,
  /// The skeleton and its arrows.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
  /// The skeleton.
  archer: EntityId,
  /// The last id that was seen, so that a new arrow is known.
  last: EntityId,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A flat field of stone whose top face is at y 64.
fn field() -> World {
  let c = Content::get();
  let mut world = World::new(1, Rng::new(1), c);
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let homes: Vec<ChunkPos> = (0..SIDE)
    .flat_map(|x| (0..SIDE).map(move |z| ChunkPos::new(x, z)))
    .collect();
  for &home in &homes {
    let mut chunk = Chunk::new(home, DimensionHeights::OVERWORLD);
    for cz in 0..4 {
      for cx in 0..4 {
        chunk.set_biome(cx, cz, Biome::Plains);
      }
    }
    world.insert_chunk(chunk);
  }
  for x in 0..16 * SIDE {
    for z in 0..16 * SIDE {
      let cell = BlockPos::new(x, 63, z);
      world
        .set_block(cell, stone, SetBlockFlags::DEFAULT)
        .expect("the cell lies in the field");
    }
  }
  for home in homes {
    world.finish_chunk(home);
  }
  world.spawn = BlockPos::new(1000, 64, 1000);
  world.clock.set(MIDNIGHT);
  world
}

impl Duel {
  /// A skeleton at `ARCHER` with a plain bow, and a survival player at `at`,
  /// on `difficulty`.
  fn new(difficulty: Difficulty, at: Vec3) -> Duel {
    let c = Content::get();
    let mut world = field();
    world.difficulty = difficulty;
    let mut store = EntityStore::new(c);
    let mut rng = Rng::new(689);
    let why = SpawnReason::Command;
    let archer = store
      .summon(MobKind::Skeleton, ARCHER, why, &world, &mut rng)
      .expect("the spot is free");
    let mut duel = Duel {
      world,
      player: Player::new(at, GameMode::Survival, c),
      store,
      rng,
      archer,
      last: archer,
    };
    let EntityKind::Mob(mob) = &mut duel.body().kind else {
      panic!("a skeleton is a creature");
    };
    let bow = ItemStack::of(ItemKind::Bow, 1, c);
    mob.equip(EquipmentSlot::Mainhand, Some(bow), c);
    duel
  }

  /// The skeleton as an entity.
  fn body(&mut self) -> &mut Entity {
    self.store.get_mut(self.archer).expect("the skeleton is there")
  }

  /// The skeleton.
  fn mob(&self) -> &Mob {
    match self.store.get(self.archer).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => mob,
      _ => panic!("the skeleton is there"),
    }
  }

  /// Puts the skeleton back at `at`, where it stands still.
  fn hold(&mut self, at: Vec3) {
    let entity = self.body();
    entity.body.pos = at;
    entity.body.velocity = Vec3::ZERO;
  }

  /// One tick of the store. Returns whether an arrow left the bow in it.
  fn tick(&mut self) -> bool {
    let ticking = self.world.chunk_positions();
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut self.rng,
    };
    self.store.tick(&mut ctx);
    let newest = self.store.ids().into_iter().max();
    let newest = newest.expect("the skeleton is there");
    let shot = newest > self.last;
    self.last = self.last.max(newest);
    shot
  }

  /// Gives the player a shield that has been up for five ticks.
  fn raise_shield(&mut self) {
    let c = Content::get();
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    self.player.using = Some(ItemUseState {
      hand: Hand::Off,
      item: shield.item,
      ticks: 5,
      kind: ItemUse::Block,
    });
    *self.player.inventory.hand_mut(Hand::Off) = Some(shield);
  }

  /// Turns the player to the skeleton.
  fn face_it(&mut self) {
    let to = self.body().body.pos - self.player.body.pos;
    self.player.body.yaw = (-to.x).atan2(to.z).to_degrees() as f32;
  }

  /// Heals the player and ends the pause after a hit. Returns the points
  /// that he had lost.
  fn heal(&mut self) -> f32 {
    let lost = 20.0 - self.player.health;
    self.player.health = 20.0;
    self.player.damage_window = DamageWindow::default();
    lost
  }

  /// Stands a wall between `ARCHER` and `OPEN`.
  fn wall(&mut self) {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for y in 64..68 {
      for z in 22..=26 {
        let cell = BlockPos::new(24, y, z);
        self
          .world
          .set_block(cell, stone, SetBlockFlags::DEFAULT)
          .expect("the cell lies in the field");
      }
    }
  }
}

/// Beside the wall, in the sight of the skeleton.
fn beside() -> Vec3 {
  OPEN + Vec3::new(0.0, 0.0, 7.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r689_b1_so_many_arrows_come_in_60_seconds() {
  // About 20 on Easy and Normal, about 30 on Hard. The skeleton circles as
  // it likes, and the player turns with it.
  for (difficulty, want) in [
    (Difficulty::Easy, 20),
    (Difficulty::Normal, 20),
    (Difficulty::Hard, 30),
  ] {
    let mut duel = Duel::new(difficulty, OPEN);
    duel.raise_shield();
    let mut shots = 0;
    for _ in 0..1_200 {
      duel.face_it();
      shots += i32::from(duel.tick());
    }
    assert_eq!(shots, want, "{difficulty:?}");
    assert_eq!(duel.player.health, 20.0, "{difficulty:?}: the shield");
  }
}

#[test]
fn r690_b12_a_raised_shield_stops_the_harm_and_the_push() {
  let mut duel = Duel::new(Difficulty::Hard, OPEN);
  duel.raise_shield();
  let mut stopped = 0;
  for _ in 0..200 {
    duel.face_it();
    duel.tick();
    stopped += i32::from(duel.player.take_guard_cue().is_some());
  }
  assert!(stopped >= 4, "it was struck {stopped} times");
  assert_eq!(duel.player.health, 20.0);
  assert_eq!(duel.player.body.velocity, Vec3::ZERO, "he is not pushed");
  assert!(duel.player.using.is_some(), "the shield stays up");
  assert_eq!(duel.player.cooldown_share(ItemKind::Shield), 0.0);
}

#[test]
fn r689_b2_the_first_arrow_comes_a_second_after_he_steps_into_view() {
  let mut duel = Duel::new(Difficulty::Normal, OPEN);
  duel.wall();
  for _ in 0..100 {
    duel.hold(ARCHER);
    assert!(!duel.tick(), "it does not know of him");
    assert_eq!(duel.mob().bow_stage(Content::get()), None);
  }
  duel.player.body.pos = beside();
  let mut ticks = 0;
  loop {
    ticks += 1;
    duel.hold(ARCHER);
    if duel.tick() {
      break;
    }
    assert!(ticks < 100, "no arrow");
    assert!(duel.mob().bow_stage(Content::get()).is_some());
  }
  // The draw begins in the first tick, and the arrow leaves 20 later.
  assert_eq!(ticks, 21);
}

/// The skeleton draws at the player beside the wall for 20 ticks. Then he
/// hides for `hidden` ticks and steps out again. Returns the ticks from then
/// to the next arrow, and what its bow showed in the last tick in which he
/// was hidden.
fn hide_and_step_out(hidden: u32) -> (u32, Option<BowStage>) {
  let mut duel = Duel::new(Difficulty::Normal, beside());
  duel.wall();
  for _ in 0..20 {
    duel.hold(ARCHER);
    assert!(!duel.tick(), "it still draws");
  }
  duel.player.body.pos = OPEN;
  for _ in 0..hidden {
    duel.hold(ARCHER);
    assert!(!duel.tick(), "it shoots at nobody whom it does not see");
  }
  let stage = duel.mob().bow_stage(Content::get());
  duel.player.body.pos = beside();
  for ticks in 1..=100 {
    duel.hold(ARCHER);
    if duel.tick() {
      return (ticks, stage);
    }
  }
  panic!("no arrow in 100 ticks");
}

#[test]
fn r689_b3_one_who_steps_out_again_is_shot_at_at_once() {
  let (ticks, stage) = hide_and_step_out(40);
  assert_eq!(ticks, 1, "in the first tick in which it sees him");
  assert_eq!(stage, Some(BowStage::Full), "it held the shot");
  assert_eq!(hide_and_step_out(60), (1, Some(BowStage::Full)));
}

#[test]
fn r689_b4_after_three_seconds_the_bow_goes_down() {
  let (ticks, stage) = hide_and_step_out(100);
  assert_eq!(ticks, 21, "a whole draw anew");
  assert_eq!(stage, None, "it was lowered");
  assert_eq!(hide_and_step_out(61), (21, None));
}

/// The way that the skeleton goes in each of the ticks 40 to 100 while the
/// player stands `away` blocks east of wherever it is, and whether it shot
/// in the 100 ticks.
fn steps_at(away: f64) -> (Vec<Vec3>, bool) {
  let mut duel = Duel::new(Difficulty::Normal, OPEN);
  let mut steps = Vec::new();
  let mut shot = false;
  for tick in 1..=100 {
    let from = duel.body().body.pos;
    duel.player.body.pos = from + Vec3::new(away, 0.0, 0.0);
    shot |= duel.tick();
    let body = &duel.body().body;
    if tick >= 40 {
      steps.push(body.pos - from);
      let looks = Vec3::from_angles(body.yaw, 0.0);
      assert!(looks.x > 0.999, "it faces him: {looks:?}");
    }
    duel.heal();
  }
  (steps, shot)
}

#[test]
fn r689_b5_it_circles_and_then_backs_away_while_it_shoots() {
  // It backs away within 7.5 blocks (open point 2 of the document), at half
  // of its pace, and walks to one who is beyond 15.
  let (walk, _) = steps_at(15.5);
  let pace = walk.iter().map(|way| way.x).fold(0.0, f64::max);
  let straight = |way: &Vec3| way.x > 0.99 * pace && way.z.abs() < 1e-6;
  assert!(walk.iter().all(straight), "{walk:?}");
  for (away, ahead) in [(14.0, 1.0), (7.4, -1.0), (5.0, -1.0)] {
    let (steps, shot) = steps_at(away);
    assert!(shot, "at {away} it shoots");
    for way in &steps {
      assert!(way.x * ahead > 0.0, "at {away} it goes {way:?}");
      assert!(way.horizontal_length() < 0.51 * pace, "half the pace");
    }
    assert!(steps.iter().any(|way| way.z.abs() > 0.3 * pace), "it circles");
  }
}

#[test]
fn r690_b9_the_arrows_pass_behind_one_who_walks_across() {
  // The skeleton is kept level with him at 10 blocks, and aims at where he
  // is when it shoots.
  let mut duel = Duel::new(Difficulty::Hard, OPEN);
  let (mut shots, mut hits) = (0, 0);
  let mut way = WALK;
  for _ in 0..3_000 {
    let z = duel.player.body.pos.z + way;
    if !(4.0..44.0).contains(&z) {
      way = -way;
    }
    duel.player.body.pos.z = z;
    duel.hold(Vec3::new(ARCHER.x, FLOOR_Y, z));
    shots += i32::from(duel.tick());
    hits += i32::from(duel.heal() > 0.0);
  }
  assert_eq!(shots, 75);
  assert!(hits * 10 <= shots, "{hits} of {shots} hit him");
}

#[test]
fn r690_b10_the_points_of_200_hits_at_10_blocks() {
  for (difficulty, average, least, most) in [
    (Difficulty::Easy, 2.8, 2.0, 4.0),
    (Difficulty::Normal, 3.8, 3.0, 5.0),
    (Difficulty::Hard, 6.0, 4.0, 8.0),
  ] {
    let mut duel = Duel::new(difficulty, OPEN);
    let mut hits: Vec<f32> = Vec::new();
    for _ in 0..60_000 {
      duel.hold(ARCHER);
      duel.tick();
      let lost = duel.heal();
      if lost > 0.0 {
        hits.push(lost);
      }
      if hits.len() == 200 {
        break;
      }
    }
    assert_eq!(hits.len(), 200, "{difficulty:?}");
    let within = hits.iter().all(|hit| (least..=most).contains(hit));
    assert!(within, "{difficulty:?}: {hits:?}");
    let mean = hits.iter().sum::<f32>() / 200.0;
    assert!((mean - average).abs() < 0.2, "{difficulty:?}: {mean}");
  }
}

#[test]
fn r690_b13_an_arrow_in_the_ground_is_not_picked_up_and_goes_in_a_minute() {
  let c = Content::get();
  let mut duel = Duel::new(Difficulty::Normal, Vec3::new(40.5, 64.0, 40.5));
  let shot = MobShot {
    from: Vec3::new(40.5, 67.0, 44.5),
    velocity: Vec3::new(0.0, -1.0, 0.0),
    base: 2.2,
    power: 0,
    punch: 0,
    flame: false,
    tip: None,
  };
  let archer = duel.archer;
  let id = duel.store.shoot_mob_arrow(shot, archer);
  let sticks = |duel: &Duel| match duel.store.get(id).map(|e| &e.kind) {
    Some(EntityKind::Arrow(arrow)) => arrow.stuck.is_some(),
    _ => panic!("the arrow is there"),
  };
  while !sticks(&duel) {
    duel.hold(ARCHER);
    duel.tick();
  }
  // He stands on it for 60 seconds. The skeleton is too far away for him.
  duel.player.body.pos = Vec3::new(40.5, FLOOR_Y, 44.5);
  for _ in 0..1_200 {
    duel.hold(ARCHER);
    duel.tick();
  }
  assert!(sticks(&duel), "60 seconds are not over");
  duel.hold(ARCHER);
  duel.tick();
  assert!(duel.store.get(id).is_none(), "it is gone");
  let plain = c.items.id(ItemKind::Arrow);
  assert_eq!(duel.player.inventory.count(plain), 0);
}
