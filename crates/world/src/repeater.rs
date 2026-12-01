//! Repeaters (Spec 5.7.2 (L2143), 5.8.4 (L2196 to L2201); R304): a diode
//! that reads the block behind it, delays its change by a setting of 1 to 4
//! steps of 2 ticks, restores a full 15 while on, and holds its output while
//! a powered repeater or comparator feeds one of its sides.
//!
//! A change of input schedules a tick for the delay. The tick rechecks the
//! input when it runs, and a change undone before the tick cancels it, so a
//! pulse shorter than the delay is absorbed (APPROX: the spec gives no rule
//! for a short pulse). A locked repeater cancels its wait and holds; when
//! the lock lifts, the update starts a new wait. The scheduled priorities of
//! L2200 are not built (gap): ticks run in due order, then insertion order.
//! The delay setting is changed by a use (`use_at`, R304).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{diode, redstone, World};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks per delay step: 2 ticks, 0.1 s (L2198).
pub(crate) const STEP_TICKS: u32 = 2;

/// The smallest delay setting, 1 (L2198, R304).
pub(crate) const DELAY_MIN: u8 = 1;

/// The largest delay setting, 4 (L2198, R304).
pub(crate) const DELAY_MAX: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the repeater in state `s` is powered, so its output is on (R304).
pub(crate) fn powered(w: &World, s: BlockStateId) -> bool {
  w.value(s, PropertyKey::Powered) == 1
}

/// The output of the repeater in state `s`: a full 15 while it is powered,
/// as it restores the signal (L2199).
pub(crate) fn output(w: &World, s: BlockStateId) -> u8 {
  if powered(w, s) {
    redstone::MAX_POWER
  } else {
    0
  }
}

/// The delay of the repeater in state `s`, in ticks (L2198).
fn delay_ticks(w: &World, s: BlockStateId) -> u32 {
  u32::from(w.value(s, PropertyKey::Delay)) * STEP_TICKS
}

/// Whether the repeater at `pos` in state `s` is locked: a powered repeater
/// or comparator feeds one of its sides (L2199, R304).
fn locked(w: &World, pos: BlockPos, s: BlockStateId) -> bool {
  diode::fed_from_side(w, pos, s)
}

/// Whether the repeater at `pos` in state `s` wants to be on: the block
/// behind it gives it any power (L2198, R304).
fn wanted(w: &World, pos: BlockPos, s: BlockStateId) -> bool {
  diode::input(w, pos, s) > 0
}

/// Settles the repeater at `pos` in state `s` after a neighbour change
/// (L2198, L2199; R304). A locked repeater cancels any wait and holds. Else
/// a wish that differs from its output starts a wait of its delay, which
/// keeps a wait already due, and a wish that is met cancels the wait.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let block = w.content().blocks.block_of(s);
  if locked(w, pos, s) || wanted(w, pos, s) == powered(w, s) {
    w.cancel_tick(pos, block);
  } else {
    w.schedule_state(pos, s, delay_ticks(w, s));
  }
}

/// Runs the scheduled tick of the repeater at `pos` (L2198; R304). The cell
/// is checked again: a cell that holds no repeater does nothing, a locked
/// repeater holds, and a repeater whose wish is met does nothing. Otherwise
/// the output takes the wish and its neighbours are updated.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::Repeater {
    return;
  }
  if locked(w, pos, s) {
    return;
  }
  let on = wanted(w, pos, s);
  if on == powered(w, s) {
    return;
  }
  let next = w.with(s, PropertyKey::Powered, u8::from(on));
  w.put(pos, next);
}

