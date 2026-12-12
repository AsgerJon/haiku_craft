//! A boat from the hand to the far shore (Spec 8.10.4; R554): the player
//! sets it on the water, sits in it, rows, steers, gets out, and takes it
//! back, all through the player's tick and the store's, in the order of
//! the session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind, RockKind, WoodType};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3};
use haiku_items::{BlockEntities, Hand, ItemStack};
use haiku_mobs::{Boat, EntityKind, EntityStore, MobTickContext};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext,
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

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A lake with its surface at y 64, two deep, between a stone shore up to
/// z 4 and one from z 28, whose tops are at y 64 too.
struct Lake {
  /// The world.
  world: World,
  /// The player, standing on the near shore with a boat in hand.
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
    let mut player = Player::new(feet, GameMode::Survival, c);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Boat(WoodType::Birch), 1, c));
    Lake {
      world,
      player,
      store: EntityStore::new(c),
      rng: Rng::new(554),
      yaw: 0.0,
    }
  }

  /// One tick: the player, its events, then the entities.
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
    for event in self.player.tick(&input, &mut ctx) {
      if let PlayerEvent::BoatPlaced { wood, feet, yaw } = event {
        self.store.set_boat(wood, feet, yaw);
      }
    }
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

  fn ticks(&mut self, n: usize, input: PlayerInput) {
    for _ in 0..n {
      self.tick(input);
    }
  }

  /// The only boat, with its id.
  fn boat(&self) -> Option<(EntityId, Vec3)> {
    self.store.ids().into_iter().find_map(|id| {
      let entity = self.store.get(id).expect("a live id");
      matches!(entity.kind, EntityKind::Boat(_))
        .then_some((id, entity.body.pos))
    })
  }

  /// Sets the boat on the water before the player and lets it settle.
  fn launch(&mut self) -> EntityId {
    self.tick(PlayerInput {
      use_item: true,
      use_held: true,
      pitch: 35.0,
      ..PlayerInput::default()
    });
    self.ticks(60, PlayerInput::default());
    let (id, at) = self.boat().expect("a boat was set");
    assert!(at.z > 4.5 && (at.y - 63.8).abs() < 0.1, "it floats: {at:?}");
    id
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r554_a_boat_crosses_a_lake_with_its_rider() {
  let mut lake = Lake::new();
  let id = lake.launch();
  assert!(lake.player.inventory.hand(Hand::Main).is_none(), "used up");
  assert!(lake.store.board(id, &mut lake.player));
  assert!(!lake.store.board(id, &mut lake.player), "sits already");
  let row = PlayerInput {
    forward: 1.0,
    ..PlayerInput::default()
  };
  lake.ticks(30, row);
  let (_, at) = lake.boat().expect("the boat");
  let seat = Boat::seat(&lake.store.get(id).expect("the boat").body);
  assert_eq!(lake.player.body.pos, seat, "the rider is carried");
  assert!(at.z > 10.0, "it went on: {at:?}");
  // To the far shore, where it stops.
  lake.ticks(60, row);
  let (_, at) = lake.boat().expect("the boat");
  assert!((at.z - (28.0 - 1.375 / 2.0)).abs() < 1e-6, "{at:?}");
  let food = lake.player.food.exhaustion;
  assert_eq!(food, 0.0, "rowing is no walk");
  // Sneaking steps out onto the shore.
  lake.tick(PlayerInput {
    sneak: true,
    ..PlayerInput::default()
  });
  assert_eq!(lake.player.vehicle, None);
  let feet = lake.player.body.pos;
  assert!(feet.y >= 63.9 && feet.z > 27.5, "on the shore: {feet:?}");
}

#[test]
fn r554_steering_turns_the_rider_with_the_boat() {
  let mut lake = Lake::new();
  let id = lake.launch();
  assert!(lake.store.board(id, &mut lake.player));
  lake.ticks(
    6,
    PlayerInput {
      strafe: 1.0,
      ..PlayerInput::default()
    },
  );
  let bow = lake.store.get(id).expect("the boat").body.yaw;
  assert!(bow < -10.0, "a left turn: {bow}");
  assert!((lake.player.body.yaw - bow).abs() < 1e-3, "he turns with it");
  assert!((lake.yaw - bow).abs() < 1e-3, "and so does the game's look");
}

#[test]
fn r554_a_player_moved_away_is_out_of_the_boat() {
  let mut lake = Lake::new();
  let id = lake.launch();
  assert!(lake.store.board(id, &mut lake.player));
  lake.ticks(3, PlayerInput::default());
  // As the command /tp does.
  let there = Vec3::new(16.5, 64.0, 2.0);
  lake.player.body.pos = there;
  lake.ticks(2, PlayerInput::default());
  assert_eq!(lake.player.vehicle, None);
  assert!((lake.player.body.pos - there).length() < 0.2);
}

#[test]
fn r554_a_boat_is_saved_with_its_wood() {
  let mut lake = Lake::new();
  lake.store.set_boat(WoodType::Bamboo, Vec3::new(8.5, 64.0, 8.5), 40.0);
  let blob = lake.store.encode_chunk(ChunkPos::new(0, 0));
  let c = Content::get();
  let mut loaded = EntityStore::new(c);
  let mut ctx = haiku_content::DecodeContext::new(c);
  loaded.load_chunk(&blob, &mut ctx).expect("loads");
  let ids = loaded.ids();
  assert_eq!(ids.len(), 1);
  let entity = loaded.get(ids[0]).expect("the boat");
  let EntityKind::Boat(boat) = &entity.kind else {
    panic!("no boat: {:?}", entity.kind);
  };
  assert_eq!(boat.wood, WoodType::Bamboo);
  assert_eq!(entity.body.yaw, 40.0);
}
