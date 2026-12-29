//! The inventory's quality-of-life input, driven through the same events
//! the window sends: shift clicks, double clicks, drags, the drop key, and
//! a click outside the window (R174).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::{
  BlockKind, Content, ItemKind, RockKind, ToolKind, ToolMaterial,
};
use haiku_core::{BlockPos, Vec3};
use haiku_game::{
  CreateWorldOptions, Game, GameConfig, InputEvent, Key, UiPrim,
};
use haiku_items::{ItemStack, SlotRef};
use haiku_mobs::EntityKind;
use haiku_world::SetBlockFlags;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The canvas the window gives at GUI scale 2 for the window below.
const CANVAS: (i32, i32) = (640, 360);

/// The window size the tests report, in framebuffer pixels.
const WINDOW: (u32, u32) = (1280, 720);

/// The top of the floor that `stand_in_the_air` lays, far over the land.
const FLOOR_TOP: i32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_inventory_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// A world with the game's controls ready, sized to the window.
fn open(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  game.create_world(options).expect("world created");
  let (width, height) = WINDOW;
  game
    .handle_input(InputEvent::Resized { width, height })
    .expect("the resize is handled");
  game.settings.gui_scale = 2;
  let started = Instant::now();
  while !game.mouse_grabbed() {
    assert!(started.elapsed() < Duration::from_secs(300), "no control");
    game.tick().expect("tick");
    thread::sleep(Duration::from_millis(2));
  }
  game
}

fn send(game: &mut Game, event: InputEvent) {
  game.handle_input(event).expect("the event is handled");
}

fn press(game: &mut Game, key: Key) {
  send(game, InputEvent::KeyDown { key, repeat: false });
}

fn release(game: &mut Game, key: Key) {
  send(game, InputEvent::KeyUp(key));
}

fn point_at(game: &mut Game, p: (i32, i32)) {
  send(
    game,
    InputEvent::Cursor {
      x: f64::from(p.0),
      y: f64::from(p.1),
    },
  );
}

/// The centre-ish point of the open container's slot for `slot`.
fn slot_point(game: &Game, slot: SlotRef) -> (i32, i32) {
  let session = game.session().expect("world");
  let menu = session.player.menu.as_ref().expect("an open menu");
  let index = menu
    .slots()
    .iter()
    .position(|s| *s == slot)
    .expect("the menu has the slot");
  let frame = game.ui_frame(CANVAS.0, CANVAS.1);
  let (x, y) = frame
    .prims
    .iter()
    .filter_map(|prim| match prim {
      UiPrim::Slot { x, y, .. } => Some((*x, *y)),
      _ => None,
    })
    .nth(index)
    .expect("the window draws every slot");
  (x + 1, y + 1)
}

fn open_inventory(game: &mut Game) {
  press(game, Key::E);
  release(game, Key::E);
}

fn stone(n: u8) -> ItemStack {
  let c = Content::get();
  ItemStack::of(
    ItemKind::Block(haiku_content::BlockKind::Rock(
      haiku_content::RockKind::Stone,
    )),
    n,
    c,
  )
}

fn inventory_count(game: &Game, slot: usize) -> Option<u8> {
  game
    .session()
    .expect("world")
    .player
    .inventory
    .slot(slot)
    .map(|s| s.count)
}

fn cursor_count(game: &Game) -> Option<u8> {
  game
    .session()
    .expect("world")
    .player
    .menu
    .as_ref()
    .and_then(|m| m.cursor.as_ref().map(|s| s.count))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn shift_click_moves_a_stack_to_the_other_side() {
  let mut game = open("shift");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::LeftShift);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  release(&mut game, Key::LeftShift);
  assert_eq!(inventory_count(&game, 9), None, "the stack did not leave");
  assert_eq!(
    inventory_count(&game, 0),
    Some(64),
    "the hotbar has no stack"
  );
}

#[test]
fn a_left_drag_spreads_the_carried_stack_evenly() {
  let mut game = open("spread");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), Some(64), "the stack was not picked up");
  let at = slot_point(&game, SlotRef::Player(10));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  for slot in [11, 12] {
    let at = slot_point(&game, SlotRef::Player(slot));
    point_at(&mut game, at);
  }
  release(&mut game, Key::MouseLeft);
  for slot in [10, 11, 12] {
    assert_eq!(inventory_count(&game, slot), Some(21), "slot {slot}");
  }
}

