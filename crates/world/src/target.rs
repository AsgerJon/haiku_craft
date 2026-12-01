//! Targets: a projectile that hits a target powers it for a while (Spec
//! 5.8.6; R366).
//!
//! A hit sets the output from where it lands on the face: the centre gives
//! 15 and the edge gives 1 (L2210). The output is kept in the `Power`
//! state, which the neighbours read. The target gives it weakly to every
//! neighbour that is not a cube, and so to dust beside it (APPROX: the spec
//! gives no strength for a target, and the daylight detector is the nearest
//! precedent, R306). It is released by a scheduled tick, 20 ticks after a
//! hit by an arrow or another pickup-style projectile and 8 ticks after any
//! other (L2211). A later hit cancels the release of the earlier one, so
//! each hit holds for its own time (APPROX: the spec gives no rule for a
//! second hit).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockHit, World};
use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a target stays powered after an arrow or another pickup-style
/// projectile hits it: 20 ticks, 1 s (L2211; R366).
pub(crate) const PICKUP_HOLD_TICKS: u32 = 20;

/// Ticks a target stays powered after any other projectile hits it: 8
/// ticks, 0.4 s (L2211; R366).
pub(crate) const OTHER_HOLD_TICKS: u32 = 8;

/// The output at the centre of a face (L2210; R366).
const CENTRE_SIGNAL: f64 = 15.0;

/// The output at the edge of a face (L2210; R366).
const EDGE_SIGNAL: f64 = 1.0;

/// The output lost per block of offset from the centre. The output falls
/// by 14 from the centre to the edge, which is 0.5 block away (APPROX,
/// R366: the spec gives the two ends and no curve between them).
const SIGNAL_PER_BLOCK: f64 = (CENTRE_SIGNAL - EDGE_SIGNAL) / 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `pos` holds a target (R366).
pub(crate) fn is_target(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos) == Some(BlockKind::Target)
}

/// The output of the target at `pos`, 0 to 15, or 0 for any other cell
/// (L2210; R366).
pub(crate) fn output(w: &World, pos: BlockPos) -> u8 {
  let Some(s) = w.block(pos) else {
    return 0;
  };
  if w.kind_of(s) != BlockKind::Target {
    return 0;
  }
  w.value(s, PropertyKey::Power)
}

/// The output that a hit gives, from where it lands on its face (L2210;
/// R366).
///
/// The offset from the centre of the face is the larger of the two in-face
/// offsets, from 0 at the centre to 0.5 at an edge. The output falls from
/// 15 at the centre to 1 at the edge, and is rounded up (APPROX, R366).
pub(crate) fn signal_at(hit: &BlockHit) -> u8 {
  let dx = hit.point.x - f64::from(hit.pos.x) - 0.5;
  let dy = hit.point.y - f64::from(hit.pos.y) - 0.5;
  let dz = hit.point.z - f64::from(hit.pos.z) - 0.5;
  let (a, b) = match hit.face {
    Direction::Up | Direction::Down => (dx, dz),
    Direction::North | Direction::South => (dx, dy),
    Direction::East | Direction::West => (dz, dy),
  };
  let offset = a.abs().max(b.abs());
  let raw = CENTRE_SIGNAL - SIGNAL_PER_BLOCK * offset;
  raw.ceil().clamp(EDGE_SIGNAL, CENTRE_SIGNAL) as u8
}

/// Takes a projectile's hit on the target at `hit.pos` (L2210, L2211;
/// R366). The output is set from the hit point, and the target is released
/// after the hold of the projectile: `pickup_style` is true for an arrow.
/// A later hit cancels the release of the earlier one. Returns `false`
/// when the cell holds no target.
pub(crate) fn strike(
  w: &mut World,
  hit: &BlockHit,
  pickup_style: bool,
) -> bool {
  let Some(s) = w.block(hit.pos) else {
    return false;
  };
  if w.kind_of(s) != BlockKind::Target {
    return false;
  }
  let next = w.with(s, PropertyKey::Power, signal_at(hit));
  w.put(hit.pos, next);
  let block = w.content().blocks.block_of(next);
  w.cancel_tick(hit.pos, block);
  let hold = if pickup_style {
    PICKUP_HOLD_TICKS
  } else {
    OTHER_HOLD_TICKS
  };
  w.schedule_state(hit.pos, next, hold);
  true
}

