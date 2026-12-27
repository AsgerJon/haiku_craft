//! The faults a review found in the boats (R564, after R554), through the
//! player's tick and the store's, in the order of the session: a boat that
//! is rowed inside one chunk is saved, a pearl takes its thrower out of the
//! boat, a sleeper does not board, a rider killed after his tick is lifted
//! out of the ground, and a wood without a boat is not read.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, DecodeContext, RockKind,
  WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, CodecError, DimensionHeights, Rng, Vec3,
};
use haiku_items::BlockEntities;
use haiku_mobs::{EntityStore, MobTickContext};
use haiku_player::{
  GameMode, Player, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks of the scene, all ticking.
const CHUNKS: [ChunkPos; 4] = [
  ChunkPos { x: 0, z: 0 },
  ChunkPos { x: 0, z: 1 },
  ChunkPos { x: 1, z: 0 },
  ChunkPos { x: 1, z: 1 },
];

/// Where the wood of the first entity of a chunk blob is, when that is a
/// boat: after the count of four bytes, the tag, and the age of four.
const WOOD_BYTE: usize = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A lake with its surface at y 64, two deep, between a stone shore up to
/// z 4 and one from z 28, whose tops are at y 64 too.
struct Lake {
  /// The world.
  world: World,
  /// The player, standing on the near shore.
  player: Player,
  /// The entities.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
  /// The look the game would carry from tick to tick.
  yaw: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lake {
  /// The lake, with no boat on it yet.
  fn new() -> Lake {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    for pos in CHUNKS {
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    }
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let water = c.blocks.default_state(BlockKind::Water);
    for x in 0..32 {
      for z in 0..32 {
        for y in 61..64 {
          let shore = !(4..28).contains(&z) || y == 61;
          let state = if shore { stone } else { water };
          world
            .set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
            .expect("the chunk is loaded");
        }
      }
    }
    let feet = Vec3::new(16.5, 64.0, 3.0);
    Lake {
      world,
      player: Player::new(feet, GameMode::Survival, c),
      store: EntityStore::new(c),
      rng: Rng::new(564),
      yaw: 0.0,
    }
  }

  /// One tick: the player, then the entities.
  fn tick(&mut self, input: PlayerInput) {
    let input = PlayerInput {
      yaw: self.yaw,
      ..input
    };
    let mut blocks = BlockEntities::new();
    let mut ctx = PlayerTickContext {
      world: &mut self.world,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut self.rng,
      enchant_seed: 0,
    };
    self.player.tick(&input, &mut ctx);
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &CHUNKS,
      live: &CHUNKS,
      rng: &mut self.rng,
    };
    self.store.tick(&mut ctx);
    self.yaw += self.player.take_turned();
  }

  /// Runs `n` ticks with `input`.
  fn ticks(&mut self, n: usize, input: PlayerInput) {
    for _ in 0..n {
      self.tick(input);
    }
  }
}

/// The number of entities that the chunk blob `blob` loads as.
fn loaded(blob: &[u8]) -> Result<usize, CodecError> {
  let c = Content::get();
  let mut store = EntityStore::new(c);
  let mut ctx = DecodeContext::new(c);
  store.load_chunk(blob, &mut ctx)?;
  Ok(store.len())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r564_a_boat_rowed_inside_its_chunk_marks_the_chunk() {
  // boat-1. The boat lies in the chunk (0, 0), which reaches to z 16.
  let home = ChunkPos::new(0, 0);
  let mut lake = Lake::new();
  let id =
    lake.store.set_boat(WoodType::Oak, Vec3::new(8.5, 63.8, 8.5), 0.0);
  lake.ticks(400, PlayerInput::default());
  assert_eq!(lake.store.take_dirty_chunks(), vec![home], "it was set");
  lake.ticks(5, PlayerInput::default());
  let marked = lake.store.take_dirty_chunks();
  assert!(marked.is_empty(), "a boat at rest marked {marked:?}");
  // Rowed ahead for half a second, it is still in its chunk.
  assert!(lake.store.board(id, &mut lake.player));
  let row = PlayerInput {
    forward: 1.0,
    ..PlayerInput::default()
  };
  lake.ticks(10, row);
  let boat = lake.store.get(id).expect("the boat");
  assert!(boat.body.pos.z > 9.0, "it went on: {:?}", boat.body.pos);
  assert_eq!(boat.chunk(), home);
  assert_eq!(lake.store.take_dirty_chunks(), vec![home], "not saved");
}

#[test]
fn r564_a_pearl_takes_its_thrower_out_of_a_younger_boat() {
  // boat-3. The pearl is thrown first, so its id is the lower one and it
  // ticks before the boat. It falls onto the far shore from 6 blocks up.
  let mut lake = Lake::new();
  let shore = Vec3::new(16.5, 64.0, 30.5);
  let above = shore + Vec3::new(0.0, 6.0, 0.0);
  let pearl = lake.store.shoot_pearl(above, Vec3::ZERO);
  let id =
    lake.store.set_boat(WoodType::Oak, Vec3::new(16.5, 63.8, 10.0), 0.0);
  assert!(pearl < id, "the pearl is the older one");
  assert!(lake.store.board(id, &mut lake.player));
  for _ in 0..80 {
    lake.tick(PlayerInput::default());
    if lake.store.get(pearl).is_none() {
      break;
    }
  }
  assert!(lake.store.get(pearl).is_none(), "the pearl landed");
  assert_eq!(lake.player.vehicle, None, "he is pulled back into the boat");
  let off = lake.player.body.pos - shore;
  assert!(off.length() < 0.5, "he is at {:?}", lake.player.body.pos);
  assert_eq!(lake.player.health, lake.player.max_health() - 5.0);
  // And he stays there.
  lake.ticks(3, PlayerInput::default());
  let off = lake.player.body.pos - shore;
  assert!(off.length() < 0.5, "he is at {:?}", lake.player.body.pos);
}

#[test]
fn r564_a_sleeper_and_a_dead_player_board_no_boat() {
  // boat-4.
  let mut lake = Lake::new();
  let id =
    lake.store.set_boat(WoodType::Oak, Vec3::new(16.5, 63.8, 6.0), 0.0);
  let bed = BlockPos::new(16, 64, 2);
  lake.player.sleep = SleepState::Asleep { bed, ticks: 0 };
  assert!(!lake.store.board(id, &mut lake.player), "a sleeper boards");
  lake.player.sleep = SleepState::Waking { ticks: 0 };
  assert!(!lake.store.board(id, &mut lake.player), "a riser boards");
  lake.player.sleep = SleepState::Awake;
  lake.player.dead = true;
  assert!(!lake.store.board(id, &mut lake.player), "a dead player boards");
  assert_eq!(lake.player.vehicle, None);
  // Alive and awake, he sits down.
  lake.player.dead = false;
  assert!(lake.store.board(id, &mut lake.player));
  assert_eq!(lake.player.vehicle, Some(id));
}

#[test]
fn r564_a_rider_killed_after_his_tick_lies_at_the_bottom_of_the_boat() {
  // boat-2, for a death between the player's tick and the store's, as by
  // the blast of a bed: it is reported in the next tick, when he is out
  // of the boat. The boat lies on the near shore, whose top is at y 64.
  let mut lake = Lake::new();
  let bottom = Vec3::new(16.5, 64.0, 2.0);
  let id = lake.store.set_boat(WoodType::Oak, bottom, 0.0);
  assert!(lake.store.board(id, &mut lake.player));
  let seat = lake.player.body.pos;
  assert!(seat.y < 63.7, "the seat is in the ground: {seat:?}");
  lake.player.body.prev_pos = seat;
  let src = DamageSource::new(DamageType::GenericKill);
  let (world, rng) = (&mut lake.world, &mut lake.rng);
  let outcome = lake.player.hurt(&src, f32::MAX, world, rng);
  assert!(outcome.killed && lake.player.dead);
  let mut ctx = MobTickContext {
    world: &mut lake.world,
    player: &mut lake.player,
    ticking: &CHUNKS,
    live: &CHUNKS,
    rng: &mut lake.rng,
  };
  lake.store.tick(&mut ctx);
  assert_eq!(lake.player.vehicle, None);
  let at = lake.player.saved_feet();
  assert!((at - bottom).length() < 1e-9, "his things fall from {at:?}");
  // The view of a dead player is drawn between his last two positions,
  // which no tick sets any more.
  assert_eq!(lake.player.body.prev_pos, lake.player.body.pos);
}

#[test]
fn r564_a_boat_of_a_wood_without_a_boat_does_not_load() {
  // boat-5. Bamboo is the last wood with a boat, the eleventh of all, and
  // its byte is as R554 wrote it.
  let mut store = EntityStore::new(Content::get());
  store.set_boat(WoodType::Bamboo, Vec3::new(8.5, 64.0, 8.5), 40.0);
  let mut blob = store.encode_chunk(ChunkPos::new(0, 0));
  assert_eq!(blob[WOOD_BYTE], 10);
  assert_eq!(loaded(&blob), Ok(1));
  // Crimson and Warped are the two after it, and have no boat item.
  for wood in [11, 12, 13] {
    blob[WOOD_BYTE] = wood;
    assert!(loaded(&blob).is_err(), "wood {wood} loads as a boat");
  }
}