#[test]
fn a_right_drag_deposits_one_item_in_each_slot() {
  let mut game = open("deposit");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  let at = slot_point(&game, SlotRef::Player(10));
  point_at(&mut game, at);
  press(&mut game, Key::MouseRight);
  for slot in [11, 12] {
    let at = slot_point(&game, SlotRef::Player(slot));
    point_at(&mut game, at);
  }
  release(&mut game, Key::MouseRight);
  for slot in [10, 11, 12] {
    assert_eq!(inventory_count(&game, slot), Some(1), "slot {slot}");
  }
  assert_eq!(cursor_count(&game), Some(61));
}

/// The counts the window draws: in slot `slot`, and on the cursor.
fn drawn(game: &Game, slot: usize) -> (Option<u8>, Option<u8>) {
  let session = game.session().expect("world");
  let menu = session.player.menu.as_ref().expect("an open menu");
  let index = menu
    .slots()
    .iter()
    .position(|s| *s == SlotRef::Player(slot))
    .expect("the menu has the slot");
  let frame = game.ui_frame(CANVAS.0, CANVAS.1);
  let in_slot = frame
    .prims
    .iter()
    .filter_map(|prim| match prim {
      UiPrim::Slot { stack, .. } => Some(stack.as_ref().map(|s| s.count)),
      _ => None,
    })
    .nth(index)
    .expect("the window draws every slot");
  let carried = frame.prims.iter().rev().find_map(|prim| match prim {
    UiPrim::Item { stack, .. } => Some(stack.count),
    _ => None,
  });
  (in_slot, carried)
}

#[test]
fn r551_a_held_drag_shows_the_items_before_the_release() {
  // The owner (2026-12-12): the items of a right drag did not show until
  // the button was released. The left drag had the same gap.
  for (button, shares) in
    [(Key::MouseRight, [1, 1, 1]), (Key::MouseLeft, [5, 2, 1])]
  {
    let mut game = open("preview");
    *game
      .session_mut()
      .expect("world")
      .player
      .inventory
      .slot_mut(9) = Some(stone(5));
    open_inventory(&mut game);
    let at = slot_point(&game, SlotRef::Player(9));
    point_at(&mut game, at);
    press(&mut game, Key::MouseLeft);
    release(&mut game, Key::MouseLeft);
    let at = slot_point(&game, SlotRef::Player(10));
    point_at(&mut game, at);
    press(&mut game, button);
    for (n, slot) in [10_usize, 11, 12].into_iter().enumerate() {
      let at = slot_point(&game, SlotRef::Player(slot));
      point_at(&mut game, at);
      let share = shares[n];
      let held = 5 - share * u8::try_from(n + 1).expect("a few slots");
      let carried = (held > 0).then_some(held);
      for shown in 10..=slot {
        assert_eq!(drawn(&game, shown), (Some(share), carried));
      }
      // Nothing has moved yet.
      assert_eq!(inventory_count(&game, slot), None);
      assert_eq!(cursor_count(&game), Some(5));
    }
    let before = drawn(&game, 12);
    release(&mut game, button);
    assert_eq!(drawn(&game, 12), before, "the release keeps the picture");
    assert_eq!(inventory_count(&game, 12), Some(shares[2]));
  }
}

/// A stack of `n` Dirt, which does not merge with Stone.
fn dirt(n: u8) -> ItemStack {
  let kind = ItemKind::Block(haiku_content::BlockKind::Dirt);
  ItemStack::of(kind, n, Content::get())
}

