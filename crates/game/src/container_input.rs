//! ContainerInput: the mouse and keys of an open container (R174). A click
//! takes or places a stack; Shift clicks move it to the other side; a
//! double click gathers matching stacks; a drag spreads, deposits, or
//! quick-moves; a click outside the window throws out the carried stack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, Content, PropertyKey};
use haiku_core::{BlockPos, Rng};
use haiku_items::{
  can_buy, BlockEntities, ClickAction, ClickResult, Menu, MenuKind,
  PlayerInventory, SlotRef, WEAVE_COLUMNS,
};
use haiku_player::Experience;
use haiku_world::{SetBlockFlags, World};

use crate::container_drag::ContainerDrag;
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
  /// cursor to the other side and starts a quick drag. On the Survival
  /// Inventory tab of the Creative inventory, a press on the other tab
  /// shows Item Selection (R561).
  pub(crate) fn container_press(
    &mut self,
    button: Key,
  ) -> Result<(), GameError> {
    // R561: the tabs above the Survival Inventory are taken here, before
    // `choose_click`, which knows no button of the inventory window.
    if self.survival_tab_press()? {
      return Ok(());
    }
    if button == Key::MouseLeft {
      if let Some(action) = self.choice_under_cursor() {
        return self.apply_action(action);
      }
      if self.weave_bar_press() {
        return Ok(());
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

  /// Draws in `frame` what releasing `drag` would give: the items in the
  /// slots passed over and the count left on the cursor (R551). Nothing
  /// moves until the release, which follows the same plan. A drag over
  /// one slot is let go as a click, and `Menu::drag_preview` then gives
  /// what the click puts down or swaps; what a click takes from an output
  /// slot is not shown (R564). A quick drag has already moved its stacks,
  /// so it shows nothing more.
  pub(crate) fn show_drag(&self, frame: &mut UiFrame, drag: &ContainerDrag) {
    if drag.quick() {
      return;
    }
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let Some(menu) = session.player.menu.as_ref() else {
      return;
    };
    let all = menu.slots();
    let over: Vec<SlotRef> = drag
      .slots()
      .iter()
      .filter_map(|&index| all.get(index).copied())
      .collect();
    let (placed, rest) = menu.drag_preview(
      &over,
      drag.button() == Key::MouseRight,
      &session.player.inventory,
      &session.block_entities,
      self.content,
    );
    let mut drawn = all.iter();
    for prim in &mut frame.prims {
      if let UiPrim::Slot { stack, .. } = prim {
        let slot = drawn.next().expect("the window draws only menu slots");
        if let Some((_, after)) = placed.iter().find(|(s, _)| s == slot) {
          *stack = Some(after.clone());
        }
      }
    }
    // The carried stack is the last item the window draws.
    let carried = frame
      .prims
      .iter()
      .rposition(|prim| matches!(prim, UiPrim::Item { .. }));
    if let (Some(at), true) = (carried, menu.cursor.is_some()) {
      match rest {
        Some(left) => {
          if let UiPrim::Item { stack, .. } = &mut frame.prims[at] {
            *stack = left;
          }
        }
        None => {
          frame.prims.remove(at);
        }
      }
    }
  }

  /// The drop key over a slot: the whole stack with Control, one item
  /// otherwise (R174), and none of a stack that asks for Control
  /// (`drops_with_control_only`, R595).
  pub(crate) fn container_drop_key(&mut self) -> Result<(), GameError> {
    let whole = self.control_down;
    let Some(index) = self.hovered_index() else {
      return Ok(());
    };
    if !whole && self.asks_for_control(index) {
      return Ok(());
    }
    self.apply_index(index, |slot| ClickAction::Drop { slot, whole })
  }

  /// A click that hits no slot: outside the window, it throws out the
  /// carried stack (all of it for the left button, one item for the right).
  fn container_outside(&mut self, button: Key) -> Result<(), GameError> {
    if !self.carrying() || !self.container_open() {
      return Ok(());
    }
    let (x, y) = self.cursor;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    // The window of a container screen is a `Window` (R569); a `Panel`
    // is the window of any other screen.
    let inside = frame.prims.iter().any(|prim| {
      matches!(
        prim,
        UiPrim::Panel { rect }
          | UiPrim::SolidPanel { rect }
          | UiPrim::Window { rect, .. }
          if rect.contains(x, y)
      )
    });
    if inside {
      return Ok(());
    }
    let whole = button == Key::MouseLeft;
    self.apply_action(ClickAction::DropCursor { whole })
  }

  /// Scrolls the patterns of the Loom to the place that a press on their
  /// scroll bar asks for. Returns whether the cursor was on the bar of a
  /// list that scrolls (R652).
  fn weave_bar_press(&mut self) -> bool {
    let layout = ScreenLayout::new(self.canvas(), self.cursor, true, 0.0);
    let c = self.content;
    let menu = self.session.as_mut().and_then(|s| s.player.menu.as_mut());
    let Some(menu) = menu else {
      return false;
    };
    let last = menu.weave().map_or(0, |state| state.last_row(c));
    let Some(row) = layout.weave_bar_row(last) else {
      return false;
    };
    menu.scroll_weave(row, c);
    true
  }

  /// Scrolls the patterns of an open Loom by `steps` rows, wherever the
  /// cursor is. A positive step is the wheel turned up and shows earlier
  /// rows, as on the Item Selection screen (R561, R652). Every other menu
  /// stays as it is.
  pub(crate) fn weave_scroll(&mut self, steps: i32) {
    let c = self.content;
    let menu = self.session.as_mut().and_then(|s| s.player.menu.as_mut());
    let Some(menu) = menu else {
      return;
    };
    let Some(from) = menu.weave().map(|state| state.first_row(c)) else {
      return;
    };
    let by = usize::try_from(steps.unsigned_abs())
      .expect("a u32 fits in usize on supported targets");
    let row = if steps > 0 {
      from.saturating_sub(by)
    } else {
      from.saturating_add(by)
    };
    menu.scroll_weave(row, c);
  }

  /// The click of the choice button under the cursor, if one is: a
  /// Stonecutter recipe, a pattern of the Loom (R652) or an Enchanting Table
  /// offer (R334).
  fn choice_under_cursor(&self) -> Option<ClickAction> {
    let menu = self.session.as_ref()?.player.menu.as_ref()?;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    choose_click(menu, &frame, self.cursor, self.content)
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

  /// Whether the stack in the slot at menu index `index` is dropped with
  /// Control only (R595).
  fn asks_for_control(&self, index: usize) -> bool {
    let found = self.session.as_ref().zip(self.slot_of(index));
    let Some((session, slot)) = found else {
      return false;
    };
    let Some(menu) = session.player.menu.as_ref() else {
      return false;
    };
    let inventory = &session.player.inventory;
    menu
      .stack(slot, inventory, &session.block_entities, self.content)
      .is_some_and(|stack| stack.drops_with_control_only(self.content))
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

  /// Applies `action` to the open menu, and drops what it spilled at the
  /// player's feet, with the experience it released. What the player throws
  /// out on purpose lands out of his reach, or he would have it back before
  /// he closes the screen (R579). An enchanting purchase is paid
  /// here (`buy_enchant`), and the table's seed moves to the session when
  /// the purchase happens (Spec 7.9.3). When the wear of a take leaves no
  /// anvil, or finds none, the screen closes and gives back what it held
  /// (R572). APPROX: the spec names no rule for the screen of an anvil
  /// that is destroyed (L3059).
  pub(crate) fn apply_action(
    &mut self,
    action: ClickAction,
  ) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    let Some(menu) = session.player.menu.as_mut() else {
      return Ok(());
    };
    if let ClickAction::Enchant { offer } = action {
      let bought = buy_enchant(
        menu,
        &mut session.player.experience,
        &mut session.player.inventory,
        &mut session.block_entities,
        self.content,
        &mut session.rng,
        offer,
      );
      if bought {
        session.enchant_seed = menu
          .enchant_seed()
          .expect("a bought offer is on the enchanting table");
      }
      return Ok(());
    }
    if takes_anvil_result(&action) {
      let cost = menu.anvil_plan(self.content).map_or(0, |p| p.cost());
      if session.player.experience.level < cost {
        return Ok(());
      }
    }
    let anvil_at: Option<BlockPos> = menu.targets.first().copied();
    let trades = matches!(action, ClickAction::Trade { .. });
    let picks = matches!(action, ClickAction::Choose { .. });
    let earned = menu.trade_visit().map_or(0, |visit| visit.business);
    let ClickResult {
      dropped,
      thrown,
      xp,
      levels,
      anvil_wear,
      woven,
      ..
    } = menu.click(
      action,
      &mut session.player.inventory,
      &mut session.block_entities,
      self.content,
      &mut session.rng,
    );
    // R652: a pattern that is chosen, and a banner that is taken out.
    let picks = picks && menu.kind == MenuKind::Loom;
    if trades {
      session.answer_trade(earned);
    }
    if picks {
      session.play_sound(Sound::WeavePick, VoicePlace::Own(0.0));
    }
    if woven > 0 {
      session.play_sound(Sound::Shuttle, VoicePlace::Own(0.0));
    }
    if levels > 0 {
      let spent = i32::try_from(levels).expect("a cost fits an i32");
      session.player.experience.add_levels(-spent);
    }
    let gone = if anvil_wear {
      let pos = anvil_at.expect("an anvil take has its anvil");
      wear_anvil(&mut session.world, self.content, pos)
    } else {
      false
    };
    let at = session.player.saved_feet();
    session.entities.drop_stacks(at, dropped, &mut session.rng);
    if let Some(stack) = thrown {
      session.entities.throw_out(stack, &session.player, &session.world);
    }
    session.entities.drop_xp(at, xp);
    if gone {
      return self.close_container();
    }
    // R568: the chest of a boat takes what the click left in its screen.
    session.sync_boat_chest();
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

  /// Whether a screen with slots is the one on top: a container, or the
  /// Item Selection screen, whose hotbar row takes the same clicks and
  /// drags (R561).
  fn container_open(&self) -> bool {
    matches!(
      self.screens.last(),
      Some(Screen::Container | Screen::CreativeInventory { .. })
    )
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

/// The click a press at `cursor` sends to a choice button of `frame`,
/// for the open `menu`. A Stonecutter button chooses its option
/// (`Choose`, L5531), and one of the Loom its pattern, counted from the rows
/// that are scrolled away (R652). An Enchanting Table button buys its offer,
/// numbered from the top (`Enchant`, L5525). `None` when no button lies
/// under the cursor.
///
/// # Panics
///
/// When a button lies under the cursor on a menu with no choice buttons,
/// which the layout does not draw.
pub(crate) fn choose_click(
  menu: &Menu,
  frame: &UiFrame,
  cursor: (i32, i32),
  c: &Content,
) -> Option<ClickAction> {
  let (x, y) = cursor;
  let index = frame.button_at(x, y)?;
  match menu.kind {
    MenuKind::Stonecutter => Some(ClickAction::Choose { index }),
    MenuKind::Loom => {
      let above = menu.weave().map_or(0, |state| state.first_row(c));
      let index = index + above * WEAVE_COLUMNS;
      Some(ClickAction::Choose { index })
    }
    MenuKind::EnchantingTable => {
      let offer = u8::try_from(index + 1).expect("an offer fits a u8");
      Some(ClickAction::Enchant { offer })
    }
    MenuKind::Trading => Some(ClickAction::Trade { index }),
    kind => panic!("a {kind:?} window has no choice buttons"),
  }
}

/// Buys offer `offer` of the open menu, when it is the Enchanting Table
/// (Spec 7.9.3). The player must reach the offer's level requirement and
/// have `offer` levels, and the table must hold `offer` Lapis Lazuli;
/// `can_buy` checks all three (L3086). Then `offer` levels are spent, and
/// the click spends the Lapis and enchants the item. Returns whether the
/// purchase happened. Otherwise nothing changes.
pub(crate) fn buy_enchant(
  menu: &mut Menu,
  experience: &mut Experience,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  rng: &mut Rng,
  offer: u8,
) -> bool {
  if menu.kind != MenuKind::EnchantingTable {
    return false;
  }
  let plan = menu.enchant_offer(offer);
  let lapis = menu
    .stack(SlotRef::EnchantLapis, inv, e, c)
    .map_or(0, |stack| stack.count);
  if !can_buy(plan.as_ref(), experience.level, lapis) {
    return false;
  }
  menu.click(ClickAction::Enchant { offer }, inv, e, c, rng);
  experience.add_levels(-i32::from(offer));
  true
}

/// Whether `action` takes the anvil's result, which costs levels (Spec
/// 7.7.3; R401). A click that takes it is refused below the cost.
fn takes_anvil_result(action: &ClickAction) -> bool {
  matches!(
    action,
    ClickAction::Primary(SlotRef::AnvilResult)
      | ClickAction::QuickMove(SlotRef::AnvilResult)
  )
}

/// Wears the anvil at `pos` after a take (Spec 7.7.3, L3059; R401): an
/// Anvil becomes a Chipped Anvil, a Chipped Anvil a Damaged Anvil, and a
/// Damaged Anvil is destroyed. The worn anvil keeps its facing (APPROX:
/// the spec names no facing rule for the worn forms).
///
/// Returns whether no anvil is left at `pos`: this take destroyed it, or a
/// blast or a fall took it away behind its open screen (R572).
///
/// # Panics
///
/// When the anvil's chunk is not loaded, since a chunk that unloads closes
/// the menu of its blocks first.
fn wear_anvil(world: &mut World, c: &Content, pos: BlockPos) -> bool {
  let state = world.block(pos).expect("an anvil take has its anvil loaded");
  let next = match c.blocks.kind_of(state) {
    BlockKind::Anvil => BlockKind::ChippedAnvil,
    BlockKind::ChippedAnvil => BlockKind::DamagedAnvil,
    BlockKind::DamagedAnvil => BlockKind::Air,
    _ => return true,
  };
  let base = c.blocks.default_state(next);
  let facing = c.blocks.value(state, PropertyKey::HorizontalFacing);
  let next_state = match (next, facing) {
    (BlockKind::Air, _) | (_, None) => base,
    (_, Some(value)) => {
      c.blocks.with_value(base, PropertyKey::HorizontalFacing, value)
    }
  };
  world
    .set_block(pos, next_state, SetBlockFlags::DEFAULT)
    .expect("the anvil's chunk is loaded");
  next == BlockKind::Air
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
  use haiku_content::{
    BlockKind, Content, ItemKind, RockKind, ToolKind, ToolMaterial,
  };
  use haiku_core::Rng;
  use haiku_items::{
    plan_offer, BlockEntities, ItemStack, Menu, PlayerInventory,
  };

  #[test]
  fn r652_a_press_on_a_pattern_counts_the_rows_that_are_scrolled_away() {
    use haiku_content::{BannerPattern, DyeColor};
    let c = Content::get();
    let mut menu = Menu::loom();
    let mut inv = PlayerInventory::new();
    let mut e = BlockEntities::new();
    let red = ItemKind::Block(BlockKind::Banner(DyeColor::Red));
    for kind in [red, ItemKind::Dye(DyeColor::White)] {
      *inv.slot_mut(0) = Some(ItemStack::of(kind, 1, c));
      let a = ClickAction::QuickMove(SlotRef::Player(0));
      menu.click(a, &mut inv, &mut e, c, &mut Rng::new(1));
    }
    menu.scroll_weave(2, c);
    let layout = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    let frame = layout.container(&menu, &inv, &e, c);
    let first = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::PatternButton { rect, .. } => Some(*rect),
      _ => None,
    });
    let first = first.expect("the grid has buttons");
    let spot = (first.x + 1, first.y + 1);
    let action = choose_click(&menu, &frame, spot, c);
    assert_eq!(action, Some(ClickAction::Choose { index: 8 }));
    let action = action.expect("just seen");
    menu.click(action, &mut inv, &mut e, c, &mut Rng::new(1));
    let chosen = menu.weave().and_then(|state| state.choice(c));
    assert_eq!(chosen, Some(BannerPattern::ALL[8]));
  }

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
    let spot = first_button_centre(&frame);
    let action = choose_click(&menu, &frame, spot, Content::get());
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
    assert_eq!(choose_click(&menu, &frame, spot, Content::get()), None);
  }

  #[test]
  fn a_click_on_the_output_slot_is_no_choice() {
    let (menu, inv, _) = stonecutter_with_stone();
    let frame = stonecutter_frame(&menu, &inv);
    // The output slot sits at (143, 33) in its window at (72, 18).
    let spot = (72 + 143 + 8, 18 + 33 + 8);
    assert_eq!(choose_click(&menu, &frame, spot, Content::get()), None);
  }

  /// A table of 15 shelves with an iron sword in its item slot and `lapis`
  /// Lapis Lazuli in its Lapis slot. The seed shows offer `slot`.
  fn enchanting_table(
    slot: u8,
    lapis: u8,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let seed = (0..10_000_u64)
      .find(|&s| plan_offer(s, slot, sword, 15).is_some())
      .expect("some seed shows the offer");
    table_with_seed(seed, lapis)
  }

  /// A table of 15 shelves drawn from `seed`, with an iron sword in its
  /// item slot and `lapis` Lapis Lazuli in its Lapis slot (R334).
  fn table_with_seed(
    seed: u64,
    lapis: u8,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let c = Content::get();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(0) = Some(ItemStack::of(sword, 1, c));
    *inv.slot_mut(1) = Some(ItemStack::of(ItemKind::LapisLazuli, lapis, c));
    let mut e = BlockEntities::new();
    let mut menu = Menu::enchanting(15, seed);
    let mut rng = Rng::new(0);
    let placements = [(0, SlotRef::EnchantItem), (1, SlotRef::EnchantLapis)];
    for (from, to) in placements {
      let pick = ClickAction::Primary(SlotRef::Player(from));
      menu.click(pick, &mut inv, &mut e, c, &mut rng);
      menu.click(ClickAction::Primary(to), &mut inv, &mut e, c, &mut rng);
    }
    (menu, inv, e)
  }

  #[test]
  fn r333_buying_offer_two_with_too_few_levels_changes_nothing() {
    // [L3086] the player must have 2 levels and the offered level.
    let c = Content::get();
    let (mut menu, mut inv, mut e) = enchanting_table(2, 2);
    let before = menu.clone();
    let mut experience = Experience {
      level: 1,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      2,
    );
    assert!(!bought, "one level is short of the requirement");
    assert_eq!(menu, before, "the table is unchanged");
    assert_eq!(experience.level, 1, "no level is spent");
    let lapis = menu.stack(SlotRef::EnchantLapis, &inv, &e, c);
    assert_eq!(lapis.map(|s| s.count), Some(2), "no lapis is spent");
  }

  #[test]
  fn r333_buying_with_enough_levels_spends_n_levels_and_lapis() {
    // [L3086] N levels and N lapis are spent; [L3091] the item takes the
    // offer's enchantments.
    let c = Content::get();
    let (mut menu, mut inv, mut e) = enchanting_table(2, 2);
    let plan = menu.enchant_offer(2).expect("offer 2 is shown");
    let mut experience = Experience {
      level: 30,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      2,
    );
    assert!(bought);
    assert_eq!(experience.level, 28, "2 levels are spent");
    let lapis = menu.stack(SlotRef::EnchantLapis, &inv, &e, c);
    assert_eq!(lapis, None, "2 lapis are spent");
    let held = menu.stack(SlotRef::EnchantItem, &inv, &e, c);
    let held = held.expect("the item stays in its slot");
    assert_eq!(held.enchants, plan.enchantments().to_vec());
  }

  #[test]
  fn r333_buying_at_exactly_the_offered_level_is_allowed() {
    // [L3086] the offered level is the requirement, and it is met at once.
    let c = Content::get();
    let (mut menu, mut inv, mut e) = enchanting_table(2, 2);
    let plan = menu.enchant_offer(2).expect("offer 2 is shown");
    let needed = plan.offered_level();
    let mut experience = Experience {
      level: needed,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      2,
    );
    assert!(bought, "the offered level {needed} meets the requirement");
    assert_eq!(experience.level, needed - 2);
  }

  #[test]
  fn r333_buying_without_enough_lapis_changes_nothing() {
    // [L3086] offer 2 needs 2 lapis; the player has the levels.
    let (mut menu, mut inv, mut e) = enchanting_table(2, 1);
    let mut experience = Experience {
      level: 30,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let c = Content::get();
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      2,
    );
    assert!(!bought, "1 lapis is short of 2");
    assert_eq!(experience.level, 30, "no level is spent");
  }

  #[test]
  fn r333_buying_on_another_menu_is_refused() {
    let c = Content::get();
    let mut menu = Menu::stonecutter();
    let mut inv = PlayerInventory::new();
    let mut e = BlockEntities::new();
    let mut experience = Experience {
      level: 30,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      1,
    );
    assert!(!bought);
    assert_eq!(experience.level, 30);
  }

  /// A frame of an Enchanting Table on a 320 by 240 canvas, out of a
  /// world (R334).
  fn table_frame(
    menu: &Menu,
    inv: &PlayerInventory,
    e: &BlockEntities,
  ) -> UiFrame {
    let c = Content::get();
    let layout = ScreenLayout::new((320, 240), (0, 0), true, 0.0);
    layout.container(menu, inv, e, c)
  }

  /// The centre of the button at draw position `index` of `frame`.
  fn button_centre(frame: &UiFrame, index: usize) -> (i32, i32) {
    let found = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, .. } => Some(*rect),
        _ => None,
      })
      .nth(index);
    let rect = found.expect("the frame has a button at that index");
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
  }

  #[test]
  fn r334_a_click_on_an_offer_button_buys_that_offer() {
    // [L5525] the three buttons are offers 1 to 3, from the top.
    let (menu, inv, e) = enchanting_table(2, 2);
    let frame = table_frame(&menu, &inv, &e);
    for index in 0..3 {
      let spot = button_centre(&frame, index);
      let offer = u8::try_from(index + 1).expect("an offer fits a u8");
      let action = choose_click(&menu, &frame, spot, Content::get());
      assert_eq!(action, Some(ClickAction::Enchant { offer }));
    }
  }

  #[test]
  fn r334_a_disabled_offer_button_is_no_choice() {
    // With no item in the table every offer is blank, so its button is
    // drawn disabled and a click on it chooses nothing (L3078).
    let menu = Menu::enchanting(15, 1);
    let inv = PlayerInventory::new();
    let e = BlockEntities::new();
    let frame = table_frame(&menu, &inv, &e);
    let spot = button_centre(&frame, 0);
    assert_eq!(choose_click(&menu, &frame, spot, Content::get()), None);
  }

  #[test]
  fn r334_the_same_seed_gives_the_same_offers_before_a_purchase() {
    // [L3079] the offers stay the same until the player enchants.
    let (first, _, _) = table_with_seed(41, 3);
    let (second, _, _) = table_with_seed(41, 3);
    for slot in 1..=3_u8 {
      let offer = first.enchant_offer(slot);
      assert!(offer.is_some(), "offer {slot} shows");
      assert_eq!(offer, second.enchant_offer(slot));
    }
    assert_eq!(first.enchant_seed(), second.enchant_seed());
  }

  #[test]
  fn r334_a_purchase_moves_the_seed_the_next_offers_come_from() {
    // [L3079] the seed changes when the player enchants.
    let c = Content::get();
    let (mut menu, mut inv, mut e) = enchanting_table(2, 2);
    let before = menu.enchant_seed();
    let mut experience = Experience {
      level: 100,
      progress: 0.0,
      total: 0,
    };
    let mut rng = Rng::new(0);
    let bought = buy_enchant(
      &mut menu,
      &mut experience,
      &mut inv,
      &mut e,
      c,
      &mut rng,
      2,
    );
    assert!(bought, "offer 2 is bought with 2 Lapis and 2 levels");
    assert_ne!(menu.enchant_seed(), before, "the purchase moves the seed");
  }
}
