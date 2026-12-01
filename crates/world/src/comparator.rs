//! Comparators (Spec 5.7.2 (L2144), 5.8.2 (L2185 to L2190); R304): a diode
//! with a compare or a subtract mode and a delay of 2 ticks. Its rear input
//! is the power of the block behind it, and its side inputs are the powers
//! of the two cells beside it.
//!
//! Compare mode outputs the rear input when it is at least the greatest side
//! input, else 0. Subtract mode outputs the rear input minus the greatest
//! side input, not below 0 (L2186, L2187). The output is stored in `Power`,
//! and `Powered` is set while it is above 0 (R304).
//!
//! The rear reading is the analog value of the block behind when it has one:
//! a Copper Bulb reads 15 when lit and 0 when unlit (R305, L2169). A
//! container behind reads its fullness, 0 to 15, from the game through
//! `ContainerFullness` (R364, L2153). Any other block gives its power.
//! Gaps: a Detector Rail, an item frame, or any other analog reading (L2187,
//! L2153), and a reading through one solid block (L2188).
//! A use toggles the mode, which the spec does not name (APPROX): the new
//! output follows the 2 tick delay (APPROX). The scheduled priorities of
//! L2188 are not built (gap), as for the repeater.
//! The reading is taken at the tick, where the containers are known, so a
//! neighbour change only schedules the comparator (R364, APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{consumers, container_fullness, diode, redstone};
use crate::{ContainerFullness, World};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks of the comparator's delay: 2 ticks, 0.1 s (L2190, R304).
pub(crate) const DELAY_TICKS: u32 = 2;

/// The compare mode, value 0 (L1535, L2186). APPROX: the spec gives no
/// default mode, so compare is ours.
pub(crate) const COMPARE: u8 = 0;

/// The subtract mode, value 1 (L1535, L2187).
pub(crate) const SUBTRACT: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The output power of the comparator in state `s`: its stored `Power`
/// (L2144, R304).
pub(crate) fn output(w: &World, s: BlockStateId) -> u8 {
  w.value(s, PropertyKey::Power)
}

/// The value the comparator at `pos` in state `s` should output (L2186,
/// L2187; R304). The rear input is the power the block behind gives it, and
/// the side input is the greatest power of the two cells beside it.
pub(crate) fn wanted(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
  containers: &dyn ContainerFullness,
) -> u8 {
  let rear = rear_input(w, pos, s, containers);
  let [a, b] = diode::sides(w, pos, s);
  let side =
    redstone::power_from(w, pos, a).max(redstone::power_from(w, pos, b));
  if w.value(s, PropertyKey::ComparatorMode) == SUBTRACT {
    rear.saturating_sub(side)
  } else if rear >= side {
    rear
  } else {
    0
  }
}

/// The rear input of the comparator at `pos` in state `s` (L2188; R305,
/// R364): the analog reading of the block behind, where it has one (a
/// lit Copper Bulb, or the fullness of a container), else its power.
fn rear_input(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
  containers: &dyn ContainerFullness,
) -> u8 {
  let behind = diode::behind(w, pos, s);
  consumers::analog(w, behind)
    .or_else(|| container_fullness::reading(w, containers, behind))
    .unwrap_or_else(|| redstone::power_from(w, pos, behind))
}

/// The state `s` with its output set to `out`, and `Powered` set while the
/// output is above 0 (R304).
fn with_output(w: &World, s: BlockStateId, out: u8) -> BlockStateId {
  let s = w.with(s, PropertyKey::Power, out);
  w.with(s, PropertyKey::Powered, u8::from(out > 0))
}

/// Settles the comparator at `pos` in state `s` after a neighbour change
/// (L2190; R304). The wish is not known here, since a container's reading
/// needs the containers of the tick (R364), so the change starts a wait of
/// `DELAY_TICKS`. A wait already due is kept, and the tick finds whether the
/// wish differs from the output.
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  w.schedule_state(pos, s, DELAY_TICKS);
}

/// Runs the scheduled tick of the comparator at `pos` (L2190; R304, R364).
/// The cell is checked again: a cell that holds no comparator does nothing,
/// and a wish that is met does nothing. Otherwise the output takes the wish
/// and its neighbours are updated. `containers` gives a container's reading.
pub(crate) fn tick(
  w: &mut World,
  pos: BlockPos,
  containers: &dyn ContainerFullness,
) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::Comparator {
    return;
  }
  let want = wanted(w, pos, s, containers);
  if want == output(w, s) {
    return;
  }
  let next = with_output(w, s, want);
  w.put(pos, next);
}