#[test]
fn r564_a_held_press_on_another_stack_shows_the_swap() {
  // A drag over one slot is let go as a click (R174), and the click swaps
  // the carried stack with a stack that does not merge. The held press
  // showed the plan of a drag instead, which leaves both where they are.
  for button in [Key::MouseLeft, Key::MouseRight] {
    let mut game = open("swap");
    {
      let session = game.session_mut().expect("world");
      *session.player.inventory.slot_mut(9) = Some(stone(5));
      *session.player.inventory.slot_mut(10) = Some(dirt(3));
    }
    open_inventory(&mut game);
    let at = slot_point(&game, SlotRef::Player(9));
    point_at(&mut game, at);
    press(&mut game, Key::MouseLeft);
    release(&mut game, Key::MouseLeft);
    assert_eq!(cursor_count(&game), Some(5), "the Stone is carried");
    let at = slot_point(&game, SlotRef::Player(10));
    point_at(&mut game, at);
    press(&mut game, button);
    // The picture: the 5 Stone in the slot and the 3 Dirt on the cursor.
    assert_eq!(drawn(&game, 10), (Some(5), Some(3)), "{button:?} held");
    // Nothing has moved yet.
    assert_eq!(inventory_count(&game, 10), Some(3));
    assert_eq!(cursor_count(&game), Some(5));
    release(&mut game, button);
    assert_eq!(drawn(&game, 10), (Some(5), Some(3)), "{button:?} let go");
    let session = game.session().expect("world");
    assert_eq!(session.player.inventory.slot(10), Some(&stone(5)));
    let menu = session.player.menu.as_ref().expect("an open menu");
    assert_eq!(menu.cursor, Some(dirt(3)));
  }
}

#[test]
fn a_double_click_gathers_the_matching_stacks() {
  let mut game = open("gather");
  {
    let session = game.session_mut().expect("world");
    *session.player.inventory.slot_mut(9) = Some(stone(10));
    *session.player.inventory.slot_mut(20) = Some(stone(10));
  }
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), Some(20), "the stacks did not gather");
  assert_eq!(inventory_count(&game, 20), None);
}

#[test]
fn ctrl_q_drops_the_whole_stack_under_the_cursor() {
  let mut game = open("drop");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::LeftControl);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  release(&mut game, Key::LeftControl);
  assert_eq!(inventory_count(&game, 9), None, "the stack was not dropped");
}

#[test]
fn r595_a_tool_leaves_its_slot_with_control_only() {
  let mut game = open("drop_tool");
  let pickaxe = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
  let stack = ItemStack::of(pickaxe, 1, Content::get());
  {
    let session = game.session_mut().expect("world");
    *session.player.inventory.slot_mut(9) = Some(stack);
  }
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  assert_eq!(inventory_count(&game, 9), Some(1), "the key alone took it");
  press(&mut game, Key::LeftControl);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  release(&mut game, Key::LeftControl);
  assert_eq!(inventory_count(&game, 9), None, "Control did not drop it");
}

#[test]
fn r595_control_and_the_drop_key_drop_the_held_stack_in_the_world() {
  let mut game = open("drop_world");
  let fill = |game: &mut Game| {
    let session = game.session_mut().expect("world");
    session.player.inventory.selected = 0;
    *session.player.inventory.slot_mut(0) = Some(stone(64));
  };
  fill(&mut game);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  game.tick().expect("tick");
  assert_eq!(inventory_count(&game, 0), Some(63), "one item");
  fill(&mut game);
  // Both keys are up again before the tick.
  press(&mut game, Key::LeftControl);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  release(&mut game, Key::LeftControl);
  game.tick().expect("tick");
  assert_eq!(inventory_count(&game, 0), None, "the whole stack");
}

#[test]
fn a_click_outside_the_window_drops_the_carried_stack() {
  let mut game = open("outside");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), Some(64));
  point_at(&mut game, (2, 2));
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(
    cursor_count(&game),
    None,
    "the carried stack was not dropped"
  );
}

#[test]
fn r569_a_click_inside_the_window_beside_the_slots_keeps_the_stack() {
  let mut game = open("inside");
  *game
    .session_mut()
    .expect("world")
    .player
    .inventory
    .slot_mut(9) = Some(stone(64));
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), Some(64));
  // The window of a container screen is a `Window` primitive (R569). Its
  // corner holds no slot: the first slot lies 8 units in.
  let frame = game.ui_frame(CANVAS.0, CANVAS.1);
  let corner = frame
    .prims
    .iter()
    .find_map(|prim| match prim {
      UiPrim::Window { rect, .. } => Some((rect.x + 2, rect.y + 2)),
      _ => None,
    })
    .expect("the screen has a window");
  point_at(&mut game, corner);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), Some(64), "the stack was dropped");
}

