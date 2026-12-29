//! Boats, the rest (Spec 8.10.4; R568): the boat with a chest from the
//! hand to its 27 slots, its break and its save, and the creature that
//! rides in the back seat of a plain boat. All of it runs through the
//! player's tick and the store's, in the order of the session, on the
//! lake of the R554 tests.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, DecodeContext, ItemKind,
  MobKind, RockKind, WoodType,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3};
use haiku_items::{BlockEntities, Container, Hand, ItemStack};
use haiku_mobs::{
  Boat, EntityKind, EntityStore, MobTickContext, SpawnReason,
  BOAT_CHEST_SLOTS,
};
use haiku_player::{
  GameMode, MeleeHit, Player, PlayerEvent, PlayerInput, PlayerTickContext,
  BOAT_WIDTH,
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

/// The tag byte of a boat in a chunk blob (R554).
const TAG_BOAT: u8 = 11;

/// The bit of the wood byte that marks a boat with a chest (R568).
const CHEST_FLAG: u8 = 0x80;

/// Where the tag of the first entity lies in a chunk blob: after the
/// count of four bytes.
const TAG_AT: usize = 4;

/// Where the wood byte of a first entity that is a boat lies in a chunk
/// blob: after the count, the tag and the age of four bytes.
const WOOD_AT: usize = 9;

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
  /// The lake, with `held` in the player's main hand.
  fn new(held: ItemKind) -> Lake {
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
    *player.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(held, 1, c));
    Lake {
      world,
      player,
      store: EntityStore::new(c),
      rng: Rng::new(568),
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
      match event {
        PlayerEvent::BoatPlaced { wood, feet, yaw } => {
          self.store.set_boat(wood, feet, yaw);
        }
        PlayerEvent::ChestBoatPlaced { wood, feet, yaw } => {
          self.store.set_chest_boat(wood, feet, yaw);
        }
        _ => {}
      }
    }
    tick_store(
      &mut self.store,
      &mut self.world,
      &mut self.player,
      &mut self.rng,
    );
    self.yaw += self.player.take_turned();
  }

  /// `n` ticks with the same input.
  fn ticks(&mut self, n: usize, input: PlayerInput) {
    for _ in 0..n {
      self.tick(input);
    }
  }

  /// The only boat, with its id and where it is.
  fn boat(&self) -> Option<(EntityId, Vec3)> {
    self.store.ids().into_iter().find_map(|id| {
      let entity = self.store.get(id).expect("a live id");
      matches!(entity.kind, EntityKind::Boat(_))
        .then_some((id, entity.body.pos))
    })
  }

  /// Sets the held boat on the water before the player and lets it
  /// settle.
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

  /// A creature of `kind` summoned with its feet at `feet`.
  fn summon(&mut self, kind: MobKind, feet: Vec3) -> EntityId {
    self
      .store
      .summon(kind, feet, SpawnReason::Command, &self.world, &mut self.rng)
      .expect("the spot is free")
  }

  /// A boat on the lake with a pig in its back seat: the boat, the pig.
  fn boat_with_pig() -> (Lake, EntityId, EntityId) {
    let mut lake = Lake::new(ItemKind::Boat(WoodType::Birch));
    let id = lake.launch();
    let (_, at) = lake.boat().expect("the boat");
    let pig = lake.summon(MobKind::Pig, at);
    lake.ticks(2, PlayerInput::default());
    assert_eq!(lake.store.passenger_of(id), Some(pig), "it touched it");
    (lake, id, pig)
  }

  /// One blow of the bare hand on the boat `id`, as the session routes
  /// an attack.
  fn hit(&mut self, id: EntityId) {
    let hit = MeleeHit {
      source: DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true),
      damage: 1.0,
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
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &CHUNKS,
      live: &CHUNKS,
      rng: &mut self.rng,
    };
    let hurt = self.store.melee(id, &hit, &mut ctx);
    assert!(hurt.is_none(), "a boat is struck, not hurt as a creature");
  }

  /// The dropped stacks, in the order they were dropped, as kind and
  /// count.
  fn dropped(&self) -> Vec<(ItemKind, u8)> {
    let c = Content::get();
    let mut out = Vec::new();
    for id in self.store.ids() {
      let entity = self.store.get(id).expect("a live id");
      if let EntityKind::Item(item) = &entity.kind {
        out.push((item.stack.def(c).kind, item.stack.count));
      }
    }
    out
  }

  /// The body of the entity `id`.
  fn body(&self, id: EntityId) -> haiku_player::Body {
    self.store.get(id).expect("a live entity").body.clone()
  }
}

