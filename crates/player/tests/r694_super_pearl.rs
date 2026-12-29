//! The Super Ender Pearl in the hands of the player (the owner, 28 December
//! 2026; R693, R694): what a throw costs, the pause after it, and that no
//! button, no pedestal and no death takes it from him.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, ItemKind, RockKind,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_items::{BlockEntities, Hand, ItemStack, Menu, PlayerInventory};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell that `press` looks into, on the floor before the player.
const BEFORE: BlockPos = BlockPos::new(8, 1, 6);

/// The stone of the floor.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

/// The ticks from one throw of a pearl to the next (L2386).
const PAUSE: u32 = 20;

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
  /// The room with a player in `mode`.
  fn new(mode: GameMode) -> Room {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    let chunk = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let mut room = Room {
      world,
      blocks: BlockEntities::new(),
      player: Player::new(Vec3::new(8.5, 1.0, 4.5), mode, c),
      rng: Rng::new(694),
    };
    for x in 0..16 {
      for z in 0..16 {
        room.set(BlockPos::new(x, 0, z), STONE);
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

  /// Puts `count` of `kind` into `hand`.
  fn hold(&mut self, hand: Hand, kind: ItemKind, count: u8) {
    let stack = ItemStack::of(kind, count, Content::get());
    *self.player.inventory.hand_mut(hand) = Some(stack);
  }

  /// The kind and the count of what `hand` holds.
  fn held(&self, hand: Hand) -> Option<(ItemKind, u8)> {
    let stack = self.player.inventory.hand(hand)?;
    Some((stack.def(Content::get()).kind, stack.count))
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

  /// Presses the use button once, and says whether a pearl flew.
  fn throws(&mut self) -> bool {
    let events = self.tick(press());
    events
      .iter()
      .any(|event| matches!(event, PlayerEvent::PearlThrown { .. }))
  }

  /// Kills the player with a blow, and returns what the tick that reports it
  /// drops.
  fn die(&mut self) -> Vec<ItemStack> {
    let blow = DamageSource::new(DamageType::PlayerAttack);
    let (world, rng) = (&mut self.world, &mut self.rng);
    self.player.hurt(&blow, 1000.0, world, rng);
    assert!(self.player.dead, "the blow kills");
    let events = self.tick(PlayerInput::default());
    let died = events.into_iter().find_map(|event| match event {
      PlayerEvent::Died { drops, .. } => Some(drops),
      _ => None,
    });
    died.expect("the death is reported")
  }
}

/// A press of the use button with the look on the cell `BEFORE`, there on
/// the shaft of a pedestal or else on the floor under it.
fn press() -> PlayerInput {
  PlayerInput {
    use_item: true,
    use_held: true,
    pitch: 36.0,
    ..PlayerInput::default()
  }
}

/// The Super Ender Pearl.
fn super_pearl() -> ItemStack {
  ItemStack::of(ItemKind::SuperEnderPearl, 1, Content::get())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r694_a_hundred_throws_take_nothing_from_either_hand() {
  let pearl = Some((ItemKind::SuperEnderPearl, 1));
  for hand in [Hand::Main, Hand::Off] {
    let mut room = Room::new(GameMode::Survival);
    room.hold(hand, ItemKind::SuperEnderPearl, 1);
    let mut thrown = 0;
    // He presses in every tick, and it flies when its pause is over.
    for tick in 0..100 * PAUSE {
      let flew = room.throws();
      assert_eq!(flew, tick % PAUSE == 0, "{hand:?}, tick {tick}");
      thrown += u32::from(flew);
      assert_eq!(room.held(hand), pearl, "{hand:?}, tick {tick}");
    }
    assert_eq!(thrown, 100);
    assert_eq!(room.player.swing_hand, hand, "the hand that threw swings");
  }
}

#[test]
fn r694_the_two_pearls_share_one_pause() {
  let kinds = [ItemKind::SuperEnderPearl, ItemKind::EnderPearl];
  for (first, second) in [(kinds[0], kinds[1]), (kinds[1], kinds[0])] {
    let mut room = Room::new(GameMode::Survival);
    room.hold(Hand::Main, first, 1);
    room.hold(Hand::Off, second, 1);
    for kind in kinds {
      assert_eq!(room.player.cooldown_share(kind), 0.0);
    }
    assert!(room.throws());
    for kind in kinds {
      assert_eq!(room.player.cooldown_share(kind), 1.0, "{kind:?}");
    }
    assert!(!room.throws(), "the other hand waits as well");
    for _ in 0..PAUSE / 2 - 1 {
      room.tick(PlayerInput::default());
    }
    for kind in kinds {
      assert_eq!(room.player.cooldown_share(kind), 0.5, "{kind:?}");
    }
  }
}

#[test]
fn r694_a_plain_pearl_is_used_up_from_the_hand_that_threw_it() {
  let mut room = Room::new(GameMode::Survival);
  let plain = ItemKind::EnderPearl;
  let stack = ItemStack::of(plain, 7, Content::get());
  *room.player.inventory.slot_mut(5) = Some(stack);
  room.hold(Hand::Main, ItemKind::Stick, 1);
  room.hold(Hand::Off, plain, 2);
  assert!(room.throws());
  assert_eq!(room.held(Hand::Off), Some((plain, 1)));
  let rest = room.player.inventory.slot(5).map(|stack| stack.count);
  assert_eq!(rest, Some(7), "those in the hotbar are left alone");
}

#[test]
fn r694_from_its_own_slot_nothing_is_thrown() {
  let mut room = Room::new(GameMode::Survival);
  *room.player.inventory.slot_mut(PlayerInventory::PEARL) =
    Some(super_pearl());
  assert!(!room.throws(), "what lies there is in no hand");
}

#[test]
fn r693_the_drop_key_leaves_the_super_pearl_in_the_hand() {
  let mut room = Room::new(GameMode::Survival);
  room.hold(Hand::Main, ItemKind::SuperEnderPearl, 1);
  for all in [false, true] {
    let events = room.tick(PlayerInput {
      drop: Some(all),
      ..PlayerInput::default()
    });
    assert!(events.is_empty(), "{events:?}");
  }
  let swap = PlayerInput {
    swap_hands: true,
    ..PlayerInput::default()
  };
  room.tick(swap);
  let pearl = Some((ItemKind::SuperEnderPearl, 1));
  assert_eq!((room.held(Hand::Main), room.held(Hand::Off)), (None, pearl));
}

#[test]
fn r693_a_death_leaves_it_where_it_lies_under_every_rule() {
  let places = [0, 20, PlayerInventory::OFFHAND, PlayerInventory::PEARL];
  for keeps in [false, true] {
    for place in places {
      let mut room = Room::new(GameMode::Survival);
      room.world.rules.keep_inventory = keeps;
      let sticks = ItemStack::of(ItemKind::Stick, 5, Content::get());
      *room.player.inventory.slot_mut(3) = Some(sticks.clone());
      *room.player.inventory.slot_mut(place) = Some(super_pearl());
      let drops = room.die();
      let wanted = if keeps { vec![] } else { vec![sticks] };
      assert_eq!(drops, wanted, "slot {place}");
      room.player.revive(&room.world);
      let own = room.player.inventory.slot(place);
      assert_eq!(own, Some(&super_pearl()), "slot {place}");
    }
  }
}

#[test]
fn r693_a_death_with_an_open_screen_gives_it_back_to_him() {
  // It is on the cursor, and there is room for it in its own slot only.
  let mut room = Room::new(GameMode::Survival);
  for slot in PlayerInventory::HOTBAR.chain(PlayerInventory::MAIN) {
    let stack = ItemStack::of(ItemKind::Flint, 64, Content::get());
    *room.player.inventory.slot_mut(slot) = Some(stack);
  }
  let mut menu = Menu::inventory();
  menu.cursor = Some(super_pearl());
  room.player.menu = Some(menu);
  assert!(room.player.has_super_pearl());
  let drops = room.die();
  assert_eq!(drops.len(), 36, "the flint falls");
  assert!(!drops.contains(&super_pearl()));
  let own = room.player.inventory.slot(PlayerInventory::PEARL);
  assert_eq!(own, Some(&super_pearl()));
}

#[test]
fn r693_a_pedestal_takes_a_plain_pearl_and_not_the_super_one() {
  for mode in [GameMode::Survival, GameMode::Creative] {
    let mut room = Room::new(mode);
    room.set(BEFORE, BlockKind::Pedestal);
    room.hold(Hand::Main, ItemKind::SuperEnderPearl, 1);
    assert!(room.throws(), "{mode:?}: it is thrown as at any block");
    assert!(room.blocks.get(BEFORE).is_none(), "{mode:?}");
    let pearl = Some((ItemKind::SuperEnderPearl, 1));
    assert_eq!(room.held(Hand::Main), pearl, "{mode:?}");
    room.hold(Hand::Main, ItemKind::EnderPearl, 1);
    assert!(!room.throws());
    assert!(room.blocks.get(BEFORE).is_some(), "{mode:?}: it is set down");
  }
}

#[test]
fn r693_a_picked_block_moves_the_super_pearl_aside() {
  // In Creative a picked block takes the place of what is in the hand.
  let picks = PlayerInput {
    pick_block: true,
    pitch: 40.0,
    ..PlayerInput::default()
  };
  for full in [false, true] {
    let mut room = Room::new(GameMode::Creative);
    if full {
      for slot in PlayerInventory::HOTBAR.chain(PlayerInventory::MAIN) {
        let stack = ItemStack::of(ItemKind::Flint, 64, Content::get());
        *room.player.inventory.slot_mut(slot) = Some(stack);
      }
    }
    room.hold(Hand::Main, ItemKind::SuperEnderPearl, 1);
    room.tick(picks);
    let held = room.held(Hand::Main);
    assert_eq!(held, Some((ItemKind::Block(STONE), 64)));
    let place = if full { PlayerInventory::PEARL } else { 1 };
    let aside = room.player.inventory.slot(place);
    assert_eq!(aside, Some(&super_pearl()), "full: {full}");
  }
}
