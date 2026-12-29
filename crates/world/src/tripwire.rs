//! Tripwire strings and Tripwire Hooks: a string between two hooks is
//! triggered by an entity that touches it, and a hook outputs 15 while its
//! line is triggered (Spec 5.8.7; R311).
//!
//! A hook faces along its line (APPROX: the spec gives no line direction),
//! and the line runs from it through strings to the hook at its other end,
//! which faces back. The hooks are at most 42 apart (L2216), so a run looks
//! at most 42 cells on. A string holds its axis, its `Powered` flag (its
//! trigger), its `Disarmed` flag (shears), and its `Touched` flag (contact
//! at the last settle). A touched, armed string on a line is powered and
//! schedules its recheck 10 ticks on (L2217). At a recheck a string still
//! touched stays powered for 10 more ticks, and any other string is
//! released. A hook's output is read from its line, so it keeps no state.
//! A change to a string or hook queues the hooks of its line, so the dust
//! beside a hook follows the change.
//!
//! The two hooks click when their line comes on and when it goes off, by
//! `WorldEvent::PartMoved` (L6277; R612). APPROX: each at its own place,
//! since they may stand 42 apart, and none when the line is broken.
//!
//! Gaps: the use that places a string (R311), so `link_tripwire` is the only
//! way to make a line; a broken hook leaves its strings in place, inert
//! (the spec names no rule for it); the particles, and the sounds of a
//! string that is strung or parted (L6277).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone::MAX_POWER;
use crate::switch;
use crate::tripwire_link_error::TripwireLinkError;
use crate::World;
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The longest distance between two hooks of one line: 42 (L2216, R311), so
/// at most 41 strings lie between them.
pub(crate) const MAX_SPAN: u32 = 42;

/// Ticks between the rechecks of a powered string: 10 ticks, 0.5 s
/// (L2217, R311).
pub(crate) const RECHECK_TICKS: u32 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `pos` holds a Tripwire string.
fn is_string(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::Tripwire)
}

/// Whether `pos` holds a Tripwire Hook (R311). Dust joins a hook beside it
/// as it joins a source.
pub(crate) fn is_hook(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::TripwireHook)
}

/// The direction a hook in state `s` faces, which is its line (R311).
fn facing_dir(w: &World, s: BlockStateId) -> Direction {
  let index = w.value(s, PropertyKey::HorizontalFacing);
  Direction::HORIZONTAL[usize::from(index)]
}

/// The direction of the line of a string whose axis value is `axis`: 0 is
/// x (east), 1 is z (south) (R311).
fn axis_dir(axis: u8) -> Direction {
  if axis == 0 {
    Direction::East
  } else {
    Direction::South
  }
}

/// The facing of the hook at `pos`, or `None` when `pos` holds no hook or
/// lies in an unloaded chunk.
fn hook_facing(w: &World, pos: BlockPos) -> Option<Direction> {
  let s = w.block(pos)?;
  if w.kind_of(s) != BlockKind::TripwireHook {
    return None;
  }
  Some(facing_dir(w, s))
}

/// Walks from `from` toward `d` through strings to the hook that ends the
/// run, which must face back along the run. Returns the strings passed, and
/// the hook. `None` when the run ends at anything else, or when no hook lies
/// within `MAX_SPAN` cells (R311).
fn run(
  w: &World,
  from: BlockPos,
  d: Direction,
) -> Option<(Vec<BlockPos>, BlockPos)> {
  let mut strings = Vec::new();
  let mut at = from;
  for _ in 0..MAX_SPAN {
    at = at.offset(d);
    if is_string(w, at) {
      strings.push(at);
      continue;
    }
    let s = w.block(at)?;
    let faces_back = w.kind_of(s) == BlockKind::TripwireHook
      && facing_dir(w, s) == d.opposite();
    return faces_back.then_some((strings, at));
  }
  None
}

/// The line through the string at `pos` (R311): its strings, including
/// `pos`, and the two hooks at its ends. `None` when `pos` holds no string,
/// or when a run on either side does not end at a hook facing back, or the
/// hooks lie more than `MAX_SPAN` apart.
pub(crate) fn line_of(
  w: &World,
  pos: BlockPos,
) -> Option<(Vec<BlockPos>, BlockPos, BlockPos)> {
  let s = w.block(pos)?;
  if w.kind_of(s) != BlockKind::Tripwire {
    return None;
  }
  let d = axis_dir(w.value(s, PropertyKey::HorizontalAxis));
  let (ahead, far) = run(w, pos, d)?;
  let (behind, near) = run(w, pos, d.opposite())?;
  // Each run counts its hook's step, so the two hooks are this far apart.
  let apart = ahead.len() + behind.len() + 2;
  if apart as u32 > MAX_SPAN {
    return None;
  }
  let mut strings = behind;
  strings.push(pos);
  strings.extend(ahead);
  Some((strings, near, far))
}

