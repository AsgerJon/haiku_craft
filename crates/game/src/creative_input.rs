//! CreativeInput: the keys and the mouse of the Item Selection screen,
//! and the two tabs of the Creative inventory (12.4.2; R561). A press on
//! a cell takes from the catalogue; a press on the hotbar row is the
//! press of any container (`container_input.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::{ClickAction, Menu, MenuKind};
use haiku_player::GameMode;

use crate::action::Action;
use crate::creative_list::CreativeList;
use crate::game::Game;
use crate::game_error::GameError;
use crate::key::Key;
use crate::screen::Screen;
use crate::screen_layout::ScreenLayout;
use crate::ui_frame::UiFrame;
use crate::ui_prim::UiPrim;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The button of the Survival Inventory tab, among the buttons of the
/// Item Selection screen in draw order (`ScreenLayout::creative`).
const SURVIVAL_TAB: usize = 1;

/// The button of the Destroy Item slot, in the same order.
const DESTROY: usize = 2;

/// The button of the first cell of the item area; the other cells
/// follow it row by row.
const FIRST_CELL: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Game {
  /// Handles a key on the Item Selection screen (12.4.2; R561). Escape
  /// closes it (L5414). A mouse button acts on what is under the cursor,
  /// unless the inventory action is bound to it: then it closes the
  /// screen, also while the search box has the keys, for it types
  /// nothing. While the search box has the keys, the editing keys go to
  /// it and Enter gives the keys back. Otherwise the keys are those of
  /// any container, so the inventory key closes the screen (L5516).
  pub(crate) fn creative_key(&mut self, key: Key) -> Result<(), GameError> {
    if key == Key::Escape {
      return self.close_container();
    }
    let mouse =
      matches!(key, Key::MouseLeft | Key::MouseRight | Key::MouseMiddle);
    if mouse {
      // L5516: the inventory key closes any container, also when it is
      // bound to a mouse button.
      if self.bindings.actions_for(key).contains(&Action::Inventory) {
        return self.close_container();
      }
      return self.creative_press(key);
    }
    if !self.creative_typing() {
      return self.container_key(key);
    }
    if key == Key::Enter {
      self.set_creative_typing(false);
    } else {
      self.menu_text_key(key);
    }
    Ok(())
  }

  /// Handles a press of `button` on the Item Selection screen (R561).
  ///
  /// A press on the search box gives it the keys; any other press takes
  /// them back. A press on the scroll bar scrolls to that place. A press
  /// on a cell takes its item (L5550), on the Destroy Item slot removes
  /// the carried stack, and on the other tab shows the Survival
  /// Inventory. A press on a button that is drawn disabled, such as the
  /// tab shown, does nothing. Any other press of the left or right
  /// button is the press of a container, so the hotbar row and the space
  /// outside the window act as in every window. The middle button is
  /// there a key of a container, which does what it is bound to.
  pub(crate) fn creative_press(
    &mut self,
    button: Key,
  ) -> Result<(), GameError> {
    let (x, y) = self.cursor;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    let on_search = frame.prims.iter().any(|prim| {
      matches!(prim, UiPrim::TextField { rect, .. } if rect.contains(x, y))
    });
    self.set_creative_typing(on_search);
    if on_search || self.creative_bar_press() {
      return Ok(());
    }
    match frame.button_at(x, y) {
      Some(SURVIVAL_TAB) => self.show_creative_tab(true),
      Some(DESTROY) => {
        self.creative_destroy();
        Ok(())
      }
      Some(index) if index >= FIRST_CELL => {
        self.creative_cell(button, index - FIRST_CELL)
      }
      Some(_) => Ok(()),
      None if button == Key::MouseMiddle => self.container_key(button),
      None if over_button(&frame, x, y) => Ok(()),
      None => self.container_press(button),
    }
  }

  /// A press of `button` on cell `cell` of the item area (L5550; R561):
  /// a click or a middle click takes a full stack onto the cursor, a
  /// shift-click puts a full stack into the hotbar, and a right click
  /// takes one item (APPROX: the spec names no right click).
  fn creative_cell(
    &mut self,
    button: Key,
    cell: usize,
  ) -> Result<(), GameError> {
    let Some(Screen::CreativeInventory { search, scroll, .. }) =
      self.screens.last()
    else {
      return Ok(());
    };
    let list = CreativeList::new(self.content, search.text(), *scroll);
    let Some(item) = list.item_at(cell) else {
      return Ok(());
    };
    let action = if button == Key::MouseLeft && self.shift_down {
      ClickAction::CreativeStow { item }
    } else {
      let whole = button != Key::MouseRight;
      ClickAction::CreativeTake { item, whole }
    };
    // The take is no pickup from a slot, so the next press on a hotbar
    // slot is no double click.
    self.last_pickup = None;
    self.apply_action(action)
  }

  /// Removes the carried stack: the Destroy Item slot (L5550; R561). A
  /// drag that was held with the other button ends with it. The Super Ender
  /// Pearl stays on the cursor (R693).
  fn creative_destroy(&mut self) {
    let c = self.content;
    let menu = self.session.as_mut().and_then(|s| s.player.menu.as_mut());
    if let Some(menu) = menu {
      menu.cursor = menu.cursor.take().filter(|s| s.is_super_pearl(c));
    }
    self.drag = None;
    self.last_pickup = None;
  }

  /// Scrolls to the place a press on the scroll bar asks for. Returns
  /// whether the cursor was on the bar of a list that scrolls (R561).
  fn creative_bar_press(&mut self) -> bool {
    let layout = ScreenLayout::new(
      self.canvas(),
      self.cursor,
      self.session.is_some(),
      0.0,
    );
    let content = self.content;
    let Some(Screen::CreativeInventory { search, scroll, .. }) =
      self.screens.last_mut()
    else {
      return false;
    };
    let list = CreativeList::new(content, search.text(), *scroll);
    match layout.creative_bar_scroll(list.max_scroll()) {
      Some(row) => {
        *scroll = row;
        true
      }
      None => false,
    }
  }

  /// Scrolls the item area by `steps` rows. A positive step is the
  /// wheel turned up and shows earlier rows, as in the world list
  /// (APPROX: one row a notch, wherever the cursor is; R561).
  pub(crate) fn creative_scroll(&mut self, steps: i32) {
    let content = self.content;
    let Some(Screen::CreativeInventory { search, scroll, .. }) =
      self.screens.last_mut()
    else {
      return;
    };
    let list = CreativeList::new(content, search.text(), *scroll);
    let last =
      i64::try_from(list.max_scroll()).expect("a row count fits i64");
    let from = i64::try_from(list.scroll()).expect("a scroll fits i64");
    let moved = (from - i64::from(steps)).clamp(0, last);
    *scroll = usize::try_from(moved).expect("clamped to 0 or more");
  }

  /// Shows the other tab of the Creative inventory (L5547; R561): the
  /// Survival Inventory, which is the inventory window, or Item
  /// Selection. The menu changes with the tab. The carried stack stays
  /// on the cursor, and what the old menu held besides, such as the
  /// crafting grid of the inventory, goes back as on closing.
  ///
  /// # Errors
  ///
  /// `GameError::NoSession` when no world is open.
  pub(crate) fn show_creative_tab(
    &mut self,
    survival: bool,
  ) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    let Some(mut old) = session.player.menu.take() else {
      return Ok(());
    };
    let carried = old.cursor.take();
    let rest = old.close(&mut session.player.inventory, self.content);
    // R564: not the seat of a rider, which lies in the ground on land.
    let at = session.player.saved_feet();
    session.entities.drop_stacks(at, rest, &mut session.rng);
    let mut menu = if survival {
      Menu::inventory()
    } else {
      Menu::creative()
    };
    menu.cursor = carried;
    session.player.menu = Some(menu);
    let screen = if survival {
      Screen::Container
    } else {
      Screen::creative_inventory()
    };
    if let Some(top) = self.screens.last_mut() {
      *top = screen;
    }
    self.drag = None;
    self.last_pickup = None;
    Ok(())
  }

  /// Handles a press on the tabs above the Survival Inventory (R561):
  /// on the other tab it shows Item Selection, and on the tab shown it
  /// does nothing. Returns whether the press met a tab, so that the
  /// window under the tabs does not take it as a click outside. False
  /// on every other window.
  ///
  /// # Errors
  ///
  /// As `show_creative_tab`.
  pub(crate) fn survival_tab_press(&mut self) -> Result<bool, GameError> {
    if !self.on_survival_tab() {
      return Ok(false);
    }
    let (x, y) = self.cursor;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    if frame.button_at(x, y).is_some() {
      self.show_creative_tab(false)?;
      return Ok(true);
    }
    Ok(over_button(&frame, x, y))
  }

  /// Whether the window on top is the Survival Inventory tab: the
  /// inventory of a player in Creative mode (L5547; R561).
  pub(crate) fn on_survival_tab(&self) -> bool {
    let Some(session) = self.session.as_ref() else {
      return false;
    };
    let inventory = session
      .player
      .menu
      .as_ref()
      .is_some_and(|menu| menu.kind == MenuKind::Inventory);
    inventory
      && session.player.game_mode == GameMode::Creative
      && matches!(self.screens.last(), Some(Screen::Container))
  }

  /// Whether typed text goes to the search box of the Item Selection
  /// screen (R561).
  fn creative_typing(&self) -> bool {
    matches!(
      self.screens.last(),
      Some(Screen::CreativeInventory { typing: true, .. })
    )
  }

  /// Gives the keys to the search box of the Item Selection screen, or
  /// takes them back (R561).
  fn set_creative_typing(&mut self, on: bool) {
    if let Some(Screen::CreativeInventory { typing, .. }) =
      self.screens.last_mut()
    {
      *typing = on;
    }
  }
}

