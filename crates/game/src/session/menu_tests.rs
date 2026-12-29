//! The R572 checks that run the session or the whole game: the screen of
//! a block that goes, the stacks a screen holds at a death and at the end
//! of a session, the anvil that breaks under its screen, the containers of
//! a chunk saved before it was finished, and a triggered block that is
//! gone when its action is due. Also what a click throws out on purpose
//! and what falls at the feet (R579). The tests of the loom and of the books
//! build their worlds with the functions of this file too (R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::rc::Rc;

use haiku_audio::Audio;
use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, ItemKind, MineralKind,
  MobKind, Profession, RockKind, ToolKind, ToolMaterial, TradeSwitches,
  VillagerType,
};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, DimensionHeights, DimensionId, EntityId, Rng,
  Vec3,
};
use haiku_items::{
  BlockEntity, ClickAction, ItemStack, Menu, PlayerInventory, SlotRef,
  TradeList, TradeTerms,
};
use haiku_mobs::{EntityKind, SpawnReason};
use haiku_player::{GameMode, PlayerInput, PlayerTickContext};
use haiku_save::{
  ChunkLoad, LevelData, SaveLayout, StrongholdRecord, WorldSave,
};
use haiku_world::{
  ChestLoot, Chunk, ChunkStatus, Clock, Difficulty, GameRules,
  SetBlockFlags, Weather, WorldEvent,
};

use super::Session;
use crate::create_world_options::CreateWorldOptions;
use crate::game::Game;
use crate::game_config::GameConfig;
use crate::input_event::InputEvent;
use crate::key::Key;
use crate::screen::Screen;
use crate::settings::{MIN_RENDER_DISTANCE, MIN_SIMULATION_DISTANCE};
use crate::ui_prim::UiPrim;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell of the block whose screen a test opens.
pub(super) const AT: BlockPos = BlockPos::new(4, 64, 4);

/// The chunk that holds `AT`.
pub(super) const CENTRE: ChunkPos = ChunkPos::new(0, 0);

/// More takes than any test needs until the 12 percent roll wears the
/// anvil: 500 misses in a row have a chance below 1e-27.
const MOST_TAKES: u32 = 500;

/// The block ticks from a rising signal to the action (R307).
const TRIGGER_TICKS: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new folder for a test world, emptied first.
pub(super) fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_r572_{tag}_{}", std::process::id()));
  if dir.exists() {
    std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
  }
  std::fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// The save folders of the test world under `dir`.
fn layout_in(dir: &Path) -> SaveLayout {
  SaveLayout::new(dir.join("saves"), dir.join("backups"))
}

/// A session on a new world kept under `dir`, with the nine chunks round
/// the origin loaded and empty.
pub(super) fn session_in(dir: &Path) -> Session {
  let c = Content::get();
  let level = LevelData {
    world_name: "menus".to_owned(),
    seed: 5,
    game_time: 0,
    clock: Clock::new(),
    weather: Weather::new(&mut Rng::new(1)),
    spawn: BlockPos::new(0, 64, 0),
    spawn_angle: 0.0,
    default_game_mode: GameMode::Survival,
    difficulty: Difficulty::Normal,
    difficulty_locked: false,
    commands_allowed: false,
    rules: GameRules::new(),
    last_played_ms: 0,
    created_ms: None,
    version_history: Vec::new(),
    dimension: DimensionId::Overworld,
    portals: Vec::new(),
    strongholds: StrongholdRecord::new(),
    end: haiku_save::EndRecord::default(),
    dream: haiku_save::DreamRecord::default(),
    world_type: haiku_world::WorldType::Normal,
    dragon: haiku_core::DragonRecord::default(),
  };
  let save = WorldSave::create(&layout_in(dir), "world", &level, c)
    .expect("the world folder is new");
  let audio = Rc::new(Audio::silent());
  let mut session =
    Session::create(save, level, c, 1, audio).expect("the session opens");
  load_nine(&mut session);
  session
}

