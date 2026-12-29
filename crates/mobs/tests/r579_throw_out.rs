//! The throw out of a screen (R579), after the owner's request in
//! features/inventory_drop.md: a stack that the player throws out of a
//! screen comes to rest where he does not pick it up again, whichever way
//! he looks and whatever he does, and none of it is lost.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorPiece, BlockKind, Content, ItemKind, RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3,
};
use haiku_items::{BlockEntities, ItemStack};
use haiku_mobs::{EntityKind, EntityStore, ItemEntity, MobTickContext};
use haiku_player::{GameMode, Player, PlayerInput, PlayerTickContext, Pose};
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

/// Where the player stands: in the middle of the floor.
const FEET: Vec3 = Vec3::new(16.5, 64.0, 16.5);

/// How far to each side of the player's box an item is picked up (R151).
const REACH: f64 = 1.0;

/// The block of the floor and the walls.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A stone floor whose top is at y 64, with a player over it.
struct Scene {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The entities.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Scene {
  /// The floor, with a player in `mode` at `feet`.
  fn new(feet: Vec3, mode: GameMode) -> Scene {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    for pos in CHUNKS {
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    }
    let mut scene = Scene {
      world,
      player: Player::new(feet, mode, c),
      store: EntityStore::new(c),
      rng: Rng::new(579),
    };
    scene.fill((0, 63, 0), (31, 63, 31), STONE);
    scene
  }

  /// Fills the cells from `low` to `high`, both included, with `kind`.
  fn fill(
    &mut self,
    low: (i32, i32, i32),
    high: (i32, i32, i32),
    kind: BlockKind,
  ) {
    let state = Content::get().blocks.default_state(kind);
    for x in low.0..=high.0 {
      for y in low.1..=high.1 {
        for z in low.2..=high.2 {
          self
            .world
            .set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
            .expect("the chunk is loaded");
        }
      }
    }
  }

  /// Puts the player's body into `pose`.
  fn lie(&mut self, pose: Pose) {
    let (width, height, eye) = pose.size();
    self.player.pose = pose;
    self.player.body.params.width = width;
    self.player.body.params.height = height;
    self.player.body.params.eye_height = eye;
  }

  /// Throws out 64 sticks while the player looks along `yaw` and `pitch`.
  fn throw(&mut self, yaw: f32, pitch: f32) -> EntityId {
    self.player.body.yaw = yaw;
    self.player.body.pitch = pitch;
    let sticks = ItemStack::of(ItemKind::Stick, 64, Content::get());
    self.store.throw_out(sticks, &self.player, &self.world)
  }

  /// One tick of the player, who holds jump or presses nothing.
  fn tick_player(&mut self, jump: bool) {
    let input = PlayerInput {
      yaw: self.player.body.yaw,
      pitch: self.player.body.pitch,
      jump,
      ..PlayerInput::default()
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
  }

  /// One tick of the entities.
  fn tick_store(&mut self) {
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &CHUNKS,
      live: &CHUNKS,
      rng: &mut self.rng,
    };
    self.store.tick(&mut ctx);
  }

  /// Runs `n` ticks of the player and the entities, with no key pressed.
  fn ticks(&mut self, n: usize) {
    for _ in 0..n {
      self.tick_player(false);
      self.tick_store();
    }
  }

  /// Where each dropped stack is, and how many items it holds.
  fn lying(&self) -> Vec<(Vec3, u8)> {
    self
      .store
      .ids()
      .into_iter()
      .filter_map(|id| {
        let entity = self.store.get(id)?;
        match &entity.kind {
          EntityKind::Item(item) => {
            Some((entity.body.pos, item.stack.count))
          }
          _ => None,
        }
      })
      .collect()
  }

  /// How many sticks the player carries.
  fn carried(&self) -> u32 {
    let stick = Content::get().items.id(ItemKind::Stick);
    self.player.inventory.count(stick)
  }

