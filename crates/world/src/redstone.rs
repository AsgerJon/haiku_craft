//! The signal network: the power a cell receives and the level of Redstone
//! Wire (Spec 5.7.1, 5.7.2; R300).
//!
//! A Redstone Block is a source of 15. A full cube that a source touches
//! carries the power on to the non-cube blocks it touches (strong power,
//! one cube deep). A non-cube that a source touches takes the power at
//! once (weak power). Wire levels are stored; every other power is read
//! from the neighbours when a block updates. A wire is at 15 beside a
//! source or a carrying cube, and otherwise one level less than the
//! highest wire it links to (one level lost per block, Spec 5.7.1).
//!
//! A wire links to a wire beside it, to a wire one block lower beside it
//! when the cell beside it is open (a step down), and to a wire one block
//! higher when the cell above it is open (a step up). A source beside a
//! wire is a line end: it gives the wire its power, not a level.
//!
//! Levers and buttons (R301) are sources too. A powered lever or button
//! gives 15 weakly to every neighbour that is not a cube, and strongly to
//! the block it is mounted on, so a cube it is mounted on carries the power
//! on as a Redstone Block does. Dust joins a lever or button beside it as
//! it joins a source, whatever its state.
//!
//! Pressure plates (R302) are sources too, with the lever's rule: a plate
//! gives its output to every neighbour that is not a cube and strongly to
//! the block beneath it (APPROX). A weighted plate's output is its signal,
//! so dust beside it takes that level and steps down from it.
//!
//! Redstone Torches (R303) are sources too. A lit torch gives 15 to every
//! neighbour except its mount, and strong power to the block above it
//! (L2142). An unlit torch gives nothing. Dust joins a torch beside it,
//! lit or not.
//! The torch's toggling is in `redstone_torch.rs`.
//!
//! Repeaters and comparators (R304) are diodes. A diode gives its stored
//! output to the block in front of it only (`diode::output_to`), and
//! strongly into a cube in front of it, which then carries it on. Dust joins
//! a diode on its input and front axis only. A diode's input is read with
//! `power_from` from the cell behind it. The diode rules are in `diode.rs`.
//!
//! Detector Rails (R310) give 15 while their `Powered` flag is set, as a
//! pressure plate gives its output: weakly to every neighbour that is not a
//! cube, and strongly into the block beneath (APPROX, `rail.rs`). No cart
//! sets the flag, so the output stays 0 (gap). Powered and Activator Rails
//! give no power; they only read it (`rail.rs`).
//!
//! Daylight detectors (R306) give their stored output, 0 to 15, as a
//! pressure plate does: weakly to every neighbour that is not a cube, and
//! strongly into the block beneath (`daylight.rs`, APPROX). Dust joins a
//! detector on any side, as it joins a source.
//!
//! Tripwire Hooks (R311) give 15 while their line is triggered, as a
//! pressure plate gives its output: weakly to every neighbour that is not a
//! cube, and strongly into the block they are mounted on (L2218, APPROX).
//! Dust joins a hook beside it, on any side. A hook's output is read from
//! its line (`tripwire.rs`), so a hook keeps no power state.
//!
//! Observers (R305) give 15 from their back only while pulsing
//! (`observer.rs`, `observer::output_to`): strong into a cube there, weak to
//! dust there.
//! Dust joins an observer on its back only. A carried cube powers the
//! power-driven blocks beside it (`consumers.rs`) as well as the dust and
//! the non-cubes (L2124, 5.7.3), but a plain cube never takes it (R300).
//!
//! Cascades: a changed level is written with light work only, and the
//! cell and its neighbours are queued. The links of a wire do not change
//! during a cascade (a wire never changes kind), and every level lies in
//! 0 to 15, so the level updates settle.
//!
//! The guard (R312, `redstone_guard.rs`): each cascade has a budget of
//! wire writes (APPROX). A wire queued twice in one cascade is taken once.
//! A wire that needs a write after the budget is spent is scheduled for
//! the next game tick instead, and `tick_blocks` settles the wires due
//! then in one cascade of their own. A repeat computation at the level a
//! wire already holds is free (the visited record).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  daylight, diode, observer, pressure_plate, rail, redstone_torch, switch,
  target, tripwire, World,
};
use haiku_content::{
  BlockKind, BlockStateId, MineralKind, PropertyKey, RedstoneSide,
  StateFlags,
};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The strongest signal, 15 (L2121, R300).
pub(crate) const MAX_POWER: u8 = 15;

/// The horizontal sides with their wire connection keys (L1533, R300).
/// Direction table, exempt from C7 (R85).
const WIRE_SIDES: [(Direction, PropertyKey); 4] = [
  (Direction::North, PropertyKey::WireNorth),
  (Direction::East, PropertyKey::WireEast),
  (Direction::South, PropertyKey::WireSouth),
  (Direction::West, PropertyKey::WireWest),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `pos` holds Redstone Wire.
fn is_wire(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::RedstoneWire)
}