/// The power that the hook at `pos` outputs (Spec 5.8.7; R311): 15 while a
/// string of its line is powered, else 0. A cell that holds no hook, or a
/// hook with no line, gives 0.
pub(crate) fn output(w: &World, pos: BlockPos) -> u8 {
  let Some(s) = w.block(pos) else {
    return 0;
  };
  if w.kind_of(s) != BlockKind::TripwireHook {
    return 0;
  }
  let Some((strings, _)) = run(w, pos, facing_dir(w, s)) else {
    return 0;
  };
  if is_lit(w, &strings) {
    MAX_POWER
  } else {
    0
  }
}

/// Whether one of the `strings` of a line is powered, so that its hooks
/// are on (R311).
fn is_lit(w: &World, strings: &[BlockPos]) -> bool {
  strings.iter().any(|&p| {
    w.block(p)
      .is_some_and(|t| w.value(t, PropertyKey::Powered) == 1)
  })
}

/// Has the hooks at `hooks` click as they come on, or as they go off
/// (L6277; R612).
fn click(w: &mut World, hooks: [BlockPos; 2], on: bool) {
  for hook in hooks {
    let s = w.block(hook).expect("a hook of a line is loaded");
    w.part_moved(hook.center(), s, on);
  }
}

/// Has the hooks of the line through the string at `pos` click when the
/// power that this string has just lost was the last of the line (R612).
fn click_off(w: &mut World, pos: BlockPos) {
  if let Some((strings, near, far)) = line_of(w, pos) {
    if !is_lit(w, &strings) {
      click(w, [near, far], false);
    }
  }
}

/// The block that the hook at `pos` is mounted on, which it powers strongly
/// (L2218; R311). `None` when `pos` holds no hook.
pub(crate) fn mount(w: &World, pos: BlockPos) -> Option<BlockPos> {
  let s = w.block(pos)?;
  if w.kind_of(s) != BlockKind::TripwireHook {
    return None;
  }
  Some(switch::mount(w, pos, s))
}

/// Writes `key` as `v` into the state `s` at `pos` when it differs, and
/// returns the state now there (R311).
fn set(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  key: PropertyKey,
  v: u8,
) -> BlockStateId {
  let next = w.with(s, key, v);
  if next != s {
    w.put(pos, next);
  }
  next
}

/// Settles the string at `pos` against the entities that touch it (Spec
/// 5.8.7; R311). The session calls this for each string that an entity
/// touches now or touched at the last tick. A touched, armed string on a
/// line is powered, and its recheck is due 10 ticks on (L2217). Returns
/// whether the string is powered after the call, and `false` for a cell
/// that holds no string.
pub(crate) fn settle(w: &mut World, pos: BlockPos, touched: bool) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::Tripwire {
    return false;
  }
  let s = set(w, pos, s, PropertyKey::Touched, u8::from(touched));
  let armed = w.value(s, PropertyKey::Disarmed) == 0;
  let powered = w.value(s, PropertyKey::Powered) == 1;
  if touched && armed && !powered {
    if let Some((strings, near, far)) = line_of(w, pos) {
      if !is_lit(w, &strings) {
        click(w, [near, far], true);
      }
      let on = w.with(s, PropertyKey::Powered, 1);
      w.put(pos, on);
      w.schedule_state(pos, on, RECHECK_TICKS);
      return true;
    }
  }
  powered
}

/// Rechecks the string at `pos` when its tick is due (Spec 5.8.7; R311). A
/// string still touched, and armed, stays powered for another 10 ticks
/// (L2217). Any other powered string is released, and its hooks follow.
/// A cell that holds no string does nothing.
pub(crate) fn release_tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::Tripwire {
    return;
  }
  let armed = w.value(s, PropertyKey::Disarmed) == 0;
  let touched = w.value(s, PropertyKey::Touched) == 1;
  let powered = w.value(s, PropertyKey::Powered) == 1;
  if armed && touched && powered {
    w.schedule_state(pos, s, RECHECK_TICKS);
    return;
  }
  if powered {
    let off = w.with(s, PropertyKey::Powered, 0);
    w.put(pos, off);
    click_off(w, pos);
  }
}

