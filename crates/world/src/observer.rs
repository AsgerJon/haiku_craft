//! Observers (Spec 5.7.2 (L2145), 5.8.3 (L2191 to L2194); R305): a block
//! that faces a direction, sees the cell in front of it change, and gives a
//! 2 tick pulse of 15 from its back.
//!
//! The world gives no direction to a block update, so the observer does not
//! read its front cell at each update. `World::write` calls `watch` for each
//! cell whose state changes, and an observer that faces that cell schedules
//! its pulse 2 ticks later. Placement, removal, and any property change all
//! count (L2193), since each one is a write. An observer that is placed
//! while a neighbour powers it schedules a pulse too (`placed`, L2194).
//! APPROX: "powered" is read as `redstone::power_at` above 0.
//!
//! The pulse runs on the observer's own tick: the first tick turns `Powered`
//! on and schedules the second, which turns it off 2 ticks later (L2194). A
//! change while a tick already waits adds nothing, since the tick queue
//! keeps one tick per cell and block (APPROX: the spec names no rule for a
//! change during a pulse). The output is 15 from the back only
//! (`output_to`, L2194), strong into a cube there and weak to dust (the
//! rule of `redstone.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone::{self, MAX_POWER};
use crate::World;
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks from a change to the start of the pulse, and from the start to its
/// end: 2 ticks, 0.1 s (L2191, L2194; R305).
pub(crate) const PULSE_TICKS: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The direction that the observer in state `s` faces: its front, the cell
/// it watches (L2191, R305).
pub(crate) fn facing(w: &World, s: BlockStateId) -> Direction {
  Direction::from_index(usize::from(w.value(s, PropertyKey::Facing)))
}

/// The cell behind the observer at `pos` in state `s`: its back, where its
/// output goes (L2194, R305).
pub(crate) fn back(w: &World, pos: BlockPos, s: BlockStateId) -> BlockPos {
  pos.offset(facing(w, s).opposite())
}

/// The output that the cell `src` gives the cell `to` (Spec 5.7.2 (L2145),
/// 5.8.3; R305). A powered observer gives 15 to the cell behind it and
/// nothing to any other cell. Any other cell gives 0.
pub(crate) fn output_to(w: &World, src: BlockPos, to: BlockPos) -> u8 {
  let Some(s) = w.block(src) else {
    return 0;
  };
  if w.kind_of(s) != BlockKind::Observer {
    return 0;
  }
  if w.value(s, PropertyKey::Powered) == 0 {
    return 0;
  }
  if back(w, src, s) == to {
    MAX_POWER
  } else {
    0
  }
}

/// Whether the observer at `src` joins the dust at `from` as a line end: the
/// dust behind it, where its output goes (R305). Dust in front of it or at a
/// side takes nothing from it, so it does not join there.
pub(crate) fn joins(w: &World, src: BlockPos, from: BlockPos) -> bool {
  let Some(s) = w.block(src) else {
    return false;
  };
  w.kind_of(s) == BlockKind::Observer && back(w, src, s) == from
}

/// Schedules the pulse of each observer that faces `changed`, a cell whose
/// state has just changed (L2191, L2193; R305). Called by `World::write`.
pub(crate) fn watch(w: &mut World, changed: BlockPos) {
  for d in Direction::ALL {
    let pos = changed.offset(d);
    let Some(s) = w.block(pos) else {
      continue;
    };
    // The observer at `pos` faces `changed` when it faces back toward it.
    if w.kind_of(s) == BlockKind::Observer && facing(w, s) == d.opposite() {
      w.schedule_state(pos, s, PULSE_TICKS);
    }
  }
}

/// Schedules the pulse of an observer just placed at `pos` when a neighbour
/// powers it (L2194; R305). Called by `World::write` for a new observer.
pub(crate) fn placed(w: &mut World, pos: BlockPos) {
  if redstone::power_at(w, pos) == 0 {
    return;
  }
  if let Some(s) = w.block(pos) {
    w.schedule_state(pos, s, PULSE_TICKS);
  }
}

