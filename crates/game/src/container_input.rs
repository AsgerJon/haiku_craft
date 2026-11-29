//! ContainerInput: the mouse and keys of an open container (R174). A click
//! takes or places a stack; Shift clicks move it to the other side; a
//! double click gathers matching stacks; a drag spreads, deposits, or
//! quick-moves; a click outside the window drops the carried stack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::{ClickAction, ClickResult, SlotRef};

use crate::container_drag::ContainerDrag;
use crate::game::Game;
use crate::game_error::GameError;
use crate::key::Key;
use crate::screen::Screen;
use crate::ui_frame::UiFrame;
use crate::ui_prim::UiPrim;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks within which a second click on the same slot is a double
/// click (own choice, R174).
const DOUBLE_CLICK_TICKS: u64 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Game {
  /// Handles a press of `button` in the open container (R174). A left
  /// press on a Stonecutter recipe button chooses that option (L5531).
  ///
  /// With nothing carried, a press takes or places nothing yet: it picks up
  /// the stack under the cursor (Primary for the left button, which takes
  /// it all; Secondary for the right, which takes half). With a stack
  /// carried, a press starts a drag, which acts on release; a second press
  /// on the slot that was just picked up is a double click and gathers the
  /// matching stacks. A left press with Shift held moves the stack under the
  /// cursor to the other side and starts a quick drag.
  pub(crate) fn container_press(
    &mut self,
    button: Key,
  ) -> Result<(), GameError> {
    if button == Key::MouseLeft {
      if let Some(action) = self.choice_under_cursor() {
        return self.apply_action(action);
      }
    }
    let Some(index) = self.hovered_index() else {
      return self.container_outside(button);
    };
    let now = self.container_now();
    if button == Key::MouseLeft && self.shift_down {
      self.last_pickup = None;
      self.drag = Some(ContainerDrag::new(button, index, true));
      return self.apply_index(index, ClickAction::QuickMove);
    }
    if !self.carrying() {
      self.last_pickup = (button == Key::MouseLeft).then_some((now, index));
      let build: fn(SlotRef) -> ClickAction = if button == Key::MouseLeft {
        ClickAction::Primary
      } else {
        ClickAction::Secondary
      };
      return self.apply_index(index, build);
    }
    if button == Key::MouseLeft && self.is_double_click(index, now) {
      self.last_pickup = None;
      return self.apply_index(index, ClickAction::Gather);
    }
    self.last_pickup = None;
    self.drag = Some(ContainerDrag::new(button, index, false));
    Ok(())
  }

  /// Handles the release of `button`: a drag that started with it acts on
  /// the slots it passed over (R174). One slot is a plain click; several
  /// slots spread the carried stack (left) or deposit one item in each
  /// (right). A quick drag has already acted.
  pub(crate) fn container_release(
    &mut self,
    button: Key,
  ) -> Result<(), GameError> {
    if !self.container_open() {
      self.drag = None;
      return Ok(());
    }
    let Some(drag) = self.drag.take() else {
      return Ok(());
    };
    if drag.button() != button {
      self.drag = Some(drag);
      return Ok(());
    }
    if drag.quick() {
      return Ok(());
    }
    let slots: Vec<SlotRef> = drag
      .slots()
      .iter()
      .filter_map(|&index| self.slot_of(index))
      .collect();
    let left = button == Key::MouseLeft;
    let action = match slots.len() {
      0 => return Ok(()),
      1 if left => ClickAction::Primary(slots[0]),
      1 => ClickAction::Secondary(slots[0]),
      _ if left => ClickAction::SpreadEven(slots),
      _ => ClickAction::SpreadOne(slots),
    };
    self.apply_action(action)
  }

  /// Extends the drag in progress to the slot under the cursor. A quick
  /// drag moves each new slot it reaches at once (R174).
  pub(crate) fn container_drag_moved(&mut self) -> Result<(), GameError> {
    if self.drag.is_none() {
      return Ok(());
    }
    let Some(index) = self.hovered_index() else {
      return Ok(());
    };
    let quick = self.drag.as_ref().is_some_and(|d| d.quick());
    let fresh = self.drag.as_mut().is_some_and(|d| d.visit(index));
    if fresh && quick {
      return self.apply_index(index, ClickAction::QuickMove);
    }
    Ok(())
  }

  /// The drop key over a slot: the whole stack with Control, one item
  /// otherwise (R174).
  pub(crate) fn container_drop_key(&mut self) -> Result<(), GameError> {
    let whole = self.control_down;
    let Some(index) = self.hovered_index() else {
      return Ok(());
    };
    self.apply_index(index, |slot| ClickAction::Drop { slot, whole })
  }

  /// A click that hits no slot: outside the window, it drops the carried
  /// stack (the whole stack for the left button, one item for the right).
  fn container_outside(&mut self, button: Key) -> Result<(), GameError> {
    if !self.carrying() || !self.container_open() {
      return Ok(());
    }
    let (x, y) = self.cursor;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    let inside = frame.prims.iter().any(
      |prim| matches!(prim, UiPrim::Panel { rect } if rect.contains(x, y)),
    );
    if inside {
      return Ok(());
    }
    let whole = button == Key::MouseLeft;
    self.apply_action(ClickAction::DropCursor { whole })
  }

  /// The Stonecutter choice under the cursor, if a recipe button is.
  fn choice_under_cursor(&self) -> Option<ClickAction> {
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    choose_click(&frame, self.cursor)
  }

  /// The index of the menu slot under the cursor, if the cursor is over one.
  pub(crate) fn hovered_index(&self) -> Option<usize> {
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    frame.slot_at(self.cursor.0, self.cursor.1)
  }

  /// The slot at menu index `index`.
  fn slot_of(&self, index: usize) -> Option<SlotRef> {
    let session = self.session.as_ref()?;
    let menu = session.player.menu.as_ref()?;
    menu.slots().get(index).copied()
  }

  /// Applies `build` to the slot at menu index `index`.
  pub(crate) fn apply_index(
    &mut self,
    index: usize,
    build: impl FnOnce(SlotRef) -> ClickAction,
  ) -> Result<(), GameError> {
    match self.slot_of(index) {
      None => Ok(()),
      Some(slot) => self.apply_action(build(slot)),
    }
  }

  /// Applies `action` to the open menu, and drops what it spilled into the
  /// world, with the experience it released.
  fn apply_action(&mut self, action: ClickAction) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    let Some(menu) = session.player.menu.as_mut() else {
      return Ok(());
    };
    let ClickResult { dropped, xp, .. } = menu.click(
      action,
      &mut session.player.inventory,
      &mut session.block_entities,
      self.content,
      &mut session.rng,
    );
    let at = session.player.body.pos;
    session.entities.drop_stacks(at, dropped, &mut session.rng);
    session.entities.drop_xp(at, xp);
    Ok(())
  }

  /// Whether the open menu's cursor carries a stack.
  fn carrying(&self) -> bool {
    self
      .session
      .as_ref()
      .and_then(|s| s.player.menu.as_ref())
      .is_some_and(|m| m.cursor.is_some())
  }

  /// Whether the container screen is the one on top.
  fn container_open(&self) -> bool {
    matches!(self.screens.last(), Some(Screen::Container))
  }

  /// The game time, which dates the double-click window.
  fn container_now(&self) -> u64 {
    self.session.as_ref().map_or(0, |s| s.world.game_time)
  }

  /// Whether a press of `index` at `now` completes a double click on the
  /// slot picked up last.
  fn is_double_click(&self, index: usize, now: u64) -> bool {
    match self.last_pickup {
      Some((tick, slot)) => {
        slot == index && now.saturating_sub(tick) <= DOUBLE_CLICK_TICKS
      }
      None => false,
    }
  }
}