/// One tick of `store`, as the session runs it.
fn tick_store(
  store: &mut EntityStore,
  world: &mut World,
  player: &mut Player,
  rng: &mut Rng,
) {
  let mut ctx = MobTickContext {
    world,
    player,
    ticking: &CHUNKS,
    live: &CHUNKS,
    rng,
  };
  store.tick(&mut ctx);
}

/// A chest of a boat with `stacks` in the slots named.
fn chest_with(stacks: &[(usize, ItemKind, u8)]) -> Container {
  let c = Content::get();
  let mut chest = Container::new(BOAT_CHEST_SLOTS);
  for &(slot, kind, count) in stacks {
    *chest.slot_mut(slot) = Some(ItemStack::of(kind, count, c));
  }
  chest
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r568_a_boat_with_a_chest_is_set_from_its_item_with_27_empty_slots() {
  let wood = WoodType::Birch;
  let mut lake = Lake::new(ItemKind::ChestBoat(wood));
  let id = lake.launch();
  assert!(lake.player.inventory.hand(Hand::Main).is_none(), "used up");
  let entity = lake.store.get(id).expect("the boat");
  let EntityKind::Boat(boat) = &entity.kind else {
    panic!("no boat: {:?}", entity.kind);
  };
  assert_eq!(boat.wood, wood);
  assert_eq!(boat.item(), ItemKind::ChestBoat(wood));
  assert_eq!(boat.seats(), 1, "one rider beside the chest (L3828)");
  let chest = lake.store.boat_chest(id).expect("a chest");
  assert_eq!(chest.len(), 27);
  assert!((0..chest.len()).all(|slot| chest.slot(slot).is_none()));
  // The one seat is the player's, and the boat rows as a plain one does.
  assert!(lake.store.board(id, &mut lake.player));
  lake.ticks(
    30,
    PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    },
  );
  let hull = lake.body(id);
  assert_eq!(lake.player.body.pos, Boat::seat(&hull), "he is carried");
  assert!(hull.pos.z > 10.0, "it went on: {:?}", hull.pos);
}

#[test]
fn r568_a_plain_boat_has_two_seats_and_no_chest() {
  let mut lake = Lake::new(ItemKind::Boat(WoodType::Oak));
  let id = lake.launch();
  let entity = lake.store.get(id).expect("the boat");
  let EntityKind::Boat(boat) = &entity.kind else {
    panic!("no boat: {:?}", entity.kind);
  };
  assert_eq!(boat.seats(), 2, "two riders (L3828)");
  assert_eq!(boat.item(), ItemKind::Boat(WoodType::Oak));
  assert!(lake.store.boat_chest(id).is_none());
  let full = chest_with(&[(0, ItemKind::Stick, 1)]);
  assert!(!lake.store.set_boat_chest(id, full), "it has no chest");
}