/// Whether `pos` holds a Redstone Block, a strong source of 15 (L2141).
fn is_source(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::MineralBlock(MineralKind::Redstone))
}

/// Whether `pos` holds a lever or a button, in any state (R301). Dust
/// joins one beside it as it joins a source.
fn is_switch(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(|k| k.is_switch())
}

/// Whether `pos` holds a Redstone Torch, lit or not (R303).
fn is_torch(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(|k| k.is_redstone_torch())
}

/// Whether `src` ends a line of dust at `from`: a Redstone Block, a switch
/// (R301), a pressure plate, which is a signal source (R302), a Redstone
/// Torch (R303), a diode on the axis of `from` (R304), an observer with
/// `from` behind it (R305), a daylight detector (R306), or a detector rail
/// (R310), a Tripwire Hook (R311), or a Target (R366).
fn is_line_end(w: &World, src: BlockPos, from: BlockPos) -> bool {
  is_source(w, src)
    || is_switch(w, src)
    || pressure_plate::is_plate(w, src)
    || tripwire::is_hook(w, src)
    || is_torch(w, src)
    || daylight::is_detector(w, src)
    || target::is_target(w, src)
    || rail::is_detector(w, src)
    || diode::joins(w, src, from)
    || observer::joins(w, src, from)
}

/// Whether `pos` holds a full opaque cube (the FULL_CUBE flag, Spec 5.7.1).
fn is_cube(w: &World, pos: BlockPos) -> bool {
  w.info_at(pos)
    .is_some_and(|i| i.flags.contains(StateFlags::FULL_CUBE))
}

/// Whether the cell `src` gives strong power into its neighbour `to`
/// (L2124, R301, R302). A Redstone Block gives it to every side. A powered
/// lever or button gives it to the block it is mounted on, and so does a
/// plate with an output (APPROX, R302) to the block beneath it. A diode
/// with an output gives it to the block in front of it (APPROX, R304). A
/// pulsing observer gives it to the block behind it (R305). A daylight
/// detector with an output gives it to the block beneath it (APPROX, R306).
fn strong_into(w: &World, src: BlockPos, to: BlockPos) -> bool {
  if is_source(w, src)
    || redstone_torch::gives_strong(w, src, to)
    || diode::output_to(w, src, to) > 0
    || observer::output_to(w, src, to) > 0
  {
    return true;
  }
  if pressure_plate::output(w, src) > 0 {
    return pressure_plate::mount(src) == to;
  }
  if tripwire::output(w, src) > 0 {
    return tripwire::mount(w, src) == Some(to);
  }
  if daylight::output(w, src) > 0 {
    return daylight::mount(src) == to;
  }
  if rail::detector_output(w, src) > 0 {
    return rail::detector_mount(src) == to;
  }
  switch::mount_of(w, src) == Some(to) && switch::is_powered(w, src)
}

/// Whether a full cube at `pos` carries strong power: a source touches it
/// (L2124).
fn carries(w: &World, pos: BlockPos) -> bool {
  if !is_cube(w, pos) {
    return false;
  }
  Direction::ALL
    .iter()
    .any(|&d| strong_into(w, pos.offset(d), pos))
}

/// The power that the cell `src` gives its neighbour `to` directly (Spec
/// 5.7.1, 5.7.2; R301, R302). A Redstone Block gives 15 to every neighbour.
/// A powered lever or button gives 15 into its mount, and 15 to every
/// non-cube neighbour (weak, L2124). A plate gives its output in the same
/// way, which is 15 for a pressed plate and the signal for a weighted one.
/// A lit Redstone Torch gives 15 to every neighbour except its mount (R303).
/// A diode gives its output to the block in front of it (R304), and a
/// pulsing observer gives 15 to the block behind it (R305). A daylight
/// detector gives its output to every non-cube neighbour, and to the block
/// beneath it (APPROX, R306). A target gives its output to every non-cube
/// neighbour (APPROX, R366). Any other cell gives 0.
fn direct(w: &World, src: BlockPos, to: BlockPos) -> u8 {
  if is_source(w, src) || redstone_torch::gives_power(w, src, to) {
    return MAX_POWER;
  }
  let out = diode::output_to(w, src, to);
  if out > 0 {
    return out;
  }
  let pulse = observer::output_to(w, src, to);
  if pulse > 0 {
    return pulse;
  }
  let level = daylight::output(w, src);
  if level > 0 {
    let mount = daylight::mount(src);
    return if mount == to || !is_cube(w, to) { level } else { 0 };
  }
  let aim = target::output(w, src);
  if aim > 0 {
    return if is_cube(w, to) { 0 } else { aim };
  }
  let plate = pressure_plate::output(w, src);
  if plate > 0 {
    let mount = pressure_plate::mount(src);
    return if mount == to || !is_cube(w, to) { plate } else { 0 };
  }
  let rail_out = rail::detector_output(w, src);
  if rail_out > 0 {
    let mount = rail::detector_mount(src);
    return if mount == to || !is_cube(w, to) { rail_out } else { 0 };
  }
  if tripwire::output(w, src) > 0 {
    let mount = tripwire::mount(w, src);
    let open = mount == Some(to) || !is_cube(w, to);
    return if open { MAX_POWER } else { 0 };
  }
  if !switch::is_powered(w, src) {
    return 0;
  }
  if switch::mount_of(w, src) == Some(to) || !is_cube(w, to) {
    return MAX_POWER;
  }
  0
}