/// Takes a use on the comparator at `pos` (R304, APPROX): its mode toggles
/// between compare and subtract. The new output follows the 2 tick delay,
/// since the write queues the comparator for its own update. Returns `false`
/// when `pos` holds no comparator.
pub(crate) fn use_at(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::Comparator {
    return false;
  }
  let next_mode = if w.value(s, PropertyKey::ComparatorMode) == SUBTRACT {
    COMPARE
  } else {
    SUBTRACT
  };
  let next = w.with(s, PropertyKey::ComparatorMode, next_mode);
  w.put(pos, next);
  true
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::container_fullness::tests::FixedReadings;
  use crate::world::tests::{all_chunks, flat_world, put_diode, put_kind};
  use crate::{NoContainers, SetBlockFlags};
  use haiku_content::{CopperStage, MineralKind};
  use haiku_core::Direction;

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

  /// The mode value of the comparator at `pos`.
  fn mode(w: &World, pos: BlockPos) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::ComparatorMode)
  }

  /// Whether the cell at `pos` is powered, by its `Powered` key.
  fn powered_key(w: &World, pos: BlockPos) -> bool {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Powered) == 1
  }

  /// A comparator at (1, 64, 0) facing east, in `mode`, with a dust cell in
  /// front of it at (2, 64, 0). Its rear is (0, 64, 0).
  fn comparator_line(mode: u8) -> (World, BlockPos, BlockPos) {
    let mut w = flat_world();
    let cmp = BlockPos::new(1, 64, 0);
    put_diode(&mut w, cmp, BlockKind::Comparator, Direction::East);
    let s = w.block(cmp).expect("loaded");
    let s = w.with(s, PropertyKey::ComparatorMode, mode);
    w.set_block(cmp, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    let front = BlockPos::new(2, 64, 0);
    put_kind(&mut w, front, BlockKind::RedstoneWire);
    (w, cmp, front)
  }

  /// A dust line at x = 1 from z = 1 to z = 10, fed by a Redstone Block at
  /// (1, 64, 11). The dust at (1, 64, 1), beside the comparator's south
  /// side, is at level 6.
  fn side_input_of_6(w: &mut World) {
    put_kind(w, BlockPos::new(1, 64, 11), source());
    for z in 1..=10 {
      put_kind(w, BlockPos::new(1, 64, z), BlockKind::RedstoneWire);
    }
    assert_eq!(w.power_at(BlockPos::new(1, 64, 1)), 6, "the side input");
  }

  #[test]
  fn r304_a_comparator_outputs_its_rear_input_after_2_ticks() {
    let (mut w, cmp, front) = comparator_line(COMPARE);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(front), 0, "the 2 tick delay has not passed");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(front), 15, "the rear 15 comes out after 2 ticks");
    assert!(powered_key(&w, cmp), "powered while the output is above 0");
    let s = w.block(cmp).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Power), 15, "stored as 15");
  }

  #[test]
  fn r304_a_subtract_comparator_subtracts_the_side_input() {
    let (mut w, _cmp, front) = comparator_line(SUBTRACT);
    side_input_of_6(&mut w);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(front), 0, "the delay has not passed");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(front), 9, "rear 15 minus side 6, after 2 ticks");
  }

  #[test]
  fn r304_a_compare_comparator_outputs_the_rear_only_when_not_below_the_side(
  ) {
    let (mut w, _cmp, front) = comparator_line(COMPARE);
    side_input_of_6(&mut w);
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(front), 0, "no rear input, below the side: 0");
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(front), 15, "rear 15 is at least side 6");
  }

  #[test]
  fn r304_a_subtract_comparator_is_not_below_0() {
    let (mut w, _cmp, front) = comparator_line(SUBTRACT);
    side_input_of_6(&mut w);
    // No rear input: 0 minus 6 is held at 0, not below it.
    put_kind(&mut w, BlockPos::new(0, 64, 0), BlockKind::Air);
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(front), 0, "clamped at 0");
  }

  #[test]
  fn r304_a_comparator_feeds_only_the_block_in_front() {
    let (mut w, _cmp, front) = comparator_line(COMPARE);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    let side = BlockPos::new(1, 64, 1);
    put_kind(&mut w, side, BlockKind::RedstoneWire);
    run_ticks(&mut w, 2);
    assert_eq!(w.power_at(front), 15, "the front");
    assert_eq!(w.power_at(side), 0, "the side gets nothing");
  }

  #[test]
  fn r304_a_right_click_toggles_the_comparator_mode() {
    let (mut w, cmp, _) = comparator_line(COMPARE);
    assert_eq!(mode(&w, cmp), COMPARE);
    assert!(w.use_diode(cmp), "the comparator takes the use");
    assert_eq!(mode(&w, cmp), SUBTRACT, "compare becomes subtract");
    assert!(w.use_diode(cmp));
    assert_eq!(mode(&w, cmp), COMPARE, "and back");
  }

  #[test]
  fn r304_a_powered_comparator_locks_a_repeater_on_its_side() {
    let mut w = flat_world();
    // A comparator at (1, 64, -1) faces south into the side of the repeater
    // at (1, 64, 0), with a Redstone Block behind it at (1, 64, -2).
    let cmp = BlockPos::new(1, 64, -1);
    put_diode(&mut w, cmp, BlockKind::Comparator, Direction::South);
    put_kind(&mut w, BlockPos::new(1, 64, -2), source());
    run_ticks(&mut w, 2);
    assert!(powered_key(&w, cmp), "the comparator outputs 15");
    let rep = BlockPos::new(1, 64, 0);
    put_diode(&mut w, rep, BlockKind::Repeater, Direction::East);
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks(&mut w, 6);
    assert!(!powered_key(&w, rep), "the comparator locks the repeater");
  }

  #[test]
  fn r305_a_comparator_reads_a_lit_copper_bulb_behind_it_as_15() {
    let (mut w, cmp, _) = comparator_line(COMPARE);
    let bulb = BlockPos::new(0, 64, 0);
    put_kind(&mut w, bulb, BlockKind::CopperBulb(CopperStage::Unaffected));
    run_ticks(&mut w, 2);
    let s = w.block(cmp).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Power), 0, "an unlit bulb reads 0");
    let s = w.block(bulb).expect("loaded");
    let lit = w.with(s, PropertyKey::Lit, 1);
    w.set_block(bulb, lit, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    run_ticks(&mut w, 2);
    let s = w.block(cmp).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Power), 15, "a lit bulb reads 15");
  }

  /// Advances `n` game ticks, the due ticks reading `containers` (R364).
  fn run_ticks_with(
    w: &mut World,
    n: u32,
    containers: &dyn ContainerFullness,
  ) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks_with(&chunks, &[], containers);
    }
  }

  /// The stored output of the comparator at `pos` (R364).
  fn stored(w: &World, pos: BlockPos) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, PropertyKey::Power)
  }

  /// The chest at (0, 64, 0), the rear of the comparator at (1, 64, 0)
  /// in `mode`, read as `value` by the fixed readings (R364).
  fn behind_a_container(
    mode: u8,
    kind: BlockKind,
    value: u8,
  ) -> (World, BlockPos, FixedReadings) {
    let (mut w, cmp, _) = comparator_line(mode);
    let rear = BlockPos::new(0, 64, 0);
    put_kind(&mut w, rear, kind);
    let mut fixed = FixedReadings::default();
    fixed.set(rear, value);
    (w, cmp, fixed)
  }

  #[test]
  fn r364_a_comparator_behind_a_half_full_chest_reads_its_fullness() {
    let (mut w, cmp, fixed) =
      behind_a_container(COMPARE, BlockKind::Chest, 8);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 8, "the chest's 8 comes out");
    assert_eq!(w.power_at(BlockPos::new(2, 64, 0)), 8, "and the dust");
  }

  #[test]
  fn r364_an_empty_chest_reads_0() {
    let (mut w, cmp, fixed) =
      behind_a_container(COMPARE, BlockKind::Chest, 0);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 0, "an empty chest reads 0");
  }

  #[test]
  fn r364_a_full_chest_reads_15() {
    let (mut w, cmp, fixed) =
      behind_a_container(COMPARE, BlockKind::Chest, 15);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 15, "a full chest reads 15");
    assert!(powered_key(&w, cmp), "and is powered");
  }

  #[test]
  fn r364_a_barrel_behind_a_comparator_reads_too() {
    let (mut w, cmp, fixed) =
      behind_a_container(COMPARE, BlockKind::Barrel, 5);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 5, "the barrel's 5 comes out");
  }

  #[test]
  fn r364_a_subtract_comparator_takes_a_container_minus_its_side() {
    let (mut w, _cmp, front) = comparator_line(SUBTRACT);
    side_input_of_6(&mut w);
    let rear = BlockPos::new(0, 64, 0);
    put_kind(&mut w, rear, BlockKind::Chest);
    let mut fixed = FixedReadings::default();
    fixed.set(rear, 12);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(w.power_at(front), 6, "chest 12 minus side 6");
  }

  #[test]
  fn r364_a_container_beside_a_comparator_is_not_its_rear() {
    let (mut w, cmp, _) = comparator_line(COMPARE);
    // The chest is on the comparator's south side, not behind it.
    let side = BlockPos::new(1, 64, 1);
    put_kind(&mut w, side, BlockKind::Chest);
    let mut fixed = FixedReadings::default();
    fixed.set(side, 15);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 0, "a side chest gives no rear reading");
  }

  #[test]
  fn r364_a_container_change_reaches_the_comparator_within_2_ticks() {
    let (mut w, cmp, mut fixed) =
      behind_a_container(COMPARE, BlockKind::Chest, 0);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 0, "the chest starts empty");
    fixed.set(BlockPos::new(0, 64, 0), 15);
    w.queue_container_readers(&[BlockPos::new(0, 64, 0)]);
    run_ticks_with(&mut w, 2, &fixed);
    assert_eq!(stored(&w, cmp), 15, "the filled chest reads 15 at once");
  }

  #[test]
  fn r364_a_container_with_no_reading_leaves_the_power_reading() {
    let (mut w, cmp, _) = behind_a_container(COMPARE, BlockKind::Chest, 9);
    run_ticks_with(&mut w, 2, &NoContainers);
    assert_eq!(stored(&w, cmp), 0, "no entry: the chest gives no power");
    put_kind(&mut w, BlockPos::new(0, 64, 0), source());
    run_ticks_with(&mut w, 2, &NoContainers);
    assert_eq!(stored(&w, cmp), 15, "a redstone block still gives 15");
  }
}