/// Releases the target at `pos` when its scheduled tick runs (L2211;
/// R366). A cell that holds no powered target does nothing.
pub(crate) fn release_tick(w: &mut World, pos: BlockPos) {
  let Some(s) = w.block(pos) else {
    return;
  };
  if w.kind_of(s) != BlockKind::Target {
    return;
  }
  if w.value(s, PropertyKey::Power) > 0 {
    let next = w.with(s, PropertyKey::Power, 0);
    w.put(pos, next);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::switch;
  use crate::world::tests::{all_chunks, flat_world, put_kind};
  use haiku_content::WoodType;
  use haiku_core::Vec3;

  /// A hit on the west face of the block at `pos`, `offset` blocks from
  /// the centre of that face toward +z.
  fn west_hit(pos: BlockPos, offset: f64) -> BlockHit {
    BlockHit {
      pos,
      face: Direction::West,
      point: Vec3::new(
        f64::from(pos.x),
        f64::from(pos.y) + 0.5,
        f64::from(pos.z) + 0.5 + offset,
      ),
    }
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
  fn r366_a_centre_hit_gives_15_and_an_edge_hit_gives_1() {
    let pos = BlockPos::new(0, 64, 0);
    assert_eq!(signal_at(&west_hit(pos, 0.0)), 15, "the centre");
    assert_eq!(signal_at(&west_hit(pos, 0.5)), 1, "the edge");
    assert_eq!(signal_at(&west_hit(pos, -0.5)), 1, "the other edge");
  }

  #[test]
  fn r366_the_output_falls_between_the_centre_and_the_edge() {
    let pos = BlockPos::new(0, 64, 0);
    assert_eq!(signal_at(&west_hit(pos, 0.25)), 8, "a quarter out");
    assert_eq!(signal_at(&west_hit(pos, 0.1)), 13, "rounded up");
  }

  #[test]
  fn r366_an_arrow_hit_powers_a_target_for_20_ticks() {
    let mut w = flat_world();
    let target = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, target, BlockKind::Target);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert_eq!(w.power_at(dust), 0, "the target is off");
    assert!(w.projectile_hit(west_hit(target, 0.0), true));
    assert_eq!(w.power_at(dust), 15, "a centre hit gives 15");
    run_ticks(&mut w, 19);
    assert_eq!(w.power_at(dust), 15, "still powered after 19 ticks");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(dust), 0, "released after 20 ticks");
  }

  #[test]
  fn r366_another_projectile_holds_a_target_for_8_ticks() {
    let mut w = flat_world();
    let target = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, target, BlockKind::Target);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert!(w.projectile_hit(west_hit(target, 0.0), false));
    run_ticks(&mut w, 7);
    assert_eq!(w.power_at(dust), 15, "still powered after 7 ticks");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(dust), 0, "released after 8 ticks");
  }

  #[test]
  fn r366_a_second_hit_gives_its_own_full_hold() {
    let mut w = flat_world();
    let target = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, target, BlockKind::Target);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert!(w.projectile_hit(west_hit(target, 0.0), true));
    run_ticks(&mut w, 10);
    assert!(w.projectile_hit(west_hit(target, 0.0), true));
    run_ticks(&mut w, 19);
    assert_eq!(w.power_at(dust), 15, "the second hit holds to tick 30");
    run_ticks(&mut w, 1);
    assert_eq!(w.power_at(dust), 0, "released 20 ticks after it");
  }

  #[test]
  fn r366_an_off_centre_hit_powers_the_dust_less() {
    let mut w = flat_world();
    let target = BlockPos::new(0, 64, 0);
    let dust = BlockPos::new(1, 64, 0);
    put_kind(&mut w, target, BlockKind::Target);
    put_kind(&mut w, dust, BlockKind::RedstoneWire);
    assert!(w.projectile_hit(west_hit(target, 0.25), true));
    assert_eq!(w.power_at(dust), 8, "the output of a quarter-out hit");
  }

  #[test]
  fn r366_an_arrow_presses_a_wooden_button_for_30_ticks() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::WoodButton(WoodType::Oak));
    assert!(w.projectile_hit(west_hit(button, 0.0), true));
    assert!(switch::is_powered(&w, button), "pressed by the arrow");
    run_ticks(&mut w, 29);
    assert!(switch::is_powered(&w, button), "still pressed after 29");
    run_ticks(&mut w, 1);
    assert!(!switch::is_powered(&w, button), "released after 30");
  }

  #[test]
  fn r366_an_arrow_does_not_press_a_stone_button() {
    let mut w = flat_world();
    let button = BlockPos::new(0, 64, 0);
    put_kind(&mut w, button, BlockKind::StoneButton);
    assert!(!w.projectile_hit(west_hit(button, 0.0), true), "no reaction");
    assert!(!switch::is_powered(&w, button), "still up (L2135)");
  }

  #[test]
  fn r366_an_arrow_does_not_toggle_a_lever() {
    let mut w = flat_world();
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert!(!w.projectile_hit(west_hit(lever, 0.0), true), "no reaction");
    assert!(!switch::is_powered(&w, lever), "still off (L2134)");
  }

  #[test]
  fn r366_a_projectile_hit_on_air_takes_no_reaction() {
    let mut w = flat_world();
    let air = BlockPos::new(5, 64, 5);
    assert!(!w.projectile_hit(west_hit(air, 0.0), true));
  }
}
