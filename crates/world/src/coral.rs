//! Live coral dies without water (Spec 4.4.14 (L1753), 4.1.9 (L1512)).
//!
//! Live coral is a live coral block, plant, fan, or wall fan (R208,
//! R376). When no water touches it, it is scheduled to die. If the tick is
//! due and still no water touches it, it becomes its dead form and keeps
//! its waterlogged state (`random_ticks::convert`). The spec says only
//! that live coral dies "after a short delay" (L1753), so the delay is
//! APPROX. Dead coral has no water rule (R376).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::random_ticks;
use crate::World;
use haiku_content::{BlockStateId, FluidKind};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks from a check with no water beside live coral to its death
/// (APPROX, R376: L1753 gives only "a short delay").
pub(crate) const CORAL_DIE_DELAY: u32 = 60;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether any of the six neighbours of `pos` holds water (R376). Flowing
/// and source water both count (APPROX). The cell's own water does not.
pub(crate) fn water_beside(w: &World, pos: BlockPos) -> bool {
  Direction::ALL.iter().any(|&d| {
    w.fluid(pos.offset(d))
      .is_some_and(|f| f.kind == FluidKind::Water)
  })
}

/// Schedules the death of the live coral `s` at `pos` when no water is
/// beside it (R376). Water beside it cancels nothing, as the tick checks
/// again when it is due.
pub(crate) fn schedule(w: &mut World, pos: BlockPos, s: BlockStateId) {
  if !water_beside(w, pos) {
    w.schedule_state(pos, s, CORAL_DIE_DELAY);
  }
}

/// Kills the live coral at `pos` when its tick is due and still no water
/// is beside it (R376). Its dead form keeps its waterlogged state.
///
/// # Panics
///
/// When `pos` is not in a loaded chunk, or holds a block that is not live
/// coral. The scheduled ticks send only live coral here.
pub(crate) fn tick(w: &mut World, pos: BlockPos) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  if water_beside(w, pos) {
    return;
  }
  let dead = w
    .kind_of(s)
    .dead_coral()
    .expect("only live coral is scheduled to die (R376)");
  let new = random_ticks::convert(w, s, dead);
  w.put(pos, new);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind, SURFACE};
  use crate::SetBlockFlags;
  use haiku_content::{BlockKind, CoralKind, PropertyKey, RockKind};

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// The cell on the grass that the coral tests build on.
  fn spot() -> BlockPos {
    BlockPos::new(2, SURFACE + 1, 2)
  }

  /// Puts `kind` at `pos` and runs its neighbour update, as a placement
  /// does (R376).
  fn place_and_notify(w: &mut World, pos: BlockPos, kind: BlockKind) {
    put_kind(w, pos, kind);
    w.notify(&[pos]);
  }

  /// Puts `kind` at `pos` waterlogged, as live coral sits in water
  /// (L1512), and runs its neighbour update (R376). Dry coral beside
  /// flowing water is washed away (L1862), so the live coral tests need
  /// this form.
  fn place_waterlogged(w: &mut World, pos: BlockPos, kind: BlockKind) {
    let s = w.state_of(kind);
    let s = w.with(s, PropertyKey::Waterlogged, 1);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    w.notify(&[pos]);
  }

  #[test]
  fn r376_the_death_delay_is_sixty_ticks_approx() {
    assert_eq!(CORAL_DIE_DELAY, 60, "APPROX: L1753 gives no number");
  }

  #[test]
  fn r376_water_beside_is_any_of_the_six_neighbours() {
    let mut w = flat_world();
    let pos = spot();
    assert!(!water_beside(&w, pos), "no water yet");
    put_kind(&mut w, pos.offset(Direction::East), BlockKind::Water);
    assert!(water_beside(&w, pos), "water to the east");
    let mut above = flat_world();
    put_kind(&mut above, pos.offset(Direction::Up), BlockKind::Water);
    assert!(water_beside(&above, pos), "water above");
  }

  #[test]
  fn r376_live_coral_without_water_dies_after_the_delay() {
    let mut w = flat_world();
    let pos = spot();
    let live = BlockKind::CoralPlant(CoralKind::Tube);
    place_and_notify(&mut w, pos, live);
    run_ticks(&mut w, CORAL_DIE_DELAY - 1);
    assert_eq!(w.kind_at(pos), Some(live), "alive before the delay");
    run_ticks(&mut w, 2);
    assert_eq!(
      w.kind_at(pos),
      Some(BlockKind::DeadCoralPlant(CoralKind::Tube)),
      "L1753 (R376)"
    );
  }

  #[test]
  fn r376_live_coral_with_water_beside_it_stays_alive() {
    let mut w = flat_world();
    let pos = spot();
    let live = BlockKind::CoralPlant(CoralKind::Brain);
    place_waterlogged(&mut w, pos, live);
    put_kind(&mut w, pos.offset(Direction::North), BlockKind::Water);
    w.notify(&[pos]);
    run_ticks(&mut w, CORAL_DIE_DELAY * 4);
    assert_eq!(w.kind_at(pos), Some(live), "water beside keeps it");
  }

  #[test]
  fn r376_a_dead_coral_fan_has_no_water_rule() {
    let mut w = flat_world();
    let pos = spot();
    let dead = BlockKind::DeadCoralFan(CoralKind::Horn);
    place_and_notify(&mut w, pos, dead);
    run_ticks(&mut w, CORAL_DIE_DELAY * 4);
    assert_eq!(w.kind_at(pos), Some(dead), "dead coral needs no water");
  }

  #[test]
  fn r376_a_live_coral_block_dies_without_water_to_its_dead_form() {
    let mut w = flat_world();
    let pos = spot();
    place_and_notify(&mut w, pos, BlockKind::FireCoralBlock);
    run_ticks(&mut w, CORAL_DIE_DELAY + 2);
    assert_eq!(
      w.kind_at(pos),
      Some(BlockKind::DeadFireCoralBlock),
      "L1753, R208"
    );
  }

  #[test]
  fn r376_a_live_wall_fan_dies_and_keeps_its_facing() {
    let mut w = flat_world();
    let pos = spot();
    let wall = BlockKind::CoralWallFan(CoralKind::Bubble);
    let s = w.state_of(wall);
    let s = w.with(s, PropertyKey::HorizontalFacing, 2);
    // Facing 2 is South (N, E, S, W), so its wall is the stone to the
    // North. A fan with no wall behind it breaks (R376).
    let wall_cell = pos.offset(Direction::North);
    put_kind(&mut w, wall_cell, BlockKind::Rock(RockKind::Stone));
    let flags = SetBlockFlags::DEFAULT;
    w.set_block(pos, s, flags).expect("loaded");
    w.notify(&[pos]);
    run_ticks(&mut w, CORAL_DIE_DELAY + 2);
    assert_eq!(
      w.kind_at(pos),
      Some(BlockKind::DeadCoralWallFan(CoralKind::Bubble)),
      "L1753 (R376)"
    );
    let dead = pos_state(&w, pos);
    assert_eq!(w.value(dead, PropertyKey::HorizontalFacing), 2, "APPROX");
  }

  /// The state at `pos`, which the test has placed.
  fn pos_state(w: &World, pos: BlockPos) -> BlockStateId {
    w.block(pos).expect("placed")
  }
}