/// Takes a use on the repeater at `pos` (L2198; R304): its delay setting
/// goes 1, 2, 3, 4, and back to 1. The new state is written with the usual
/// neighbour work, so the repeater itself is updated with the new delay.
/// Returns `false` when `pos` holds no repeater.
pub(crate) fn use_at(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::Repeater {
    return false;
  }
  let delay = w.value(s, PropertyKey::Delay);
  let next_delay = if delay >= DELAY_MAX {
    DELAY_MIN
  } else {
    delay + 1
  };
  let next = w.with(s, PropertyKey::Delay, next_delay);
  w.put(pos, next);
  true
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_diode, put_kind};
  use crate::SetBlockFlags;
  use haiku_content::MineralKind;
  use haiku_core::Direction;

  /// The Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// Places a repeater at `pos` facing `d` with delay setting `delay`.
  fn put_repeater(w: &mut World, pos: BlockPos, d: Direction, delay: u8) {
    put_diode(w, pos, BlockKind::Repeater, d);
    let s = w.block(pos).expect("loaded");
    let s = w.with(s, PropertyKey::Delay, delay);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Whether the repeater at `pos` is powered.
  fn on(w: &World, pos: BlockPos) -> bool {
    let s = w.block(pos).expect("loaded");
    powered(w, s)
  }

  /// The delay setting of the repeater at `pos`.
  fn setting(w: &World, pos: BlockPos) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Delay)
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// A repeater facing east at (1, 64, 0), its input a Redstone Block at
  /// (0, 64, 0), and a dust cell in front of it at (2, 64, 0).
  fn pulse_line(delay: u8) -> (World, BlockPos, BlockPos) {
    let mut w = flat_world();
    let rep = BlockPos::new(1, 64, 0);
    let front = BlockPos::new(2, 64, 0);
    put_repeater(&mut w, rep, Direction::East, delay);
    put_kind(&mut w, front, BlockKind::RedstoneWire);
    (w, rep, front)
  }

  #[test]
  fn r304_a_repeater_on_setting_1_passes_a_pulse_2_ticks_later() {
    let (mut w, rep, front) = pulse_line(1);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 1);
    assert!(!on(&w, rep), "the 2 tick delay has not passed after 1");
    assert_eq!(w.power_at(front), 0, "nothing in front yet");
    run_ticks(&mut w, 1);
    assert!(on(&w, rep), "on after exactly 2 ticks");
    assert_eq!(w.power_at(front), 15, "the front gets a full 15");
  }

  #[test]
  fn r304_each_delay_setting_passes_the_pulse_after_2_4_6_or_8_ticks() {
    for delay in 1..=4_u8 {
      let (mut w, rep, _) = pulse_line(delay);
      put_kind(&mut w, BlockPos::new(0, 64, 0), source());
      let ticks = u32::from(delay) * 2;
      run_ticks(&mut w, ticks - 1);
      assert!(!on(&w, rep), "setting {delay}: still off at {}", ticks - 1);
      run_ticks(&mut w, 1);
      assert!(on(&w, rep), "setting {delay}: on at {ticks}");
    }
  }

  #[test]
  fn r304_a_pulse_shorter_than_the_delay_is_cancelled() {
    // APPROX: the spec gives no rule for a short pulse, so a change undone
    // before its tick cancels the output change.
    let (mut w, rep, front) = pulse_line(1);
    let input = BlockPos::new(0, 64, 0);
    put_kind(&mut w, input, source());
    run_ticks(&mut w, 1);
    put_kind(&mut w, input, BlockKind::Air);
    run_ticks(&mut w, 5);
    assert!(!on(&w, rep), "the pulse did not last 2 ticks");
    assert_eq!(w.power_at(front), 0, "and the front stayed unpowered");
  }

  #[test]
  fn r304_a_repeater_restores_a_weak_input_to_15() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(-13, 64, 0), source());
    for x in -12..=-1 {
      put_kind(&mut w, BlockPos::new(x, 64, 0), BlockKind::RedstoneWire);
    }
    let back = BlockPos::new(-1, 64, 0);
    assert_eq!(w.power_at(back), 4, "dust 11 steps from the source");
    let rep = BlockPos::new(0, 64, 0);
    let front = BlockPos::new(1, 64, 0);
    put_repeater(&mut w, rep, Direction::East, 1);
    run_ticks(&mut w, 2);
    assert!(on(&w, rep), "a weak input of 4 turns it on");
    assert_eq!(w.power_at(front), 15, "the output is a full 15");
  }

  #[test]
  fn r304_a_repeater_feeds_only_the_block_in_front() {
    let (mut w, rep, front) = pulse_line(1);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    let side_a = BlockPos::new(1, 64, 1);
    let side_b = BlockPos::new(1, 64, -1);
    put_kind(&mut w, side_a, BlockKind::RedstoneWire);
    put_kind(&mut w, side_b, BlockKind::RedstoneWire);
    run_ticks(&mut w, 2);
    assert!(on(&w, rep));
    assert_eq!(w.power_at(front), 15, "the front");
    assert_eq!(w.power_at(side_a), 0, "a side gets nothing");
    assert_eq!(w.power_at(side_b), 0, "the other side gets nothing");
  }

  #[test]
  fn r304_a_locked_repeater_holds_off_until_the_lock_lifts() {
    let mut w = flat_world();
    // A second repeater at (1, 64, -1) faces south into this one's side.
    let rep = BlockPos::new(1, 64, 0);
    let locker = BlockPos::new(1, 64, -1);
    let locker_input = BlockPos::new(1, 64, -2);
    put_repeater(&mut w, locker, Direction::South, 1);
    put_kind(&mut w, locker_input, source());
    run_ticks(&mut w, 2);
    assert!(on(&w, locker), "the locking repeater is on");
    put_repeater(&mut w, rep, Direction::East, 1);
    let input = BlockPos::new(0, 64, 0);
    put_kind(&mut w, input, source());
    run_ticks(&mut w, 3);
    assert!(!on(&w, rep), "locked: the output holds off");
    put_kind(&mut w, locker_input, BlockKind::Air);
    run_ticks(&mut w, 2);
    assert!(!on(&w, locker), "the locker is off 2 ticks later");
    assert!(!on(&w, rep), "the lock lifts now, so the wait starts");
    run_ticks(&mut w, 1);
    assert!(!on(&w, rep), "the new wait runs 2 ticks");
    run_ticks(&mut w, 1);
    assert!(on(&w, rep), "on 2 ticks after the lock lifted");
  }

  #[test]
  fn r304_a_locked_repeater_holds_an_on_output_when_its_input_goes() {
    let mut w = flat_world();
    let rep = BlockPos::new(1, 64, 0);
    let input = BlockPos::new(0, 64, 0);
    put_repeater(&mut w, rep, Direction::East, 1);
    put_kind(&mut w, input, source());
    run_ticks(&mut w, 2);
    assert!(on(&w, rep), "on before the lock");
    let locker = BlockPos::new(1, 64, -1);
    let locker_input = BlockPos::new(1, 64, -2);
    put_repeater(&mut w, locker, Direction::South, 1);
    put_kind(&mut w, locker_input, source());
    run_ticks(&mut w, 2);
    put_kind(&mut w, input, BlockKind::Air);
    run_ticks(&mut w, 6);
    assert!(on(&w, rep), "the lock holds the output on");
    assert_eq!(w.power_at(BlockPos::new(2, 64, 0)), 15, "front still 15");
  }

  #[test]
  fn r304_a_use_cycles_the_delay_setting_from_1_to_4_and_back() {
    let (mut w, rep, _) = pulse_line(1);
    assert_eq!(setting(&w, rep), 1);
    let mut seen = Vec::new();
    for _ in 0..4 {
      assert!(w.use_diode(rep), "the repeater takes the use");
      seen.push(setting(&w, rep));
    }
    assert_eq!(seen, [2, 3, 4, 1], "1 to 4, then back to 1");
  }

  #[test]
  fn r304_a_use_on_a_cell_with_no_repeater_is_not_taken() {
    let mut w = flat_world();
    let air = BlockPos::new(5, 64, 5);
    assert!(!w.use_diode(air), "air takes no use");
    put_kind(&mut w, air, BlockKind::Rock(haiku_content::RockKind::Stone));
    assert!(!w.use_diode(air), "stone takes no use");
  }

  #[test]
  fn r304_a_repeater_loop_with_dust_stays_on_and_settles() {
    // A repeater at (0, 64, 0) facing east, its front dust at (1, 64, 0),
    // and dust round to its back at (-1, 64, 0). The loop feeds itself.
    let mut w = flat_world();
    let rep = BlockPos::new(0, 64, 0);
    put_repeater(&mut w, rep, Direction::East, 1);
    let ring = [(1, 1), (0, 1), (-1, 1), (-1, 0), (1, 0)];
    for (x, z) in ring {
      let p = BlockPos::new(x, 64, z);
      put_kind(&mut w, p, BlockKind::RedstoneWire);
    }
    put_kind(&mut w, BlockPos::new(-2, 64, 0), source());
    run_ticks(&mut w, 3);
    assert!(on(&w, rep), "the input starts the loop");
    put_kind(&mut w, BlockPos::new(-2, 64, 0), BlockKind::Air);
    run_ticks(&mut w, 200);
    assert!(on(&w, rep), "the loop holds itself on");
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 15, "front dust");
    assert_eq!(w.power_at(BlockPos::new(-1, 64, 0)), 11, "back dust");
  }
}