#[test]
fn r568_the_slots_of_the_chest_are_saved_with_the_boat() {
  let c = Content::get();
  let home = ChunkPos::new(0, 0);
  let mut store = EntityStore::new(c);
  let at = Vec3::new(8.5, 64.0, 8.5);
  let id = store.set_chest_boat(WoodType::Bamboo, at, 40.0);
  let chest =
    chest_with(&[(0, ItemKind::Diamond, 3), (26, ItemKind::Stick, 64)]);
  store.take_dirty_chunks();
  assert!(store.set_boat_chest(id, chest.clone()));
  assert_eq!(store.take_dirty_chunks(), [home], "a change is saved");
  assert!(store.set_boat_chest(id, chest.clone()));
  assert!(store.take_dirty_chunks().is_empty(), "the same slots are not");
  let plain = store.set_boat(WoodType::Oak, Vec3::new(4.5, 64.0, 4.5), 0.0);
  let blob = store.encode_chunk(home);
  // The wood of Bamboo is the eleventh, and the chest marks its byte.
  assert_eq!(blob[TAG_AT], TAG_BOAT);
  assert_eq!(blob[WOOD_AT], 10 | CHEST_FLAG);
  let mut loaded = EntityStore::new(c);
  let mut ctx = DecodeContext::new(c);
  loaded.load_chunk(&blob, &mut ctx).expect("loads");
  let ids = loaded.ids();
  assert_eq!(ids.len(), 2);
  assert_eq!(loaded.boat_chest(ids[0]), Some(&chest));
  assert!(loaded.boat_chest(ids[1]).is_none(), "the other stays plain");
  let entity = loaded.get(ids[0]).expect("the boat");
  let EntityKind::Boat(boat) = &entity.kind else {
    panic!("no boat: {:?}", entity.kind);
  };
  assert_eq!(boat.wood, WoodType::Bamboo);
  assert_eq!(entity.body.yaw, 40.0);
  // A plain boat is written as before R568: the bare index of its wood.
  store.remove(id);
  let old = store.encode_chunk(home);
  assert_eq!(old[TAG_AT], TAG_BOAT);
  assert_eq!(old[WOOD_AT], 0, "Oak, with no mark");
  assert!(store.get(plain).is_some());
}

#[test]
fn r568_a_broken_boat_with_a_chest_drops_itself_and_spills_its_slots() {
  let wood = WoodType::Oak;
  let mut lake = Lake::new(ItemKind::ChestBoat(wood));
  let id = lake.launch();
  let chest =
    chest_with(&[(5, ItemKind::Diamond, 7), (6, ItemKind::Wheat, 2)]);
  assert!(lake.store.set_boat_chest(id, chest));
  for _ in 0..4 {
    lake.hit(id);
    assert!(lake.store.get(id).is_some(), "four blows do not break it");
  }
  lake.hit(id);
  assert!(lake.store.get(id).is_none(), "the fifth does (L3828)");
  let want = [
    (ItemKind::Diamond, 7),
    (ItemKind::Wheat, 2),
    (ItemKind::ChestBoat(wood), 1),
  ];
  assert_eq!(lake.dropped(), want);
}

#[test]
fn r568_in_creative_the_slots_spill_and_the_boat_does_not_drop() {
  let mut lake = Lake::new(ItemKind::ChestBoat(WoodType::Spruce));
  let id = lake.launch();
  let chest = chest_with(&[(0, ItemKind::Stick, 9)]);
  assert!(lake.store.set_boat_chest(id, chest));
  lake.player.abilities.infinite_materials = true;
  lake.hit(id);
  assert!(lake.store.get(id).is_none(), "one blow breaks it");
  assert_eq!(lake.dropped(), [(ItemKind::Stick, 9)]);
}

#[test]
fn r568_a_boat_that_lava_takes_still_spills_its_chest() {
  let c = Content::get();
  let mut lake = Lake::new(ItemKind::Stick);
  // It stands on the near shore, away from the player.
  let at = Vec3::new(8.5, 64.0, 2.5);
  let id = lake.store.set_chest_boat(WoodType::Oak, at, 0.0);
  let chest =
    chest_with(&[(5, ItemKind::Diamond, 7), (6, ItemKind::Wheat, 2)]);
  assert!(lake.store.set_boat_chest(id, chest));
  lake.tick(PlayerInput::default());
  assert_eq!(lake.body(id).pos, at, "it rests on the shore");
  // Lava in the next cell reaches the side of the hull, at x 9.1875.
  let lava = c.blocks.default_state(BlockKind::Lava);
  lake
    .world
    .set_block(BlockPos::new(9, 64, 2), lava, SetBlockFlags::RAW)
    .expect("the chunk is loaded");
  lake.tick(PlayerInput::default());
  assert!(lake.store.get(id).is_none(), "lava takes the boat (R554)");
  // The contents drop (L4240), and the boat itself does not.
  let want = [(ItemKind::Diamond, 7), (ItemKind::Wheat, 2)];
  assert_eq!(lake.dropped(), want);
}