/// Loads empty `Decorated` chunks in the 3 by 3 around `CENTRE`.
fn load_nine(session: &mut Session) {
  for dz in -1..=1 {
    for dx in -1..=1 {
      let pos = ChunkPos::new(CENTRE.x + dx, CENTRE.z + dz);
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      chunk.status = ChunkStatus::Decorated;
      session.world.insert_chunk(chunk);
    }
  }
}

/// A game in a world with no screen open, the nine chunks round the origin
/// loaded and empty, and the player inside them.
pub(super) fn game_in(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  game.settings.render_distance = MIN_RENDER_DISTANCE;
  game.settings.simulation_distance = MIN_SIMULATION_DISTANCE;
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  game.create_world(options).expect("world created");
  game.screens.clear();
  let session = world_of(&mut game);
  load_nine(session);
  session.player.body.pos = Vec3::new(8.5, 64.0, 8.5);
  game
}

/// The open session of `game`.
pub(super) fn world_of(game: &mut Game) -> &mut Session {
  game.session_mut().expect("a world is open")
}

/// Writes a block of `kind` at `at`.
pub(super) fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
  let state = Content::get().blocks.default_state(kind);
  session
    .world
    .set_block(at, state, SetBlockFlags::DEFAULT)
    .expect("the cell lies in a loaded chunk");
}

/// Writes a block of `kind` at `AT` with a container that holds `stacks`
/// in its first slots.
fn put_store(
  session: &mut Session,
  kind: BlockKind,
  stacks: Vec<ItemStack>,
) {
  put(session, AT, kind);
  let mut entity =
    BlockEntity::empty_for(kind).expect("the block keeps a container");
  let store = entity.container_mut().expect("the block keeps a container");
  for (i, stack) in stacks.into_iter().enumerate() {
    *store.slot_mut(i) = Some(stack);
  }
  session.block_entities.insert(AT, entity);
}

/// `n` items of `kind` as one stack.
pub(super) fn stack(kind: ItemKind, n: u8) -> ItemStack {
  ItemStack::of(kind, n, Content::get())
}

/// How many items of `kind` the player's inventory holds.
pub(super) fn carried(inventory: &PlayerInventory, kind: ItemKind) -> u32 {
  inventory.count(Content::get().items.id(kind))
}

/// Applies `action` to the open menu of the player.
fn click(session: &mut Session, action: ClickAction) {
  let player = &mut session.player;
  let menu = player.menu.as_mut().expect("a screen is open");
  menu.click(
    action,
    &mut player.inventory,
    &mut session.block_entities,
    Content::get(),
    &mut Rng::new(1),
  );
}

/// Routes the world events that are waiting, as step 13 of the tick does.
pub(super) fn route_events(session: &mut Session) {
  for event in session.world.drain_events() {
    session.route_world_event(event, &[]);
  }
}

/// The item entities that lie in the world, as their stacks.
pub(super) fn dropped(session: &Session) -> Vec<ItemStack> {
  let everywhere = Aabb::new(
    Vec3::new(-1.0e6, -1.0e6, -1.0e6),
    Vec3::new(1.0e6, 1.0e6, 1.0e6),
  );
  session
    .entities
    .item_ids_in(everywhere)
    .into_iter()
    .filter_map(|id| match &session.entities.get(id)?.kind {
      EntityKind::Item(item) => Some(item.stack.clone()),
      _ => None,
    })
    .collect()
}

/// Takes the item entities out of the world: where each was, its count,
/// and its thrower.
fn take_items(
  session: &mut Session,
) -> Vec<(Vec3, u8, Option<EntityId>)> {
  let mut found = Vec::new();
  for id in session.entities.ids() {
    let entity = session.entities.get(id).expect("a listed entity");
    let at = entity.body.pos;
    if let EntityKind::Item(item) = &entity.kind {
      found.push((at, item.stack.count, item.thrower));
      session.entities.remove(id);
    }
  }
  found
}

