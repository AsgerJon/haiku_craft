//! The books and the loom of an End ship through the player's tick (the
//! End ship design, 7.6, 17.3 and 18; R601): the book in the hand, the
//! bare stand, and the loom's screen.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_items::{
  BlockEntities, BlockEntity, BookId, Hand, ItemStack, Lectern, MenuKind,
};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell on the floor before the player that `press(DOWN)` looks into.
const BEFORE: BlockPos = BlockPos::new(8, 1, 6);

/// The pitch of a look into `BEFORE`.
const DOWN: f32 = 40.0;

/// The pitch of a look into the air.
const UP: f32 = -60.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A stone floor whose top is at y 1, with a player on it.
struct Room {
  /// The world: one chunk.
  world: World,
  /// The block entities of the world.
  blocks: BlockEntities,
  /// The player, who looks along +z.
  player: Player,
  /// The random stream.
  rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Room {
  /// The room with a survival player.
  fn new() -> Room {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    let chunk = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let feet = Vec3::new(8.5, 1.0, 4.5);
    let mut room = Room {
      world,
      blocks: BlockEntities::new(),
      player: Player::new(feet, GameMode::Survival, c),
      rng: Rng::new(601),
    };
    for x in 0..16 {
      for z in 0..16 {
        let floor = BlockKind::Rock(RockKind::Stone);
        room.set(BlockPos::new(x, 0, z), floor);
      }
    }
    room
  }

  /// Sets the block at `at` to the default state of `kind`.
  fn set(&mut self, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    self
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Runs one tick of `input`.
  fn tick(&mut self, input: PlayerInput) -> Vec<PlayerEvent> {
    let mut ctx = PlayerTickContext {
      world: &mut self.world,
      block_entities: &mut self.blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut self.rng,
      enchant_seed: 0,
    };
    self.player.tick(&input, &mut ctx)
  }

  /// The events of a press of the use button with the look at `pitch`,
  /// of ten ticks of the button held, and of its release.
  fn use_button(&mut self, pitch: f32) -> Vec<PlayerEvent> {
    let hold = PlayerInput {
      use_held: true,
      use_repeat: Some(4),
      pitch,
      ..PlayerInput::default()
    };
    let press = PlayerInput {
      use_item: true,
      ..hold
    };
    let mut events = self.tick(press);
    for _ in 0..10 {
      events.extend(self.tick(hold));
    }
    events.extend(self.tick(PlayerInput::default()));
    events
  }
}

/// The ship's book as an item.
fn ship_book() -> ItemStack {
  ItemStack::of(ItemKind::ShipBook, 1, Content::get())
}

/// The event of opening the ship's book, in the hand or on `lectern`.
fn opened(lectern: Option<BlockPos>) -> PlayerEvent {
  let book = BookId::ToSteerHer;
  PlayerEvent::BookOpened { book, lectern }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r601_the_book_in_either_hand_opens_once_a_press() {
  for hand in [Hand::Main, Hand::Off] {
    let mut room = Room::new();
    *room.player.inventory.hand_mut(hand) = Some(ship_book());
    let events = room.use_button(UP);
    assert_eq!(events, vec![opened(None)], "{hand:?}");
    let held = room.player.inventory.hand(hand);
    assert_eq!(held, Some(&ship_book()), "it stays in the hand");
    assert_eq!(room.use_button(UP), vec![opened(None)], "and again");
  }
}

#[test]
fn r601_the_book_in_the_hand_opens_before_a_plain_lectern() {
  let mut room = Room::new();
  room.set(BEFORE, BlockKind::Lectern);
  *room.player.inventory.hand_mut(Hand::Main) = Some(ship_book());
  assert_eq!(room.use_button(DOWN), vec![opened(None)]);
  assert!(room.blocks.get(BEFORE).is_none(), "it gets no entity");
}

#[test]
fn r601_the_book_is_laid_with_one_press_and_read_with_the_next() {
  let mut room = Room::new();
  room.set(BEFORE, BlockKind::Lectern);
  let bare = BlockEntity::Lectern(Lectern::default());
  room.blocks.insert(BEFORE, bare);
  *room.player.inventory.hand_mut(Hand::Main) = Some(ship_book());
  let laid = PlayerEvent::BookLaid { lectern: BEFORE };
  assert_eq!(room.use_button(DOWN), vec![laid]);
  assert!(room.player.inventory.hand(Hand::Main).is_none());
  assert_eq!(room.use_button(DOWN), vec![opened(Some(BEFORE))]);
}

#[test]
fn r601_a_press_on_the_loom_opens_its_screen() {
  let mut room = Room::new();
  room.set(BEFORE, BlockKind::WingLoom);
  assert!(room.use_button(DOWN).is_empty());
  let menu = room.player.menu.as_ref().expect("the screen opens");
  assert_eq!(menu.kind, MenuKind::WingLoom);
  assert_eq!(menu.targets, vec![BEFORE]);
  let loom = room.blocks.get(BEFORE);
  assert!(matches!(loom, Some(BlockEntity::WingLoom(_))));
}