#[test]
fn r568_a_creature_that_touches_a_boat_rides_in_the_back_seat() {
  let (mut lake, id, pig) = Lake::boat_with_pig();
  assert_eq!(lake.store.boat_of(pig), Some(id));
  let hull = lake.body(id);
  let rider = lake.body(pig);
  let seat = Boat::back_seat(hull.pos, hull.yaw);
  assert!((rider.pos - seat).length() < 1e-9, "{:?}", rider.pos);
  assert_eq!(rider.pos.y, hull.pos.y, "on the boat's bottom");
  // The player keeps the front seat, and the pig goes along behind him.
  assert!(lake.store.board(id, &mut lake.player));
  lake.ticks(
    30,
    PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    },
  );
  let hull = lake.body(id);
  let rider = lake.body(pig);
  assert!(hull.pos.z > 10.0, "it went on: {:?}", hull.pos);
  assert_eq!(lake.player.vehicle, Some(id));
  assert_eq!(lake.player.body.pos, Boat::seat(&hull));
  let seat = Boat::back_seat(hull.pos, hull.yaw);
  assert!((rider.pos - seat).length() < 1e-9, "{:?}", rider.pos);
  assert!(rider.pos.z < lake.player.body.pos.z - 0.5, "behind him");
  assert_eq!(rider.yaw, hull.yaw, "it faces the bow");
  assert_eq!(lake.store.passenger_of(id), Some(pig));
}

#[test]
fn r568_a_boat_with_a_chest_and_a_full_boat_take_no_creature() {
  let mut lake = Lake::new(ItemKind::ChestBoat(WoodType::Oak));
  let id = lake.launch();
  let (_, at) = lake.boat().expect("the boat");
  let pig = lake.summon(MobKind::Pig, at);
  lake.ticks(5, PlayerInput::default());
  assert_eq!(lake.store.passenger_of(id), None, "the chest has the room");
  assert_eq!(lake.store.boat_of(pig), None);
  // The back seat of a plain boat holds one creature.
  let (mut lake, id, pig) = Lake::boat_with_pig();
  let (_, at) = lake.boat().expect("the boat");
  let hen = lake.summon(MobKind::Chicken, at);
  lake.ticks(5, PlayerInput::default());
  assert_eq!(lake.store.passenger_of(id), Some(pig));
  assert_eq!(lake.store.boat_of(hen), None);
}

#[test]
fn r568_a_creature_wider_than_the_boat_does_not_ride() {
  let mut lake = Lake::new(ItemKind::Boat(WoodType::Oak));
  let id = lake.launch();
  let (_, at) = lake.boat().expect("the boat");
  let horse = lake.summon(MobKind::Horse, at);
  assert!(lake.body(horse).params.width > BOAT_WIDTH);
  lake.ticks(5, PlayerInput::default());
  assert_eq!(lake.store.passenger_of(id), None);
  assert_eq!(lake.store.boat_of(horse), None);
}