/// Kills the player, without running the tick that reports the death.
pub(super) fn kill(session: &mut Session) {
  let src = DamageSource::new(DamageType::PlayerAttack);
  session
    .player
    .hurt(&src, 1000.0, &mut session.world, &mut Rng::new(3));
  assert!(session.player.dead, "the player is dead");
}

/// Runs the tick of the player with no input and routes its events.
pub(super) fn tick_player(session: &mut Session) {
  let mut rng = Rng::new(4);
  let events = {
    let mut ctx = PlayerTickContext {
      world: &mut session.world,
      block_entities: &mut session.block_entities,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    session.player.tick(&PlayerInput::default(), &mut ctx)
  };
  for event in events {
    session.route_player_event(event, &[]);
  }
}

/// Puts a worn sword and two iron ingots into the open anvil screen, gives
/// the player the levels, and shift-clicks the result.
fn repair_once(game: &mut Game) {
  let session = world_of(game);
  let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
  let mut worn = stack(sword, 1);
  worn.damage = 100;
  session.player.inventory = PlayerInventory::new();
  *session.player.inventory.slot_mut(0) = Some(worn);
  *session.player.inventory.slot_mut(1) =
    Some(stack(ItemKind::IronIngot, 2));
  session.player.experience.level = 30;
  for (from, to) in [(0, SlotRef::AnvilLeft), (1, SlotRef::AnvilRight)] {
    click(session, ClickAction::Primary(SlotRef::Player(from)));
    click(session, ClickAction::Primary(to));
  }
  let menu = session.player.menu.as_ref().expect("the anvil screen is open");
  let index = menu
    .slots()
    .iter()
    .position(|s| *s == SlotRef::AnvilResult)
    .expect("the anvil screen has a result slot");
  game
    .apply_index(index, ClickAction::QuickMove)
    .expect("the click is handled");
}

/// Opens the anvil screen at `AT` and repairs swords until the screen
/// closes. Returns the takes it took.
fn repair_until_closed(game: &mut Game) -> u32 {
  world_of(game).player.menu = Some(Menu::anvil(AT));
  game.screens.push(Screen::Container);
  let mut takes = 0;
  while world_of(game).player.menu.is_some() {
    assert!(takes < MOST_TAKES, "no take wore the anvil");
    takes += 1;
    repair_once(game);
  }
  takes
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r572_a_lost_chest_closes_its_screen_and_spills() {
  let dir = scratch("lost_chest");
  let mut session = session_in(&dir);
  let held = vec![stack(ItemKind::Diamond, 5), stack(ItemKind::Stick, 3)];
  put_store(&mut session, BlockKind::Chest, held);
  session.player.menu = Some(Menu::chest(vec![AT]));
  let first = SlotRef::Container {
    target: 0,
    index: 0,
  };
  click(&mut session, ClickAction::Primary(first));
  put(&mut session, AT, BlockKind::Air);
  route_events(&mut session);
  // Before R572 the menu stayed, and drawing it panicked.
  assert!(session.player.menu.is_none(), "the screen closes");
  assert!(session.block_entities.get(AT).is_none());
  let diamonds = carried(&session.player.inventory, ItemKind::Diamond);
  assert_eq!(diamonds, 5, "the cursor stack goes to the inventory");
  let spilled = dropped(&session);
  assert_eq!(spilled.len(), 1, "the rest of the chest spills");
  assert_eq!(spilled[0].count, 3);
}

#[test]
fn r572_a_shulker_box_a_blast_took_closes_its_screen() {
  // The blast takes the entry with the item (R247), so the event that
  // follows finds none. The screen has to close all the same.
  let dir = scratch("shulker");
  let mut session = session_in(&dir);
  put_store(&mut session, BlockKind::ShulkerBox, Vec::new());
  session.player.menu = Some(Menu::shulker_box(AT));
  assert!(session.block_entities.remove(AT).is_some());
  put(&mut session, AT, BlockKind::Air);
  route_events(&mut session);
  assert!(session.player.menu.is_none(), "the screen closes");
}

#[test]
fn r572_a_chunk_that_unloads_closes_the_screen_of_its_block() {
  let dir = scratch("unload");
  let mut session = session_in(&dir);
  put_store(&mut session, BlockKind::Chest, Vec::new());
  session.player.menu = Some(Menu::chest(vec![AT]));
  let other = ChunkPos::new(CENTRE.x + 1, CENTRE.z);
  let record = session.capture_unload(other);
  assert_eq!(record.pos(), other);
  assert!(session.player.menu.is_some(), "another chunk closes nothing");
  let record = session.capture_unload(CENTRE);
  assert_eq!(record.pos(), CENTRE);
  assert!(session.player.menu.is_none(), "the screen closes");
}

#[test]
fn r572_a_death_closes_the_screen_and_writes_the_trades_back() {
  let dir = scratch("death");
  let mut session = session_in(&dir);
  let villager = session
    .entities
    .summon(
      MobKind::Villager,
      Vec3::new(8.5, 64.0, 8.5),
      SpawnReason::Command,
      &session.world,
      &mut session.rng,
    )
    .expect("the spot is free");
  let terms =
    TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
  let list = TradeList::new(
    Profession::Cleric,
    terms.home,
    terms.switches,
    Content::get(),
    &mut Rng::new(3),
  );
  // It has the job of its trades, which a job site gives (R574).
  match session.entities.get_mut(villager).map(|e| &mut e.kind) {
    Some(EntityKind::Mob(mob)) => mob.set_trades(list.clone()),
    _ => panic!("the villager is in the store"),
  }
  session.player.menu = Some(Menu::trading(villager, list.clone(), terms));
  *session.player.inventory.slot_mut(20) = Some(stack(ItemKind::Diamond, 7));
  click(&mut session, ClickAction::Primary(SlotRef::Player(20)));
  kill(&mut session);
  tick_player(&mut session);
  assert!(session.player.menu.is_none(), "the screen ends with the death");
  let fallen = dropped(&session);
  assert_eq!(fallen.len(), 1, "the cursor stack drops (L4137)");
  assert_eq!(fallen[0].count, 7);
  let kept = match session.entities.get(villager).map(|e| &e.kind) {
    Some(EntityKind::Mob(mob)) => {
      mob.villager().and_then(|villager| villager.trades()).cloned()
    }
    _ => None,
  };
  assert_eq!(kept, Some(list), "the villager has its trades again");
}

#[test]
fn r572_the_end_of_a_session_saves_what_the_screen_held() {
  let dir = scratch("quit");
  let mut session = session_in(&dir);
  *session.player.inventory.slot_mut(20) = Some(stack(ItemKind::Diamond, 7));
  *session.player.inventory.slot_mut(21) = Some(stack(ItemKind::Stick, 4));
  session.player.menu = Some(Menu::inventory());
  click(&mut session, ClickAction::Primary(SlotRef::Player(20)));
  click(&mut session, ClickAction::Primary(SlotRef::Grid(0)));
  click(&mut session, ClickAction::Primary(SlotRef::Player(21)));
  session.close().expect("the session closes");
  let (mut save, _, _) =
    WorldSave::open(&layout_in(&dir), "world", Content::get())
      .expect("the world opens");
  let (player, _) = save
    .load_player()
    .expect("the player file reads")
    .expect("the player was saved");
  let diamonds = carried(&player.inventory, ItemKind::Diamond);
  assert_eq!(diamonds, 7, "the grid stack is saved");
  let sticks = carried(&player.inventory, ItemKind::Stick);
  assert_eq!(sticks, 4, "the cursor stack is saved");
  save.close().expect("the save closes");
}

#[test]
fn r572_a_chest_of_a_chunk_saved_unfinished_keeps_its_loot() {
  // Before R572 the loot waited in memory until the chunk was finished,
  // so a session that ended before lost it.
  let dir = scratch("unfinished");
  let mut session = session_in(&dir);
  put(&mut session, AT, BlockKind::Chest);
  let mut region = session
    .world
    .take_region(CENTRE)
    .expect("the nine chunks are loaded");
  region.push_pending_chest(AT, ChestLoot::Igloo);
  session.keep_decorated(region);
  let filled = session
    .block_entities
    .get(AT)
    .cloned()
    .expect("the chest is filled when its chunk is decorated");
  let store = filled.container().expect("a chest keeps a container");
  let holds = (0..store.len()).any(|i| store.slot(i).is_some());
  assert!(holds, "an igloo chest is never empty (L1372)");
  let status = session.world.chunk(CENTRE).map(|chunk| chunk.status);
  assert_eq!(status, Some(ChunkStatus::Decorated), "it is not finished");
  session.close().expect("the session closes");
  let (mut save, _, _) =
    WorldSave::open(&layout_in(&dir), "world", Content::get())
      .expect("the world opens");
  let loaded = save.load_chunk(CENTRE, 0).expect("the region reads");
  let ChunkLoad::Loaded(chunk) = loaded else {
    panic!("the decorated chunk was not saved");
  };
  assert_eq!(chunk.chunk.status, ChunkStatus::Decorated);
  assert_eq!(chunk.block_entities, vec![(AT, filled)]);
  save.close().expect("the save closes");
}

#[test]
fn r572_a_triggered_block_gone_in_its_tick_does_nothing() {
  // The trigger fires in the block ticks, and a break or a blast of the
  // same tick takes the block before the event is routed.
  for kind in [BlockKind::Dispenser, BlockKind::Dropper, BlockKind::Crafter]
  {
    let dir = scratch("triggered");
    let mut session = session_in(&dir);
    put_store(&mut session, kind, vec![stack(ItemKind::Stick, 1)]);
    let power = BlockKind::MineralBlock(MineralKind::Redstone);
    put(&mut session, BlockPos::new(4, 64, 5), power);
    let chunks = session.world.chunk_positions();
    for pos in &chunks {
      let chunk = session.world.chunk_mut(*pos).expect("a listed chunk");
      chunk.status = ChunkStatus::Full;
    }
    for _ in 0..TRIGGER_TICKS {
      route_events(&mut session);
      session.world.tick_clock();
      session.world.tick_blocks(&chunks, &[]);
    }
    put(&mut session, AT, BlockKind::Air);
    let events = session.world.drain_events();
    let fired = events.iter().any(|event| {
      matches!(
        event,
        WorldEvent::DispenserTriggered { pos }
          | WorldEvent::CrafterTriggered { pos } if *pos == AT
      )
    });
    assert!(fired, "the trigger of the {kind:?} did not fire");
    for event in events {
      session.route_world_event(event, &[]);
    }
    let spilled = dropped(&session);
    assert_eq!(spilled.len(), 1, "the {kind:?} spills its stick once");
    assert_eq!(spilled[0].count, 1);
  }
}

#[test]
fn r572_the_game_leaves_the_screen_of_a_lost_chest() {
  let mut game = game_in("lost_screen");
  let session = world_of(&mut game);
  put_store(session, BlockKind::Chest, Vec::new());
  session.player.menu = Some(Menu::chest(vec![AT]));
  put(session, AT, BlockKind::Air);
  game.screens.push(Screen::Container);
  game.tick().expect("the game ticks");
  assert!(game.screens.is_empty(), "{:?}", game.screens);
  let (w, h) = game.canvas();
  assert!(game.ui_frame(w, h).prims.is_empty(), "no window is drawn");
}

#[test]
fn r572_the_respawn_button_does_not_bring_a_closed_screen_back() {
  let mut game = game_in("respawn");
  let session = world_of(&mut game);
  session.player.menu = Some(Menu::inventory());
  kill(session);
  // Long enough dead for the buttons of the death screen to work.
  session.player.death_ticks = 1000;
  game.screens.push(Screen::Container);
  game.tick().expect("the game ticks");
  let only_death = matches!(game.screens.as_slice(), [Screen::Death { .. }]);
  assert!(only_death, "{:?}", game.screens);
  let (w, h) = game.canvas();
  let rect = game
    .ui_frame(w, h)
    .prims
    .iter()
    .find_map(|prim| match prim {
      UiPrim::Button { rect, .. } => Some(*rect),
      _ => None,
    })
    .expect("the death screen has a Respawn button");
  let at = InputEvent::Cursor {
    x: f64::from(rect.x + rect.w / 2),
    y: f64::from(rect.y + rect.h / 2),
  };
  game.handle_input(at).expect("the cursor moves");
  let down = InputEvent::KeyDown {
    key: Key::MouseLeft,
    repeat: false,
  };
  game.handle_input(down).expect("the button is pressed");
  assert!(game.screens.is_empty(), "{:?}", game.screens);
  assert!(game.ui_frame(w, h).prims.is_empty(), "no window is drawn");
}

#[test]
fn r572_the_anvil_screen_closes_when_a_take_destroys_the_anvil() {
  let mut game = game_in("anvil_worn");
  put(world_of(&mut game), AT, BlockKind::DamagedAnvil);
  let takes = repair_until_closed(&mut game);
  assert!(takes > 0);
  assert!(game.screens.is_empty(), "{:?}", game.screens);
  let session = world_of(&mut game);
  let c = Content::get();
  let state = session.world.block(AT).expect("a loaded cell");
  assert_eq!(c.blocks.kind_of(state), BlockKind::Air);
  let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
  assert_eq!(carried(&session.player.inventory, sword), 1);
}

#[test]
fn r572_an_anvil_gone_behind_its_screen_closes_it_at_the_next_wear() {
  // The cell holds air, as after a blast. Before R572 the wear panicked:
  // Air is not an anvil that wears.
  let mut game = game_in("anvil_gone");
  let takes = repair_until_closed(&mut game);
  assert!(takes > 0);
  assert!(game.screens.is_empty(), "{:?}", game.screens);
}

#[test]
fn r579_only_what_is_thrown_out_on_purpose_leaves_the_feet() {
  let mut game = game_in("throw_out");
  let session = world_of(&mut game);
  take_items(session);
  let feet = session.player.saved_feet();
  let eyes = session.player.eye_pos();
  for slot in 0..PlayerInventory::MAIN.end {
    *session.player.inventory.slot_mut(slot) =
      Some(stack(ItemKind::Stick, 64));
  }
  // The two slabs of a cut find no room in the full inventory.
  let rock = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
  let mut menu = Menu::stonecutter();
  menu.cursor = Some(stack(rock, 1));
  session.player.menu = Some(menu);
  click(session, ClickAction::Primary(SlotRef::StonecutterInput));
  click(session, ClickAction::Choose { index: 0 });
  game.screens.push(Screen::Container);
  let cut = ClickAction::QuickMove(SlotRef::StonecutterOutput);
  game.apply_action(cut).expect("the click is handled");
  let session = world_of(&mut game);
  assert_eq!(take_items(session), vec![(feet, 2, None)]);
  // One of five Diamonds is thrown out by a right click outside.
  let menu = session.player.menu.as_mut().expect("the screen is open");
  menu.cursor = Some(stack(ItemKind::Diamond, 5));
  let one = ClickAction::DropCursor { whole: false };
  game.apply_action(one).expect("the click is handled");
  let session = world_of(&mut game);
  let thrown = take_items(session);
  assert_eq!(thrown.len(), 1, "{thrown:?}");
  let (at, count, thrower) = thrown[0];
  assert_eq!((count, thrower), (1, Some(EntityId::PLAYER)));
  assert!((at - eyes).length() < 0.2, "it leaves the eyes, not {at:?}");
  // The other four are given back when the screen closes, and find no room.
  game.close_container().expect("the screen closes");
  assert!(game.screens.is_empty(), "{:?}", game.screens);
  let session = world_of(&mut game);
  assert_eq!(take_items(session), vec![(feet, 4, None)]);
}