/// Runs the scheduled tick of the observer at `pos` (L2194; R305). The first
/// tick turns the pulse on and schedules the second, which turns it off. A
/// cell that holds no observer does nothing.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::Observer {
    return;
  }
  let on = w.value(s, PropertyKey::Powered) == 1;
  let next = w.with(s, PropertyKey::Powered, u8::from(!on));
  w.put(pos, next);
  if !on {
    w.schedule_state(pos, next, PULSE_TICKS);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use crate::SetBlockFlags;
  use haiku_content::{MineralKind, RockKind};

  /// The Redstone Block, a strong source of 15 on every side.
  fn source() -> BlockKind {
    BlockKind::MineralBlock(MineralKind::Redstone)
  }

  /// Places an observer at `pos` facing `d` and settles the light (R305).
  fn put_observer(w: &mut World, pos: BlockPos, d: Direction) {
    let s = w.state_of(BlockKind::Observer);
    let s = w.with(s, PropertyKey::Facing, d.index() as u8);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Whether the observer at `pos` is pulsing, so its output is on.
  fn pulsing(w: &World, pos: BlockPos) -> bool {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Powered) == 1
  }

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  #[test]
  fn r305_an_observer_pulses_2_ticks_after_its_front_block_changes() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let front = BlockPos::new(1, 64, 0);
    put_kind(&mut w, front, BlockKind::Rock(RockKind::Stone));
    run_ticks(&mut w, 1);
    assert!(!pulsing(&w, obs), "the pulse waits 2 ticks after 1");
    run_ticks(&mut w, 1);
    assert!(pulsing(&w, obs), "on 2 ticks after the change");
  }

  #[test]
  fn r305_the_pulse_gives_15_from_the_back_for_2_ticks() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let back_cell = BlockPos::new(-1, 64, 0);
    put_kind(&mut w, back_cell, BlockKind::RedstoneWire);
    let stone = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    assert_eq!(w.power_at(back_cell), 0, "no pulse yet");
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(back_cell), 15, "the back gets 15 while on");
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(back_cell), 0, "off 2 ticks later");
  }

  #[test]
  fn r305_the_observer_gives_nothing_from_its_front_or_its_sides() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let stone = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, BlockPos::new(1, 64, 0), stone);
    run_ticks(&mut w, 2);
    assert!(pulsing(&w, obs), "on for the pulse");
    assert_eq!(w.power_at(BlockPos::new(1, 64, 0)), 0, "the front");
    assert_eq!(w.power_at(BlockPos::new(0, 64, 1)), 0, "a side");
    assert_eq!(w.power_at(BlockPos::new(0, 64, -1)), 0, "the other side");
  }

  #[test]
  fn r305_a_change_at_the_back_or_a_side_does_not_pulse() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let stone = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, BlockPos::new(-1, 64, 0), stone);
    put_kind(&mut w, BlockPos::new(0, 64, 1), stone);
    run_ticks(&mut w, 5);
    assert!(!pulsing(&w, obs), "only the front is watched");
  }

  #[test]
  fn r305_a_change_while_the_pulse_is_on_starts_no_second_pulse() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let front = BlockPos::new(1, 64, 0);
    put_kind(&mut w, front, BlockKind::Rock(RockKind::Stone));
    run_ticks(&mut w, 2);
    assert!(pulsing(&w, obs), "on");
    put_kind(&mut w, front, BlockKind::Air);
    run_ticks(&mut w, 2);
    assert!(!pulsing(&w, obs), "the pulse ends at 4 ticks");
    run_ticks(&mut w, 4);
    assert!(!pulsing(&w, obs), "the change during the pulse made no pulse");
  }

  #[test]
  fn r305_placing_an_observer_beside_a_power_source_pulses_it() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(1, 64, 0), source());
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::West);
    run_ticks(&mut w, 1);
    assert!(!pulsing(&w, obs), "the pulse waits 2 ticks after placement");
    run_ticks(&mut w, 1);
    assert!(pulsing(&w, obs), "a placed observer that is powered pulses");
  }

  #[test]
  fn r305_two_facing_observers_keep_pulsing_each_other_without_a_cascade() {
    let mut w = flat_world();
    let a = BlockPos::new(0, 64, 0);
    let b = BlockPos::new(1, 64, 0);
    put_observer(&mut w, a, Direction::East);
    put_observer(&mut w, b, Direction::West);
    let mut rises = 0;
    let mut was = false;
    for _ in 0..40 {
      run_ticks(&mut w, 1);
      let now = pulsing(&w, a);
      if now && !was {
        rises += 1;
      }
      was = now;
    }
    assert!(rises >= 5, "a clock of two observers pulses, {rises} rises");
  }

  #[test]
  fn r305_a_back_that_is_a_dust_wire_joins_the_observer() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::East);
    let back_cell = BlockPos::new(-1, 64, 0);
    put_kind(&mut w, back_cell, BlockKind::RedstoneWire);
    let s = w.block(back_cell).expect("loaded");
    let east = w.value(s, PropertyKey::WireEast);
    assert_eq!(east, 1, "the wire joins the observer on its back");
    assert!(joins(&w, obs, back_cell));
    assert!(!joins(&w, obs, BlockPos::new(1, 64, 0)), "not the front");
  }

  #[test]
  fn r305_an_observer_names_its_back_opposite_its_facing() {
    let mut w = flat_world();
    let obs = BlockPos::new(0, 64, 0);
    put_observer(&mut w, obs, Direction::North);
    let s = w.block(obs).expect("loaded");
    assert_eq!(facing(&w, s), Direction::North);
    assert_eq!(back(&w, obs, s), BlockPos::new(0, 64, 1), "south of it");
  }
}
