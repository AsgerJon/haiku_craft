//! Triggered blocks: the Dispenser, the Dropper, and the Crafter (Spec 5.10
//! (L2271 to L2278), 5.8.11 (L2239 to L2241); R307).
//!
//! A triggered block is powered when power reaches the cell itself or the
//! cell above it, as a piston is (L2273). The reach to the cell above is
//! the quasi-connection of 5.9.1, which the spec marks as inferred. The
//! `Triggered` state follows that power. A rising signal, from unpowered to
//! powered, turns it on and schedules its action `TRIGGER_TICKS` ticks
//! later (L2274, L2241). A falling signal turns it off, and a held signal
//! schedules nothing more, so the action runs once per rising signal
//! (L2274).
//!
//! The world holds no block entities, so the scheduled tick only emits
//! `WorldEvent::DispenserTriggered` or `WorldEvent::CrafterTriggered`. The
//! session runs the action when it drains the events: it picks a slot and
//! ejects one item, or it crafts from the grid
//! (`crates/game/src/triggered.rs`).
//!
//! APPROX: a block placed beside a signal counts the signal as rising at its
//! first update, as the Note Block does (R305). Gap: the tick queue keeps
//! one tick per cell and block, so two rising signals within 4 ticks give
//! one action, not two (L2274).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone;
use crate::{World, WorldEvent};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks from a rising signal to the action: 4 ticks, 0.2 s (L2274, L2241;
/// R307).
pub(crate) const TRIGGER_TICKS: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the triggered block at `pos` is powered: power reaches the cell,
/// or the cell above it (L2273; R307).
fn is_powered(w: &World, pos: BlockPos) -> bool {
  redstone::power_at(w, pos) > 0
    || redstone::power_at(w, pos.offset(Direction::Up)) > 0
}

/// Settles the triggered block in state `s` at `pos` after a neighbour
/// change (L2273, L2274; R307). A rising signal sets `Triggered` and
/// schedules the action; a falling one clears `Triggered`. A block whose
/// `Triggered` state already matches the power does nothing.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = is_powered(w, pos);
  if powered == (w.value(s, PropertyKey::Triggered) == 1) {
    return;
  }
  let block = w.content().blocks.block_of(s);
  let next = w.with(s, PropertyKey::Triggered, u8::from(powered));
  w.put(pos, next);
  if powered {
    w.schedule_tick(pos, block, TRIGGER_TICKS);
  }
}

/// Runs the scheduled tick of the triggered block at `pos` (L2274, L2241;
/// R307). The cell is checked again: a cell that holds no triggered block
/// emits nothing. Otherwise the action is emitted for the session to run.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  match w.kind_of(s) {
    BlockKind::Dispenser | BlockKind::Dropper => {
      w.emit(WorldEvent::DispenserTriggered { pos });
    }
    BlockKind::Crafter => {
      w.emit(WorldEvent::CrafterTriggered { pos });
    }
    _ => {}
  }
}