/// The level stored in the wire at `pos`.
///
/// # Panics
///
/// When `pos` holds no wire; callers check `is_wire` first.
fn stored(w: &World, pos: BlockPos) -> u8 {
  let s = w.block(pos).expect("a wire is in a loaded cell");
  w.value(s, PropertyKey::Power)
}

/// The connection of the wire at `pos` toward horizontal side `d`
/// (Spec 5.7.1, L1533). A wire or source beside it joins flat; a wire one
/// block lower joins flat when the cell beside it is open; a wire one
/// block higher joins by climbing when the cell above `pos` is open.
pub(crate) fn connection(
  w: &World,
  pos: BlockPos,
  d: Direction,
) -> RedstoneSide {
  let beside = pos.offset(d);
  if is_wire(w, beside) || is_line_end(w, beside, pos) {
    return RedstoneSide::Side;
  }
  if !is_cube(w, beside) && is_wire(w, beside.offset(Direction::Down)) {
    return RedstoneSide::Side;
  }
  let open_above = !is_cube(w, pos.offset(Direction::Up));
  if open_above && is_wire(w, beside.offset(Direction::Up)) {
    return RedstoneSide::Up;
  }
  RedstoneSide::None
}

/// The wire that the wire at `pos` links to toward `d`, if any.
fn link(w: &World, pos: BlockPos, d: Direction) -> Option<BlockPos> {
  let beside = pos.offset(d);
  match connection(w, pos, d) {
    RedstoneSide::None => None,
    RedstoneSide::Up => Some(beside.offset(Direction::Up)),
    RedstoneSide::Side if is_wire(w, beside) => Some(beside),
    RedstoneSide::Side if is_line_end(w, beside, pos) => None,
    RedstoneSide::Side => Some(beside.offset(Direction::Down)),
  }
}

/// The level the wire at `pos` should hold (Spec 5.7.1): 15 beside a
/// source or a carrying cube, else the highest power a neighbour gives it
/// directly (a weighted plate gives its signal, R302), or one less than the
/// highest level of a linked wire, and 0 when no link gives power.
pub(crate) fn wire_level(w: &World, pos: BlockPos) -> u8 {
  let mut level = 0;
  for d in Direction::ALL {
    let n = pos.offset(d);
    if carries(w, n) {
      return MAX_POWER;
    }
    level = level.max(direct(w, n, pos));
  }
  for (d, _) in WIRE_SIDES {
    if let Some(m) = link(w, pos, d) {
      level = level.max(stored(w, m).saturating_sub(1));
    }
  }
  level
}

/// The power the cell at `pos` receives from its six neighbours (Spec
/// 5.7.1). A wire gives its stored level. A source gives 15 to every
/// neighbour. A carrying cube gives 15 to a non-cube neighbour. A wire
/// gives its level to any neighbour it touches (inferred from L2124: weak
/// power goes to touched dust and touched blocks). A cube that takes weak
/// power is powered but does not carry it on (inferred from L2124).
pub(crate) fn power_at(w: &World, pos: BlockPos) -> u8 {
  if is_wire(w, pos) {
    return stored(w, pos);
  }
  Direction::ALL
    .iter()
    .fold(0, |p, &d| p.max(power_from(w, pos, pos.offset(d))))
}

/// The power that the neighbour `n` gives the cell `pos` (Spec 5.7.1; R304).
/// A wire gives its stored level. A carrying cube gives 15 to a cell that
/// takes it (`takes_carry`). Any other cell gives its direct power
/// (`direct`). A diode reads its input this way from the cell behind it
/// (`diode::input`).
pub(crate) fn power_from(w: &World, pos: BlockPos, n: BlockPos) -> u8 {
  if is_wire(w, n) {
    return stored(w, n);
  }
  if takes_carry(w, pos) && carries(w, n) {
    return MAX_POWER;
  }
  direct(w, n, pos)
}