/// Sets the player down in the middle of a Stone floor high in the air,
/// looking along `yaw` straight at the ground, and returns his feet. The
/// floor fills his chunk but for its rim, so that what lies on it ticks.
fn stand_in_the_air(game: &mut Game, yaw: f32) -> Vec3 {
  let kind = BlockKind::Rock(RockKind::Stone);
  let state = Content::get().blocks.default_state(kind);
  let session = game.session_mut().expect("world");
  let chunk = BlockPos::containing(session.player.body.pos).chunk();
  let (x, z) = (16 * chunk.x + 8, 16 * chunk.z + 8);
  for dx in -7..=7 {
    for dz in -7..=7 {
      let cell = BlockPos::new(x + dx, FLOOR_TOP - 1, z + dz);
      session
        .world
        .set_block(cell, state, SetBlockFlags::RAW)
        .expect("the chunk of the player is loaded");
    }
  }
  let top = BlockPos::new(x, FLOOR_TOP, z);
  let feet = top.center() - Vec3::new(0.0, 0.5, 0.0);
  session.player.body.pos = feet;
  session.player.body.yaw = yaw;
  session.player.body.pitch = 90.0;
  feet
}

/// Where the stacks of `kind` lie on that floor, with their counts.
fn lying(game: &Game, kind: ItemKind) -> Vec<(Vec3, u8)> {
  let wanted = Content::get().items.id(kind);
  let floor = f64::from(FLOOR_TOP - 1);
  let entities = &game.session().expect("world").entities;
  entities
    .ids()
    .into_iter()
    .filter_map(|id| {
      let entity = entities.get(id)?;
      let at = entity.body.pos;
      match &entity.kind {
        EntityKind::Item(item)
          if item.stack.item == wanted && at.y > floor =>
        {
          Some((at, item.stack.count))
        }
        _ => None,
      }
    })
    .collect()
}

#[test]
fn r579_what_is_thrown_out_of_the_inventory_stays_out() {
  // The owner: a stack clicked outside the inventory came back while the
  // inventory was still open.
  let mut game = open("throw_out");
  let feet = stand_in_the_air(&mut game, 30.0);
  {
    let session = game.session_mut().expect("world");
    *session.player.inventory.slot_mut(9) = Some(stone(64));
    *session.player.inventory.slot_mut(10) = Some(dirt(5));
  }
  open_inventory(&mut game);
  let at = slot_point(&game, SlotRef::Player(9));
  point_at(&mut game, at);
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  // Outside the window, the right button throws one and the left the rest.
  point_at(&mut game, (2, 2));
  press(&mut game, Key::MouseRight);
  release(&mut game, Key::MouseRight);
  assert_eq!(cursor_count(&game), Some(63));
  press(&mut game, Key::MouseLeft);
  release(&mut game, Key::MouseLeft);
  assert_eq!(cursor_count(&game), None);
  // The drop key throws out one item of the slot under the cursor.
  let at = slot_point(&game, SlotRef::Player(10));
  point_at(&mut game, at);
  press(&mut game, Key::Q);
  release(&mut game, Key::Q);
  assert_eq!(inventory_count(&game, 10), Some(4));
  for _ in 0..200 {
    game.tick().expect("tick");
  }
  assert!(!game.mouse_grabbed(), "the inventory is still open");
  assert_eq!(inventory_count(&game, 10), Some(4), "the Dirt came back");
  let session = game.session().expect("world");
  let block = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
  let stone_id = Content::get().items.id(block);
  assert_eq!(session.player.inventory.count(stone_id), 0, "it came back");
  let earth = ItemKind::Block(BlockKind::Dirt);
  for (kind, count) in [(block, 64_u8), (earth, 1)] {
    let stacks = lying(&game, kind);
    let total: u8 = stacks.iter().map(|(_, n)| n).sum();
    assert_eq!(total, count, "{stacks:?}");
    for (at, _) in stacks {
      let off = at - feet;
      // The reach ends 1.425 from the player on both axes (R151).
      assert!(off.x.abs().max(off.z.abs()) >= 2.425, "it lies at {off:?}");
    }
  }
}