/// Whether a button of `frame`, enabled or not, lies under `(x, y)`.
/// `UiFrame::button_at` finds the enabled ones only.
fn over_button(frame: &UiFrame, x: i32, y: i32) -> bool {
  frame.prims.iter().any(|prim| {
    matches!(prim, UiPrim::Button { rect, .. } if rect.contains(x, y))
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::create_world_options::CreateWorldOptions;
  use crate::game_config::GameConfig;
  use crate::input_event::InputEvent;
  use crate::settings::{MIN_RENDER_DISTANCE, MIN_SIMULATION_DISTANCE};
  use crate::ui_rect::UiRect;
  use haiku_audio::Audio;
  use haiku_content::{Content, FoodKind, ItemId, ItemKind, StatusEffect};
  use haiku_core::EntityId;
  use haiku_items::{ItemStack, PlayerInventory, SlotRef};
  use haiku_mobs::EntityKind;

  /// A new scratch folder for one test, emptied first.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_creative_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A game with an open world, no menu, and the player in `mode`.
  fn game_in(tag: &str, mode: GameMode) -> Game {
    let config = GameConfig::in_game_dir(scratch(tag), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.settings.render_distance = MIN_RENDER_DISTANCE;
    game.settings.simulation_distance = MIN_SIMULATION_DISTANCE;
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    game.screens.clear();
    let session = game.session.as_mut().expect("a world is open");
    session.player.set_game_mode(mode);
    game
  }

  /// A Creative game with the Item Selection screen open.
  fn opened(tag: &str) -> Game {
    let mut game = game_in(tag, GameMode::Creative);
    tap(&mut game, Key::E);
    game
  }

  /// Presses and releases `key`.
  fn tap(game: &mut Game, key: Key) {
    game
      .handle_input(InputEvent::KeyDown { key, repeat: false })
      .expect("the key goes down");
    game.handle_input(InputEvent::KeyUp(key)).expect("the key goes up");
  }

  /// Sends one event that must not fail.
  fn send(game: &mut Game, event: InputEvent) {
    game.handle_input(event).expect("the event is handled");
  }

  /// The frame of the screen on top.
  fn frame(game: &Game) -> UiFrame {
    let (w, h) = game.canvas();
    game.ui_frame(w, h)
  }

  /// Moves the cursor to `(x, y)`.
  fn point_at(game: &mut Game, x: i32, y: i32) {
    let at = InputEvent::Cursor {
      x: f64::from(x),
      y: f64::from(y),
    };
    send(game, at);
  }

  /// The rectangle of button `index` of the frame, in draw order.
  fn button_rect(game: &Game, index: usize) -> UiRect {
    frame(game)
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, .. } => Some(*rect),
        _ => None,
      })
      .nth(index)
      .expect("the screen has that button")
  }

  /// Moves the cursor to the centre of button `index` of the frame.
  fn point_at_button(game: &mut Game, index: usize) {
    let rect = button_rect(game, index);
    point_at(game, rect.x + rect.w / 2, rect.y + rect.h / 2);
  }

  /// Moves the cursor onto slot `index` of the frame.
  fn point_at_slot(game: &mut Game, index: usize) {
    let (x, y) = frame(game)
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Slot { x, y, .. } => Some((*x, *y)),
        _ => None,
      })
      .nth(index)
      .expect("the screen has that slot");
    point_at(game, x + 1, y + 1);
  }

  /// Clicks the search box of the Item Selection screen.
  fn click_search(game: &mut Game) {
    let rect = frame(game)
      .prims
      .iter()
      .find_map(|prim| match prim {
        UiPrim::TextField { rect, .. } => Some(*rect),
        _ => None,
      })
      .expect("the screen has a search box");
    point_at(game, rect.x + rect.w / 2, rect.y + rect.h / 2);
    tap(game, Key::MouseLeft);
  }

  /// Clicks cell 0 of the item area with `button`.
  fn click_first_cell(game: &mut Game, button: Key) {
    point_at_button(game, FIRST_CELL);
    tap(game, button);
  }

  /// The stack on the cursor of the open menu.
  fn carried(game: &Game) -> Option<ItemStack> {
    let session = game.session.as_ref().expect("a world is open");
    let menu = session.player.menu.as_ref().expect("a menu is open");
    menu.cursor.clone()
  }

  /// The kind of the open menu, if one is open.
  fn menu_kind(game: &Game) -> Option<MenuKind> {
    let session = game.session.as_ref().expect("a world is open");
    session.player.menu.as_ref().map(|menu| menu.kind)
  }

  /// The player's inventory.
  fn inventory(game: &Game) -> &PlayerInventory {
    &game.session.as_ref().expect("a world is open").player.inventory
  }

  /// How many entities the open world holds.
  fn entity_count(game: &Game) -> usize {
    let session = game.session.as_ref().expect("a world is open");
    session.entities.len()
  }

  /// How many slots and how many buttons the frame on top draws.
  fn slots_and_buttons(game: &Game) -> (usize, usize) {
    let shown = frame(game);
    let slots = shown
      .prims
      .iter()
      .filter(|prim| matches!(prim, UiPrim::Slot { .. }))
      .count();
    let buttons = shown
      .prims
      .iter()
      .filter(|prim| matches!(prim, UiPrim::Button { .. }))
      .count();
    (slots, buttons)
  }

  /// A full stack of the first registered item, the one in cell 0.
  fn first_stack() -> ItemStack {
    let c = Content::get();
    let first = ItemId(0);
    ItemStack::new(first, c.items.def(first).max_stack, c)
  }

  /// The search text, the scroll, and the typing flag of the Item
  /// Selection screen on top.
  fn state(game: &Game) -> (String, usize, bool) {
    match game.screens.last() {
      Some(Screen::CreativeInventory {
        search,
        scroll,
        typing,
      }) => (search.text().to_string(), *scroll, *typing),
      other => panic!("Item Selection is not on top: {other:?}"),
    }
  }

  #[test]
  fn r561_the_inventory_key_opens_item_selection_in_creative() {
    let game = opened("open");
    assert_eq!(game.screens, vec![Screen::creative_inventory()]);
    assert_eq!(menu_kind(&game), Some(MenuKind::Creative));
    let paused = game.session.as_ref().expect("a world").paused;
    assert!(!paused, "the screen does not hold the world still");
    // The hotbar row only; two tabs, Destroy Item and the 45 cells.
    assert_eq!(slots_and_buttons(&game), (9, 48));
  }

  #[test]
  fn r561_the_inventory_key_opens_the_inventory_in_survival() {
    let mut game = game_in("survival", GameMode::Survival);
    tap(&mut game, Key::E);
    assert_eq!(game.screens, vec![Screen::Container]);
    assert_eq!(menu_kind(&game), Some(MenuKind::Inventory));
    assert!(!game.on_survival_tab(), "Survival mode has no tabs (L5551)");
    assert_eq!(slots_and_buttons(&game), (47, 0), "no tab is drawn");
  }

  #[test]
  fn r596_a_stew_names_its_effect_in_creative_and_not_in_survival() {
    // Suspicious stew document, 4 and test 2.
    let c = Content::get();
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let mut stew = ItemStack::of(kind, 1, c);
    stew.stew_effects = vec![(StatusEffect::Poison, 220)];
    let modes = [
      ("stew_secret", GameMode::Survival, 1),
      ("stew_told", GameMode::Creative, 2),
    ];
    for (tag, mode, count) in modes {
      let mut game = game_in(tag, mode);
      let session = game.session.as_mut().expect("a world is open");
      *session.player.inventory.slot_mut(0) = Some(stew.clone());
      tap(&mut game, Key::E);
      let session = game.session.as_ref().expect("a world is open");
      let menu = session.player.menu.as_ref().expect("a menu is open");
      let first = SlotRef::Player(0);
      let index = menu.slots().iter().position(|slot| *slot == first);
      point_at_slot(&mut game, index.expect("the hotbar is drawn"));
      let drawn = frame(&game);
      let lines = drawn.prims.iter().find_map(|prim| match prim {
        UiPrim::Tooltip { lines, .. } => Some(lines),
        _ => None,
      });
      let lines = lines.expect("a tooltip over the stew");
      assert_eq!(lines[0].0, "Suspicious Stew");
      assert_eq!(lines.len(), count, "in {mode:?}: {lines:?}");
      if count == 2 {
        assert_eq!(lines[1].0, "Poison (11 s)");
      }
    }
  }

  #[test]
  fn r561_a_click_on_a_cell_takes_a_full_stack() {
    let mut game = opened("take");
    click_first_cell(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(first_stack()));
    assert_eq!(inventory(&game), &PlayerInventory::new());
  }

  #[test]
  fn r561_a_middle_click_takes_a_full_stack_and_a_right_click_one_item() {
    let mut game = opened("buttons");
    click_first_cell(&mut game, Key::MouseMiddle);
    assert_eq!(carried(&game), Some(first_stack()));
    // The take replaces what the cursor held.
    click_first_cell(&mut game, Key::MouseRight);
    let held = carried(&game).expect("the right click takes an item");
    assert_eq!((held.item, held.count), (ItemId(0), 1));
    assert_eq!(inventory(&game), &PlayerInventory::new());
  }

  #[test]
  fn r561_a_shift_click_puts_a_full_stack_in_the_hotbar() {
    let mut game = opened("stow");
    let shift = Key::LeftShift;
    send(
      &mut game,
      InputEvent::KeyDown {
        key: shift,
        repeat: false,
      },
    );
    click_first_cell(&mut game, Key::MouseLeft);
    send(&mut game, InputEvent::KeyUp(shift));
    assert_eq!(inventory(&game).slot(0), Some(&first_stack()));
    assert_eq!(carried(&game), None, "the cursor is untouched");
  }

  #[test]
  fn r561_the_taken_stack_goes_into_a_hotbar_slot_by_the_usual_click() {
    let mut game = opened("place");
    click_first_cell(&mut game, Key::MouseLeft);
    point_at_slot(&mut game, 4);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(inventory(&game).slot(4), Some(&first_stack()));
    assert_eq!(carried(&game), None);
    // A number key swaps the hovered hotbar slot, as in any window.
    tap(&mut game, Key::Digit1);
    assert_eq!(inventory(&game).slot(4), None);
    assert_eq!(inventory(&game).slot(0), Some(&first_stack()));
  }

  #[test]
  fn r561_the_destroy_slot_removes_the_carried_stack() {
    let mut game = opened("destroy");
    click_first_cell(&mut game, Key::MouseLeft);
    assert!(carried(&game).is_some(), "a stack is carried");
    let before = entity_count(&game);
    point_at_button(&mut game, DESTROY);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), None, "the stack is gone");
    assert_eq!(entity_count(&game), before, "it is not thrown out");
    assert_eq!(inventory(&game), &PlayerInventory::new());
    assert_eq!(state(&game), (String::new(), 0, false), "the screen stays");
  }

  #[test]
  fn r561_the_wheel_scrolls_the_item_area_and_stops_at_its_ends() {
    let mut game = opened("wheel");
    send(&mut game, InputEvent::Wheel(-1.0));
    assert_eq!(state(&game).1, 1, "one row a notch");
    send(&mut game, InputEvent::Wheel(1.0));
    assert_eq!(state(&game).1, 0);
    send(&mut game, InputEvent::Wheel(1.0));
    assert_eq!(state(&game).1, 0, "the top is the end");
    send(&mut game, InputEvent::Wheel(-10000.0));
    let last = CreativeList::new(Content::get(), "", 0).max_scroll();
    assert!(last > 0, "the catalogue has more rows than the area shows");
    assert_eq!(state(&game).1, last, "the last row is the other end");
  }

  #[test]
  fn r561_a_scrolled_cell_gives_the_item_drawn_in_it() {
    let mut game = opened("scrolled");
    send(&mut game, InputEvent::Wheel(-2.0));
    click_first_cell(&mut game, Key::MouseLeft);
    let held = carried(&game).expect("the click takes an item");
    assert_eq!(held.item, ItemId(18), "two rows of nine down");
  }

  #[test]
  fn r561_a_press_on_the_scroll_bar_scrolls_to_that_place() {
    let mut game = opened("bar");
    // The track is the first fill after the cells; its lower end asks
    // for the last row.
    let track = frame(&game)
      .prims
      .iter()
      .find_map(|prim| match prim {
        UiPrim::Fill { rect, .. } => Some(*rect),
        _ => None,
      })
      .expect("the screen draws the track of its scroll bar");
    point_at(&mut game, track.x + 1, track.y + track.h - 1);
    tap(&mut game, Key::MouseLeft);
    let last = CreativeList::new(Content::get(), "", 0).max_scroll();
    assert_eq!(state(&game).1, last);
    assert_eq!(carried(&game), None, "the press took nothing");
  }

  #[test]
  fn r561_text_goes_to_the_search_box_only_after_a_click_on_it() {
    let c = Content::get();
    let mut game = opened("search");
    send(&mut game, InputEvent::Text('d'));
    assert_eq!(state(&game), (String::new(), 0, false));
    click_search(&mut game);
    for letter in ['d', 'i', 'a'] {
      send(&mut game, InputEvent::Text(letter));
    }
    assert_eq!(state(&game), ("dia".to_string(), 0, true));
    let listed = CreativeList::new(c, "dia", 0).shown().len();
    assert!(listed > 0, "some item has dia in its name");
    let drawn = frame(&game)
      .prims
      .iter()
      .filter(|prim| matches!(prim, UiPrim::Item { .. }))
      .count();
    assert_eq!(drawn, listed, "the cells show the filtered list");
    // A press elsewhere takes the keys back, and still acts.
    click_first_cell(&mut game, Key::MouseLeft);
    assert!(!state(&game).2, "a press off the box ends the typing");
    let first = CreativeList::new(c, "dia", 0).item_at(0);
    assert_eq!(carried(&game).map(|held| held.item), first);
    send(&mut game, InputEvent::Text('m'));
    assert_eq!(state(&game).0, "dia", "the box no longer takes text");
  }

  #[test]
  fn r693_the_creative_screen_cannot_take_the_super_ender_pearl() {
    let mut game = opened("super_pearl");
    let c = Content::get();
    let pearl = ItemStack::of(ItemKind::SuperEnderPearl, 1, c);
    let session = game.session.as_mut().expect("a world is open");
    *session.player.inventory.slot_mut(4) = Some(pearl.clone());
    point_at_slot(&mut game, 4);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(pearl.clone()));
    // Neither the Destroy Item slot nor the catalogue nor a click outside
    // of the window takes it off the cursor.
    point_at_button(&mut game, DESTROY);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(pearl.clone()));
    click_first_cell(&mut game, Key::MouseLeft);
    click_first_cell(&mut game, Key::MouseRight);
    assert_eq!(carried(&game), Some(pearl.clone()));
    let lying = entity_count(&game);
    point_at(&mut game, 1, 1);
    tap(&mut game, Key::MouseLeft);
    tap(&mut game, Key::MouseRight);
    assert_eq!(carried(&game), Some(pearl.clone()));
    assert_eq!(entity_count(&game), lying, "nothing is thrown out");
    // It is put down as any stack, and any other stack is destroyed.
    point_at_slot(&mut game, 4);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(inventory(&game).slot(4), Some(&pearl));
    click_first_cell(&mut game, Key::MouseLeft);
    point_at_button(&mut game, DESTROY);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), None);
  }

  #[test]
  fn r561_the_inventory_key_types_while_searching_and_closes_otherwise() {
    let mut game = opened("keys");
    click_search(&mut game);
    tap(&mut game, Key::E);
    assert!(state(&game).2, "the key went to the search box");
    tap(&mut game, Key::Enter);
    assert!(!state(&game).2, "Enter gives the keys back");
    tap(&mut game, Key::E);
    assert!(game.screens.is_empty(), "the inventory key closes");
    assert_eq!(menu_kind(&game), None);
  }

  #[test]
  fn r561_a_middle_button_bound_to_a_container_key_acts_as_that_key() {
    let middle = Key::MouseMiddle;
    let mut game = game_in("rebound", GameMode::Creative);
    game.bindings.set(Action::Inventory, Some(middle));
    tap(&mut game, middle);
    assert_eq!(game.screens, vec![Screen::creative_inventory()]);
    // The inventory key closes also over a cell, and takes nothing.
    click_first_cell(&mut game, middle);
    assert!(game.screens.is_empty(), "the inventory key closes (L5516)");
    assert_eq!(menu_kind(&game), None);
    assert_eq!(inventory(&game), &PlayerInventory::new());
    // The off-hand key works on the hovered hotbar slot.
    game.bindings.reset_action(Action::Inventory);
    game.bindings.set(Action::SwapOffHand, Some(middle));
    tap(&mut game, Key::E);
    click_first_cell(&mut game, Key::MouseLeft);
    point_at_slot(&mut game, 4);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(inventory(&game).slot(4), Some(&first_stack()));
    tap(&mut game, middle);
    assert_eq!(inventory(&game).slot(4), None);
    let off = inventory(&game).slot(PlayerInventory::OFFHAND);
    assert_eq!(off, Some(&first_stack()));
  }

  #[test]
  fn r561_a_new_search_text_puts_the_list_at_its_top() {
    let mut game = opened("top");
    send(&mut game, InputEvent::Wheel(-3.0));
    assert_eq!(state(&game).1, 3);
    click_search(&mut game);
    send(&mut game, InputEvent::Text('a'));
    assert_eq!(state(&game), ("a".to_string(), 0, true));
  }

  #[test]
  fn r561_the_tabs_switch_and_keep_the_carried_stack() {
    let mut game = opened("tabs");
    click_first_cell(&mut game, Key::MouseLeft);
    point_at_button(&mut game, SURVIVAL_TAB);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(game.screens, vec![Screen::Container]);
    assert_eq!(menu_kind(&game), Some(MenuKind::Inventory));
    assert!(game.on_survival_tab());
    assert_eq!(carried(&game), Some(first_stack()));
    assert_eq!(slots_and_buttons(&game), (47, 2));
    // A press on the tab shown is no click outside the window: the
    // carried stack is not thrown out.
    point_at_button(&mut game, SURVIVAL_TAB);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(first_stack()));
    assert_eq!(game.screens, vec![Screen::Container]);
    point_at_button(&mut game, 0);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(game.screens, vec![Screen::creative_inventory()]);
    assert_eq!(menu_kind(&game), Some(MenuKind::Creative));
    assert_eq!(carried(&game), Some(first_stack()));
    // The same holds for the tab shown on Item Selection.
    point_at_button(&mut game, 0);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(first_stack()));
    assert_eq!(game.screens, vec![Screen::creative_inventory()]);
  }

  #[test]
  fn r561_escape_closes_and_the_carried_stack_goes_to_the_inventory() {
    let mut game = opened("escape");
    click_first_cell(&mut game, Key::MouseLeft);
    tap(&mut game, Key::Escape);
    assert!(game.screens.is_empty());
    assert_eq!(menu_kind(&game), None);
    assert_eq!(inventory(&game).slot(0), Some(&first_stack()));
  }

  #[test]
  fn r595_a_click_on_the_window_beside_its_slots_keeps_the_stack() {
    let mut game = opened("beside");
    click_first_cell(&mut game, Key::MouseLeft);
    let corner = frame(&game).prims.iter().find_map(|prim| match prim {
      UiPrim::SolidPanel { rect } => Some((rect.x + 2, rect.y + 2)),
      _ => None,
    });
    let (x, y) = corner.expect("the screen has a window");
    point_at(&mut game, x, y);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), Some(first_stack()), "it was thrown out");
  }

  #[test]
  fn r561_a_click_outside_the_window_drops_the_carried_stack() {
    let mut game = opened("outside");
    click_first_cell(&mut game, Key::MouseLeft);
    let before = entity_count(&game);
    point_at(&mut game, 1, 1);
    tap(&mut game, Key::MouseLeft);
    assert_eq!(carried(&game), None, "the stack left the cursor");
    assert_eq!(entity_count(&game), before + 1, "it lies in the world");
    assert_eq!(inventory(&game), &PlayerInventory::new());
    assert_eq!(game.screens, vec![Screen::creative_inventory()]);
    // R579: it is thrown out of his reach, as from every screen.
    let entities = &game.session.as_ref().expect("a world is open").entities;
    let newest = entities.ids().into_iter().max().expect("the stack");
    let kind = entities.get(newest).map(|entity| &entity.kind);
    let Some(EntityKind::Item(item)) = kind else {
      panic!("the newest entity is no item: {kind:?}");
    };
    assert_eq!(item.stack, first_stack());
    assert_eq!(item.thrower, Some(EntityId::PLAYER));
  }
}
