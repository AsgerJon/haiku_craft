//! Pressure plates: the power a plate gives while occupied, and the hold
//! after its last occupant leaves (Spec 5.7.2; R302).
//!
//! The session counts the entities inside each plate's box every tick and
//! calls `World::settle_pressure_plate`. A plate with occupants is powered,
//! and any release waiting for it is cancelled. A plate without occupants
//! keeps its power until a scheduled tick releases it: 20 ticks for the
//! stone, polished blackstone, and wooden plates (L2137, L2138), and 10
//! ticks for the weighted plates (L2139, L2140). A weighted plate gives its
//! entity count as its signal, which is kept in its `Power` state.
//!
//! A plate clicks when it comes on and when it is released, by
//! `WorldEvent::PartMoved`, and not when its count changes in between
//! (L6277; R612).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone::MAX_POWER;
use crate::World;
use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a stone, polished blackstone, or wooden plate stays powered after
/// its last occupant leaves: 20 ticks, 1.0 s (L2137, L2138).
pub(crate) const PLATE_HOLD_TICKS: u32 = 20;

/// Ticks a weighted plate keeps its signal after its last occupant leaves:
/// 10 ticks, 0.5 s (L2139, L2140).
pub(crate) const WEIGHTED_HOLD_TICKS: u32 = 10;

/// The entity count at which a light plate reaches its full signal of 15
/// (L2139).
const LIGHT_CAP: u32 = 15;

/// The entity count at which a heavy plate reaches its full signal of 15
/// (L2140).
const HEAVY_CAP: u32 = 150;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The signal of a weighted plate of `kind` under `count` entities (L2139,
/// L2140; R302). A light plate gives the count capped at 15. A heavy plate
/// gives the count capped at 150, divided by 150 and times 15, rounded up.
/// Any other kind gives 0.
pub(crate) fn weighted_signal(kind: BlockKind, count: u32) -> u8 {
  match kind {
    BlockKind::LightWeightedPressurePlate => {
      let capped = count.min(LIGHT_CAP);
      // At most 15, so the cast keeps every bit.
      capped as u8
    }
    BlockKind::HeavyWeightedPressurePlate => {
      let capped = count.min(HEAVY_CAP);
      let scaled = (capped * u32::from(MAX_POWER)).div_ceil(HEAVY_CAP);
      // At most 15, so the cast keeps every bit.
      scaled as u8
    }
    _ => 0,
  }
}

/// The power that the plate at `pos` gives its neighbours (Spec 5.7.2;
/// R302). A weighted plate gives its signal, and a stone, polished
/// blackstone, or wooden plate gives 15 while powered. Any other cell, or
/// a cell in an unloaded chunk, gives 0.
pub(crate) fn output(w: &World, pos: BlockPos) -> u8 {
  let Some(s) = w.block(pos) else {
    return 0;
  };
  let kind = w.kind_of(s);
  if kind.is_weighted_plate() {
    w.value(s, PropertyKey::Power)
  } else if kind.is_pressure_plate()
    && w.value(s, PropertyKey::Powered) == 1
  {
    MAX_POWER
  } else {
    0
  }
}

/// Whether `pos` holds a pressure plate (R302).
pub(crate) fn is_plate(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(|k| k.is_pressure_plate())
}

/// The cell a plate at `pos` gives strong power to: the block beneath it
/// (APPROX, R302: the spec gives no strength for plates, so the lever rule
/// of L1529 and R301 is used).
pub(crate) fn mount(pos: BlockPos) -> BlockPos {
  pos.offset(Direction::Down)
}

/// Settles the plate at `pos` against its occupants (Spec 5.7.2; R302).
///
/// `occupants` counts every entity inside the plate's box, and `living`
/// the living ones. A stone or polished blackstone plate counts only
/// `living`, and every other plate counts `occupants`. An occupied plate
/// is powered and any release waiting for it is cancelled. A plate that
/// was powered and is now empty is released after its hold, once. Returns
/// whether the plate still gives power after the call, and `false` for a
/// cell that holds no pressure plate.
pub(crate) fn settle(
  w: &mut World,
  pos: BlockPos,
  occupants: u32,
  living: u32,
) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  let kind = w.kind_of(s);
  if !kind.is_pressure_plate() {
    return false;
  }
  let block = w.content().blocks.block_of(s);
  if kind.is_weighted_plate() {
    let signal = weighted_signal(kind, occupants);
    if signal > 0 {
      w.cancel_tick(pos, block);
      let next = w.with(s, PropertyKey::Power, signal);
      if next != s {
        if w.value(s, PropertyKey::Power) == 0 {
          w.part_moved(pos.center(), s, true);
        }
        w.put(pos, next);
      }
      return true;
    }
    // The signal holds through the hold, so only the release is queued.
    if w.value(s, PropertyKey::Power) > 0 {
      w.schedule_state(pos, s, WEIGHTED_HOLD_TICKS);
      return true;
    }
    return false;
  }
  let count = if kind.is_living_only_plate() {
    living
  } else {
    occupants
  };
  let powered = w.value(s, PropertyKey::Powered) == 1;
  if count > 0 {
    w.cancel_tick(pos, block);
    if !powered {
      w.part_moved(pos.center(), s, true);
      let next = w.with(s, PropertyKey::Powered, 1);
      w.put(pos, next);
    }
    return true;
  }
  if powered {
    w.schedule_state(pos, s, PLATE_HOLD_TICKS);
  }
  powered
}