#[test]
fn r568_the_player_puts_the_creature_out_beside_the_boat() {
  let (mut lake, id, pig) = Lake::boat_with_pig();
  let hull = lake.body(id);
  assert!(lake.store.put_out(id, &lake.world));
  assert_eq!(lake.store.passenger_of(id), None);
  assert_eq!(lake.store.boat_of(pig), None);
  // On the left of a bow that points along +z, which is +x, a tenth of
  // a block clear of the hull.
  let rider = lake.body(pig);
  let reach = (BOAT_WIDTH + rider.params.width) / 2.0 + 0.1;
  let want = hull.pos + Vec3::new(reach, 0.0, 0.0);
  assert!((rider.pos - want).length() < 1e-9, "{:?}", rider.pos);
  assert!(!lake.store.put_out(id, &lake.world), "the seat is empty");
  // The boat waits before it takes a creature again, though this one is
  // set back onto it.
  let creature = lake.store.get_mut(pig).expect("the pig");
  creature.body.pos = hull.pos;
  lake.ticks(5, PlayerInput::default());
  assert_eq!(lake.store.passenger_of(id), None, "it waits");
  let entity = lake.store.get(id).expect("the boat");
  let EntityKind::Boat(boat) = &entity.kind else {
    panic!("no boat: {:?}", entity.kind);
  };
  assert!(boat.board_wait > 0);
}

#[test]
fn r568_a_broken_boat_sets_its_creature_down() {
  let (mut lake, id, pig) = Lake::boat_with_pig();
  let hull = lake.body(id);
  let seat = lake.body(pig).pos;
  assert_eq!(seat.y, hull.pos.y, "it sits at the level of the bottom");
  for _ in 0..5 {
    lake.hit(id);
  }
  assert!(lake.store.get(id).is_none(), "the boat broke");
  assert_eq!(lake.store.boat_of(pig), None);
  assert_eq!(lake.body(pig).pos, seat, "set down where it sat");
  assert_eq!(lake.dropped(), [(ItemKind::Boat(WoodType::Birch), 1)]);
}

#[test]
fn r568_sixty_ticks_under_water_put_the_creature_out() {
  let (mut lake, id, pig) = Lake::boat_with_pig();
  // The boat is held under the surface, as a current or a block would.
  let dunk = |lake: &mut Lake| {
    let boat = lake.store.get_mut(id).expect("the boat");
    boat.body.pos.y = 62.5;
    boat.body.velocity.y = 0.0;
    lake.tick(PlayerInput::default());
  };
  for _ in 0..59 {
    dunk(&mut lake);
  }
  assert_eq!(lake.store.passenger_of(id), Some(pig), "59 ticks hold it");
  dunk(&mut lake);
  assert_eq!(lake.store.passenger_of(id), None, "the 60th does not");
  assert_eq!(lake.store.boat_of(pig), None);
}

#[test]
fn r568_a_creature_in_a_boat_is_saved_on_its_bottom_and_sits_again() {
  let (mut lake, id, pig) = Lake::boat_with_pig();
  let hull = lake.body(id);
  let seat = lake.body(pig).pos;
  let home = BlockPos::containing(hull.pos).chunk();
  assert_eq!(BlockPos::containing(seat).chunk(), home, "one chunk");
  let blob = lake.store.encode_chunk(home);
  assert_eq!(lake.body(pig).pos, seat, "the save moves nothing");
  let c = Content::get();
  let mut loaded = EntityStore::new(c);
  let mut ctx = DecodeContext::new(c);
  loaded.load_chunk(&blob, &mut ctx).expect("loads");
  let ids = loaded.ids();
  assert_eq!(ids.len(), 2, "the boat and the pig");
  // No id is saved, so no link is: the pig stands on the boat's bottom.
  assert_eq!(loaded.passenger_of(ids[0]), None);
  let saved = loaded.get(ids[1]).expect("the pig").body.pos;
  assert_eq!(saved, seat);
  assert_eq!(saved.y, hull.pos.y);
  // It stands in the boat's box, so the first tick seats it again.
  tick_store(
    &mut loaded,
    &mut lake.world,
    &mut lake.player,
    &mut lake.rng,
  );
  assert_eq!(loaded.passenger_of(ids[0]), Some(ids[1]));
  let hull = loaded.get(ids[0]).expect("the boat").body.clone();
  let rider = loaded.get(ids[1]).expect("the pig").body.clone();
  let seat = Boat::back_seat(hull.pos, hull.yaw);
  assert!((rider.pos - seat).length() < 1e-9, "{:?}", rider.pos);
}