/// Whether the cell `pos` takes the power a carrying cube gives it: any cell
/// that is not a cube, and a power-driven block of R305 even when it is a
/// cube (L2124, 5.7.3). A plain cube takes none (R300).
fn takes_carry(w: &World, pos: BlockPos) -> bool {
  !is_cube(w, pos)
    || w.kind_at(pos).is_some_and(BlockKind::is_power_consumer)
}

/// The state `s` of the wire at `pos` with its four connections set.
pub(crate) fn shape(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> BlockStateId {
  let mut out = s;
  for (d, key) in WIRE_SIDES {
    out = w.with(out, key, connection(w, pos, d).index());
  }
  out
}

/// Settles the level of the wire at `pos` (state `s`). A changed level is
/// written with light work only and the cell with its neighbours is
/// queued, so the neighbours see the new level in the same cascade. Each
/// write is charged to the cascade (R312). When the budget is spent the
/// wire is scheduled for the next game tick and counted as deferred.
pub(crate) fn update_wire(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let level = wire_level(w, pos);
  let stored = w.value(s, PropertyKey::Power);
  if !w.redstone_mut().visit(pos, level, stored) {
    return;
  }
  if !w.redstone_mut().charge() {
    let block = w.content().blocks.block_of(s);
    w.schedule_tick(pos, block, 1);
    w.redstone_mut().defer();
    return;
  }
  let next = w.with(s, PropertyKey::Power, level);
  w.put_quiet(pos, next);
  w.notify(&[pos]);
}

/// Queues the wire at `pos` for the update of its deferred tick (R312).
/// The cascade of `tick_blocks` takes it, so the budget of that cascade
/// applies to it.
pub(crate) fn queue_deferred(w: &mut World, pos: BlockPos) {
  w.queue_update(pos);
}

/// Queues the wires beside the full cube at `pos`. A cube that a source
/// touches carries the power to the wire beside it (Spec 5.7.1), so a
/// source placed or removed beside a cube must reach that wire.
pub(crate) fn wake_wire_beside(w: &mut World, pos: BlockPos) {
  for d in Direction::ALL {
    let n = pos.offset(d);
    if is_wire(w, n) {
      w.queue_update(n);
    }
  }
}

/// Queues the power-driven blocks beside each full cube that is `pos` or
/// one of its six neighbours (R305). A full cube that a source touches
/// carries the power to the consumers beside it (Spec 5.7.1, L2124), so a
/// change at `pos` must reach them. The wake is queued with the change
/// (Spec 5.7.1, L2127: neighbours are updated when a block changes), not
/// by the cube's own update. A consumer that is itself a full cube thus
/// never wakes the consumer that woke it, and two TNT blocks side by side
/// do not queue each other without end (R305).
pub(crate) fn queue_consumers_beside_cubes(w: &mut World, pos: BlockPos) {
  if is_cube(w, pos) {
    queue_consumers_around(w, pos);
  }
  for d in Direction::ALL {
    let n = pos.offset(d);
    if is_cube(w, n) {
      queue_consumers_around(w, n);
    }
  }
}

/// Queues the power-driven blocks among the six neighbours of `cube` (R305).
fn queue_consumers_around(w: &mut World, cube: BlockPos) {
  for d in Direction::ALL {
    let n = cube.offset(d);
    if w.kind_at(n).is_some_and(BlockKind::is_power_consumer) {
      w.queue_update(n);
    }
  }
}

/// Queues the wires one block diagonal from `pos` (one block up or down
/// and one block to the side). Such a wire links through `pos` (the step
/// rule of Spec 5.7.1), so a change at `pos` can change its connection.
pub(crate) fn queue_linked_wires(w: &mut World, pos: BlockPos) {
  for (d, _) in WIRE_SIDES {
    for v in [Direction::Up, Direction::Down] {
      let p = pos.offset(d).offset(v);
      if is_wire(w, p) {
        w.queue_update(p);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::redstone_guard::WIRE_BUDGET;
  use crate::world::tests::{
    all_chunks, flat_world, flat_world_in, put_diode, put_kind,
  };
  use crate::SetBlockFlags;
  use haiku_content::RockKind;
  use std::collections::{HashMap, HashSet, VecDeque};

  /// The Redstone Block kind.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// The level of the wire at (`x`, `y`, `z`).
  fn level(w: &World, x: i32, y: i32, z: i32) -> u8 {
    stored(w, BlockPos::new(x, y, z))
  }

  /// The connection key value of the wire at (`x`, `y`, `z`) toward `d`.
  fn side(w: &World, x: i32, y: i32, z: i32, d: Direction) -> u8 {
    let s = w.block(BlockPos::new(x, y, z)).expect("loaded");
    let key = WIRE_SIDES
      .iter()
      .find(|(dir, _)| *dir == d)
      .map(|(_, k)| *k)
      .expect("a horizontal side");
    w.value(s, key)
  }

  #[test]
  fn r300_a_source_feeds_dust_that_steps_down_one_level_per_block() {
    let mut w = flat_world();
    for x in 1..=15 {
      put_kind(&mut w, BlockPos::new(x, 64, 0), BlockKind::RedstoneWire);
    }
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    for x in 1..=15 {
      assert_eq!(level(&w, x, 64, 0), (16 - x) as u8, "x = {x}");
    }
  }

  #[test]
  fn r300_dust_steps_down_one_block_over_open_air() {
    let mut w = flat_world();
    let gap = BlockPos::new(7, 63, 0);
    w.set_block(gap, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    for x in 1..=6 {
      put_kind(&mut w, BlockPos::new(x, 64, 0), BlockKind::RedstoneWire);
    }
    put_kind(&mut w, gap, BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    assert_eq!(level(&w, 6, 64, 0), 10, "the high end");
    assert_eq!(level(&w, 7, 63, 0), 9, "one lower, one level less");
    assert_eq!(side(&w, 6, 64, 0, Direction::East), 1, "flat step");
    assert_eq!(side(&w, 7, 63, 0, Direction::West), 2, "climb back up");
  }

  #[test]
  fn r300_strong_power_passes_a_full_cube_and_weak_power_does_not() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    // Strong: source, then a stone cube, then dust beyond the cube.
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 2, 64, 0), 15, "strong power through the cube");
    assert_eq!(power_at(&w, BlockPos::new(1, 64, 0)), 15, "the cube");
    // Weak: source, then dust that touches a cube, then dust beyond it.
    put_kind(&mut w, BlockPos::new(0, 64, 4), source());
    put_kind(&mut w, BlockPos::new(1, 64, 4), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 4), stone);
    put_kind(&mut w, BlockPos::new(3, 64, 4), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 1, 64, 4), 15, "dust touching the source");
    assert_eq!(power_at(&w, BlockPos::new(2, 64, 4)), 15, "touched cube");
    assert_eq!(level(&w, 3, 64, 4), 0, "weak power stops at the cube");
  }

  #[test]
  fn r300_a_dust_ring_settles_without_panic() {
    let mut w = flat_world();
    let cycle: [(i32, i32); 12] = [
      (1, 1),
      (2, 1),
      (3, 1),
      (4, 1),
      (4, 2),
      (4, 3),
      (4, 4),
      (3, 4),
      (2, 4),
      (1, 4),
      (1, 3),
      (1, 2),
    ];
    for (x, z) in cycle {
      let p = BlockPos::new(x, 64, z);
      put_kind(&mut w, p, BlockKind::RedstoneWire);
    }
    let src = BlockPos::new(0, 64, 2);
    put_kind(&mut w, src, source());
    // The source touches (1, 2), index 11. Each wire is 15 less its
    // distance around the ring.
    for (i, (x, z)) in cycle.into_iter().enumerate() {
      let fwd = (i as i32 - 11).rem_euclid(12);
      let back = (11 - i as i32).rem_euclid(12);
      let want = 15 - fwd.min(back) as u8;
      assert_eq!(level(&w, x, 64, z), want, "ring cell ({x}, {z})");
    }
    // Removing the source drains the ring to 0 without panic.
    w.set_block(src, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    w.process_light(usize::MAX);
    for (x, z) in cycle {
      assert_eq!(level(&w, x, 64, z), 0, "drained ring cell ({x}, {z})");
    }
  }

  #[test]
  fn r300_a_large_dust_ring_settles_under_the_update_cap() {
    let mut w = flat_world();
    // The perimeter of a 30 by 30 square, walked in order from (1, 1).
    let mut cycle: Vec<(i32, i32)> = Vec::new();
    cycle.extend((1..=30).map(|x| (x, 1)));
    cycle.extend((2..=30).map(|z| (30, z)));
    cycle.extend((1..=29).rev().map(|x| (x, 30)));
    cycle.extend((2..=29).rev().map(|z| (1, z)));
    let n = cycle.len() as i32;
    let wire = w.state_of(BlockKind::RedstoneWire);
    for &(x, z) in &cycle {
      let p = BlockPos::new(x, 64, z);
      w.set_block(p, wire, SetBlockFlags::DEFAULT).expect("loaded");
    }
    let src = w.state_of(source());
    let touch = BlockPos::new(0, 64, 1);
    w.set_block(touch, src, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    // The source touches cycle index 0. Each wire is 15 less its distance
    // around the ring, and 0 once that is below zero.
    for (i, &(x, z)) in cycle.iter().enumerate() {
      let i = i as i32;
      let d = i.min(n - i);
      let want = (15 - d).max(0) as u8;
      assert_eq!(level(&w, x, 64, z), want, "ring cell ({x}, {z})");
    }
    w.set_block(touch, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    w.process_light(usize::MAX);
    for &(x, z) in &cycle {
      assert_eq!(level(&w, x, 64, z), 0, "drained ring cell ({x}, {z})");
    }
  }

  #[test]
  fn r300_a_redstone_block_powers_all_six_neighbours() {
    let mut w = flat_world();
    let block = BlockPos::new(0, 66, 0);
    put_kind(&mut w, block, source());
    for d in Direction::ALL {
      let n = block.offset(d);
      assert_eq!(power_at(&w, n), MAX_POWER, "neighbour {d:?}");
    }
    assert_eq!(power_at(&w, BlockPos::new(2, 66, 0)), 0, "two blocks out");
  }

  #[test]
  fn r303_a_lit_torch_gives_15_to_dust_beside_it_and_dust_steps_down() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::RedstoneTorch);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 1, 64, 0), 15, "beside the torch");
    assert_eq!(level(&w, 2, 64, 0), 14, "one step on");
  }

  #[test]
  fn r303_dust_joins_an_unlit_torch_and_takes_no_power_from_it() {
    let mut w = flat_world();
    let lit = w.state_of(BlockKind::RedstoneTorch);
    let unlit = w.with(lit, PropertyKey::Lit, 0);
    w.set_block(BlockPos::new(0, 64, 0), unlit, SetBlockFlags::DEFAULT)
      .expect("loaded");
    w.process_light(usize::MAX);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(side(&w, 1, 64, 0, Direction::West), 1, "joins the torch");
    assert_eq!(level(&w, 1, 64, 0), 0, "an unlit torch gives nothing");
  }

  #[test]
  fn r303_a_lit_torch_does_not_power_its_own_mount() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::RedstoneTorch);
    let mount = BlockPos::new(0, 63, 0);
    assert_eq!(power_at(&w, mount), 0, "the mount gets nothing from it");
  }

  /// Places a powered repeater facing east at (0, 64, 0), without waiting
  /// for its delay (R304).
  fn powered_repeater_at_origin(w: &mut World) {
    let rep = BlockPos::new(0, 64, 0);
    put_diode(w, rep, BlockKind::Repeater, Direction::East);
    let s = w.block(rep).expect("loaded");
    let on = w.with(s, PropertyKey::Powered, 1);
    w.set_block(rep, on, SetBlockFlags::DEFAULT)
      .expect("loaded");
    w.process_light(usize::MAX);
  }

  #[test]
  fn r304_a_powered_repeater_gives_15_to_the_dust_in_front_and_it_steps() {
    let mut w = flat_world();
    powered_repeater_at_origin(&mut w);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 1, 64, 0), 15, "in front of the repeater");
    assert_eq!(level(&w, 2, 64, 0), 14, "one step on");
    assert_eq!(side(&w, 1, 64, 0, Direction::West), 1, "joins its front");
  }

  #[test]
  fn r304_dust_beside_a_diode_takes_no_power_and_does_not_join_it() {
    let mut w = flat_world();
    powered_repeater_at_origin(&mut w);
    put_kind(&mut w, BlockPos::new(0, 64, 1), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 0, 64, 1), 0, "a side of a diode gets nothing");
    assert_eq!(side(&w, 0, 64, 1, Direction::North), 0, "no join at a side");
  }

  #[test]
  fn r303_a_standing_torch_strongly_powers_only_the_block_above() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::RedstoneTorch);
    put_kind(&mut w, BlockPos::new(0, 65, 0), stone);
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    put_kind(&mut w, BlockPos::new(1, 65, 0), BlockKind::RedstoneWire);
    // The wire at (1, 65, 0) is 15, and an open cell at (2, 65, 0) would
    // let the probe at (2, 64, 0) climb to it (Spec 5.7.1, one step up).
    // A cube there closes that path, so only the side cube can reach it.
    put_kind(&mut w, BlockPos::new(2, 65, 0), stone);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(level(&w, 1, 65, 0), 15, "the cube above carries it");
    assert_eq!(power_at(&w, BlockPos::new(1, 64, 0)), 15, "the side cube");
    assert_eq!(level(&w, 2, 64, 0), 0, "a side cube does not carry it on");
  }

  /// Places an observer at `pos` facing `d` and sets it pulsing, without
  /// waiting for its tick (R305).
  fn pulsing_observer_at(w: &mut World, pos: BlockPos, d: Direction) {
    let s = w.state_of(BlockKind::Observer);
    let s = w.with(s, PropertyKey::Facing, d.index() as u8);
    let on = w.with(s, PropertyKey::Powered, 1);
    w.set_block(pos, on, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  #[test]
  fn r305_a_pulsing_observer_gives_15_from_its_back_only() {
    let mut w = flat_world();
    pulsing_observer_at(&mut w, BlockPos::new(0, 64, 0), Direction::East);
    assert_eq!(power_at(&w, BlockPos::new(-1, 64, 0)), 15, "the back");
    assert_eq!(power_at(&w, BlockPos::new(1, 64, 0)), 0, "the front");
    assert_eq!(power_at(&w, BlockPos::new(0, 64, 1)), 0, "a side");
  }

  #[test]
  fn r305_a_pulsing_observer_carries_its_power_through_a_cube_behind() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    pulsing_observer_at(&mut w, BlockPos::new(0, 64, 0), Direction::East);
    put_kind(&mut w, BlockPos::new(-1, 64, 0), stone);
    put_kind(&mut w, BlockPos::new(-2, 64, 0), BlockKind::RedstoneWire);
    assert_eq!(level(&w, -2, 64, 0), 15, "the cube carries it to the dust");
  }

  #[test]
  fn r305_a_lamp_directly_behind_a_pulsing_observer_is_powered() {
    let mut w = flat_world();
    pulsing_observer_at(&mut w, BlockPos::new(0, 64, 0), Direction::East);
    let lamp = BlockPos::new(-1, 64, 0);
    put_kind(&mut w, lamp, BlockKind::RedstoneLamp);
    let s = w.block(lamp).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Lit), 1, "lit by the back output");
  }

  #[test]
  fn r306_a_daylight_detector_feeds_the_dust_beside_it_and_steps_down() {
    let mut w = flat_world();
    let det = BlockPos::new(0, 64, 0);
    put_kind(&mut w, det, BlockKind::DaylightDetector);
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::RedstoneWire);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneWire);
    let s = w.state_of(BlockKind::DaylightDetector);
    let on = w.with(s, PropertyKey::Power, 9);
    w.put(det, on);
    assert_eq!(power_at(&w, BlockPos::new(1, 64, 0)), 9, "the output");
    assert_eq!(power_at(&w, BlockPos::new(2, 64, 0)), 8, "one step down");
  }

  #[test]
  fn r305_a_lit_lamp_carries_nothing_on_through_its_cube() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    put_kind(&mut w, BlockPos::new(2, 64, 0), BlockKind::RedstoneLamp);
    put_kind(&mut w, BlockPos::new(3, 64, 0), stone);
    assert_eq!(power_at(&w, BlockPos::new(3, 64, 0)), 0, "past the lamp");
  }
  /// The cells of the square of `lo` to `hi` on x and z, at y 64.
  fn square(lo: i32, hi: i32) -> Vec<BlockPos> {
    (lo..=hi)
      .flat_map(|x| (lo..=hi).map(move |z| BlockPos::new(x, 64, z)))
      .collect()
  }

  /// The levels a flat field of dust settles at (Spec 5.7.1): 15 beside a
  /// source, and one less per dust step from there, 0 beyond 15. Found by
  /// breadth first search, independent of the engine under test (R312).
  fn settled(
    cells: &[BlockPos],
    sources: &[BlockPos],
  ) -> HashMap<BlockPos, u8> {
    let dust: HashSet<BlockPos> = cells.iter().copied().collect();
    let mut dist: HashMap<BlockPos, u32> = HashMap::new();
    let mut queue = VecDeque::new();
    for &p in cells {
      let touches = Direction::ALL
        .iter()
        .any(|&d| sources.contains(&p.offset(d)));
      if touches {
        dist.insert(p, 0);
        queue.push_back(p);
      }
    }
    while let Some(p) = queue.pop_front() {
      let d = dist[&p];
      for (side, _) in WIRE_SIDES {
        let n = p.offset(side);
        if dust.contains(&n) && !dist.contains_key(&n) {
          dist.insert(n, d + 1);
          queue.push_back(n);
        }
      }
    }
    cells
      .iter()
      .map(|&p| {
        let top = u32::from(MAX_POWER);
        let level = dist.get(&p).map_or(0, |&d| top.saturating_sub(d));
        (p, level as u8)
      })
      .collect()
  }

  /// Places the Redstone Blocks of `sources` and the dust of `cells`
  /// quietly, then settles every dust cell in one cascade (R312).
  fn place_plane(w: &mut World, cells: &[BlockPos], sources: &[BlockPos]) {
    let src = w.state_of(source());
    for &p in sources {
      w.set_block(p, src, SetBlockFlags::LIGHT).expect("loaded");
    }
    let wire = w.state_of(BlockKind::RedstoneWire);
    for &p in cells {
      w.set_block(p, wire, SetBlockFlags::LIGHT).expect("loaded");
    }
    w.process_light(usize::MAX);
    w.notify(cells);
  }

  /// Asserts that each dust cell of `cells` holds the level in `want`.
  fn assert_settled(
    w: &World,
    cells: &[BlockPos],
    want: &HashMap<BlockPos, u8>,
  ) {
    for &p in cells {
      let got = stored(w, p);
      assert_eq!(got, want[&p], "dust at ({}, {})", p.x, p.z);
    }
  }

  #[test]
  fn r312_a_16_by_16_field_settles_with_no_deferred_work() {
    let mut w = flat_world();
    let cells = square(1, 16);
    let sources = [BlockPos::new(0, 64, 1)];
    place_plane(&mut w, &cells, &sources);
    assert_settled(&w, &cells, &settled(&cells, &sources));
    assert_eq!(w.redstone_deferred(), 0, "a small field waits for nothing");
    assert!(w.redstone_mut().peak() < WIRE_BUDGET);
  }

  #[test]
  fn r312_a_128_by_128_grid_settles_in_one_cascade_under_the_budget() {
    // Chunks -4 to 3 on each axis: x and z run from -64 to 63. The fill
    // measured 24,383 writes and 214,681 queue takes (R312); the drain of
    // the same grid needs 79,688 writes, so it spans a second tick.
    let mut w = flat_world_in(-4, 3);
    let sources: Vec<BlockPos> = [-60, -45, -30, -15, 0, 15, 30, 45, 60]
      .iter()
      .flat_map(|&x| {
        [-60, -45, -30, -15, 0, 15, 30, 45, 60]
          .iter()
          .map(move |&z| BlockPos::new(x, 64, z))
      })
      .collect();
    let cells: Vec<BlockPos> = square(-64, 63)
      .into_iter()
      .filter(|p| !sources.contains(p))
      .collect();
    place_plane(&mut w, &cells, &sources);
    assert_settled(&w, &cells, &settled(&cells, &sources));
    assert_eq!(w.redstone_deferred(), 0, "the fill fits the budget");
    let peak = w.redstone_mut().peak();
    assert!(peak < WIRE_BUDGET, "fill writes {peak}");
    assert!(w.redstone_mut().peak_pops() < UPDATE_CAP, "the cap");
    // The drain: every source leaves in one cascade.
    for &p in &sources {
      w.set_block(p, BlockStateId::AIR, SetBlockFlags::LIGHT)
        .expect("loaded");
    }
    w.process_light(usize::MAX);
    let mut all = cells.clone();
    all.extend(sources.iter().copied());
    w.notify(&all);
    tick_until_settled(&mut w);
    let zero: HashMap<BlockPos, u8> =
      cells.iter().map(|&p| (p, 0)).collect();
    assert_settled(&w, &cells, &zero);
    assert!(w.redstone_mut().peak_pops() < UPDATE_CAP, "the drain");
  }

  /// The cap on queue takes of one cascade in `World::run_updates`.
  const UPDATE_CAP: usize = 1 << 20;

  /// Runs game ticks until no scheduled tick waits, and returns how many
  /// ran. The deferred wires settle over the ticks they wait for (R312).
  fn tick_until_settled(w: &mut World) -> u32 {
    let chunks = all_chunks(w);
    let mut ticks = 0;
    while chunks.iter().any(|&c| !w.scheduled_in(c).is_empty()) {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
      ticks += 1;
      assert!(ticks < 5000, "the deferred wires do not settle");
    }
    ticks
  }

  #[test]
  fn r312_a_field_over_the_budget_settles_over_later_ticks() {
    let mut w = flat_world();
    let cells = square(1, 16);
    let sources = [BlockPos::new(0, 64, 1)];
    w.redstone_mut().set_budget(40);
    place_plane(&mut w, &cells, &sources);
    assert!(w.redstone_deferred() > 0, "the budget ran out");
    let ticks = tick_until_settled(&mut w);
    assert!(ticks > 1, "the field needed more than one tick");
    assert_settled(&w, &cells, &settled(&cells, &sources));
  }

  #[test]
  fn r312_each_cascade_stays_within_its_budget() {
    let mut w = flat_world();
    let cells = square(1, 8);
    let sources = [BlockPos::new(0, 64, 1)];
    w.redstone_mut().set_budget(10);
    place_plane(&mut w, &cells, &sources);
    let first = w.redstone_deferred();
    assert!(first > 0);
    let chunks = all_chunks(&w);
    w.tick_clock();
    w.tick_blocks(&chunks, &[]);
    assert!(w.redstone_mut().peak() <= 10, "each cascade stays in budget");
  }
}