/// Disarms the string at `pos` with shears (Spec 5.8.7; R311). A disarmed
/// string never triggers, and it loses any power it had. Returns `false`
/// when `pos` holds no armed string, so the break goes on as usual.
pub(crate) fn disarm(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::Tripwire {
    return false;
  }
  if w.value(s, PropertyKey::Disarmed) == 1 {
    return false;
  }
  let powered = w.value(s, PropertyKey::Powered) == 1;
  let next = w.with(s, PropertyKey::Disarmed, 1);
  let next = w.with(next, PropertyKey::Powered, 0);
  w.put(pos, next);
  if powered {
    click_off(w, pos);
  }
  true
}

/// Links the hooks at `a` and `b` with an unpowered string across the cells
/// between them (Spec 5.8.7; R311). The hooks must lie in one horizontal
/// line, 1 to 42 apart (L2216), face each other along it, and have air
/// between them. A refused pair leaves the world as it was.
pub(crate) fn link(
  w: &mut World,
  a: BlockPos,
  b: BlockPos,
) -> Result<(), TripwireLinkError> {
  let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
  let (d, apart) = if dy == 0 && dz == 0 && dx != 0 {
    let d = if dx > 0 { Direction::East } else { Direction::West };
    (d, dx.unsigned_abs())
  } else if dy == 0 && dx == 0 && dz != 0 {
    let d = if dz > 0 { Direction::South } else { Direction::North };
    (d, dz.unsigned_abs())
  } else {
    return Err(TripwireLinkError::NotInLine);
  };
  if apart > MAX_SPAN {
    return Err(TripwireLinkError::TooFar(apart));
  }
  match hook_facing(w, a) {
    None => return Err(TripwireLinkError::NoHook(a)),
    Some(f) if f != d => return Err(TripwireLinkError::NotInLine),
    Some(_) => {}
  }
  match hook_facing(w, b) {
    None => return Err(TripwireLinkError::NoHook(b)),
    Some(f) if f != d.opposite() => {
      return Err(TripwireLinkError::NotInLine);
    }
    Some(_) => {}
  }
  let mut cells = Vec::new();
  let mut at = a;
  for _ in 1..apart {
    at = at.offset(d);
    if w.kind_at(at) != Some(BlockKind::Air) {
      return Err(TripwireLinkError::Blocked(at));
    }
    cells.push(at);
  }
  let axis = u8::from(!matches!(d, Direction::East | Direction::West));
  let string = w.state_of(BlockKind::Tripwire);
  let string = w.with(string, PropertyKey::HorizontalAxis, axis);
  for cell in cells {
    w.put(cell, string);
  }
  Ok(())
}