  /// Where the 64 sticks lie, which must be one stack, none of it carried
  /// and a block or more past the box that picks items up.
  fn resting_place(&self) -> Vec3 {
    let lying = self.lying();
    assert_eq!(lying.len(), 1, "{lying:?}");
    let (at, count) = lying[0];
    assert_eq!((count, self.carried()), (64, 0));
    let item = ItemEntity::body_params().width;
    let edge = (self.player.body.params.width + item) / 2.0 + REACH;
    let off = at - self.player.body.pos;
    let past = off.x.abs().max(off.z.abs()) - edge;
    assert!(past >= 1.0, "{past} past the reach, at {at:?}");
    at
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r579_a_thrown_stack_stays_out_of_reach_at_every_look() {
  let mut scene = Scene::new(FEET, GameMode::Survival);
  for yaw in [0.0_f32, 30.0, 45.0, 90.0, 135.0, 200.0, 270.0, -60.0] {
    for pitch in [-90.0_f32, 0.0, 90.0] {
      scene.store = EntityStore::new(Content::get());
      scene.throw(yaw, pitch);
      scene.ticks(200);
      let off = scene.resting_place() - FEET;
      let far = off.horizontal_length();
      assert!((4.6..4.8).contains(&far), "{far} at {yaw} and {pitch}");
      let ahead = Vec3::from_angles(yaw, 0.0) * far;
      assert!((off - ahead).length() < 1e-6, "{off:?} at {yaw}");
    }
  }
}

#[test]
fn r579_a_player_who_faces_a_wall_throws_to_the_side() {
  let mut scene = Scene::new(FEET, GameMode::Survival);
  scene.fill((0, 64, 17), (31, 67, 17), STONE);
  scene.throw(0.0, 0.0);
  scene.ticks(200);
  // A quarter turn is the first way that leads far enough past the wall.
  let off = scene.resting_place() - FEET;
  assert!(off.x < -4.6, "{off:?}");
  assert!(off.z.abs() < 1e-6, "{off:?}");
}

#[test]
fn r579_in_a_small_room_the_way_that_leads_farthest_is_taken() {
  // The cells of the room, the player's being (16, 16), and where the
  // stack ends. No way leads 3.5 blocks away in any of them.
  let rooms = [
    // A dead end that the player faces: the stack goes behind him.
    ((16, 13), (16, 16), Vec3::new(0.0, 0.0, -3.375)),
    // Against the wall of a hut: it goes to a corner behind him.
    ((15, 14), (17, 16), Vec3::new(-1.375, 0.0, -2.375)),
    // In the middle every way ends as far, so it goes ahead.
    ((14, 14), (18, 18), Vec3::new(0.0, 0.0, 2.375)),
  ];
  for (low, high, end) in rooms {
    let mut scene = Scene::new(FEET, GameMode::Survival);
    let (x, z) = (low.0 - 1, low.1 - 1);
    scene.fill((x, 64, z), (high.0 + 1, 67, high.1 + 1), STONE);
    let top = (high.0, 67, high.1);
    scene.fill((low.0, 64, low.1), top, BlockKind::Air);
    scene.throw(0.0, 90.0);
    scene.ticks(200);
    let lying = scene.lying();
    assert_eq!(lying.len(), 1, "{lying:?} in {low:?} to {high:?}");
    let (at, count) = lying[0];
    assert_eq!((count, scene.carried()), (64, 0));
    let off = at - FEET;
    assert!((off - end).length() < 1e-6, "{off:?}, not {end:?}");
  }
}

#[test]
fn r579_no_stack_is_thrown_into_lava() {
  // A pool level with the floor begins 1.5 blocks ahead of the player.
  let mut scene = Scene::new(FEET, GameMode::Survival);
  scene.fill((0, 62, 0), (31, 62, 31), STONE);
  scene.fill((0, 63, 18), (31, 63, 31), BlockKind::Lava);
  scene.throw(0.0, 90.0);
  scene.ticks(200);
  // A quarter turn is the first way that passes beside it.
  let off = scene.resting_place() - FEET;
  assert!(off.x < -4.6, "{off:?}");
  assert!(off.z.abs() < 1e-6, "{off:?}");
}

#[test]
fn r579_in_a_shaft_the_stack_falls_at_the_feet_and_comes_back() {
  let mut scene = Scene::new(FEET, GameMode::Survival);
  scene.fill((15, 64, 15), (17, 67, 17), STONE);
  scene.fill((16, 64, 16), (16, 67, 16), BlockKind::Air);
  scene.throw(0.0, 0.0);
  // The hold on the thrower lasts to the 40th tick (R93).
  scene.ticks(39);
  assert_eq!((scene.lying().len(), scene.carried()), (1, 0));
  scene.ticks(1);
  assert_eq!((scene.lying().len(), scene.carried()), (0, 64));
}

#[test]
fn r579_a_stack_within_reach_is_picked_up_as_usual() {
  let mut scene = Scene::new(FEET, GameMode::Survival);
  let id = scene.throw(0.0, 0.0);
  scene.ticks(200);
  scene.resting_place();
  // Something brings it back, as a flow of water does.
  let item = scene.store.get_mut(id).expect("the stack lies there");
  item.body.pos = FEET + Vec3::new(1.0, 0.0, 0.0);
  scene.ticks(1);
  assert_eq!((scene.lying().len(), scene.carried()), (0, 64));
  // And the player walks to the next one.
  scene.throw(0.0, 0.0);
  scene.ticks(200);
  let (at, _) = scene.lying()[0];
  scene.player.body.pos = at;
  scene.ticks(1);
  assert_eq!((scene.lying().len(), scene.carried()), (0, 128));
}

#[test]
fn r579_a_rider_and_a_diver_throw_out_of_reach_in_water() {
  for riding in [true, false] {
    let on_the_bottom = Vec3::new(16.5, 61.0, 10.5);
    let mut scene = Scene::new(on_the_bottom, GameMode::Survival);
    scene.fill((0, 60, 0), (31, 60, 31), STONE);
    scene.fill((0, 61, 0), (31, 63, 31), BlockKind::Water);
    if riding {
      let feet = Vec3::new(16.5, 63.8, 10.5);
      let boat = scene.store.set_boat(WoodType::Oak, feet, 0.0);
      assert!(scene.store.board(boat, &mut scene.player));
    }
    scene.throw(0.0, 0.0);
    scene.ticks(200);
    assert_eq!(scene.player.vehicle.is_some(), riding);
    // An item goes on for long in water, so it is thrown slowly.
    let far = scene.resting_place().z - 10.5;
    assert!((6.0..13.0).contains(&far), "{far}, riding: {riding}");
  }
}

#[test]
fn r579_a_rider_on_land_throws_from_over_the_ground() {
  let mut scene = Scene::new(FEET, GameMode::Survival);
  let boat = scene.store.set_boat(WoodType::Oak, FEET, 0.0);
  assert!(scene.store.board(boat, &mut scene.player));
  assert!(scene.player.body.pos.y < 64.0, "the seat is in the ground");
  scene.throw(0.0, 0.0);
  scene.ticks(200);
  let at = scene.resting_place();
  assert!((at.y - 64.0).abs() < 1e-6, "{at:?}");
}

#[test]
fn r579_a_crawler_and_a_sleeper_throw_out_of_reach() {
  // One block of room, where only the lowest pose fits (R558).
  let mut scene = Scene::new(FEET, GameMode::Survival);
  scene.fill((0, 65, 0), (31, 65, 31), STONE);
  scene.lie(Pose::Swimming);
  scene.throw(45.0, 0.0);
  scene.ticks(200);
  assert_eq!(scene.player.pose, Pose::Swimming);
  scene.resting_place();
  // A sleeper lies on top of the bed, 0.5625 high, and does not move.
  let bed = FEET + Vec3::new(0.0, 0.5625, 0.0);
  let mut scene = Scene::new(bed, GameMode::Survival);
  scene.lie(Pose::Sleeping);
  scene.throw(45.0, 0.0);
  for _ in 0..200 {
    scene.tick_store();
  }
  scene.resting_place();
}

#[test]
fn r579_a_glider_leaves_the_stack_behind() {
  // In Creative the end of the glide does not hurt.
  let start = Vec3::new(16.5, 84.0, 4.5);
  let mut scene = Scene::new(start, GameMode::Creative);
  let wings = ItemStack::of(ItemKind::Elytra, 1, Content::get());
  *scene.player.inventory.worn_mut(ArmorPiece::Chestplate) = Some(wings);
  scene.tick_player(true);
  assert!(scene.player.is_gliding(), "the glide starts");
  scene.player.body.velocity = Vec3::new(0.0, 0.0, 1.0);
  scene.throw(0.0, 0.0);
  scene.ticks(100);
  scene.resting_place();
}