/// The click a press at `cursor` sends to a recipe button of `frame`: a
/// Stonecutter choice of the option under the cursor. `None` when no
/// button lies under the cursor (L5531).
pub(crate) fn choose_click(
  frame: &UiFrame,
  cursor: (i32, i32),
) -> Option<ClickAction> {
  let (x, y) = cursor;
  frame
    .button_at(x, y)
    .map(|index| ClickAction::Choose { index })
}

/// Marks the slots a drag has passed over as hovered, so that the window
/// shows them while the drag lasts (R174).
pub(crate) fn mark_dragged(frame: &mut UiFrame, slots: &[usize]) {
  let mut index = 0;
  for prim in frame.prims.iter_mut() {
    if let UiPrim::Slot { hovered, .. } = prim {
      if slots.contains(&index) {
        *hovered = true;
      }
      index += 1;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::screen_layout::ScreenLayout;
  use haiku_content::{BlockKind, Content, ItemKind, RockKind};
  use haiku_core::Rng;
  use haiku_items::{BlockEntities, ItemStack, Menu, PlayerInventory};

  /// A Stonecutter menu whose input holds one stone, placed from the
  /// player's first hotbar slot by two clicks.
  fn stonecutter_with_stone() -> (Menu, PlayerInventory, BlockEntities) {
    let c = Content::get();
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(ItemStack::of(stone, 1, c));
    let mut e = BlockEntities::new();
    let mut menu = Menu::stonecutter();
    let mut rng = Rng::new(0);
    let pick = ClickAction::Primary(SlotRef::Player(0));
    menu.click(pick, &mut inv, &mut e, c, &mut rng);
    let place = ClickAction::Primary(SlotRef::StonecutterInput);
    menu.click(place, &mut inv, &mut e, c, &mut rng);
    (menu, inv, e)
  }

  /// A Stonecutter frame on a 320 by 240 canvas, out of a world.
  fn stonecutter_frame(menu: &Menu, inv: &PlayerInventory) -> UiFrame {
    let c = Content::get();
    let e = BlockEntities::new();
    let layout = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    layout.container(menu, inv, &e, c)
  }

  /// The centre of the first recipe button of `frame`.
  fn first_button_centre(frame: &UiFrame) -> (i32, i32) {
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Button { rect, .. } => Some(*rect),
      _ => None,
    });
    let rect = found.expect("a Stonecutter with an input has a button");
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
  }

  #[test]
  fn a_click_on_recipe_button_zero_sends_choose_zero() {
    let c = Content::get();
    let (mut menu, mut inv, mut e) = stonecutter_with_stone();
    let frame = stonecutter_frame(&menu, &inv);
    let action = choose_click(&frame, first_button_centre(&frame));
    assert_eq!(action, Some(ClickAction::Choose { index: 0 }));
    let mut rng = Rng::new(0);
    let chosen = action.expect("the click on button zero chooses");
    menu.click(chosen, &mut inv, &mut e, c, &mut rng);
    let take = ClickAction::Primary(SlotRef::StonecutterOutput);
    menu.click(take, &mut inv, &mut e, c, &mut rng);
    let held = menu.cursor.expect("taking the output fills the cursor");
    let slab = ItemKind::Block(BlockKind::RockSlab(RockKind::Stone));
    assert_eq!(held.item, c.items.id(slab));
    assert_eq!(held.count, 2);
  }

  #[test]
  fn no_recipe_button_means_no_choice_without_an_input() {
    let menu = Menu::stonecutter();
    let inv = PlayerInventory::new();
    let frame = stonecutter_frame(&menu, &inv);
    // Where the first recipe button would be, were there an input.
    let spot = (72 + 52 + 4, 18 + 18 + 4);
    assert_eq!(choose_click(&frame, spot), None);
  }

  #[test]
  fn a_click_on_the_output_slot_is_no_choice() {
    let (menu, inv, _) = stonecutter_with_stone();
    let frame = stonecutter_frame(&menu, &inv);
    // The output slot sits at (143, 33) in its window at (72, 18).
    let spot = (72 + 143 + 8, 18 + 33 + 8);
    assert_eq!(choose_click(&frame, spot), None);
  }
}
