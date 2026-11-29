//! The slot click rules of `Menu::click` (Spec 12.4 (L5516)).
//!
//! Function-only file serving `Menu` (architecture section 2, R34).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::Rng;

use crate::player_inventory::armor_slot;
use crate::{
  BlockEntities, ClickAction, ClickResult, CraftMatch, ItemStack, Menu,
  MenuKind, PlayerInventory, SlotRef,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hotbar keys reach slots 0 to 8 (Spec 12.4 (L5516)).
const HOTBAR_KEYS: u8 = 9;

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
    xp: 0,
    crafted: None,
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
    ClickAction::DropCursor { whole } => drop_cursor(menu, whole, &mut out),
    ClickAction::Choose { index } => choose(menu, index, c),
  }
  menu.refresh(c);
  if menu.output_count(e) < output_before {
    out.xp = menu.furnace_mut(e).take_xp(rng);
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
  if s == SlotRef::StonecutterOutput {
    stonecut_to_cursor(menu, inv, e, c, out);
    return;
  }
  match (menu.cursor, menu.read(s, inv, e, c)) {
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

/// Right click: pick up half (rounded up) or put down one. The
/// stonecutter output is taken by the primary click and by shift-click
/// only (Spec 7.3), so a right click on it does nothing.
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
  if s == SlotRef::StonecutterOutput {
    return;
  }
  match (menu.cursor, menu.read(s, inv, e, c)) {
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
  let Some(st) = menu.read(s, inv, e, c) else {
    return;
  };
  for stage in quick_targets(menu, s, &st, inv, c) {
    let left = move_into(menu, st, &stage, inv, e, c);
    if left != Some(st) {
      menu.write(s, inv, e, left);
      return;
    }
  }
}

/// Swaps slot `s` with player slot `pi` (a hotbar key or the
/// off-hand key). An output moves into `pi` only when `pi` is empty.
fn swap_with(
  menu: &mut Menu,
  s: SlotRef,
  pi: usize,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if s == SlotRef::Player(pi) {
    return;
  }
  let held = inv.slot(pi).copied();
  match s {
    SlotRef::GridResult => {
      if let (None, Some(m)) = (held, menu.result()) {
        *inv.slot_mut(pi) = Some(m.result);
        finish_craft(menu, &m, inv, c, out);
      }
    }
    SlotRef::FurnaceOutput => {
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
      if let Some(h) = held {
        if !menu.accepts(s, &h, c) || h.count > menu.limit(s, &h, c) {
          return;
        }
      }
      let src = menu.read(s, inv, e, c);
      menu.write(s, inv, e, held);
      *inv.slot_mut(pi) = src;
    }
  }
}

/// The drop key over a slot with an empty cursor: one item, or the
/// whole stack. Over the crafting output it crafts once and drops
/// the result.
fn drop_from(
  menu: &mut Menu,
  s: SlotRef,
  whole: bool,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
  out: &mut ClickResult,
) {
  if menu.cursor.is_some() {
    return;
  }
  if s == SlotRef::GridResult {
    if let Some(m) = menu.result() {
      out.dropped.push(m.result);
      finish_craft(menu, &m, inv, c, out);
    }
    return;
  }
  if s == SlotRef::StonecutterOutput {
    if let Some(result) = menu.read(s, inv, e, c) {
      out.dropped.push(result);
      stonecut_use(menu, inv, e, c);
    }
    return;
  }
  let Some(st) = menu.read(s, inv, e, c) else {
    return;
  };
  let n = if whole { st.count } else { 1 };
  out.dropped.push(take(menu, s, n, inv, e, c));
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
  let Some(mut cur) = menu.cursor else {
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

/// A drag: spreads the cursor evenly (left button) or one per slot
/// (right button) over the slots that can take it, at most one slot
/// per cursor item; the rest stays on the cursor.
fn spread(
  menu: &mut Menu,
  slots: &[SlotRef],
  one: bool,
  inv: &mut PlayerInventory,
  e: &mut BlockEntities,
  c: &Content,
) {
  for &s in slots {
    menu.check(s);
  }
  let Some(cur) = menu.cursor else {
    return;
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
    return;
  }
  let share = if one {
    1
  } else {
    cur.count / u8::try_from(eligible.len()).expect("at most 64 slots")
  };
  let mut left = cur.count;
  for s in eligible {
    let have = menu.read(s, inv, e, c);
    let base = have.map_or(0, |st| st.count);
    let add = share.min(menu.limit(s, &cur, c) - base).min(left);
    if add == 0 {
      continue;
    }
    let placed = match have {
      None => ItemStack { count: add, ..cur },
      Some(st) => ItemStack {
        count: st.count + add,
        ..st
      },
    };
    menu.write(s, inv, e, Some(placed));
    left -= add;
  }
  menu.cursor = (left > 0).then_some(ItemStack { count: left, ..cur });
}

/// A click outside the window: drops one item or the whole cursor.
fn drop_cursor(menu: &mut Menu, whole: bool, out: &mut ClickResult) {
  let Some(mut cur) = menu.cursor else {
    return;
  };
  if whole || cur.count == 1 {
    menu.cursor = None;
    out.dropped.push(cur);
  } else {
    out.dropped.push(cur.split(1));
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
  let merged = match menu.cursor {
    None => m.result,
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
    let left = move_into(menu, m.result, &dests, inv, e, c);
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

/// Chooses option `index` of the stonecutter input. An index past the
/// input's options, or no input, does nothing; so does any other menu.
fn choose(menu: &mut Menu, index: usize, c: &Content) {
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
  let room = match menu.cursor {
    None => result.max_stack(c),
    Some(cur) if cur.stacks_with(&result) => {
      cur.max_stack(c) - cur.count
    }
    Some(_) => return,
  };
  let onto = result.count.min(room);
  if onto > 0 {
    menu.cursor = Some(match menu.cursor {
      None => ItemStack {
        count: onto,
        ..result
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
  let cur = menu.cursor.expect("put moves items off a filled cursor");
  let placed = match menu.read(s, inv, e, c) {
    None => ItemStack { count: n, ..cur },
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
  let cur = menu.cursor.expect("pull_to_cursor needs a cursor stack");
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
    menu.write(d, inv, e, Some(ItemStack { count: n, ..rest }));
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
    let reverse =
      matches!(s, SlotRef::Container { .. }) || s == SlotRef::FurnaceOutput;
    return vec![to_player(reverse)];
  };
  let storage = PlayerInventory::HOTBAR.start..PlayerInventory::MAIN.end;
  let other_row = if PlayerInventory::MAIN.contains(&i) {
    hotbar()
  } else {
    main()
  };
  match menu.kind {
    MenuKind::Inventory if !storage.contains(&i) => vec![to_player(false)],
    MenuKind::Inventory => {
      let mut stages = Vec::new();
      if let Some((piece, _)) = st.def(c).armor {
        let slot = armor_slot(piece);
        if inv.slot(slot).is_none() {
          stages.push(vec![SlotRef::Player(slot)]);
        }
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
    MenuKind::Furnace(station) => {
      if c.cooking.find(station.kind(), st.item).is_some() {
        vec![vec![SlotRef::FurnaceInput]]
      } else if st.def(c).fuel_ticks > 0 {
        vec![vec![SlotRef::FurnaceFuel]]
      } else {
        vec![other_row]
      }
    }
    MenuKind::Chest { .. } => {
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
  use crate::{BlockEntity, Container, Furnace};
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, CookingStation, ItemKind, RockKind,
    WoodType,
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
    e.insert(p, BlockEntity::Furnace(f));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(20));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(16));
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
    assert_eq!(m.cursor.map(|s| s.def(c).kind), Some(ItemKind::Stick));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(4));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(1));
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
      m.cursor.map(|s| (s.def(c).kind, s.count)),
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
    assert_eq!(m.cursor.map(|s| s.count), Some(8));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(6));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(2));
    let again = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Primary(SlotRef::FurnaceOutput),
    );
    assert_eq!(again.xp, 0);
    assert_eq!(m.cursor.map(|s| s.count), Some(3));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(4));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(64));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(1));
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
    assert_eq!(m.cursor.map(|s| s.count), Some(2));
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
    assert_eq!(one.dropped.iter().map(|s| s.count).sum::<u8>(), 1);
    let all = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::Drop { slot, whole: true },
    );
    assert_eq!(all.dropped.iter().map(|s| s.count).sum::<u8>(), 4);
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
    assert!(r.dropped.is_empty());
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
    assert_eq!(r.dropped.len(), 1);
    assert_eq!(r.dropped[0].count, 4);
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
    assert_eq!(one.dropped[0].count, 1);
    assert_eq!(m.cursor.map(|s| s.count), Some(2));
    let all = run(
      &mut m,
      &mut inv,
      &mut e,
      &mut rng,
      ClickAction::DropCursor { whole: true },
    );
    assert_eq!(all.dropped[0].count, 2);
    assert_eq!(m.cursor, None);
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
      m.cursor.map(|s| (s.def(c).kind, s.count)),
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
    assert_eq!(m.cursor.map(|s| s.count), Some(2));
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
      m.cursor.map(|s| s.def(c).kind),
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
    m.cursor = Some(stick);
    act(
      &mut m,
      &mut inv,
      &mut e,
      ClickAction::Primary(SlotRef::StonecutterInput),
    );
    assert_eq!(m.cursor, Some(stick));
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
}