/// Queues the triggered blocks whose power can change when the cell at
/// `pos` changes (R307). A triggered block reads the cell above it, so the
/// block one step below each neighbour of `pos` is queued when it is a
/// triggered block.
///
/// The neighbour above `pos` is skipped: the block one step below it is
/// `pos` itself, which is updated by its own neighbour change, and queuing
/// it again would repeat its update without end.
pub(crate) fn queue_near(w: &mut World, pos: BlockPos) {
  for d in Direction::ALL {
    if d == Direction::Up {
      continue;
    }
    let below = pos.offset(d).offset(Direction::Down);
    if w.kind_at(below).is_some_and(BlockKind::is_triggered_block) {
      w.queue_update(below);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use haiku_content::MineralKind;

  /// The Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// The number of dispenser actions among `events` (R307).
  fn dispensed(events: &[WorldEvent]) -> usize {
    events
      .iter()
      .filter(|e| matches!(e, WorldEvent::DispenserTriggered { .. }))
      .count()
  }

  /// The number of crafter checks among `events` (R307).
  fn crafted(events: &[WorldEvent]) -> usize {
    events
      .iter()
      .filter(|e| matches!(e, WorldEvent::CrafterTriggered { .. }))
      .count()
  }

  /// The `Triggered` value of the block at `pos` (R307).
  fn triggered_at(w: &World, pos: BlockPos) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Triggered)
  }

  #[test]
  fn r307_a_rising_signal_schedules_the_action_4_ticks_later() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    assert_eq!(triggered_at(&w, disp), 1, "on at the signal");
    run_ticks(&mut w, 3);
    assert_eq!(dispensed(&w.drain_events()), 0, "not yet at 3 ticks");
    run_ticks(&mut w, 1);
    let events = w.drain_events();
    assert_eq!(dispensed(&events), 1, "the action at 4 ticks");
    assert!(events.contains(&WorldEvent::DispenserTriggered { pos: disp }));
  }

  #[test]
  fn r307_a_dropper_is_triggered_the_same_way() {
    let mut w = flat_world();
    let drop = BlockPos::new(1, 64, 0);
    put_kind(&mut w, drop, BlockKind::Dropper);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 4);
    let events = w.drain_events();
    assert!(events.contains(&WorldEvent::DispenserTriggered { pos: drop }));
  }

  #[test]
  fn r307_the_triggered_state_follows_the_power() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    assert_eq!(triggered_at(&w, disp), 0, "off at first");
    put_kind(&mut w, src, source());
    assert_eq!(triggered_at(&w, disp), 1, "on while powered");
    put_kind(&mut w, src, BlockKind::Air);
    assert_eq!(triggered_at(&w, disp), 0, "off when the power is lost");
  }

  #[test]
  fn r307_a_held_signal_runs_the_action_once() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    w.drain_events();
    run_ticks(&mut w, 10);
    assert_eq!(dispensed(&w.drain_events()), 1, "one action, not ten");
  }

  #[test]
  fn r307_each_rising_signal_runs_one_action() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    let src = BlockPos::new(0, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    w.drain_events();
    put_kind(&mut w, src, source());
    run_ticks(&mut w, 6);
    put_kind(&mut w, src, BlockKind::Air);
    run_ticks(&mut w, 1);
    put_kind(&mut w, src, source());
    run_ticks(&mut w, 4);
    assert_eq!(dispensed(&w.drain_events()), 2, "one per rising signal");
  }

  #[test]
  fn r307_a_power_at_the_block_above_triggers_a_dispenser() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    w.drain_events();
    // The source touches the cell above the dispenser, not the dispenser.
    put_kind(&mut w, BlockPos::new(2, 65, 0), source());
    assert_eq!(redstone::power_at(&w, disp), 0, "no power at the block");
    assert_eq!(triggered_at(&w, disp), 1, "the power above triggers it");
    run_ticks(&mut w, 4);
    assert_eq!(dispensed(&w.drain_events()), 1, "the action runs");
  }

  #[test]
  fn r307_a_dispenser_with_no_signal_schedules_nothing() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(1, 64, 0), BlockKind::Dispenser);
    w.drain_events();
    run_ticks(&mut w, 10);
    assert!(w.drain_events().is_empty(), "no event without a signal");
  }

  #[test]
  fn r307_a_crafter_checks_4_ticks_after_its_signal() {
    let mut w = flat_world();
    let crafter = BlockPos::new(1, 64, 0);
    put_kind(&mut w, crafter, BlockKind::Crafter);
    w.drain_events();
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 3);
    assert_eq!(crafted(&w.drain_events()), 0, "not yet at 3 ticks");
    run_ticks(&mut w, 1);
    let events = w.drain_events();
    assert_eq!(crafted(&events), 1, "the check at 4 ticks");
    assert!(events.contains(&WorldEvent::CrafterTriggered { pos: crafter }));
  }

  #[test]
  fn r307_a_tick_on_a_cell_that_lost_its_block_emits_nothing() {
    let mut w = flat_world();
    let disp = BlockPos::new(1, 64, 0);
    put_kind(&mut w, disp, BlockKind::Dispenser);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    put_kind(&mut w, disp, BlockKind::Air);
    w.drain_events();
    run_ticks(&mut w, 5);
    assert_eq!(dispensed(&w.drain_events()), 0, "the block is gone");
  }
}
