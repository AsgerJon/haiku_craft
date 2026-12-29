//! The slot click rules of `Menu::click` (Spec 12.4 (L5516)).
//!
//! Function-only file serving `Menu` (architecture section 2, R34).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemId, ItemKind, PotionForm};
use haiku_core::Rng;

use crate::player_inventory::armor_slot;
use crate::brewing_stand::BOTTLE_SLOTS;
use crate::{
  BlockEntities, ClickAction, ClickResult, CraftMatch, ItemStack, Menu,
  MenuKind, PlayerInventory, SlotRef, WingLoom, grind_xp,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hotbar keys reach slots 0 to 8 (Spec 12.4 (L5516)).
const HOTBAR_KEYS: u8 = 9;

/// Chance that one take from an anvil wears the anvil (Spec 7.7.3,
/// L3059; R401).
const ANVIL_WEAR_CHANCE: f64 = 0.12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Applies `a` to `menu`; see `Menu::click`.
pub(crate) fn click(
  menu: &mut Menu,
  a: ClickAction,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  rng: &mut Rng,
) -> ClickResult {
  let mut out = ClickResult {
    dropped: Vec::new(),
    thrown: None,
    xp: 0,
    crafted: None,
    levels: 0,
    anvil_wear: false,
    woven: 0,
  };
  let output_before = menu.output_count(e);
  match a {
    ClickAction::Primary(s) => {
      menu.check(s);
      primary(menu, s, inv, e, c, &mut out);
    }
    ClickAction::Secondary(s) => {
      menu.check(s);
      secondary(menu, s, inv, e, c, &mut out);
    }
    ClickAction::QuickMove(s) => {
      menu.check(s);
      quick_move(menu, s, inv, e, c, &mut out);
    }
    ClickAction::HotbarSwap { slot, hotbar } => {
      menu.check(slot);
      assert!(hotbar < HOTBAR_KEYS, "hotbar key {hotbar} is not 0 to 8");
      swap_with(menu, slot, usize::from(hotbar), inv, e, c, &mut out);
    }
    ClickAction::OffhandSwap(s) => {
      menu.check(s);
      swap_with(menu, s, PlayerInventory::OFFHAND, inv, e, c, &mut out);
    }
    ClickAction::Drop { slot, whole } => {
      menu.check(slot);
      drop_from(menu, slot, whole, inv, e, c, &mut out);
    }
    ClickAction::Gather(s) => {
      menu.check(s);
      gather(menu, s, inv, e, c);
    }
    ClickAction::SpreadEven(slots) => spread(menu, &slots, false, inv, e, c),
    ClickAction::SpreadOne(slots) => spread(menu, &slots, true, inv, e, c),
    ClickAction::DropCursor { whole } => {
      drop_cursor(menu, whole, c, &mut out);
    }
    ClickAction::Choose { index } => choose(menu, index, c),
    ClickAction::Enchant { offer } => enchant(menu, offer, inv, e, c),
    ClickAction::Trade { index } => {
      trade(menu, index, inv, c, rng, &mut out);
    }
    ClickAction::CreativeTake { item, whole } => {
      creative_take(menu, item, whole, c);
    }
    ClickAction::CreativeStow { item } => {
      creative_stow(menu, item, inv, e, c);
    }
  }
  menu.refresh(c);
  if menu.output_count(e) < output_before {
    out.xp = menu.furnace_mut(e).take_xp(rng);
  }
  if menu.kind == MenuKind::Grindstone {
    out.xp = grind_xp(out.xp, rng);
  }
  if out.levels > 0 && rng.chance(ANVIL_WEAR_CHANCE) {
    out.anvil_wear = true;
  }
  out
}

/// Left click: pick up, put down, merge into, or swap with the slot;
/// on a take-only output, take as many as the cursor holds.
fn primary(
  menu: &mut Menu,
  s: SlotRef,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if s == SlotRef::GridResult {
    craft_to_cursor(menu, inv, c, out);
    return;
  }
  if s == SlotRef::AnvilResult {
    anvil_to_cursor(menu, c, out);
    return;
  }
  if s == SlotRef::SmithResult {
    smith_to_cursor(menu, c);
    return;
  }
  if s == SlotRef::GrindResult {
    grind_to_cursor(menu, c, out);
    return;
  }
  if s == SlotRef::CartResult {
    cart_to_cursor(menu, c);
    return;
  }
  if s == SlotRef::StonecutterOutput {
    stonecut_to_cursor(menu, inv, e, c, out);
    return;
  }
  if s == SlotRef::WeaveResult {
    weave_to_cursor(menu, c, out);
    return;
  }
  match (menu.cursor.clone(), menu.read(s, inv, e, c)) {
    (None, None) => {}
    (None, Some(st)) => {
      menu.write(s, inv, e, None);
      menu.cursor = Some(st);
    }
    (Some(cur), None) => {
      if menu.accepts(s, &cur, c) {
        let n = cur.count.min(menu.limit(s, &cur, c));
        put(menu, s, n, inv, e, c);
      }
    }
    (Some(cur), Some(st)) if cur.stacks_with(&st) => {
      if menu.accepts(s, &cur, c) {
        let room = menu.limit(s, &cur, c).saturating_sub(st.count);
        let n = cur.count.min(room);
        if n > 0 {
          put(menu, s, n, inv, e, c);
        }
      } else {
        pull_to_cursor(menu, s, st, inv, e, c);
      }
    }
    (Some(cur), Some(st)) => swap_cursor(menu, s, cur, st, inv, e, c),
  }
}

/// Whether `s` shows the result of an anvil, a smithing table, a
/// grindstone, a cartography table (R572) or a Loom (R652). Such a result is
/// computed from the inputs and holds nothing, so `Menu::write` refuses it.
/// Only the primary click and shift-click take it (R401, R403). APPROX: the
/// right click, the number keys, the off-hand key and the drop key do
/// nothing on it. L5516 lists these gestures for container screens as a
/// whole and does not say what they do on a result with a price or several
/// inputs.
fn is_station_result(s: SlotRef) -> bool {
  matches!(
    s,
    SlotRef::AnvilResult
      | SlotRef::SmithResult
      | SlotRef::GrindResult
      | SlotRef::CartResult
      | SlotRef::WeaveResult
  )
}

/// Right click: pick up half (rounded up) or put down one. The
/// stonecutter output is taken by the primary click and by shift-click
/// only (Spec 7.3), so a right click on it does nothing, and so it is with
/// the station results (`is_station_result`).
fn secondary(
  menu: &mut Menu,
  s: SlotRef,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if s == SlotRef::GridResult {
    craft_to_cursor(menu, inv, c, out);
    return;
  }
  if s == SlotRef::StonecutterOutput || is_station_result(s) {
    return;
  }
  match (menu.cursor.clone(), menu.read(s, inv, e, c)) {
    (None, None) => {}
    (None, Some(st)) => {
      let half = take(menu, s, st.count.div_ceil(2), inv, e, c);
      menu.cursor = Some(half);
    }
    (Some(cur), None) => {
      if menu.accepts(s, &cur, c) {
        put(menu, s, 1, inv, e, c);
      }
    }
    (Some(cur), Some(st)) if cur.stacks_with(&st) => {
      if menu.accepts(s, &cur, c) {
        if st.count < menu.limit(s, &cur, c) {
          put(menu, s, 1, inv, e, c);
        }
      } else {
        pull_to_cursor(menu, s, st, inv, e, c);
      }
    }
    (Some(cur), Some(st)) => swap_cursor(menu, s, cur, st, inv, e, c),
  }
}

/// Shift-click: moves the stack to the other side (see the README).
fn quick_move(
  menu: &mut Menu,
  s: SlotRef,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if s == SlotRef::GridResult {
    craft_all(menu, inv, e, c, out);
    return;
  }
  if s == SlotRef::StonecutterOutput {
    stonecut_quick(menu, inv, e, c, out);
    return;
  }
  if s == SlotRef::AnvilResult {
    anvil_quick(menu, inv, c, out);
    return;
  }
  if s == SlotRef::SmithResult {
    smith_quick(menu, inv, c);
    return;
  }
  if s == SlotRef::GrindResult {
    grind_quick(menu, inv, c, out);
    return;
  }
  if s == SlotRef::CartResult {
    cart_quick(menu, inv, c);
    return;
  }
  if s == SlotRef::WeaveResult {
    weave_all(menu, inv, c, out);
    return;
  }
  let Some(st) = menu.read(s, inv, e, c) else {
    return;
  };
  for stage in quick_targets(menu, s, &st, inv, c) {
    let left = move_into(menu, st.clone(), &stage, inv, e, c);
    if left != Some(st.clone()) {
      menu.write(s, inv, e, left);
      return;
    }
  }
}

/// Swaps slot `s` with player slot `pi` (a hotbar key or the
/// off-hand key). An output moves into `pi` only when `pi` is empty, and a
/// station result does not move (`is_station_result`).
fn swap_with(
  menu: &mut Menu,
  s: SlotRef,
  pi: usize,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if s == SlotRef::Player(pi) || is_station_result(s) {
    return;
  }
  let held = inv.slot(pi).cloned();
  match s {
    SlotRef::GridResult => {
      if let (None, Some(m)) = (held, menu.result()) {
        *inv.slot_mut(pi) = Some(m.result.clone());
        finish_craft(menu, &m, inv, c, out);
      }
    }
    SlotRef::FurnaceOutput | SlotRef::LoomWings => {
      if let (None, Some(st)) = (held, menu.read(s, inv, e, c)) {
        menu.write(s, inv, e, None);
        *inv.slot_mut(pi) = Some(st);
      }
    }
    SlotRef::StonecutterOutput => {
      if let (None, Some(result)) = (held, menu.read(s, inv, e, c)) {
        *inv.slot_mut(pi) = Some(result);
        stonecut_use(menu, inv, e, c);
      }
    }
    _ => {
      if let Some(h) = &held {
        if !menu.accepts(s, h, c) || h.count > menu.limit(s, h, c) {
          return;
        }
      }
      let src = menu.read(s, inv, e, c);
      menu.write(s, inv, e, held);
      *inv.slot_mut(pi) = src;
    }
  }
}

/// The drop key over a slot with an empty cursor throws out one item, or
/// the whole stack. Over the crafting output it crafts once and throws out
/// the result. Over a station result it does nothing (`is_station_result`),
/// and nothing throws out the Super Ender Pearl (R693).
fn drop_from(
  menu: &mut Menu,
  s: SlotRef,
  whole: bool,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if menu.cursor.is_some() || is_station_result(s) {
    return;
  }
  if s == SlotRef::GridResult {
    if let Some(m) = menu.result() {
      out.thrown = Some(m.result.clone());
      finish_craft(menu, &m, inv, c, out);
    }
    return;
  }
  if s == SlotRef::StonecutterOutput {
    if let Some(result) = menu.read(s, inv, e, c) {
      out.thrown = Some(result);
      stonecut_use(menu, inv, e, c);
    }
    return;
  }
  let Some(st) = menu.read(s, inv, e, c) else {
    return;
  };
  if st.is_super_pearl(c) {
    return;
  }
  let n = if whole { st.count } else { 1 };
  out.thrown = Some(take(menu, s, n, inv, e, c));
}

/// Double-click on an empty slot: fills the cursor from matching
/// stacks in screen order, partial stacks first (outputs excluded).
fn gather(
  menu: &mut Menu,
  s: SlotRef,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  let Some(mut cur) = menu.cursor.clone() else {
    return;
  };
  if menu.read(s, inv, e, c).is_some() {
    return;
  }
  let max = cur.max_stack(c);
  let slots = menu.slots();
  for full_stacks in [false, true] {
    for &d in &slots {
      if cur.count >= max {
        break;
      }
      if menu.is_output(d) {
        continue;
      }
      let Some(st) = menu.read(d, inv, e, c) else {
        continue;
      };
      if !st.stacks_with(&cur) || (!full_stacks && st.count >= max) {
        continue;
      }
      let n = st.count.min(max - cur.count);
      take(menu, d, n, inv, e, c);
      cur.count += n;
    }
  }
  menu.cursor = Some(cur);
}

/// A drag: gives the slots what `spread_plan` says and leaves the rest
/// on the cursor.
fn spread(
  menu: &mut Menu,
  slots: &[SlotRef],
  one: bool,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  let (placed, rest) = spread_plan(menu, slots, one, inv, e, c);
  for (s, stack) in placed {
    menu.write(s, inv, e, Some(stack));
  }
  menu.cursor = rest;
}

/// What a drag over `slots` gives: each slot that takes part with the
/// stack it then holds, and what stays on the cursor. Nothing is moved,
/// so the window can show it while the button is held (R551).
///
/// The cursor is spread evenly (left button) or one per slot (`one`,
/// right button) over the slots that can take it, at most one slot per
/// cursor item.
pub(crate) fn spread_plan(
  menu: &Menu,
  slots: &[SlotRef],
  one: bool,
  inv: &PlayerInventory,
  e: &BlockEntities,
  c: &Content,
) -> (Vec<(SlotRef, ItemStack)>, Option<ItemStack>) {
  for &s in slots {
    menu.check(s);
  }
  let mut plan = Vec::new();
  let Some(cur) = menu.cursor.clone() else {
    return (plan, None);
  };
  let mut eligible: Vec<SlotRef> = Vec::new();
  for &s in slots {
    if eligible.contains(&s) || !menu.accepts(s, &cur, c) {
      continue;
    }
    let fits = match menu.read(s, inv, e, c) {
      None => true,
      Some(st) => st.stacks_with(&cur) && st.count < menu.limit(s, &cur, c),
    };
    if fits {
      eligible.push(s);
    }
  }
  eligible.truncate(usize::from(cur.count));
  if eligible.is_empty() {
    return (plan, Some(cur));
  }
  let share = if one {
    1
  } else {
    cur.count / u8::try_from(eligible.len()).expect("at most 64 slots")
  };
  let mut left = cur.count;
  for s in eligible {
    let have = menu.read(s, inv, e, c);
    let base = have.as_ref().map_or(0, |st| st.count);
    let add = share.min(menu.limit(s, &cur, c) - base).min(left);
    if add == 0 {
      continue;
    }
    let placed = match have {
      None => ItemStack { count: add, ..cur.clone() },
      Some(st) => ItemStack {
        count: st.count + add,
        ..st
      },
    };
    plan.push((s, placed));
    left -= add;
  }
  let rest = (left > 0).then_some(ItemStack { count: left, ..cur });
  (plan, rest)
}

/// What a held press on the one slot `s` gives when it is let go, which
/// is a plain click and not a drag (R174; R564). Over a stack that does
/// not merge with the cursor the click swaps the two, under the rule of
/// `swap_cursor`. Otherwise the click puts down what a drag over that one
/// slot puts down, so the plan is `spread_plan`'s. A take from an output
/// slot is not shown: the plan is then empty and the cursor keeps its
/// stack, though the click takes.
pub(crate) fn press_plan(
  menu: &Menu,
  s: SlotRef,
  one: bool,
  inv: &PlayerInventory,
  e: &BlockEntities,
  c: &Content,
) -> (Vec<(SlotRef, ItemStack)>, Option<ItemStack>) {
  menu.check(s);
  let held = menu.cursor.clone();
  if let (Some(cur), Some(st)) = (held, menu.read(s, inv, e, c)) {
    let swaps = !cur.stacks_with(&st)
      && menu.accepts(s, &cur, c)
      && cur.count <= menu.limit(s, &cur, c);
    if swaps {
      return (vec![(s, cur)], Some(st));
    }
  }
  spread_plan(menu, &[s], one, inv, e, c)
}

/// A click outside the window: throws out one item or the whole cursor. The
/// Super Ender Pearl stays on it (R693).
fn drop_cursor(
  menu: &mut Menu,
  whole: bool,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(mut cur) = menu.cursor.clone() else {
    return;
  };
  if cur.is_super_pearl(c) {
    return;
  }
  if whole || cur.count == 1 {
    menu.cursor = None;
    out.thrown = Some(cur);
  } else {
    out.thrown = Some(cur.split(1));
    menu.cursor = Some(cur);
  }
}

/// Crafts once onto the cursor when the cursor is empty or can hold
/// the whole result.
fn craft_to_cursor(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(m) = menu.result() else {
    return;
  };
  let merged = match menu.cursor.clone() {
    None => m.result.clone(),
    Some(cur) => {
      let total = u16::from(cur.count) + u16::from(m.result.count);
      if !cur.stacks_with(&m.result) || total > u16::from(cur.max_stack(c)) {
        return;
      }
      ItemStack {
        count: cur.count + m.result.count,
        ..cur
      }
    }
  };
  menu.cursor = Some(merged);
  finish_craft(menu, &m, inv, c, out);
}

/// Shift-click on the crafting output: crafts the same recipe again
/// and again while the whole result fits in the player slots.
fn craft_all(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(first) = menu.result() else {
    return;
  };
  let dests = to_player(true);
  while let Some(m) = menu.result() {
    if m.recipe != first.recipe {
      break;
    }
    if room_for(menu, &m.result, &dests, inv, e, c)
      < u32::from(m.result.count)
    {
      break;
    }
    let left = move_into(menu, m.result.clone(), &dests, inv, e, c);
    assert!(left.is_none(), "the room check found space for the result");
    finish_craft(menu, &m, inv, c, out);
  }
}

/// Consumes the grid for one craft of `m` and hands remainders that
/// found no cell to the player, dropping any that do not fit.
fn finish_craft(
  menu: &mut Menu,
  m: &CraftMatch,
  inv: &mut PlayerInventory,
  c: &Content,
  out: &mut ClickResult,
) {
  for rest in menu.grid_mut().consume(m, c) {
    if let Some(left) = inv.insert(rest, c) {
      out.dropped.push(left);
    }
  }
  out.crafted = Some(m.recipe);
  menu.refresh(c);
}

/// Chooses option `index` of the stonecutter input, or of the patterns of a
/// Loom (R652). An index past the input's options, or no input, does
/// nothing; so does any other menu.
fn choose(menu: &mut Menu, index: usize, c: &Content) {
  if menu.kind == MenuKind::Loom {
    menu.weave_mut().pick(index, c);
    return;
  }
  if menu.kind != MenuKind::Stonecutter {
    return;
  }
  let state = menu.stonecut_mut();
  let Some(input) = state.input() else {
    return;
  };
  if index < c.stonecutting_options(input.item).len() {
    state.set_choice(index);
  }
}

/// Buys offer `offer` of the enchanting table (Spec 7.9.3). `offer`
/// Lapis Lazuli are spent, and the item slot takes the offer's
/// enchantments. A Book becomes an Enchanted Book. The levels are paid
/// by the game, before this click (`buy_enchant`). Nothing happens on
/// another menu, for an offer that is blank or out of range, without
/// `offer` Lapis, or with no item in the slot.
/// Buys offer `index` of the trading screen (Spec 7.11.5). The trade
/// takes the payment from `inv` and gives the result, and the experience
/// orbs it earns go to the caller as `out.xp`. A refused trade, and a
/// menu that is not the trading screen, change nothing.
fn trade(
  menu: &mut Menu,
  index: usize,
  inv: &mut PlayerInventory,
  c: &Content,
  rng: &mut Rng,
  out: &mut ClickResult,
) {
  if menu.kind != MenuKind::Trading {
    return;
  }
  let Some(visit) = menu.trade_mut() else {
    return;
  };
  if let Ok(done) = visit.buy(index, inv, c, rng) {
    out.xp = done.orbs;
  }
}

fn enchant(
  menu: &mut Menu,
  offer: u8,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  if menu.kind != MenuKind::EnchantingTable {
    return;
  }
  let Some(plan) = menu.enchant_offer(offer) else {
    return;
  };
  let lapis = menu.read(SlotRef::EnchantLapis, inv, e, c);
  let item = menu.read(SlotRef::EnchantItem, inv, e, c);
  let (Some(lapis), Some(item)) = (lapis, item) else {
    return;
  };
  if lapis.count < plan.slot() {
    return;
  }
  let base = if item.def(c).kind == ItemKind::Book {
    ItemStack::of(ItemKind::EnchantedBook, 1, c)
  } else {
    item
  };
  let enchanted = base.with_enchants(plan.enchantments().to_vec(), c);
  take(menu, SlotRef::EnchantLapis, plan.slot(), inv, e, c);
  menu.write(SlotRef::EnchantItem, inv, e, Some(enchanted));
  menu.enchant_mut().advance_seed();
}

/// Primary click on the anvil result: takes the result onto an empty
/// cursor, consumes the left item and the right units the plan used, and
/// records the levels the take costs (Spec 7.7.3; R401). Nothing happens
/// while the cursor holds an item or when no result is offered.
fn anvil_to_cursor(menu: &mut Menu, c: &Content, out: &mut ClickResult) {
  if menu.cursor.is_some() {
    return;
  }
  let Some(plan) = menu.anvil_plan(c) else {
    return;
  };
  let Some(result) = plan.result().cloned() else {
    return;
  };
  menu.cursor = Some(result);
  out.levels = plan.cost();
  menu.anvil_mut().consume(&plan);
}

/// Shift-click on the anvil result: moves the result into the player
/// slots when it fits, then consumes the inputs as `anvil_to_cursor`
/// does (Spec 7.7.3; R401). Nothing happens when it does not fit.
fn anvil_quick(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(plan) = menu.anvil_plan(c) else {
    return;
  };
  let Some(result) = plan.result().cloned() else {
    return;
  };
  if inv.insert(result, c).is_some() {
    return;
  }
  out.levels = plan.cost();
  menu.anvil_mut().consume(&plan);
}

/// Primary click on the grindstone result: takes the item onto an empty
/// cursor and consumes both inputs. The experience base of the plan is
/// recorded for the take (Spec 7.8, L3066; R403). Nothing happens while
/// the cursor holds an item or when no result is offered.
fn grind_to_cursor(menu: &mut Menu, c: &Content, out: &mut ClickResult) {
  if menu.cursor.is_some() {
    return;
  }
  let Some(plan) = menu.grind_plan(c) else {
    return;
  };
  menu.cursor = Some(plan.result().clone());
  out.xp = plan.xp_base();
  menu.pair_mut().take_all();
}

/// Shift-click on the grindstone result: moves the item into the player
/// slots when it fits, then consumes both inputs as `grind_to_cursor`
/// does (Spec 7.8; R403). Nothing happens when it does not fit.
fn grind_quick(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(plan) = menu.grind_plan(c) else {
    return;
  };
  if inv.insert(plan.result().clone(), c).is_some() {
    return;
  }
  out.xp = plan.xp_base();
  menu.pair_mut().take_all();
}

/// Primary click on the cartography result: takes the copy onto an empty
/// cursor and consumes the filled map and the blank maps the copy used
/// (Spec L2867; R403). Nothing happens while the cursor holds an item or
/// when no copy is offered.
fn cart_to_cursor(menu: &mut Menu, c: &Content) {
  if menu.cursor.is_some() {
    return;
  }
  let Some(plan) = menu.cart_plan(c) else {
    return;
  };
  menu.cursor = Some(plan.result().clone());
  menu.pair_mut().consume(1, plan.blanks());
}

/// Shift-click on the cartography result: moves the copy into the player
/// slots when it fits, then consumes the inputs as `cart_to_cursor` does
/// (Spec L2867; R403). Nothing happens when it does not fit whole: the
/// copy is several maps, so it is tried on a copy of the slots first
/// (R572).
fn cart_quick(menu: &mut Menu, inv: &mut PlayerInventory, c: &Content) {
  let Some(plan) = menu.cart_plan(c) else {
    return;
  };
  let mut after = inv.clone();
  if after.insert(plan.result().clone(), c).is_some() {
    return;
  }
  *inv = after;
  menu.pair_mut().consume(1, plan.blanks());
}

/// Primary click on the smithing result: takes the upgrade onto an empty
/// cursor and consumes its three inputs (Spec 7.5; R401). Nothing happens
/// while the cursor holds an item or when no upgrade is offered.
fn smith_to_cursor(menu: &mut Menu, c: &Content) {
  if menu.cursor.is_some() {
    return;
  }
  let Some(result) = menu.smith_result(c) else {
    return;
  };
  menu.cursor = Some(result);
  menu.smith_mut().consume();
}

/// Shift-click on the smithing result: moves the upgrade into the player
/// slots when it fits, then consumes the inputs (Spec 7.5; R401).
fn smith_quick(menu: &mut Menu, inv: &mut PlayerInventory, c: &Content) {
  let Some(result) = menu.smith_result(c) else {
    return;
  };
  if inv.insert(result, c).is_none() {
    menu.smith_mut().consume();
  }
}

/// Primary click on the result of the Loom: one banner with its new layer
/// comes onto the cursor while that is empty or holds the same with room for
/// one more, and one banner and one dye are used (R652).
fn weave_to_cursor(menu: &mut Menu, c: &Content, out: &mut ClickResult) {
  let made = menu.weave().and_then(|state| state.result(c));
  let Some(made) = made else {
    return;
  };
  let held = match menu.cursor.clone() {
    None => made,
    Some(cur) if cur.stacks_with(&made) && cur.count < cur.max_stack(c) => {
      ItemStack {
        count: cur.count + made.count,
        ..cur
      }
    }
    Some(_) => return,
  };
  menu.cursor = Some(held);
  menu.weave_mut().consume();
  out.woven = 1;
}

/// Shift-click on the result of the Loom: weaves again and again while a
/// banner and a dye are left and what comes out fits in the player slots
/// (R652).
fn weave_all(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  c: &Content,
  out: &mut ClickResult,
) {
  let state = menu.weave_mut();
  while let Some(made) = state.result(c) {
    if inv.insert(made, c).is_some() {
      break;
    }
    state.consume();
    out.woven += 1;
  }
}

/// Primary click on the stonecutter output: one use gives its result
/// onto the cursor while the cursor is empty or holds the same stack,
/// up to the stack size. The rest goes to the player slots, and what
/// does not fit there goes to `ClickResult.dropped`. A cursor holding
/// another item takes nothing.
fn stonecut_to_cursor(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(result) = menu.read(SlotRef::StonecutterOutput, inv, e, c) else {
    return;
  };
  let room = match menu.cursor.clone() {
    None => result.max_stack(c),
    Some(cur) if cur.stacks_with(&result) => {
      cur.max_stack(c) - cur.count
    }
    Some(_) => return,
  };
  let onto = result.count.min(room);
  if onto > 0 {
    menu.cursor = Some(match menu.cursor.clone() {
      None => ItemStack {
        count: onto,
        ..result.clone()
      },
      Some(cur) => ItemStack {
        count: cur.count + onto,
        ..cur
      },
    });
  }
  let rest = ItemStack {
    count: result.count - onto,
    ..result
  };
  if rest.count > 0 {
    if let Some(left) = move_into(menu, rest, &to_player(true), inv, e, c) {
      out.dropped.push(left);
    }
  }
  stonecut_use(menu, inv, e, c);
}

/// Shift-click on the stonecutter output: one use, its result moved
/// into the player slots. What does not fit goes to
/// `ClickResult.dropped`.
fn stonecut_quick(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  let Some(result) = menu.read(SlotRef::StonecutterOutput, inv, e, c) else {
    return;
  };
  if let Some(left) = move_into(menu, result, &to_player(true), inv, e, c) {
    out.dropped.push(left);
  }
  stonecut_use(menu, inv, e, c);
}

/// One use of the stonecutter: one input item is consumed. The choice
/// clears itself when the input runs out (Spec 7.3, L2874).
fn stonecut_use(
  menu: &mut Menu,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  take(menu, SlotRef::StonecutterInput, 1, inv, e, c);
}

/// A take from the catalogue of the Item Selection screen (Spec 12.4.2,
/// L5550; R561): the cursor then holds a full stack of `item`, or one
/// item when `whole` is false, in place of what it held (APPROX: the
/// spec does not say what a click does to a stack already carried, nor
/// what a right click takes). A cursor with the Super Ender Pearl takes
/// nothing, since the pearl would be gone (R693). Any other menu is left
/// alone.
///
/// # Panics
///
/// When `item` is not registered.
fn creative_take(menu: &mut Menu, item: ItemId, whole: bool, c: &Content) {
  let keeps = menu.cursor.as_ref().is_some_and(|s| s.is_super_pearl(c));
  if menu.kind != MenuKind::Creative || keeps {
    return;
  }
  let count = if whole { c.items.def(item).max_stack } else { 1 };
  menu.cursor = Some(ItemStack::new(item, count, c));
}

/// A shift-click on the catalogue of the Item Selection screen (L5550;
/// R561): a full stack of `item` goes into the hotbar. It merges into
/// matching hotbar stacks and then fills the first empty hotbar slot
/// from the left, as every quick move does (`move_into`). What finds no
/// room is let go, as the catalogue never runs out (APPROX: the spec
/// names the hotbar and no slot). Any other menu is left alone.
///
/// # Panics
///
/// When `item` is not registered.
fn creative_stow(
  menu: &mut Menu,
  item: ItemId,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  if menu.kind != MenuKind::Creative {
    return;
  }
  let stack = ItemStack::new(item, c.items.def(item).max_stack, c);
  // What finds no room is not kept: the catalogue never runs out.
  move_into(menu, stack, &hotbar(), inv, e, c);
}

/// Moves `n` items from the cursor into slot `s`, which is empty or
/// holds a matching stack with room.
fn put(
  menu: &mut Menu,
  s: SlotRef,
  n: u8,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  let cur = menu
    .cursor
    .clone()
    .expect("put moves items off a filled cursor");
  let placed = match menu.read(s, inv, e, c) {
    None => ItemStack { count: n, ..cur.clone() },
    Some(st) => ItemStack {
      count: st.count + n,
      ..st
    },
  };
  menu.write(s, inv, e, Some(placed));
  menu.cursor = (cur.count > n).then_some(ItemStack {
    count: cur.count - n,
    ..cur
  });
}

/// Removes `n` items from slot `s` and returns them.
fn take(
  menu: &mut Menu,
  s: SlotRef,
  n: u8,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) -> ItemStack {
  let mut st = menu.read(s, inv, e, c).expect("take reads a filled slot");
  if n == st.count {
    menu.write(s, inv, e, None);
    return st;
  }
  let part = st.split(n);
  menu.write(s, inv, e, Some(st));
  part
}

/// Takes as many of output `st` onto the matching cursor as fit.
fn pull_to_cursor(
  menu: &mut Menu,
  s: SlotRef,
  st: ItemStack,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  let cur = menu
    .cursor
    .clone()
    .expect("pull_to_cursor needs a cursor stack");
  let n = st.count.min(cur.max_stack(c) - cur.count);
  if n == 0 {
    return;
  }
  take(menu, s, n, inv, e, c);
  menu.cursor = Some(ItemStack {
    count: cur.count + n,
    ..cur
  });
}

/// Swaps the cursor with a different stack when the slot accepts
/// the whole cursor stack.
fn swap_cursor(
  menu: &mut Menu,
  s: SlotRef,
  cur: ItemStack,
  st: ItemStack,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  if menu.accepts(s, &cur, c) && cur.count <= menu.limit(s, &cur, c) {
    menu.write(s, inv, e, Some(cur));
    menu.cursor = Some(st);
  }
}

/// Merges `stack` into matching stacks of `dests`, then fills empty
/// ones, in order; returns what is left.
fn move_into(
  menu: &mut Menu,
  stack: ItemStack,
  dests: &[SlotRef],
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) -> Option<ItemStack> {
  let mut rest = stack;
  for &d in dests {
    if !menu.accepts(d, &rest, c) {
      continue;
    }
    let Some(t) = menu.read(d, inv, e, c) else {
      continue;
    };
    if !t.stacks_with(&rest) {
      continue;
    }
    let n = menu
      .limit(d, &rest, c)
      .saturating_sub(t.count)
      .min(rest.count);
    if n == 0 {
      continue;
    }
    let merged = ItemStack {
      count: t.count + n,
      ..t
    };
    menu.write(d, inv, e, Some(merged));
    rest.count -= n;
    if rest.count == 0 {
      return None;
    }
  }
  for &d in dests {
    if menu.read(d, inv, e, c).is_some() || !menu.accepts(d, &rest, c) {
      continue;
    }
    let n = menu.limit(d, &rest, c).min(rest.count);
    menu.write(d, inv, e, Some(ItemStack { count: n, ..rest.clone() }));
    rest.count -= n;
    if rest.count == 0 {
      return None;
    }
  }
  Some(rest)
}

/// How many of `stack` the slots `dests` can still take.
fn room_for(
  menu: &Menu,
  stack: &ItemStack,
  dests: &[SlotRef],
  inv: &PlayerInventory,
  e: &BlockEntities,
  c: &Content,
) -> u32 {
  dests
    .iter()
    .map(|&d| {
      if !menu.accepts(d, stack, c) {
        return 0;
      }
      let limit = u32::from(menu.limit(d, stack, c));
      match menu.read(d, inv, e, c) {
        None => limit,
        Some(t) if t.stacks_with(stack) => {
          limit.saturating_sub(u32::from(t.count))
        }
        Some(_) => 0,
      }
    })
    .sum()
}

/// Where a shift-click on `s` holding `st` tries to go: stages tried
/// in order until one takes at least one item.
fn quick_targets(
  menu: &Menu,
  s: SlotRef,
  st: &ItemStack,
  inv: &PlayerInventory,
  c: &Content,
) -> Vec<Vec<SlotRef>> {
  let SlotRef::Player(i) = s else {
    let reverse = matches!(s, SlotRef::Container { .. })
      || matches!(s, SlotRef::FurnaceOutput | SlotRef::LoomWings)
      || matches!(s, SlotRef::BrewBottle(_));
    return vec![to_player(reverse)];
  };
  let storage = PlayerInventory::HOTBAR.start..PlayerInventory::MAIN.end;
  let other_row = if PlayerInventory::MAIN.contains(&i) {
    hotbar()
  } else {
    main()
  };
  match menu.kind {
    // R694: the pearl comes back to where it can be thrown from. Every
    // other thing goes to the main slots first (APPROX, our own).
    MenuKind::Inventory if i == PlayerInventory::PEARL => {
      vec![hotbar(), main()]
    }
    MenuKind::Inventory if !storage.contains(&i) => vec![to_player(false)],
    MenuKind::Inventory => {
      let mut stages = Vec::new();
      // R694: its own slot refuses all but the Super Ender Pearl.
      if st.is_super_pearl(c) {
        stages.push(vec![SlotRef::Player(PlayerInventory::PEARL)]);
      }
      if let Some(piece) = st.def(c).worn_piece() {
        let slot = armor_slot(piece);
        if inv.slot(slot).is_none() {
          stages.push(vec![SlotRef::Player(slot)]);
        }
      }
      // R650: a shield goes to the hand that it is for (L2542), as armour
      // goes to its slot. From a chest it goes to the inventory, as
      // everything does (APPROX).
      let free = inv.slot(PlayerInventory::OFFHAND).is_none();
      if free && st.def(c).kind == ItemKind::Shield {
        stages.push(vec![SlotRef::Player(PlayerInventory::OFFHAND)]);
      }
      stages.push(other_row);
      stages
    }
    MenuKind::Crafting => {
      let grid: Vec<SlotRef> = menu
        .slots()
        .into_iter()
        .filter(|d| matches!(d, SlotRef::Grid(_)))
        .collect();
      vec![grid, other_row]
    }
    MenuKind::Stonecutter => {
      if c.stonecutting_options(st.item).is_empty() {
        vec![other_row]
      } else {
        vec![vec![SlotRef::StonecutterInput]]
      }
    }
    MenuKind::Trading => vec![other_row],
    // R561: the Item Selection screen shows no other side, so a
    // shift-click on its hotbar moves nothing (APPROX: L5550 speaks of
    // the catalogue only).
    MenuKind::Creative => Vec::new(),
    MenuKind::EnchantingTable => {
      if st.def(c).kind == ItemKind::LapisLazuli {
        vec![vec![SlotRef::EnchantLapis]]
      } else if st.takes_enchants(c) {
        vec![vec![SlotRef::EnchantItem]]
      } else {
        vec![other_row]
      }
    }
    MenuKind::BrewingStand => {
      let kind = st.def(c).kind;
      if kind == ItemKind::BlazePowder {
        vec![vec![SlotRef::BrewFuel]]
      } else if PotionForm::is_stand_bottle(kind) {
        vec![(0..BOTTLE_SLOTS).map(SlotRef::BrewBottle).collect()]
      } else if c.brewing.is_reagent(kind) {
        vec![vec![SlotRef::BrewIngredient]]
      } else {
        vec![other_row]
      }
    }
    MenuKind::WingLoom => {
      if WingLoom::is_fruit(st, c) {
        vec![vec![SlotRef::LoomFruit]]
      } else {
        vec![other_row]
      }
    }
    // Each thing fits one slot only, and all else goes to the other row
    // (R652). A thing whose slot is taken does so too (APPROX).
    MenuKind::Loom => vec![
      vec![
        SlotRef::WeaveBanner,
        SlotRef::WeaveDye,
        SlotRef::WeavePattern,
      ],
      other_row,
    ],
    MenuKind::Furnace(station) => {
      if c.cooking.find(station.kind(), st.item).is_some() {
        vec![vec![SlotRef::FurnaceInput]]
      } else if st.def(c).fuel_ticks > 0 {
        vec![vec![SlotRef::FurnaceFuel]]
      } else {
        vec![other_row]
      }
    }
    MenuKind::Anvil => {
      vec![vec![SlotRef::AnvilLeft, SlotRef::AnvilRight], other_row]
    }
    MenuKind::Grindstone => {
      vec![vec![SlotRef::GrindTop, SlotRef::GrindBottom], other_row]
    }
    MenuKind::CartographyTable => {
      vec![vec![SlotRef::CartMap, SlotRef::CartOther], other_row]
    }
    MenuKind::SmithingTable => vec![
      vec![
        SlotRef::SmithTemplate,
        SlotRef::SmithAddition,
        SlotRef::SmithBase,
      ],
      other_row,
    ],
    MenuKind::Chest { .. }
    | MenuKind::Barrel
    | MenuKind::Provisions
    | MenuKind::ShulkerBox
    | MenuKind::Dispenser
    | MenuKind::Dropper
    | MenuKind::Crafter
    | MenuKind::Hopper => {
      let chest: Vec<SlotRef> = menu
        .slots()
        .into_iter()
        .filter(|d| matches!(d, SlotRef::Container { .. }))
        .collect();
      vec![chest]
    }
  }
}

/// The 27 main slots in screen order.
fn main() -> Vec<SlotRef> {
  PlayerInventory::MAIN.map(SlotRef::Player).collect()
}

/// The 9 hotbar slots in screen order.
fn hotbar() -> Vec<SlotRef> {
  PlayerInventory::HOTBAR.map(SlotRef::Player).collect()
}

/// Main then hotbar slots, in screen order or reversed (hotbar from
/// the right, then main from the bottom right).
fn to_player(reverse: bool) -> Vec<SlotRef> {
  let mut all = main();
  all.extend(hotbar());
  if reverse {
    all.reverse();
  }
  all
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{plan_offer, BlockEntity, Container, Furnace};
  use crate::{TradeList, TradeTerms};
  use haiku_content::{FoodKind, Profession, TradeSwitches, VillagerType};
  use haiku_core::EntityId;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, CookingStation, ItemKind, RockKind,
    ToolKind, ToolMaterial, WoodType,
  };
  use haiku_core::BlockPos;

  /// Oak log block item kind, a stack for the click tests.
  const LOG: ItemKind = ItemKind::Block(BlockKind::Log(WoodType::Oak));
  /// Oak planks block item kind, a stack for the click tests.
  const PLANKS: ItemKind = ItemKind::Block(BlockKind::Planks(WoodType::Oak));
  /// Iron helmet item kind, an armor stack for the click tests.
  const HELMET: ItemKind =
    ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
  /// Stone block item kind, a stonecutter input for the tests.
  const STONE: ItemKind = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
  /// Cobblestone block item kind, a second stonecutter input.
  const COBBLESTONE: ItemKind =
    ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone));
  /// Stone Slab block item kind, the first result for stone (L2876).
  const STONE_SLAB: ItemKind =
    ItemKind::Block(BlockKind::RockSlab(RockKind::Stone));

  fn content() -> &'static Content {
    Content::get()
  }

  /// Applies one gesture, with a fresh rng for the few that use one.
  fn act(
    m: &mut Menu,
    inv: &mut PlayerInventory,
    e: &mut BlockEntities,
    a: ClickAction,
  ) -> ClickResult {
    m.click(a, inv, e, content(), &mut Rng::new(1))
  }

  fn stack(kind: ItemKind, n: u8) -> ItemStack {
    ItemStack::of(kind, n, content())
  }

  /// A fresh inventory, block entity store, and seeded rng.
  fn fixture() -> (PlayerInventory, BlockEntities, Rng) {
    (PlayerInventory::new(), BlockEntities::new(), Rng::new(1))
  }

  fn run(
    m: &mut Menu,
    inv: &mut PlayerInventory,
    e: &mut BlockEntities,
    rng: &mut Rng,
    a: ClickAction,
  ) -> ClickResult {
    m.click(a, inv, e, content(), rng)
  }

  fn count(
    m: &Menu,
    inv: &PlayerInventory,
    e: &BlockEntities,
    s: SlotRef,
  ) -> Option<u8> {
    m.stack(s, inv, e, content()).map(|st| st.count)
  }

  fn chest_menu(e: &mut BlockEntities) -> Menu {
    let p = BlockPos::new(0, 64, 0);
    e.insert(p, BlockEntity::Chest(Container::new(27)));
    Menu::chest(vec![p])
  }

  fn furnace_menu(e: &mut BlockEntities, f: Furnace) -> Menu {
    let p = BlockPos::new(5, 64, 5);
    let station = f.station;
    e.insert(p, BlockEntity::Furnace(Box::new(f)));
    Menu::furnace(station, p)
  }

  fn chest_slot(index: usize) -> SlotRef {
    SlotRef::Container { target: 0, index }
  }

  #[test]
  fn spec_12_4_left_click_picks_up_and_puts_down_a_stack() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(9) = Some(stack(ItemKind::Stick, 20));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(9)),
    );
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(20));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), None);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(12)),
    );
    assert_eq!(m.cursor, None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(12)), Some(20));
  }

  #[test]
  fn spec_12_4_left_click_merges_up_to_the_stack_size() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 50));
    m.cursor = Some(stack(ItemKind::Stick, 30));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(0)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(64));
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(16));
  }

  #[test]
  fn spec_12_4_left_click_swaps_different_stacks() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 5));
    m.cursor = Some(stack(ItemKind::Flint, 3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(0)),
    );
    let c = content();
    let held = m.cursor.as_ref().map(|s| s.def(c).kind);
    assert_eq!(held, Some(ItemKind::Stick));
    assert_eq!(
      m.stack(SlotRef::Player(0), &inv, &e, c).map(|s| s.def(c).kind),
      Some(ItemKind::Flint)
    );
  }

  #[test]
  fn spec_12_4_right_click_takes_half_rounded_up() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(3) = Some(stack(ItemKind::Stick, 7));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::Player(3)),
    );
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(4));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(3)), Some(3));
  }

  #[test]
  fn spec_12_4_right_click_puts_down_one() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(ItemKind::Stick, 3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::Player(3)),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::Player(3)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(3)), Some(2));
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::Player(4)),
    );
    assert_eq!(m.cursor, None);
  }

  #[test]
  fn spec_6_5_1_armor_slots_refuse_other_items() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(ItemKind::Stick, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(36)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(36)), None);
    m.cursor = Some(stack(HELMET, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(37)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(37)), None);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(36)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(36)), Some(1));
    assert_eq!(m.cursor, None);
  }

  #[test]
  fn spec_7_2_1_clicking_the_output_crafts_once() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 2));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::GridResult), Some(4));
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    assert!(r.crafted.is_some());
    assert_eq!(
      m.cursor.as_ref().map(|s| (s.def(c).kind, s.count)),
      Some((PLANKS, 4))
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(8));
    assert_eq!(count(&m, &inv, &e, SlotRef::GridResult), None);
    let none = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    assert_eq!(none.crafted, None);
  }

  #[test]
  fn spec_7_2_1_output_refuses_a_cursor_without_room() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    m.cursor = Some(stack(PLANKS, 62));
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    assert_eq!(r.crafted, None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(1));
  }

  #[test]
  fn spec_7_2_1_shift_click_repeats_while_ingredients_last() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 20));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(3)),
    );
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::GridResult),
    );
    assert!(r.crafted.is_some());
    assert_eq!(inv.count(c.items.id(PLANKS)), 80);
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(3)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(8)), Some(64));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(7)), Some(16));
  }

  #[test]
  fn spec_7_2_1_shift_click_stops_when_the_result_does_not_fit() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(stack(ItemKind::Bone, 64));
    }
    *inv.slot_mut(5) = Some(stack(PLANKS, 58));
    m.cursor = Some(stack(LOG, 5));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::GridResult),
    );
    assert_eq!(inv.count(c.items.id(PLANKS)), 62);
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(4));
  }

  #[test]
  fn spec_6_1_7_remainder_without_a_cell_goes_to_the_inventory() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    let honey = ItemKind::Food(haiku_content::FoodKind::HoneyBottle);
    m.cursor = Some(stack(honey, 2));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    assert_eq!(inv.count(c.items.id(ItemKind::GlassBottle)), 1);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::GridResult),
    );
    let left = m.stack(SlotRef::Grid(0), &inv, &e, c).expect("bottle");
    assert_eq!(left.def(c).kind, ItemKind::GlassBottle);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(6));
  }

  #[test]
  fn spec_12_4_shift_click_moves_chest_and_player_stacks_across() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = chest_menu(&mut e);
    *inv.slot_mut(9) = Some(stack(ItemKind::Stick, 10));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(9)),
    );
    assert_eq!(count(&m, &inv, &e, chest_slot(0)), Some(10));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), None);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(chest_slot(0)),
    );
    assert_eq!(count(&m, &inv, &e, chest_slot(0)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(8)), Some(10));
  }

  #[test]
  fn spec_12_4_shift_click_merges_before_using_empty_slots() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = chest_menu(&mut e);
    *inv.slot_mut(20) = Some(stack(ItemKind::Stick, 60));
    match e.get_mut(BlockPos::new(0, 64, 0)) {
      Some(BlockEntity::Chest(ch)) => {
        *ch.slot_mut(4) = Some(stack(ItemKind::Stick, 10));
      }
      _ => panic!("the chest menu's chest"),
    }
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(chest_slot(4)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(20)), Some(64));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(8)), Some(6));
  }

  #[test]
  fn r530_a_head_goes_in_the_head_slot_by_click_and_by_shift_click() {
    let head = ItemKind::Head(haiku_content::HeadKind::Creeper);
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    // A click puts it in the head slot and in no other armour slot.
    m.cursor = Some(stack(head, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(37)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(37)), None);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Player(36)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(36)), Some(1));
    // A shift click from the storage rows finds the head slot taken, so
    // the head stays in the storage rows.
    *inv.slot_mut(12) = Some(stack(head, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(12)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(12)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(1));
    // With the head slot free, the shift click fills it.
    *inv.slot_mut(36) = None;
    *inv.slot_mut(12) = Some(stack(head, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(12)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(36)), Some(1));
  }

  #[test]
  fn spec_12_4_shift_click_in_the_inventory_equips_armor() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(12) = Some(stack(HELMET, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(12)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(36)), Some(1));
    *inv.slot_mut(12) = Some(stack(HELMET, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(12)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(36)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), Some(1));
  }

  #[test]
  fn r650_a_shift_click_puts_a_shield_into_the_free_off_hand() {
    let (mut inv, mut e, _) = fixture();
    let off = SlotRef::Player(PlayerInventory::OFFHAND);
    // From a chest it goes to the hotbar, as everything does.
    let mut m = chest_menu(&mut e);
    m.write(
      chest_slot(0),
      &mut inv,
      &mut e,
      Some(stack(ItemKind::Shield, 1)),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::QuickMove(chest_slot(0)));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(8)), Some(1));
    // From the hotbar and from the main slots it goes to the off hand.
    let mut m = Menu::inventory();
    for slot in [8, 20] {
      *inv.slot_mut(PlayerInventory::OFFHAND) = None;
      *inv.slot_mut(slot) = Some(stack(ItemKind::Shield, 1));
      let quick = ClickAction::QuickMove(SlotRef::Player(slot));
      act(&mut m, &mut inv, &mut e, quick);
      assert_eq!(count(&m, &inv, &e, off), Some(1), "from {slot}");
      assert!(inv.slot(slot).is_none(), "from {slot}");
    }
    // A hand that holds something keeps it, and another item than a shield
    // does not go there.
    let stick = stack(ItemKind::Stick, 1);
    *inv.slot_mut(PlayerInventory::OFFHAND) = Some(stick);
    *inv.slot_mut(20) = Some(stack(ItemKind::Shield, 1));
    let quick = ClickAction::QuickMove(SlotRef::Player(20));
    act(&mut m, &mut inv, &mut e, quick.clone());
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(1));
    *inv.slot_mut(PlayerInventory::OFFHAND) = None;
    *inv.slot_mut(20) = Some(stack(ItemKind::Bow, 1));
    act(&mut m, &mut inv, &mut e, quick);
    assert!(inv.slot(PlayerInventory::OFFHAND).is_none(), "a bow");
  }

  /// The Super Ender Pearl.
  fn super_pearl() -> ItemStack {
    stack(ItemKind::SuperEnderPearl, 1)
  }

  /// The slot that is made for it (R694).
  const OWN: SlotRef = SlotRef::Player(PlayerInventory::PEARL);

  /// How many Super Ender Pearls the player has, in his slots and on the
  /// cursor of `m`.
  fn super_pearls(m: &Menu, inv: &PlayerInventory) -> u32 {
    let c = content();
    let carried = m.cursor.as_ref().is_some_and(|s| s.is_super_pearl(c));
    inv.count(super_pearl().item) + u32::from(carried)
  }

  #[test]
  fn r694_a_shift_click_sends_the_super_pearl_to_its_slot_and_back() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 1));
    for from in [4, 17] {
      *inv.slot_mut(from) = Some(super_pearl());
      let there = ClickAction::QuickMove(SlotRef::Player(from));
      act(&mut m, &mut inv, &mut e, there);
      assert!(inv.slot(from).is_none(), "from slot {from}");
      assert_eq!(inv.slot(PlayerInventory::PEARL), Some(&super_pearl()));
      act(&mut m, &mut inv, &mut e, ClickAction::QuickMove(OWN));
      assert!(inv.slot(PlayerInventory::PEARL).is_none());
      assert_eq!(inv.slot(1), Some(&super_pearl()), "the first free place");
      *inv.slot_mut(1) = None;
    }
    // Out of the off hand it goes to the player's rows, as all things do.
    *inv.slot_mut(40) = Some(super_pearl());
    let off = ClickAction::QuickMove(SlotRef::Player(40));
    act(&mut m, &mut inv, &mut e, off);
    assert_eq!(inv.slot(9), Some(&super_pearl()));
    // Nothing else is sent there.
    *inv.slot_mut(20) = Some(stack(ItemKind::EnderPearl, 2));
    let plain = ClickAction::QuickMove(SlotRef::Player(20));
    act(&mut m, &mut inv, &mut e, plain);
    assert!(inv.slot(PlayerInventory::PEARL).is_none());
  }

  #[test]
  fn r694_clicks_and_keys_move_the_super_pearl_in_and_out_of_its_slot() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::inventory();
    let pearl = || Some(super_pearl());
    let primary = ClickAction::Primary(OWN);
    m.cursor = pearl();
    act(&mut m, &mut inv, &mut e, primary.clone());
    assert_eq!((m.cursor.clone(), inv.slot(41).cloned()), (None, pearl()));
    // Another thing on the cursor neither goes in nor swaps with it.
    let sticks = Some(stack(ItemKind::Stick, 5));
    m.cursor = sticks.clone();
    for click in [primary.clone(), ClickAction::Secondary(OWN)] {
      act(&mut m, &mut inv, &mut e, click);
      assert_eq!(m.cursor, sticks);
      assert_eq!(inv.slot(41).cloned(), pearl());
    }
    m.cursor = None;
    act(&mut m, &mut inv, &mut e, primary);
    assert_eq!((m.cursor.clone(), inv.slot(41).cloned()), (pearl(), None));
    m.cursor = None;
    // The number keys and the off-hand key swap it with an empty place, and
    // not with a thing that its slot refuses.
    *inv.slot_mut(41) = pearl();
    let key = |hotbar: u8| ClickAction::HotbarSwap { slot: OWN, hotbar };
    act(&mut m, &mut inv, &mut e, key(3));
    assert_eq!((inv.slot(3).cloned(), inv.slot(41)), (pearl(), None));
    act(&mut m, &mut inv, &mut e, key(3));
    *inv.slot_mut(5) = sticks.clone();
    act(&mut m, &mut inv, &mut e, key(5));
    assert_eq!(inv.slot(5).cloned(), sticks);
    assert_eq!(inv.slot(41).cloned(), pearl());
    act(&mut m, &mut inv, &mut e, ClickAction::OffhandSwap(OWN));
    assert_eq!((inv.slot(40).cloned(), inv.slot(41)), (pearl(), None));
  }

  #[test]
  fn r693_no_gesture_throws_the_super_pearl_out() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::inventory();
    let places = [2, 30, PlayerInventory::OFFHAND, PlayerInventory::PEARL];
    for place in places {
      *inv.slot_mut(place) = Some(super_pearl());
      for whole in [false, true] {
        let slot = SlotRef::Player(place);
        let drop = ClickAction::Drop { slot, whole };
        let out = act(&mut m, &mut inv, &mut e, drop);
        assert_eq!((out.thrown, out.dropped), (None, Vec::new()));
        assert_eq!(inv.slot(place), Some(&super_pearl()), "slot {place}");
      }
      *inv.slot_mut(place) = None;
    }
    m.cursor = Some(super_pearl());
    for whole in [false, true] {
      let outside = ClickAction::DropCursor { whole };
      let out = act(&mut m, &mut inv, &mut e, outside);
      assert_eq!(out.thrown, None);
      assert_eq!(m.cursor, Some(super_pearl()));
    }
  }

  #[test]
  fn r693_no_gesture_puts_the_super_pearl_into_a_chest() {
    let mut e = BlockEntities::new();
    let mut m = chest_menu(&mut e);
    let mut inv = PlayerInventory::new();
    let filled = SlotRef::Container { target: 0, index: 1 };
    let sticks = Some(stack(ItemKind::Stick, 5));
    m.write(filled, &mut inv, &mut e, sticks.clone());
    let from = SlotRef::Player(4);
    for to in [chest_slot(0), filled] {
      let gestures = [
        ClickAction::Primary(to),
        ClickAction::Secondary(to),
        ClickAction::SpreadEven(vec![to, chest_slot(2)]),
        ClickAction::SpreadOne(vec![to, chest_slot(2)]),
        ClickAction::HotbarSwap { slot: to, hotbar: 4 },
        ClickAction::OffhandSwap(to),
        ClickAction::QuickMove(from),
      ];
      for (at, gesture) in gestures.into_iter().enumerate() {
        // The first four act with the cursor, the others with a slot.
        let mut bag = PlayerInventory::new();
        m.cursor = (at < 4).then(super_pearl);
        *bag.slot_mut(4) = (at == 4 || at == 6).then(super_pearl);
        *bag.slot_mut(40) = (at == 5).then(super_pearl);
        let out = act(&mut m, &mut bag, &mut e, gesture.clone());
        assert_eq!((out.thrown, out.dropped), (None, Vec::new()));
        assert_eq!(super_pearls(&m, &bag), 1, "{gesture:?}");
        assert_eq!(m.stack(filled, &bag, &e, content()), sticks);
        for slot in [chest_slot(0), chest_slot(2)] {
          assert_eq!(count(&m, &bag, &e, slot), None, "{gesture:?}");
        }
      }
    }
  }

  #[test]
  fn r693_the_catalogue_takes_no_place_from_the_super_pearl() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::creative();
    m.cursor = Some(super_pearl());
    let item = stack(ItemKind::Stick, 1).item;
    for whole in [false, true] {
      let take = ClickAction::CreativeTake { item, whole };
      act(&mut m, &mut inv, &mut e, take);
      assert_eq!(m.cursor, Some(super_pearl()));
    }
    // It is put down in the hotbar as any stack is.
    let put = ClickAction::Primary(SlotRef::Player(3));
    act(&mut m, &mut inv, &mut e, put);
    assert_eq!((m.cursor.clone(), super_pearls(&m, &inv)), (None, 1));
  }

  #[test]
  fn spec_12_4_shift_click_swaps_main_and_hotbar() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(30) = Some(stack(ItemKind::Stick, 3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(30)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(0)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), Some(3));
  }

  #[test]
  fn spec_12_4_shift_click_fills_the_crafting_table_grid_first() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::crafting_table();
    *inv.slot_mut(0) = Some(stack(LOG, 3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(0)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(3));
    assert_eq!(count(&m, &inv, &e, SlotRef::GridResult), Some(4));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Grid(0)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), Some(3));
  }

  #[test]
  fn spec_7_4_1_shift_click_sends_cookables_and_fuel_to_their_slots() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = furnace_menu(&mut e, Furnace::new(CookingStation::Furnace));
    *inv.slot_mut(0) = Some(stack(ItemKind::RawIron, 5));
    *inv.slot_mut(1) = Some(stack(ItemKind::Coal, 2));
    *inv.slot_mut(2) = Some(stack(ItemKind::Flint, 2));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(0)),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(1)),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(2)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceInput), Some(5));
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceFuel), Some(2));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), Some(2));
  }

  /// A brewing stand menu over an empty stand (R402).
  fn brewing_menu(e: &mut BlockEntities) -> Menu {
    let p = BlockPos::new(6, 64, 6);
    e.insert(p, BlockEntity::BrewingStand(Box::default()));
    Menu::brewing_stand(p)
  }

  #[test]
  fn r402_shift_click_sends_potions_to_bottles_and_powder_to_fuel() {
    use haiku_content::{PotionBase, PotionTier, PotionType};
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = brewing_menu(&mut e);
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let potion = stack(ItemKind::Potion, 1).with_potion(water, content());
    *inv.slot_mut(9) = Some(potion);
    *inv.slot_mut(10) = Some(stack(ItemKind::BlazePowder, 3));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(9)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::BrewBottle(0)), Some(1));
    assert!(inv.slot(9).is_none(), "the potion left the inventory");
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::QuickMove(SlotRef::Player(10)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::BrewFuel), Some(3));
    assert!(inv.slot(10).is_none(), "the powder left the inventory");
  }

  #[test]
  fn r402_a_bottle_slot_refuses_a_cursor_that_is_not_a_potion() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = brewing_menu(&mut e);
    m.cursor = Some(stack(ItemKind::Stick, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::BrewBottle(2)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::BrewBottle(2)), None);
    assert!(m.cursor.is_some(), "the stick stays on the cursor");
  }

  /// A Wing Loom menu over the loom `l` (R601).
  fn loom_menu(e: &mut BlockEntities, l: WingLoom) -> Menu {
    let p = BlockPos::new(7, 64, 7);
    e.insert(p, BlockEntity::WingLoom(Box::new(l)));
    Menu::wing_loom(p)
  }

  /// A stack of `n` Chorus Fruit (R601).
  fn fruit(n: u8) -> ItemStack {
    stack(ItemKind::Food(FoodKind::ChorusFruit), n)
  }

  /// A new Elytra (R601).
  fn wings() -> ItemStack {
    stack(ItemKind::Elytra, 1)
  }

  #[test]
  fn r601_shift_click_sends_fruit_in_and_all_else_to_the_other_row() {
    let (mut inv, mut e, _) = fixture();
    let mut m = loom_menu(&mut e, WingLoom::new());
    *inv.slot_mut(9) = Some(fruit(40));
    *inv.slot_mut(10) = Some(wings());
    *inv.slot_mut(11) = Some(fruit(64));
    for i in 9..12 {
      let a = ClickAction::QuickMove(SlotRef::Player(i));
      act(&mut m, &mut inv, &mut e, a);
    }
    assert_eq!(count(&m, &inv, &e, SlotRef::LoomFruit), Some(64));
    assert!(inv.slot(9).is_none(), "40 went in");
    assert_eq!(inv.slot(11), Some(&fruit(40)), "24 of 64 found room");
    assert_eq!(inv.slot(0), Some(&wings()), "wings go to the hotbar");
    assert_eq!(count(&m, &inv, &e, SlotRef::LoomWings), None);
    // With a full fruit slot a shift-click moves nothing.
    let a = ClickAction::QuickMove(SlotRef::Player(11));
    act(&mut m, &mut inv, &mut e, a);
    assert_eq!(inv.slot(11), Some(&fruit(40)));
    // And the fruit comes out again, merged and then in an empty slot.
    let a = ClickAction::QuickMove(SlotRef::LoomFruit);
    act(&mut m, &mut inv, &mut e, a);
    assert_eq!(count(&m, &inv, &e, SlotRef::LoomFruit), None);
    assert_eq!(inv.slot(11), Some(&fruit(64)));
    assert_eq!(inv.slot(9), Some(&fruit(40)));
  }

  #[test]
  fn r601_every_gesture_takes_the_wings_out_once() {
    let s = SlotRef::LoomWings;
    let gestures = [
      ClickAction::Primary(s),
      ClickAction::Secondary(s),
      ClickAction::QuickMove(s),
      ClickAction::HotbarSwap { slot: s, hotbar: 4 },
      ClickAction::OffhandSwap(s),
      ClickAction::Drop {
        slot: s,
        whole: false,
      },
    ];
    let id = content().items.id(ItemKind::Elytra);
    for a in gestures {
      let (mut inv, mut e, _) = fixture();
      let l = WingLoom {
        wings: Some(wings()),
        ..WingLoom::new()
      };
      let mut m = loom_menu(&mut e, l);
      let out = act(&mut m, &mut inv, &mut e, a.clone());
      let held = u32::from(m.cursor == Some(wings()));
      let thrown = u32::from(out.thrown == Some(wings()));
      assert_eq!(inv.count(id) + held + thrown, 1, "{a:?}");
      assert_eq!(count(&m, &inv, &e, s), None, "{a:?}");
    }
  }

  #[test]
  fn r601_no_gesture_puts_a_thing_into_the_wings_slot() {
    let s = SlotRef::LoomWings;
    for thing in [wings(), fruit(5)] {
      let (mut inv, mut e, _) = fixture();
      let mut m = loom_menu(&mut e, WingLoom::new());
      m.cursor = Some(thing.clone());
      for a in [
        ClickAction::Primary(s),
        ClickAction::Secondary(s),
        ClickAction::SpreadEven(vec![s]),
        ClickAction::SpreadOne(vec![s]),
      ] {
        act(&mut m, &mut inv, &mut e, a.clone());
        assert_eq!(m.cursor, Some(thing.clone()), "{a:?}");
        assert_eq!(count(&m, &inv, &e, s), None, "{a:?}");
      }
      m.cursor = None;
      *inv.slot_mut(2) = Some(thing.clone());
      *inv.slot_mut(PlayerInventory::OFFHAND) = Some(thing.clone());
      let swap = ClickAction::HotbarSwap { slot: s, hotbar: 2 };
      act(&mut m, &mut inv, &mut e, swap);
      act(&mut m, &mut inv, &mut e, ClickAction::OffhandSwap(s));
      assert_eq!(count(&m, &inv, &e, s), None);
      assert_eq!(inv.slot(2), Some(&thing));
      assert_eq!(inv.slot(PlayerInventory::OFFHAND), Some(&thing));
    }
  }

  #[test]
  fn r601_a_full_inventory_leaves_the_wings_in_the_loom() {
    let (mut inv, mut e, _) = fixture();
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(stack(ItemKind::Stick, 64));
    }
    let l = WingLoom {
      wings: Some(wings()),
      ..WingLoom::new()
    };
    let mut m = loom_menu(&mut e, l);
    let s = SlotRef::LoomWings;
    let full = inv.clone();
    let swap = ClickAction::HotbarSwap { slot: s, hotbar: 0 };
    for a in [ClickAction::QuickMove(s), swap] {
      let out = act(&mut m, &mut inv, &mut e, a);
      assert_eq!((out.dropped.len(), out.thrown), (0, None));
      assert_eq!(count(&m, &inv, &e, s), Some(1));
      assert_eq!(inv, full);
    }
  }

  #[test]
  fn r601_closing_the_loom_leaves_its_slots_and_gives_the_cursor_back() {
    let (mut inv, mut e, _) = fixture();
    let l = WingLoom {
      fruit: Some(fruit(10)),
      wings: None,
      work_left: 90,
    };
    let mut m = loom_menu(&mut e, l.clone());
    m.cursor = Some(fruit(3));
    assert!(m.close(&mut inv, content()).is_empty());
    assert_eq!(inv.slot(0), Some(&fruit(3)));
    let kept = e.get(m.targets[0]);
    assert_eq!(kept, Some(&BlockEntity::WingLoom(Box::new(l))));
  }

  #[test]
  fn spec_7_4_2_fuel_slot_refuses_non_fuel() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = furnace_menu(&mut e, Furnace::new(CookingStation::Furnace));
    m.cursor = Some(stack(ItemKind::IronIngot, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceFuel),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceFuel), None);
    m.cursor = Some(stack(ItemKind::Coal, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceFuel),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceFuel), Some(1));
  }

  #[test]
  fn spec_7_4_1_taking_output_releases_the_experience() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut f = Furnace::new(CookingStation::Furnace);
    f.output = Some(stack(ItemKind::IronIngot, 3));
    f.xp_credit = 2.0;
    let mut m = furnace_menu(&mut e, f);
    m.cursor = Some(stack(ItemKind::Flint, 1));
    let none = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceOutput),
    );
    assert_eq!(none.xp, 0);
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceOutput), Some(3));
    m.cursor = None;
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::FurnaceOutput),
    );
    assert_eq!(r.xp, 2);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(2));
    let again = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceOutput),
    );
    assert_eq!(again.xp, 0);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(3));
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceOutput), None);
  }

  #[test]
  fn spec_7_4_1_output_is_take_only() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = furnace_menu(&mut e, Furnace::new(CookingStation::Furnace));
    m.cursor = Some(stack(ItemKind::IronIngot, 4));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceOutput),
    );
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Secondary(SlotRef::FurnaceOutput),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::FurnaceOutput), None);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(4));
  }

  #[test]
  fn spec_12_4_double_click_gathers_partial_stacks_first() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(9) = Some(stack(ItemKind::Stick, 64));
    *inv.slot_mut(10) = Some(stack(ItemKind::Stick, 30));
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 20));
    *inv.slot_mut(1) = Some(stack(ItemKind::Flint, 5));
    m.cursor = Some(stack(ItemKind::Stick, 10));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Gather(SlotRef::Player(2)),
    );
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(64));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(9)), Some(60));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(10)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(1)), Some(5));
  }

  #[test]
  fn spec_12_4_double_click_skips_the_crafting_output() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    m.cursor = Some(stack(PLANKS, 1));
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Gather(SlotRef::Player(5)),
    );
    assert_eq!(r.crafted, None);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(1));
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(1));
  }

  #[test]
  fn spec_12_4_left_drag_spreads_evenly() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(2) = Some(stack(ItemKind::Stick, 62));
    *inv.slot_mut(3) = Some(stack(ItemKind::Flint, 1));
    m.cursor = Some(stack(ItemKind::Stick, 10));
    let slots = vec![
      SlotRef::Player(0),
      SlotRef::Player(1),
      SlotRef::Player(2),
      SlotRef::Player(3),
      SlotRef::Player(0),
    ];
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::SpreadEven(slots),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(3));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(1)), Some(3));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(2)), Some(64));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(3)), Some(1));
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(2));
  }

  #[test]
  fn spec_12_4_right_drag_puts_one_per_slot() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(ItemKind::Stick, 2));
    let slots = (0..5).map(SlotRef::Player).collect();
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::SpreadOne(slots),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), Some(1));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(1)), Some(1));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(2)), None);
    assert_eq!(m.cursor, None);
  }

  /// The stacks of `Player(slot)` and of the cursor, twice: first as the
  /// window shows them while a press holds on that one slot
  /// (`Menu::drag_preview`), then as the click of the release leaves
  /// them. The slot starts with `held` and the cursor with `cursor`;
  /// `one` is the right button.
  fn press_and_click(
    cursor: ItemStack,
    slot: usize,
    held: Option<ItemStack>,
    one: bool,
  ) -> [(Option<ItemStack>, Option<ItemStack>); 2] {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(slot) = held;
    m.cursor = Some(cursor);
    let s = SlotRef::Player(slot);
    let (placed, rest) = m.drag_preview(&[s], one, &inv, &e, content());
    let planned = placed.into_iter().find(|(at, _)| *at == s);
    let shown = match planned {
      Some((_, stack)) => Some(stack),
      None => m.stack(s, &inv, &e, content()),
    };
    let click = if one {
      ClickAction::Secondary(s)
    } else {
      ClickAction::Primary(s)
    };
    run(&mut m, &mut inv, &mut e, &mut rng, click);
    let after = (m.stack(s, &inv, &e, content()), m.cursor.clone());
    [(shown, rest), after]
  }

  #[test]
  fn r564_a_press_on_one_slot_is_planned_as_its_click() {
    let stick = |n: u8| stack(ItemKind::Stick, n);
    let flint = |n: u8| stack(ItemKind::Flint, n);
    for one in [false, true] {
      // Over a stack that does not merge the click swaps, and the plan
      // was that of a drag, which leaves both stacks where they are.
      let [shown, after] = press_and_click(flint(3), 0, Some(stick(5)), one);
      let swapped = (Some(flint(3)), Some(stick(5)));
      assert_eq!(shown, swapped, "right button: {one}");
      assert_eq!(after, swapped, "right button: {one}");
      // Where the click puts down or does nothing, the plan agrees as
      // before: an empty slot, a stack with room, a full stack, and an
      // armour slot, which refuses the swap.
      let cases = [
        (stick(10), 0, None),
        (stick(30), 0, Some(stick(50))),
        (stick(5), 0, Some(stick(64))),
        (stick(2), 36, Some(stack(HELMET, 1))),
      ];
      for (cursor, slot, held) in cases {
        let [shown, after] = press_and_click(cursor, slot, held, one);
        assert_eq!(shown, after, "slot {slot}, right button: {one}");
      }
    }
  }

  #[test]
  fn spec_12_4_number_key_swaps_with_the_hotbar() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = chest_menu(&mut e);
    *inv.slot_mut(4) = Some(stack(ItemKind::Stick, 4));
    let slot = chest_slot(7);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 4 },
    );
    assert_eq!(count(&m, &inv, &e, slot), Some(4));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(4)), None);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 2 },
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(2)), Some(4));
  }

  #[test]
  #[should_panic(expected = "hotbar key 9 is not 0 to 8")]
  fn number_keys_stop_at_9() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    let slot = SlotRef::Player(10);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 9 },
    );
  }

  #[test]
  fn spec_12_4_number_key_respects_armor_slots() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 1));
    let slot = SlotRef::Player(36);
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 0 },
    );
    assert_eq!(count(&m, &inv, &e, slot), None);
    *inv.slot_mut(0) = Some(stack(HELMET, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 0 },
    );
    assert_eq!(count(&m, &inv, &e, slot), Some(1));
  }

  #[test]
  fn spec_12_4_number_key_on_the_output_crafts_into_an_empty_slot() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 2));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(1)),
    );
    let slot = SlotRef::GridResult;
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 3 },
    );
    assert!(r.crafted.is_some());
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(3)), Some(4));
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::HotbarSwap { slot, hotbar: 3 },
    );
    assert_eq!(r.crafted, None);
  }

  #[test]
  fn spec_12_4_offhand_key_swaps_with_the_offhand() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = chest_menu(&mut e);
    *inv.slot_mut(PlayerInventory::OFFHAND) =
      Some(stack(ItemKind::Shield, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::OffhandSwap(SlotRef::Player(15)),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(15)), Some(1));
    assert!(inv.slot(PlayerInventory::OFFHAND).is_none());
  }

  #[test]
  fn spec_12_4_drop_key_drops_one_or_the_stack() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(6) = Some(stack(ItemKind::Stick, 5));
    let slot = SlotRef::Player(6);
    let one = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Drop { slot, whole: false },
    );
    assert_eq!(one.thrown.as_ref().map(|s| s.count), Some(1));
    let all = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Drop { slot, whole: true },
    );
    assert_eq!(all.thrown.as_ref().map(|s| s.count), Some(4));
    assert_eq!(count(&m, &inv, &e, slot), None);
  }

  #[test]
  fn spec_12_4_drop_key_needs_an_empty_cursor() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    *inv.slot_mut(6) = Some(stack(ItemKind::Stick, 5));
    m.cursor = Some(stack(ItemKind::Flint, 1));
    let slot = SlotRef::Player(6);
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Drop { slot, whole: true },
    );
    assert_eq!(r.thrown, None);
  }

  #[test]
  fn spec_12_4_drop_key_on_the_output_drops_one_craft() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(LOG, 1));
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::Grid(0)),
    );
    let slot = SlotRef::GridResult;
    let r = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Drop { slot, whole: false },
    );
    assert_eq!(r.thrown.as_ref().map(|s| s.count), Some(4));
    assert!(r.crafted.is_some());
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), None);
  }

  #[test]
  fn spec_12_4_click_outside_drops_from_the_cursor() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    m.cursor = Some(stack(ItemKind::Stick, 3));
    let one = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::DropCursor { whole: false },
    );
    assert_eq!(one.thrown.as_ref().map(|s| s.count), Some(1));
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(2));
    let all = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::DropCursor { whole: true },
    );
    assert_eq!(all.thrown.as_ref().map(|s| s.count), Some(2));
    assert_eq!(m.cursor, None);
  }

  #[test]
  fn r579_a_throw_is_told_apart_from_what_found_no_room() {
    // The drop key on the output throws out the 3 Sugar. The Glass Bottle
    // finds neither its cell, where a Honey Bottle is left, nor a slot.
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    let honey = ItemKind::Food(FoodKind::HoneyBottle);
    m.cursor = Some(stack(honey, 2));
    let lay = ClickAction::Primary(SlotRef::Grid(0));
    run(&mut m, &mut inv, &mut e, &mut rng, lay);
    for i in 0..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(stack(PLANKS, 64));
    }
    let before = inv.clone();
    let key = ClickAction::Drop {
      slot: SlotRef::GridResult,
      whole: false,
    };
    let out = run(&mut m, &mut inv, &mut e, &mut rng, key);
    assert_eq!(out.thrown, Some(stack(ItemKind::Sugar, 3)));
    assert_eq!(out.dropped, vec![stack(ItemKind::GlassBottle, 1)]);
    assert_eq!(count(&m, &inv, &e, SlotRef::Grid(0)), Some(1));
    assert_eq!(inv, before);
  }

  #[test]
  #[should_panic(expected = "is not a slot of the Inventory menu")]
  fn clicks_name_only_slots_of_the_menu() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceFuel),
    );
  }

  #[test]
  fn spec_7_3_stonecutter_one_stone_gives_two_slabs() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    m.cursor = Some(stack(STONE, 1));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    let r = act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterOutput),
    );
    assert_eq!(r.crafted, None);
    assert!(r.dropped.is_empty());
    assert_eq!(
      m.cursor.as_ref().map(|s| (s.def(c).kind, s.count)),
      Some((STONE_SLAB, 2))
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), None);
  }

  #[test]
  fn spec_7_3_stonecutter_takes_one_item_per_use() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    m.cursor = Some(stack(STONE, 2));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterOutput),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), Some(1));
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(2));
    // The choice survives while the input still holds stone.
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterOutput), Some(2));
  }

  #[test]
  fn spec_7_3_choice_past_the_options_does_nothing() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterOutput), None);
    m.cursor = Some(stack(STONE, 1));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    let options = c.stonecutting_options(c.items.id(STONE)).len();
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Choose { index: options },
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterOutput), None);
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterOutput),
    );
    assert_eq!(m.cursor, None);
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), Some(1));
  }

  #[test]
  fn spec_7_3_changing_the_input_clears_the_choice() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    m.cursor = Some(stack(STONE, 1));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    assert!(count(&m, &inv, &e, SlotRef::StonecutterOutput).is_some());
    // Swapping the input for cobblestone: the cursor takes the stone.
    m.cursor = Some(stack(COBBLESTONE, 1));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    assert_eq!(
      m.cursor.as_ref().map(|s| s.def(c).kind),
      Some(STONE),
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterOutput), None);
  }

  #[test]
  fn spec_7_3_closing_returns_the_input_to_the_inventory() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    m.cursor = Some(stack(STONE, 3));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    let dropped = m.close(&mut inv, c);
    assert!(dropped.is_empty());
    assert_eq!(inv.count(c.items.id(STONE)), 3);
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterOutput), None);
  }

  #[test]
  fn spec_7_3_an_item_without_a_conversion_is_refused() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    let stick = stack(ItemKind::Stick, 1);
    assert!(!m.accepts(SlotRef::StonecutterInput, &stick, c));
    m.cursor = Some(stick.clone());
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    assert_eq!(m.cursor, Some(stick.clone()));
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), None);
  }

  #[test]
  fn spec_7_3_quick_move_takes_one_use_into_the_player_slots() {
    let c = content();
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    m.cursor = Some(stack(STONE, 2));
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    act(&mut m, &mut inv, &mut e, ClickAction::Choose { index: 0 });
    let r = act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::QuickMove(SlotRef::StonecutterOutput),
    );
    assert_eq!(r.crafted, None);
    assert!(r.dropped.is_empty());
    assert_eq!(m.cursor, None);
    assert_eq!(count(&m, &inv, &e, SlotRef::StonecutterInput), Some(1));
    assert_eq!(inv.count(c.items.id(STONE_SLAB)), 2);
  }

  /// An iron sword, the enchantable stack of the table tests.
  fn sword() -> ItemStack {
    stack(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 1)
  }

  /// The first seed from 0 whose offer `slot` shows for `kind` at
  /// `shelves` bookshelves.
  fn seed_showing(slot: u8, kind: ItemKind, shelves: u8) -> u64 {
    (0..10_000_u64)
      .find(|&s| plan_offer(s, slot, kind, shelves).is_some())
      .expect("some seed shows the offer")
  }

  /// A table with `shelves` shelves, `item` in its item slot, and
  /// `lapis` Lapis Lazuli in its Lapis slot, placed by the cursor.
  fn table_with(
    item: ItemStack,
    lapis: u8,
    shelves: u8,
    seed: u64,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::enchanting(shelves, seed);
    m.cursor = Some(item);
    let put_item = ClickAction::Primary(SlotRef::EnchantItem);
    act(&mut m, &mut inv, &mut e, put_item);
    m.cursor = Some(stack(ItemKind::LapisLazuli, lapis));
    let put_lapis = ClickAction::Primary(SlotRef::EnchantLapis);
    act(&mut m, &mut inv, &mut e, put_lapis);
    (m, inv, e)
  }

  #[test]
  fn r333_buying_an_offer_spends_n_lapis_and_enchants_the_item() {
    // [L3086] N lapis is spent; [L3091] the result is the offer's.
    let c = content();
    let item = sword();
    let seed = seed_showing(2, item.def(c).kind, 15);
    let (mut m, mut inv, mut e) = table_with(item, 2, 15, seed);
    let plan = m.enchant_offer(2).expect("offer 2 is shown");
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 2 });
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantLapis), None);
    let held = m
      .stack(SlotRef::EnchantItem, &inv, &e, c)
      .expect("the item stays in its slot");
    assert_eq!(held.enchants, plan.enchantments().to_vec());
    let sword_kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    assert_eq!(held.def(c).kind, sword_kind);
    assert_ne!(m.enchant_seed(), Some(seed), "a purchase moves the seed");
  }

  #[test]
  fn r333_a_book_becomes_an_enchanted_book_with_one_enchantment() {
    // [L3090] a book keeps one enchantment; the Enchanted Book holds it.
    let c = content();
    let book = stack(ItemKind::Book, 1);
    let seed = seed_showing(1, ItemKind::Book, 15);
    let (mut m, mut inv, mut e) = table_with(book, 1, 15, seed);
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 1 });
    let held = m
      .stack(SlotRef::EnchantItem, &inv, &e, c)
      .expect("the book stays in its slot");
    assert_eq!(held.def(c).kind, ItemKind::EnchantedBook);
    assert_eq!(held.enchants.len(), 1, "one enchantment (L3090)");
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantLapis), None);
  }

  #[test]
  fn r333_too_little_lapis_changes_nothing() {
    // [L3086] offer 2 needs 2 lapis; with 1 nothing is bought.
    let c = content();
    let item = sword();
    let seed = seed_showing(2, item.def(c).kind, 15);
    let (mut m, mut inv, mut e) = table_with(item, 1, 15, seed);
    let before = m.clone();
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 2 });
    assert_eq!(m, before);
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantLapis), Some(1));
  }

  #[test]
  fn r333_a_blank_offer_is_not_bought() {
    // [L3078] with no shelves, offer 3 is blank for some seeds.
    let c = content();
    let item = sword();
    let kind = item.def(c).kind;
    let seed = (0..10_000_u64)
      .find(|&s| plan_offer(s, 3, kind, 0).is_none())
      .expect("some seed leaves offer 3 blank");
    let (mut m, mut inv, mut e) = table_with(item, 3, 0, seed);
    assert_eq!(m.enchant_offer(3), None);
    let before = m.clone();
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 3 });
    assert_eq!(m, before, "a blank offer changes nothing");
  }

  #[test]
  fn r333_offers_outside_one_to_three_do_nothing() {
    let c = content();
    let item = sword();
    let seed = seed_showing(1, item.def(c).kind, 15);
    let (mut m, mut inv, mut e) = table_with(item, 3, 15, seed);
    let before = m.clone();
    for offer in [0, 4] {
      act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer });
    }
    assert_eq!(m, before, "offers 0 and 4 are not offers");
  }

  #[test]
  fn r333_an_enchanted_item_has_no_offers_after_a_purchase() {
    let c = content();
    let item = sword();
    let seed = seed_showing(1, item.def(c).kind, 15);
    let (mut m, mut inv, mut e) = table_with(item, 1, 15, seed);
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 1 });
    for slot in 1..=3 {
      assert_eq!(m.enchant_offer(slot), None, "offer {slot} after buying");
    }
  }

  #[test]
  fn r333_a_stack_of_two_items_is_refused_by_the_item_slot() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::enchanting(15, 1);
    // A Book stacks, so a stack of two can be built (a sword cannot).
    m.cursor = Some(stack(ItemKind::Book, 2));
    let put = ClickAction::Primary(SlotRef::EnchantItem);
    act(&mut m, &mut inv, &mut e, put);
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantItem), None);
    assert_eq!(m.cursor.as_ref().map(|s| s.count), Some(2));
  }

  #[test]
  fn r333_quick_move_sends_lapis_and_an_item_to_their_slots() {
    let (mut inv, mut e, _) = fixture();
    *inv.slot_mut(0) = Some(stack(ItemKind::LapisLazuli, 3));
    *inv.slot_mut(1) = Some(sword());
    let mut m = Menu::enchanting(15, 1);
    let lapis = ClickAction::QuickMove(SlotRef::Player(0));
    act(&mut m, &mut inv, &mut e, lapis);
    let item = ClickAction::QuickMove(SlotRef::Player(1));
    act(&mut m, &mut inv, &mut e, item);
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantLapis), Some(3));
    assert_eq!(count(&m, &inv, &e, SlotRef::EnchantItem), Some(1));
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(0)), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(1)), None);
  }

  #[test]
  fn r333_the_purchase_is_refused_on_another_menu() {
    let (mut inv, mut e, _) = fixture();
    let mut m = Menu::stonecutter();
    let before = m.clone();
    act(&mut m, &mut inv, &mut e, ClickAction::Enchant { offer: 1 });
    assert_eq!(m, before);
  }

  /// Moves the stack in player slot `from` onto `to` by two left clicks.
  fn move_to(
    m: &mut Menu,
    inv: &mut PlayerInventory,
    e: &mut BlockEntities,
    from: usize,
    to: SlotRef,
  ) {
    act(m, inv, e, ClickAction::Primary(SlotRef::Player(from)));
    act(m, inv, e, ClickAction::Primary(to));
  }

  fn anvil_menu() -> Menu {
    Menu::anvil(BlockPos::new(0, 64, 0))
  }

  #[test]
  fn r403_the_grindstone_take_removes_enchantments_and_releases_xp() {
    use haiku_content::Enchantment;
    let mut m = Menu::grindstone();
    let (mut inv, mut e, _) = fixture();
    let c = content();
    let cursed = sword().with_enchants(
      vec![(Enchantment::Sharpness, 1), (Enchantment::CurseOfVanishing, 1)],
      c,
    );
    *inv.slot_mut(0) = Some(cursed);
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::GrindTop);
    let offered = m.stack(SlotRef::GrindResult, &inv, &e, c);
    let offered = offered.expect("a grindstone result is offered");
    assert_eq!(offered.enchants, vec![(Enchantment::CurseOfVanishing, 1)]);
    let taken = act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::GrindResult),
    );
    let held = m.cursor.clone().expect("the result is on the cursor");
    assert_eq!(held.enchants, vec![(Enchantment::CurseOfVanishing, 1)]);
    assert_eq!(count(&m, &inv, &e, SlotRef::GrindTop), None);
    let base = Enchantment::Sharpness.min_cost(1).div_ceil(2);
    assert!(taken.xp >= base, "the base is paid (L3066)");
    assert!(taken.xp < 2 * base, "a random 0 to base minus 1 is added");
  }

  #[test]
  fn r403_the_cartography_table_copies_a_map_into_its_output() {
    let mut m = Menu::cartography_table();
    let (mut inv, mut e, _) = fixture();
    let c = content();
    *inv.slot_mut(0) = Some(stack(ItemKind::FilledMap, 1));
    *inv.slot_mut(1) = Some(stack(ItemKind::EmptyMap, 2));
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::CartMap);
    move_to(&mut m, &mut inv, &mut e, 1, SlotRef::CartOther);
    let offered = m.stack(SlotRef::CartResult, &inv, &e, c);
    let offered = offered.expect("a copy is offered");
    assert_eq!(offered.count, 3, "the map and two blanks give three");
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::CartResult),
    );
    let held = m.cursor.clone().expect("the copy is on the cursor");
    assert_eq!(held.item, offered.item);
    assert_eq!(held.count, 3);
    assert_eq!(count(&m, &inv, &e, SlotRef::CartMap), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::CartOther), None);
  }

  #[test]
  fn r401_the_anvil_repair_uses_the_material_and_takes_the_result() {
    let mut m = anvil_menu();
    let (mut inv, mut e, _) = fixture();
    let mut damaged = sword();
    damaged.damage = 100;
    *inv.slot_mut(0) = Some(damaged);
    *inv.slot_mut(1) = Some(stack(ItemKind::IronIngot, 2));
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::AnvilLeft);
    move_to(&mut m, &mut inv, &mut e, 1, SlotRef::AnvilRight);
    let offered = m.stack(SlotRef::AnvilResult, &inv, &e, content());
    assert_eq!(offered.expect("a repair is offered").damage, 0);
    let taken = act(&mut m, &mut inv, &mut e, ClickAction::Primary(
      SlotRef::AnvilResult,
    ));
    assert_eq!(taken.levels, 2, "two units cost two levels (L2991)");
    let held = m.cursor.clone().expect("the result is on the cursor");
    assert_eq!(held.damage, 0);
    assert_eq!(count(&m, &inv, &e, SlotRef::AnvilLeft), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::AnvilRight), None);
  }

  #[test]
  fn r401_the_anvil_name_box_sets_the_name_of_the_result() {
    let mut m = anvil_menu();
    let (mut inv, mut e, _) = fixture();
    *inv.slot_mut(0) = Some(sword());
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::AnvilLeft);
    m.set_anvil_name("Blade");
    let result = m.stack(SlotRef::AnvilResult, &inv, &e, content());
    let named = result.expect("a rename is offered");
    assert_eq!(named.name.as_deref(), Some("Blade"));
    act(&mut m, &mut inv, &mut e, ClickAction::Primary(
      SlotRef::AnvilResult,
    ));
    let held = m.cursor.clone().expect("the named item is taken");
    assert_eq!(held.name.as_deref(), Some("Blade"));
  }

  #[test]
  fn r401_the_anvil_shows_nothing_while_the_cursor_blocks_the_take() {
    let mut m = anvil_menu();
    let (mut inv, mut e, _) = fixture();
    *inv.slot_mut(0) = Some(sword());
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::AnvilLeft);
    m.set_anvil_name("Blade");
    m.cursor = Some(stack(ItemKind::Stick, 1));
    let taken = act(&mut m, &mut inv, &mut e, ClickAction::Primary(
      SlotRef::AnvilResult,
    ));
    assert_eq!(taken.levels, 0, "a held cursor takes nothing");
    assert_eq!(count(&m, &inv, &e, SlotRef::AnvilLeft), Some(1));
  }

  #[test]
  fn r401_a_take_wears_the_anvil_on_a_twelve_percent_roll() {
    let mut worn = false;
    for seed in 0..200 {
      let mut m = anvil_menu();
      let (mut inv, mut e, _) = fixture();
      *inv.slot_mut(0) = Some(sword());
      move_to(&mut m, &mut inv, &mut e, 0, SlotRef::AnvilLeft);
      m.set_anvil_name("Blade");
      let mut rng = Rng::new(seed);
      let taken = run(
        &mut m,
        &mut inv,
        &mut e,
        &mut rng,
        ClickAction::Primary(SlotRef::AnvilResult),
      );
      worn |= taken.anvil_wear;
    }
    assert!(worn, "some seed of 200 wears the anvil (L3059)");
  }

  #[test]
  fn r401_the_smithing_upgrade_needs_its_template_in_the_menu() {
    let pos = BlockPos::new(0, 64, 0);
    let mut m = Menu::smithing_table(pos);
    let (mut inv, mut e, _) = fixture();
    let diamond = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let pick = stack(diamond, 1);
    *inv.slot_mut(0) = Some(pick);
    *inv.slot_mut(1) = Some(stack(ItemKind::NetheriteIngot, 1));
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::SmithBase);
    move_to(&mut m, &mut inv, &mut e, 1, SlotRef::SmithAddition);
    assert_eq!(
      m.stack(SlotRef::SmithResult, &inv, &e, content()),
      None,
      "no template, no upgrade"
    );
    let template = ItemKind::NetheriteUpgradeSmithingTemplate;
    *inv.slot_mut(2) = Some(stack(template, 1));
    move_to(&mut m, &mut inv, &mut e, 2, SlotRef::SmithTemplate);
    let taken = act(&mut m, &mut inv, &mut e, ClickAction::Primary(
      SlotRef::SmithResult,
    ));
    assert_eq!(taken.levels, 0, "the smithing table costs no levels");
    let held = m.cursor.clone().expect("the upgrade is on the cursor");
    assert_eq!(
      held.def(content()).kind,
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Netherite)
    );
    assert_eq!(count(&m, &inv, &e, SlotRef::SmithTemplate), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::SmithBase), None);
  }

  #[test]
  fn r431_a_trade_click_moves_the_items_and_gives_orbs() {
    // [L3172] 32 Rotten Flesh for 1 Emerald, and the orbs of the trade
    // (L3128, 3 to 6).
    let c = content();
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    let list = TradeList::new(
      Profession::Cleric,
      terms.home,
      terms.switches,
      c,
      &mut Rng::new(3),
    );
    let rotten = ItemKind::Food(FoodKind::RottenFlesh);
    let index = list
      .offers()
      .iter()
      .position(|o| o.wants().def(c).kind == rotten)
      .expect("the Cleric's first pool holds the trade");
    let mut m = Menu::trading(EntityId(7), list, terms);
    let mut inv = PlayerInventory::new();
    assert!(inv.insert(stack(rotten, 32), c).is_none());
    let mut e = BlockEntities::new();
    let result =
      act(&mut m, &mut inv, &mut e, ClickAction::Trade { index });
    assert!((3..=6).contains(&result.xp), "orbs {}", result.xp);
    assert_eq!(inv.count(c.items.id(rotten)), 0);
    assert_eq!(inv.count(c.items.id(ItemKind::Emerald)), 1);
  }

  #[test]
  fn r431_a_trade_click_on_another_menu_does_nothing() {
    let mut m = Menu::crafting_table();
    let mut inv = PlayerInventory::new();
    let mut e = BlockEntities::new();
    let before = m.clone();
    let result =
      act(&mut m, &mut inv, &mut e, ClickAction::Trade { index: 0 });
    assert_eq!(result.xp, 0);
    assert_eq!(m, before);
  }

  /// The iron helmet of a kit (R666).
  fn kit_helmet() -> ItemStack {
    use haiku_content::{ArmorMaterial, ArmorPiece};
    stack(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 1)
      .with_vanishing(content())
  }

  #[test]
  fn r666_the_anvil_repairs_and_names_the_helmet_of_a_kit() {
    let mut m = anvil_menu();
    let (mut inv, mut e, _) = fixture();
    let mut worn = kit_helmet();
    worn.damage = 50;
    *inv.slot_mut(0) = Some(worn);
    *inv.slot_mut(1) = Some(stack(ItemKind::IronIngot, 2));
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::AnvilLeft);
    move_to(&mut m, &mut inv, &mut e, 1, SlotRef::AnvilRight);
    m.set_anvil_name("Mine");
    let out = m
      .stack(SlotRef::AnvilResult, &inv, &e, content())
      .expect("it is worked as any other");
    assert!(out.damage < 50 && out.vanishes_on_death());
    assert_eq!(out.name.as_deref(), Some("Mine"));
  }

  #[test]
  fn r666_the_enchanting_table_takes_no_cursed_helmet() {
    // [R333]: no item that has an enchantment, and a curse is one.
    let c = content();
    let mut m = Menu::enchanting(15, 7);
    let (mut inv, mut e, _) = fixture();
    *inv.slot_mut(0) = Some(kit_helmet());
    move_to(&mut m, &mut inv, &mut e, 0, SlotRef::EnchantItem);
    assert_eq!(m.stack(SlotRef::EnchantItem, &inv, &e, c), None);
    for slot in 1..=3 {
      assert!(m.enchant_offer(slot).is_none(), "no offer {slot}");
    }
  }

  #[test]
  fn r535_two_damaged_pieces_of_a_kit_in_a_grid_repair_nothing() {
    let mut m = Menu::crafting_table();
    let (mut inv, mut e, _) = fixture();
    for (i, slot) in [0usize, 1].into_iter().enumerate() {
      let mut piece = kit_helmet();
      piece.damage = 30;
      *inv.slot_mut(slot) = Some(piece);
      move_to(&mut m, &mut inv, &mut e, slot, SlotRef::Grid(i));
    }
    assert_eq!(
      m.stack(SlotRef::GridResult, &inv, &e, content()),
      None,
      "no recipe repairs by crafting"
    );
  }

  /// The take of a full stack of `kind` from the catalogue (R561).
  fn take_whole(kind: ItemKind) -> ClickAction {
    ClickAction::CreativeTake {
      item: content().items.id(kind),
      whole: true,
    }
  }

  #[test]
  fn r561_a_take_puts_a_full_stack_on_the_cursor() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    let diamond = c.items.id(ItemKind::Diamond);
    let taken =
      run(&mut m, &mut inv, &mut e, &mut rng, take_whole(ItemKind::Diamond));
    assert_eq!(m.cursor, Some(ItemStack::new(diamond, 64, c)));
    assert!(taken.dropped.is_empty(), "a take drops nothing");
    assert_eq!((taken.xp, taken.levels), (0, 0));
    // An item that does not stack is taken as its stack of one.
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    run(&mut m, &mut inv, &mut e, &mut rng, take_whole(sword));
    assert_eq!(m.cursor, Some(stack(sword, 1)));
    assert_eq!(inv, PlayerInventory::new(), "nothing left or met a slot");
  }

  #[test]
  fn r561_a_take_of_one_puts_one_item_on_the_cursor() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    let diamond = c.items.id(ItemKind::Diamond);
    let one = ClickAction::CreativeTake {
      item: diamond,
      whole: false,
    };
    run(&mut m, &mut inv, &mut e, &mut rng, one);
    assert_eq!(m.cursor, Some(ItemStack::new(diamond, 1, c)));
    assert_eq!(inv, PlayerInventory::new());
  }

  #[test]
  fn r561_a_take_replaces_what_the_cursor_held() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    m.cursor = Some(stack(ItemKind::Stick, 5));
    let taken =
      run(&mut m, &mut inv, &mut e, &mut rng, take_whole(ItemKind::Diamond));
    assert_eq!(m.cursor, Some(stack(ItemKind::Diamond, 64)));
    assert!(taken.dropped.is_empty(), "the sticks are not thrown out");
    assert_eq!(inv, PlayerInventory::new(), "nor put into a slot");
  }

  #[test]
  fn r561_a_take_does_nothing_on_another_menu() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::inventory();
    run(&mut m, &mut inv, &mut e, &mut rng, take_whole(ItemKind::Diamond));
    let stow = ClickAction::CreativeStow {
      item: c.items.id(ItemKind::Diamond),
    };
    run(&mut m, &mut inv, &mut e, &mut rng, stow);
    assert_eq!(m.cursor, None);
    assert_eq!(inv, PlayerInventory::new());
  }

  #[test]
  fn r561_a_potion_taken_is_a_water_potion() {
    use haiku_content::{PotionBase, PotionTier, PotionType};
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    run(&mut m, &mut inv, &mut e, &mut rng, take_whole(ItemKind::Potion));
    let held = m.cursor.clone().expect("the potion is on the cursor");
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    assert_eq!(held.count, 1, "a potion stacks to one");
    assert_eq!(held.potion, Some(water));
  }

  #[test]
  fn r561_a_stow_tops_up_a_matching_stack_then_fills_the_first_empty_slot()
  {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    *inv.slot_mut(2) = Some(stack(ItemKind::Stick, 10));
    let stow = ClickAction::CreativeStow {
      item: c.items.id(ItemKind::Stick),
    };
    run(&mut m, &mut inv, &mut e, &mut rng, stow);
    assert_eq!(inv.slot(2).map(|s| s.count), Some(64), "topped up");
    assert_eq!(inv.slot(0).map(|s| s.count), Some(10), "the rest");
    assert_eq!(inv.slot(1), None);
    for main in PlayerInventory::MAIN {
      assert!(inv.slot(main).is_none(), "main slot {main} stays empty");
    }
    assert_eq!(m.cursor, None, "the cursor is untouched");
  }

  #[test]
  fn r561_a_stow_into_a_full_hotbar_changes_nothing() {
    let c = content();
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    for slot in PlayerInventory::HOTBAR {
      *inv.slot_mut(slot) = Some(stack(PLANKS, 64));
    }
    let before = inv.clone();
    let stow = ClickAction::CreativeStow {
      item: c.items.id(ItemKind::Stick),
    };
    let stowed = run(&mut m, &mut inv, &mut e, &mut rng, stow);
    assert_eq!(inv, before, "no room: the stack is let go");
    assert_eq!(m.cursor, None);
    assert!(stowed.dropped.is_empty(), "and it is not thrown out");
  }

  #[test]
  fn r561_a_shift_click_on_a_hotbar_slot_of_the_creative_menu_moves_nothing()
  {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    *inv.slot_mut(0) = Some(stack(ItemKind::Stick, 3));
    let before = inv.clone();
    let quick = ClickAction::QuickMove(SlotRef::Player(0));
    run(&mut m, &mut inv, &mut e, &mut rng, quick);
    assert_eq!(inv, before, "the screen shows no other side");
    assert_eq!(m.cursor, None);
  }

  #[test]
  fn r561_the_usual_clicks_work_on_the_hotbar_of_the_creative_menu() {
    let (mut inv, mut e, mut rng) = fixture();
    let mut m = Menu::creative();
    run(&mut m, &mut inv, &mut e, &mut rng, take_whole(ItemKind::Diamond));
    let one = ClickAction::Secondary(SlotRef::Player(4));
    run(&mut m, &mut inv, &mut e, &mut rng, one);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(4)), Some(1));
    let rest = ClickAction::Primary(SlotRef::Player(5));
    run(&mut m, &mut inv, &mut e, &mut rng, rest);
    assert_eq!(count(&m, &inv, &e, SlotRef::Player(5)), Some(63));
    assert_eq!(m.cursor, None);
    // A number key and the off-hand key swap a hotbar slot as in any
    // window, though the off-hand is no slot of this menu.
    let swap = ClickAction::HotbarSwap {
      slot: SlotRef::Player(5),
      hotbar: 0,
    };
    run(&mut m, &mut inv, &mut e, &mut rng, swap);
    assert_eq!(inv.slot(0).map(|s| s.count), Some(63));
    let off = ClickAction::OffhandSwap(SlotRef::Player(4));
    run(&mut m, &mut inv, &mut e, &mut rng, off);
    let offhand = inv.slot(PlayerInventory::OFFHAND);
    assert_eq!(offhand.map(|s| s.count), Some(1));
    assert!(inv.slot(4).is_none(), "the one diamond moved to the off-hand");
  }

  /// `m` with each stack put into its slot by two clicks, and the player
  /// slots after that (R572).
  fn r572_loaded(
    mut m: Menu,
    items: Vec<(ItemStack, SlotRef)>,
  ) -> (Menu, PlayerInventory) {
    let (mut inv, mut e, _) = fixture();
    for (i, (item, to)) in items.into_iter().enumerate() {
      *inv.slot_mut(i) = Some(item);
      move_to(&mut m, &mut inv, &mut e, i, to);
    }
    assert!(m.cursor.is_none(), "every stack is in its slot");
    (m, inv)
  }

  /// `n` red banners.
  fn red_banners(n: u8) -> ItemStack {
    let red = haiku_content::DyeColor::Red;
    stack(ItemKind::Block(BlockKind::Banner(red)), n)
  }

  /// `n` white dyes.
  fn white_dyes(n: u8) -> ItemStack {
    stack(ItemKind::Dye(haiku_content::DyeColor::White), n)
  }

  /// A Loom with `banners` red banners and `dyes` white dyes, put in by
  /// shift-click, and its first pattern chosen.
  fn loom_with(
    banners: u8,
    dyes: u8,
  ) -> (Menu, PlayerInventory, BlockEntities) {
    let (mut inv, mut e, _) = fixture();
    let mut menu = Menu::loom();
    *inv.slot_mut(0) = Some(red_banners(banners));
    *inv.slot_mut(1) = Some(white_dyes(dyes));
    for i in [0, 1] {
      let a = ClickAction::QuickMove(SlotRef::Player(i));
      act(&mut menu, &mut inv, &mut e, a);
    }
    let first = ClickAction::Choose { index: 0 };
    act(&mut menu, &mut inv, &mut e, first);
    (menu, inv, e)
  }

  #[test]
  fn r652_a_shift_click_sends_each_thing_to_its_slot_of_the_loom() {
    use haiku_content::PatternItem;
    let (mut menu, mut inv, mut e) = loom_with(3, 5);
    let sheet = stack(ItemKind::BannerPattern(PatternItem::Globe), 1);
    *inv.slot_mut(2) = Some(sheet.clone());
    *inv.slot_mut(3) = Some(stack(ItemKind::Stick, 1));
    for i in [2, 3] {
      let a = ClickAction::QuickMove(SlotRef::Player(i));
      act(&mut menu, &mut inv, &mut e, a);
    }
    let c = content();
    let held = |s| menu.stack(s, &inv, &e, c);
    assert_eq!(held(SlotRef::WeaveBanner), Some(red_banners(3)));
    assert_eq!(held(SlotRef::WeaveDye), Some(white_dyes(5)));
    assert_eq!(held(SlotRef::WeavePattern), Some(sheet));
    assert!(inv.slot(3).is_none(), "a stick goes to the other row");
    for (slot, wrong) in [
      (SlotRef::WeaveBanner, white_dyes(1)),
      (SlotRef::WeaveDye, red_banners(1)),
      (SlotRef::WeavePattern, white_dyes(1)),
      (SlotRef::WeaveResult, red_banners(1)),
    ] {
      assert!(!menu.accepts(slot, &wrong, c), "{slot:?}");
    }
  }

  #[test]
  fn r652_a_click_takes_one_banner_and_more_onto_the_same() {
    let (mut menu, mut inv, mut e) = loom_with(3, 2);
    let take = ClickAction::Primary(SlotRef::WeaveResult);
    let out = act(&mut menu, &mut inv, &mut e, take.clone());
    assert_eq!(out.woven, 1);
    let one = menu.cursor.clone().expect("a banner");
    assert_eq!((one.count, one.arms.map(|a| a.count())), (1, Some(1)));
    let out = act(&mut menu, &mut inv, &mut e, take.clone());
    assert_eq!(out.woven, 1);
    assert_eq!(menu.cursor.as_ref().map(|s| s.count), Some(2));
    // The dye is used up, and one banner is left.
    let out = act(&mut menu, &mut inv, &mut e, take);
    assert_eq!(out.woven, 0);
    assert_eq!(menu.cursor.as_ref().map(|s| s.count), Some(2));
    let back = menu.close(&mut inv, content());
    assert!(back.is_empty(), "all has room");
    let counts: Vec<u8> = (0..36)
      .filter_map(|i| inv.slot(i))
      .map(|s| s.count)
      .collect();
    assert_eq!(counts, vec![2, 1], "the woven ones and the plain one");
  }

  #[test]
  fn r652_a_shift_click_weaves_as_many_as_banner_and_dye_allow() {
    let (mut menu, mut inv, mut e) = loom_with(4, 9);
    let all = ClickAction::QuickMove(SlotRef::WeaveResult);
    let out = act(&mut menu, &mut inv, &mut e, all.clone());
    assert_eq!(out.woven, 4);
    let c = content();
    let dye = menu.stack(SlotRef::WeaveDye, &inv, &e, c);
    assert_eq!(dye, Some(white_dyes(5)));
    let made = inv.slot(0).expect("they lie in the inventory");
    assert_eq!((made.count, made.arms.is_some()), (4, true));
    let out = act(&mut menu, &mut inv, &mut e, all);
    assert_eq!(out.woven, 0, "no banner is left");
  }

  #[test]
  fn r652_the_loom_weaves_nothing_into_a_full_inventory() {
    let (mut menu, mut inv, mut e) = loom_with(2, 2);
    for i in 0..36 {
      *inv.slot_mut(i) = Some(stack(ItemKind::Stick, 64));
    }
    let all = ClickAction::QuickMove(SlotRef::WeaveResult);
    assert_eq!(act(&mut menu, &mut inv, &mut e, all).woven, 0);
    let c = content();
    let banner = menu.stack(SlotRef::WeaveBanner, &inv, &e, c);
    assert_eq!(banner, Some(red_banners(2)), "nothing is used");
    // Closed, it gives back what found no room, to be dropped.
    assert_eq!(menu.close(&mut inv, c).len(), 2);
  }

  /// The four stations that show a result, each with its result slot: a
  /// repair, a netherite upgrade, a disenchanting and a map copy (R572).
  fn r572_stations() -> Vec<(Menu, PlayerInventory, SlotRef)> {
    use haiku_content::Enchantment;
    let mut worn = sword();
    worn.damage = 100;
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let template = ItemKind::NetheriteUpgradeSmithingTemplate;
    let sharp = sword()
      .with_enchants(vec![(Enchantment::Sharpness, 1)], content());
    let table = Menu::smithing_table(BlockPos::new(0, 64, 0));
    let (anvil, anvil_inv) = r572_loaded(
      anvil_menu(),
      vec![
        (worn, SlotRef::AnvilLeft),
        (stack(ItemKind::IronIngot, 2), SlotRef::AnvilRight),
      ],
    );
    let (smith, smith_inv) = r572_loaded(
      table,
      vec![
        (stack(pick, 1), SlotRef::SmithBase),
        (stack(ItemKind::NetheriteIngot, 1), SlotRef::SmithAddition),
        (stack(template, 1), SlotRef::SmithTemplate),
      ],
    );
    let (grind, grind_inv) =
      r572_loaded(Menu::grindstone(), vec![(sharp, SlotRef::GrindTop)]);
    let (cart, cart_inv) = r572_loaded(
      Menu::cartography_table(),
      vec![
        (stack(ItemKind::FilledMap, 1), SlotRef::CartMap),
        (stack(ItemKind::EmptyMap, 2), SlotRef::CartOther),
      ],
    );
    vec![
      (anvil, anvil_inv, SlotRef::AnvilResult),
      (smith, smith_inv, SlotRef::SmithResult),
      (grind, grind_inv, SlotRef::GrindResult),
      (cart, cart_inv, SlotRef::CartResult),
    ]
  }

  #[test]
  fn r572_other_gestures_leave_a_station_result_alone() {
    // Before R572 each of these gestures wrote the result slot, which
    // `Menu::write` refuses with a panic.
    for (m, inv, result) in r572_stations() {
      let mut e = BlockEntities::new();
      assert!(count(&m, &inv, &e, result).is_some(), "{result:?} shows");
      let gestures = [
        ClickAction::Secondary(result),
        ClickAction::HotbarSwap {
          slot: result,
          hotbar: 8,
        },
        ClickAction::OffhandSwap(result),
        ClickAction::Drop {
          slot: result,
          whole: false,
        },
        ClickAction::Drop {
          slot: result,
          whole: true,
        },
      ];
      for gesture in gestures {
        let (mut menu, mut slots) = (m.clone(), inv.clone());
        let out = act(&mut menu, &mut slots, &mut e, gesture.clone());
        assert_eq!(menu, m, "{gesture:?} changed the station");
        assert_eq!(slots, inv, "{gesture:?} changed the player slots");
        assert!(out.dropped.is_empty(), "{gesture:?} dropped a stack");
        assert_eq!(out.thrown, None, "{gesture:?} threw a stack out");
        assert_eq!(out.levels, 0, "{gesture:?} cost levels");
      }
    }
  }

  #[test]
  fn r572_the_swap_keys_do_nothing_on_an_empty_station_result() {
    // The station is empty and so are the hotbar slot and the off hand.
    let pos = BlockPos::new(0, 64, 0);
    let stations = [
      (Menu::anvil(pos), SlotRef::AnvilResult),
      (Menu::smithing_table(pos), SlotRef::SmithResult),
      (Menu::grindstone(), SlotRef::GrindResult),
      (Menu::cartography_table(), SlotRef::CartResult),
    ];
    for (m, result) in stations {
      let gestures = [
        ClickAction::HotbarSwap {
          slot: result,
          hotbar: 0,
        },
        ClickAction::OffhandSwap(result),
      ];
      for gesture in gestures {
        let mut menu = m.clone();
        let (mut inv, mut e, _) = fixture();
        act(&mut menu, &mut inv, &mut e, gesture.clone());
        assert_eq!(menu, m, "{gesture:?} changed the station");
        assert_eq!(inv, PlayerInventory::new(), "{gesture:?} moved a stack");
      }
    }
  }

  #[test]
  fn r572_a_map_copy_that_does_not_fit_whole_is_not_taken() {
    let (mut m, mut inv) = r572_loaded(
      Menu::cartography_table(),
      vec![
        (stack(ItemKind::FilledMap, 1), SlotRef::CartMap),
        (stack(ItemKind::EmptyMap, 8), SlotRef::CartOther),
      ],
    );
    let mut e = BlockEntities::new();
    // Room for 4 of the 9 maps: one stack of 60, and no empty slot.
    *inv.slot_mut(0) = Some(stack(ItemKind::FilledMap, 60));
    for i in 1..PlayerInventory::MAIN.end {
      *inv.slot_mut(i) = Some(stack(ItemKind::Stick, 64));
    }
    let before = inv.clone();
    let quick = ClickAction::QuickMove(SlotRef::CartResult);
    act(&mut m, &mut inv, &mut e, quick.clone());
    assert_eq!(inv, before, "no map is given for nothing");
    assert_eq!(count(&m, &inv, &e, SlotRef::CartMap), Some(1));
    assert_eq!(count(&m, &inv, &e, SlotRef::CartOther), Some(8));
    // With one empty slot the copy fits, and the inputs are used.
    *inv.slot_mut(1) = None;
    act(&mut m, &mut inv, &mut e, quick);
    assert_eq!(inv.slot(0).map(|s| s.count), Some(64));
    assert_eq!(inv.slot(1).map(|s| s.count), Some(5));
    assert_eq!(count(&m, &inv, &e, SlotRef::CartMap), None);
    assert_eq!(count(&m, &inv, &e, SlotRef::CartOther), None);
  }
}