/// Releases the plate at `pos` when its scheduled tick runs (Spec 5.7.2;
/// R302). The cell is checked again: a cell that holds no pressure plate,
/// or a plate with no power left, does nothing.
pub(crate) fn release_tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  let kind = w.kind_of(s);
  if !kind.is_pressure_plate() {
    return;
  }
  let next = if kind.is_weighted_plate() {
    if w.value(s, PropertyKey::Power) == 0 {
      return;
    }
    w.with(s, PropertyKey::Power, 0)
  } else {
    if w.value(s, PropertyKey::Powered) == 0 {
      return;
    }
    w.with(s, PropertyKey::Powered, 0)
  };
  w.part_moved(pos.center(), s, false);
  w.put(pos, next);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, moved, put_kind};
  use haiku_content::{RockKind, WoodType};

  /// Advances `n` game ticks, running the due scheduled ticks.
  fn run_ticks(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  /// Whether the plate at `pos` gives any power.
  fn active(w: &World, pos: BlockPos) -> bool {
    output(w, pos) > 0
  }

  #[test]
  fn r302_a_light_signal_is_the_count_capped_at_15() {
    let light = BlockKind::LightWeightedPressurePlate;
    assert_eq!(weighted_signal(light, 0), 0);
    assert_eq!(weighted_signal(light, 3), 3);
    assert_eq!(weighted_signal(light, 15), 15);
    assert_eq!(weighted_signal(light, 40), 15, "capped");
  }

  #[test]
  fn r302_a_heavy_signal_scales_the_count_up_to_15_rounding_up() {
    let heavy = BlockKind::HeavyWeightedPressurePlate;
    assert_eq!(weighted_signal(heavy, 0), 0);
    assert_eq!(weighted_signal(heavy, 1), 1, "the ceiling of 0.1");
    assert_eq!(weighted_signal(heavy, 10), 1, "exactly 1.0");
    assert_eq!(weighted_signal(heavy, 11), 2, "the ceiling of 1.1");
    assert_eq!(weighted_signal(heavy, 75), 8, "the ceiling of 7.5");
    assert_eq!(weighted_signal(heavy, 150), 15);
    assert_eq!(weighted_signal(heavy, 400), 15, "capped at 150");
  }

  #[test]
  fn r302_a_wooden_plate_is_pressed_by_any_entity_and_powers_dust() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, plate, BlockKind::WoodPressurePlate(WoodType::Oak));
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert_eq!(w.power_at(dust), 0, "off");
    assert!(settle(&mut w, plate, 1, 0), "an item (no living) presses it");
    assert_eq!(w.power_at(dust), 15, "the plate gives 15 to touched dust");
  }

  #[test]
  fn r302_a_stone_plate_ignores_an_item_and_takes_a_living_creature() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    put_kind(&mut w, plate, BlockKind::StonePressurePlate);
    assert!(!settle(&mut w, plate, 1, 0), "an item is not living");
    assert!(!active(&w, plate));
    assert!(settle(&mut w, plate, 1, 1), "a mob presses it");
    assert!(active(&w, plate));
  }

  #[test]
  fn r302_a_wooden_plate_holds_exactly_20_ticks_after_its_last_occupant() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    put_kind(&mut w, plate, BlockKind::WoodPressurePlate(WoodType::Oak));
    assert!(settle(&mut w, plate, 1, 0), "pressed");
    assert!(settle(&mut w, plate, 0, 0), "the occupant leaves: held");
    run_ticks(&mut w, 19);
    assert!(active(&w, plate), "still powered after 19 ticks");
    run_ticks(&mut w, 1);
    assert!(!active(&w, plate), "released after 20 ticks");
  }

  #[test]
  fn r302_an_occupant_who_returns_cancels_the_release_and_restarts_it() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    put_kind(&mut w, plate, BlockKind::WoodPressurePlate(WoodType::Oak));
    settle(&mut w, plate, 1, 0);
    settle(&mut w, plate, 0, 0);
    run_ticks(&mut w, 10);
    assert!(settle(&mut w, plate, 1, 0), "back on: the release cancelled");
    run_ticks(&mut w, 15);
    assert!(active(&w, plate), "no release while occupied");
    settle(&mut w, plate, 0, 0);
    run_ticks(&mut w, 19);
    assert!(active(&w, plate), "held 19 ticks after the second leave");
    run_ticks(&mut w, 1);
    assert!(!active(&w, plate), "released 20 ticks after the second leave");
  }

  #[test]
  fn r302_a_light_plate_holds_its_signal_for_10_ticks_after_it_empties() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, plate, BlockKind::LightWeightedPressurePlate);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert!(settle(&mut w, plate, 5, 0));
    assert_eq!(w.power_at(dust), 5, "the signal is the count");
    assert!(settle(&mut w, plate, 0, 0), "the signal is held");
    run_ticks(&mut w, 9);
    assert_eq!(w.power_at(dust), 5, "held for 9 ticks");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(dust), 0, "released after 10 ticks");
  }

  #[test]
  fn r302_a_plate_powers_the_cube_under_it_and_the_dust_beside_it() {
    let mut w = flat_world();
    let cube = BlockPos::new(0, 64, 0);
    let plate = BlockPos::new(0, 65, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, cube, BlockKind::Rock(RockKind::Stone));
    put_kind(&mut w, plate, BlockKind::WoodPressurePlate(WoodType::Oak));
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert_eq!(w.power_at(dust), 0, "off");
    settle(&mut w, plate, 1, 0);
    assert_eq!(w.power_at(dust), 15, "the cube carries the strong power");
  }

  #[test]
  fn r302_a_plate_that_leaves_its_cell_takes_its_release_with_it() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    put_kind(&mut w, plate, BlockKind::StonePressurePlate);
    assert!(settle(&mut w, plate, 0, 1));
    assert!(settle(&mut w, plate, 0, 0), "held");
    put_kind(&mut w, plate, BlockKind::Air);
    put_kind(&mut w, plate, BlockKind::StonePressurePlate);
    // Powered by hand, with no release queued for it.
    let s = w.state_of(BlockKind::StonePressurePlate);
    let on = w.with(s, PropertyKey::Powered, 1);
    w.put(plate, on);
    run_ticks(&mut w, 25);
    assert!(active(&w, plate), "the old release missed the new plate");
  }

  #[test]
  fn r612_a_plate_clicks_when_it_comes_on_and_when_it_is_released() {
    let mut w = flat_world();
    let plate = BlockPos::new(0, 64, 0);
    let light = BlockKind::LightWeightedPressurePlate;
    for (kind, hold) in [
      (BlockKind::StonePressurePlate, PLATE_HOLD_TICKS),
      (light, WEIGHTED_HOLD_TICKS),
    ] {
      put_kind(&mut w, plate, kind);
      w.drain_events();
      settle(&mut w, plate, 1, 1);
      assert_eq!(moved(&mut w), [(kind, true)], "pressed");
      // He stands on it, somebody joins him, and he is alone again.
      for count in [1, 1, 2, 3, 1] {
        run_ticks(&mut w, 1);
        settle(&mut w, plate, count, count);
      }
      assert!(moved(&mut w).is_empty(), "{kind:?}: no more clicks");
      settle(&mut w, plate, 0, 0);
      run_ticks(&mut w, hold - 1);
      assert!(moved(&mut w).is_empty(), "{kind:?} is held");
      run_ticks(&mut w, 1);
      assert_eq!(moved(&mut w), [(kind, false)], "released");
    }
  }
}