/// Queues the hooks of the line through the string or hook at `pos`, after
/// its cell changed (R311): the first hook met along each horizontal run of
/// strings. `World::write` calls this, so the dust beside a hook follows a
/// change of its line.
pub(crate) fn queue_hooks(w: &mut World, pos: BlockPos) {
  for d in Direction::HORIZONTAL {
    let mut at = pos;
    for _ in 0..MAX_SPAN {
      at = at.offset(d);
      if is_string(w, at) {
        continue;
      }
      if is_hook(w, at) {
        w.queue_updates(at);
      }
      break;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, moved, put_kind};
  use crate::{BreakContext, SetBlockFlags, WorldEvent};
  use haiku_content::AttachFace;

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// The index of `d` in `Direction::HORIZONTAL`.
  fn index_of(d: Direction) -> u8 {
    let i = Direction::HORIZONTAL
      .iter()
      .position(|&h| h == d)
      .expect("a horizontal facing");
    i as u8
  }

  /// Places a Tripwire Hook at `pos` on `face`, facing `d` along its line.
  fn hook_on(w: &mut World, pos: BlockPos, face: AttachFace, d: Direction) {
    let s = w.state_of(BlockKind::TripwireHook);
    let s = w.with(s, PropertyKey::AttachFace, face.index());
    let s = w.with(s, PropertyKey::HorizontalFacing, index_of(d));
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Places a Tripwire Hook on the grass at `pos` (a floor mount).
  fn floor_hook(w: &mut World, pos: BlockPos, d: Direction) {
    hook_on(w, pos, AttachFace::Floor, d);
  }

  /// Places a Tripwire Hook on a wall at `pos`, facing `d` away from it.
  fn wall_hook(w: &mut World, pos: BlockPos, d: Direction) {
    hook_on(w, pos, AttachFace::Wall, d);
  }

  /// Two floor hooks at (0, 64, 0) and (`apart`, 64, 0) facing each other
  /// along x, with the dust at (-1, 64, 0) beside the first hook.
  fn line_with_dust(w: &mut World, apart: i32) -> (BlockPos, BlockPos) {
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(apart, 64, 0);
    floor_hook(w, a, Direction::East);
    floor_hook(w, b, Direction::West);
    let dust = BlockPos::new(-1, 64, 0);
    put_kind(w, dust, BlockKind::RedstoneWire);
    (a, dust)
  }

  #[test]
  fn r311_a_string_triggers_when_touched_and_powers_the_hook() {
    let mut w = flat_world();
    let (a, dust) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    assert_eq!(output(&w, a), 0, "off before any contact");
    assert_eq!(w.power_at(dust), 0);
    let string = BlockPos::new(2, 64, 0);
    assert!(w.settle_tripwire(string, true), "the string is powered");
    assert_eq!(output(&w, a), 15, "the hook outputs 15");
    assert_eq!(w.power_at(dust), 15, "the dust beside it is powered");
  }

  #[test]
  fn r311_a_hook_stays_on_for_10_ticks_after_contact_ends() {
    let mut w = flat_world();
    let (a, dust) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    let string = BlockPos::new(2, 64, 0);
    w.settle_tripwire(string, true);
    w.settle_tripwire(string, false);
    run_ticks(&mut w, 9);
    assert_eq!(output(&w, a), 15, "still on 9 ticks after contact");
    run_ticks(&mut w, 1);
    assert_eq!(output(&w, a), 0, "released at the 10 tick recheck");
    assert_eq!(w.power_at(dust), 0, "and the dust follows");
  }

  #[test]
  fn r311_a_string_still_touched_rechecks_and_stays_powered() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    let string = BlockPos::new(2, 64, 0);
    w.settle_tripwire(string, true);
    run_ticks(&mut w, 25);
    assert_eq!(output(&w, a), 15, "held while touched past two rechecks");
    w.settle_tripwire(string, false);
    run_ticks(&mut w, 4);
    assert_eq!(output(&w, a), 15, "the next recheck is at 30");
    run_ticks(&mut w, 1);
    assert_eq!(output(&w, a), 0, "released at the recheck after the leave");
  }

  #[test]
  fn r311_an_untouched_string_gives_no_power() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    let string = BlockPos::new(2, 64, 0);
    assert!(!w.settle_tripwire(string, false), "no contact, no power");
    assert_eq!(output(&w, a), 0);
  }

  #[test]
  fn r311_a_hook_43_apart_is_refused() {
    let mut w = flat_world();
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(43, 64, 0);
    floor_hook(&mut w, a, Direction::East);
    floor_hook(&mut w, b, Direction::West);
    let refused = w.link_tripwire(a, b);
    assert_eq!(refused, Err(TripwireLinkError::TooFar(43)));
    assert_eq!(w.kind_at(BlockPos::new(1, 64, 0)), Some(BlockKind::Air));
  }

  #[test]
  fn r311_hooks_42_apart_are_linked_and_power_their_line() {
    let mut w = flat_world();
    let (a, dust) = line_with_dust(&mut w, 42);
    let b = BlockPos::new(42, 64, 0);
    assert_eq!(w.link_tripwire(a, b), Ok(()), "42 is the longest run");
    assert!(w.settle_tripwire(BlockPos::new(41, 64, 0), true));
    assert_eq!(w.power_at(dust), 15);
  }

  #[test]
  fn r311_hooks_must_face_each_other_along_one_line() {
    let mut w = flat_world();
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(4, 64, 0);
    floor_hook(&mut w, a, Direction::East);
    floor_hook(&mut w, b, Direction::East);
    assert_eq!(w.link_tripwire(a, b), Err(TripwireLinkError::NotInLine));
    let off = BlockPos::new(4, 64, 2);
    floor_hook(&mut w, off, Direction::West);
    assert_eq!(w.link_tripwire(a, off), Err(TripwireLinkError::NotInLine));
  }

  #[test]
  fn r311_a_block_between_the_hooks_refuses_the_link() {
    let mut w = flat_world();
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(4, 64, 0);
    floor_hook(&mut w, a, Direction::East);
    floor_hook(&mut w, b, Direction::West);
    let stone = BlockPos::new(2, 64, 0);
    put_kind(&mut w, stone, BlockKind::Rock(haiku_content::RockKind::Stone));
    let refused = w.link_tripwire(a, b);
    assert_eq!(refused, Err(TripwireLinkError::Blocked(stone)));
  }

  #[test]
  fn r311_a_disarmed_string_does_not_trigger() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    let string = BlockPos::new(2, 64, 0);
    assert!(disarm(&mut w, string), "an armed string is disarmed");
    assert!(!disarm(&mut w, string), "a second shear finds it disarmed");
    assert!(!w.settle_tripwire(string, true), "a disarmed string is inert");
    assert_eq!(output(&w, a), 0);
  }

  #[test]
  fn r311_shears_disarm_a_string_and_leave_it_in_place() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    w.link_tripwire(a, BlockPos::new(4, 64, 0)).expect("linked");
    let string = BlockPos::new(2, 64, 0);
    let ctx = BreakContext {
      shears: true,
      ..BreakContext::BARE
    };
    let broken = w.break_block(string, ctx).expect("loaded");
    assert!(broken.drops.is_empty(), "shears give nothing");
    assert_eq!(w.kind_at(string), Some(BlockKind::Tripwire), "kept");
    let s = w.block(string).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Disarmed), 1, "disarmed");
  }

  #[test]
  fn r311_a_string_whose_hook_is_gone_does_not_power() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    let b = BlockPos::new(4, 64, 0);
    w.link_tripwire(a, b).expect("linked");
    put_kind(&mut w, b, BlockKind::Air);
    let string = BlockPos::new(2, 64, 0);
    assert!(!w.settle_tripwire(string, true), "no line, no power");
  }

  #[test]
  fn r311_a_triggered_hook_powers_the_block_it_is_on_through_a_cube() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(haiku_content::RockKind::Stone);
    // Wall hooks at (0, 64, 0) and (3, 64, 0) face each other off stone at
    // (-1, 64, 0) and (4, 64, 0). The dust at (-2, 64, 0) is beyond the
    // first mount, so only the cube can carry the power to it (L2124).
    let wall = BlockPos::new(-1, 64, 0);
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(3, 64, 0);
    put_kind(&mut w, wall, stone);
    put_kind(&mut w, BlockPos::new(4, 64, 0), stone);
    wall_hook(&mut w, a, Direction::East);
    wall_hook(&mut w, b, Direction::West);
    w.link_tripwire(a, b).expect("linked");
    let dust = BlockPos::new(-2, 64, 0);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert_eq!(mount(&w, a), Some(wall), "the mount is the wall");
    assert_eq!(w.power_at(dust), 0, "off before the contact");
    assert!(w.settle_tripwire(BlockPos::new(1, 64, 0), true));
    assert_eq!(w.power_at(dust), 15, "the hook carries 15 through the cube");
  }

  #[test]
  fn r311_a_tripwire_string_is_a_stored_axis_with_three_flags() {
    let w = flat_world();
    let s = w.state_of(BlockKind::Tripwire);
    assert_eq!(w.value(s, PropertyKey::HorizontalAxis), 0, "x by default");
    assert_eq!(w.value(s, PropertyKey::Disarmed), 0);
    assert_eq!(w.value(s, PropertyKey::Touched), 0);
  }

  #[test]
  fn r612_the_two_hooks_click_once_for_the_whole_line() {
    let mut w = flat_world();
    let (a, _) = line_with_dust(&mut w, 4);
    let b = BlockPos::new(4, 64, 0);
    w.link_tripwire(a, b).expect("linked");
    w.drain_events();
    let kind = BlockKind::TripwireHook;
    let clicks = |on: bool| {
      [a, b].map(|hook| WorldEvent::PartMoved {
        at: hook.center(),
        kind,
        on,
      })
    };
    let strings = [BlockPos::new(2, 64, 0), BlockPos::new(3, 64, 0)];
    w.settle_tripwire(strings[0], true);
    assert_eq!(w.drain_events(), clicks(true), "each hook where it is");
    w.settle_tripwire(strings[1], true);
    assert!(moved(&mut w).is_empty(), "the line is on already");
    for string in strings {
      w.settle_tripwire(string, false);
    }
    run_ticks(&mut w, 9);
    assert!(moved(&mut w).is_empty(), "both strings are held");
    run_ticks(&mut w, 1);
    assert_eq!(w.drain_events(), clicks(false), "with the last string");
    // Shears take the power out of a string, and the line with it.
    w.settle_tripwire(strings[0], true);
    w.drain_events();
    assert!(disarm(&mut w, strings[0]));
    assert_eq!(w.drain_events(), clicks(false));
    assert!(disarm(&mut w, strings[1]), "it had no power");
    assert!(moved(&mut w).is_empty());
  }
}
