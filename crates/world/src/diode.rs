//! Diodes: the rules that Repeaters and Comparators share (Spec 5.7.2,
//! 5.8.2, 5.8.4; R304).
//!
//! A diode faces one of the four horizontal directions. It takes its input
//! from the cell behind it, it gives its output to the cell in front of it
//! only, and it has two side cells that can feed it side inputs (a
//! comparator reads them; a repeater is locked by them). Its output is
//! stored in its state, so a neighbour reads it with `output_to` and never
//! recomputes it.
//! Its output changes through a scheduled tick, which the repeater and the
//! comparator own (`repeater.rs`, `comparator.rs`).
//!
//! A diode wakes for any change within two blocks of it, since a full cube
//! one block away can carry a change from a source two blocks away (R304). A
//! diode does not wake another diode, so the wake does not loop.
//!
//! Dust joins a diode only along the diode's own axis, which is its input
//! and its front (INFERRED from L2126, R304): dust beside its sides does not
//! take its output.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{comparator, redstone, repeater, ContainerFullness, World};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the block at `pos` is a diode, powered or not (R304).
pub(crate) fn is_diode_at(w: &World, pos: BlockPos) -> bool {
  w.kind_at(pos).is_some_and(BlockKind::is_diode)
}

/// The horizontal direction that the diode in state `s` faces, which is the
/// direction of its front (R304).
pub(crate) fn facing(w: &World, s: BlockStateId) -> Direction {
  let index = w.value(s, PropertyKey::HorizontalFacing);
  Direction::HORIZONTAL[usize::from(index)]
}

/// The cell behind the diode at `pos` in state `s`: its input (R304).
pub(crate) fn behind(w: &World, pos: BlockPos, s: BlockStateId) -> BlockPos {
  pos.offset(facing(w, s).opposite())
}

/// The two cells beside the diode at `pos` in state `s`: its side inputs
/// (L2186, R304).
pub(crate) fn sides(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
) -> [BlockPos; 2] {
  let f = facing(w, s);
  [
    pos.offset(f.rotate_cw()),
    pos.offset(f.rotate_cw().opposite()),
  ]
}

/// The output that the cell `src` gives the cell `to` (Spec 5.7.2, 5.7.1;
/// R304). A diode gives its output to the cell in front of it only, and
/// gives nothing to any other cell. Any cell that is not a diode gives 0.
pub(crate) fn output_to(w: &World, src: BlockPos, to: BlockPos) -> u8 {
  let Some(s) = w.block(src) else {
    return 0;
  };
  let kind = w.kind_of(s);
  if !kind.is_diode() || src.offset(facing(w, s)) != to {
    return 0;
  }
  match kind {
    BlockKind::Repeater => repeater::output(w, s),
    _ => comparator::output(w, s),
  }
}

/// Whether the diode at `src` joins the dust at `from` as a line end (R304).
/// A diode joins dust on its input side or its front, which is its axis
/// (INFERRED, L2126). Any other cell is not a diode, and joins nothing here.
pub(crate) fn joins(w: &World, src: BlockPos, from: BlockPos) -> bool {
  let Some(s) = w.block(src) else {
    return false;
  };
  if !w.kind_of(s).is_diode() {
    return false;
  }
  let f = facing(w, s);
  from == src.offset(f) || from == src.offset(f.opposite())
}

/// Settles the diode at `pos` in state `s` after a neighbour change (R304).
pub(crate) fn update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  match w.kind_of(s) {
    BlockKind::Repeater => repeater::update(w, pos, s),
    _ => comparator::update(w, pos, s),
  }
}

/// Runs the scheduled tick of the diode at `pos` (R304). A cell that holds
/// no diode does nothing. `containers` gives a container's reading to a
/// comparator (R364).
pub(crate) fn tick(
  w: &mut World,
  pos: BlockPos,
  containers: &dyn ContainerFullness,
) {
  let Some(s) = w.block(pos) else {
    return;
  };
  match w.kind_of(s) {
    BlockKind::Repeater => repeater::tick(w, pos),
    BlockKind::Comparator => comparator::tick(w, pos, containers),
    _ => {}
  }
}

/// Takes a use on the diode at `pos` (R304): a repeater cycles its delay
/// and a comparator toggles its mode. Returns `false` when `pos` holds no
/// diode.
pub(crate) fn use_at(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  match w.kind_of(s) {
    BlockKind::Repeater => repeater::use_at(w, pos),
    BlockKind::Comparator => comparator::use_at(w, pos),
    _ => false,
  }
}

/// Queues every diode within two blocks of `pos` for an update (R304). A
/// diode's input can change through a full cube one block away, so a change
/// within two blocks can reach it.
pub(crate) fn queue_diodes_near(w: &mut World, pos: BlockPos) {
  for dx in -2_i32..=2 {
    for dy in -2_i32..=2 {
      for dz in -2_i32..=2 {
        let reach = dx.abs() + dy.abs() + dz.abs();
        if reach == 0 || reach > 2 {
          continue;
        }
        let p = pos.add(dx, dy, dz);
        if is_diode_at(w, p) {
          w.queue_update(p);
        }
      }
    }
  }
}

/// The power that the cell `pos` gets from the cell behind a diode in state
/// `s` (R304): the input of a repeater. A comparator's rear reading also
/// takes a copper bulb's analog value and a container's fullness, in
/// `comparator::wanted` (R305, R364).
pub(crate) fn input(w: &World, pos: BlockPos, s: BlockStateId) -> u8 {
  redstone::power_from(w, pos, behind(w, pos, s))
}

/// Whether a powered repeater or comparator feeds a side of the diode at
/// `pos` in state `s` (L2199, R304). The side diode's output is read with
/// `output_to`, which is 0 unless the side diode faces `pos`.
pub(crate) fn fed_from_side(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
) -> bool {
  sides(w, pos, s)
    .into_iter()
    .any(|side| output_to(w, side, pos) > 0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_diode};
  use crate::SetBlockFlags;

  #[test]
  fn r304_a_diode_gives_its_output_to_the_front_only() {
    let mut w = flat_world();
    let rep = BlockPos::new(0, 64, 0);
    put_diode(&mut w, rep, BlockKind::Repeater, Direction::East);
    // Its output is stored, so the test sets it on rather than waiting for
    // the delay tick.
    let s = w.block(rep).expect("loaded");
    let on = w.with(s, PropertyKey::Powered, 1);
    w.set_block(rep, on, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
    let front = BlockPos::new(1, 64, 0);
    assert_eq!(output_to(&w, rep, front), 15, "powered, to the front");
    assert_eq!(output_to(&w, rep, BlockPos::new(-1, 64, 0)), 0, "back");
    assert_eq!(output_to(&w, rep, BlockPos::new(0, 64, 1)), 0, "side");
    assert_eq!(output_to(&w, rep, BlockPos::new(0, 63, 0)), 0, "below");
  }

  #[test]
  fn r304_dust_joins_a_diode_on_its_axis_and_not_on_its_side() {
    let mut w = flat_world();
    let rep = BlockPos::new(0, 64, 0);
    put_diode(&mut w, rep, BlockKind::Repeater, Direction::East);
    assert!(joins(&w, rep, BlockPos::new(1, 64, 0)), "the front");
    assert!(joins(&w, rep, BlockPos::new(-1, 64, 0)), "the input");
    assert!(!joins(&w, rep, BlockPos::new(0, 64, 1)), "the side");
  }

  #[test]
  fn r304_a_diode_names_its_input_and_its_sides() {
    let mut w = flat_world();
    let rep = BlockPos::new(0, 64, 0);
    put_diode(&mut w, rep, BlockKind::Repeater, Direction::North);
    let s = w.block(rep).expect("loaded");
    assert_eq!(behind(&w, rep, s), BlockPos::new(0, 64, 1), "south");
    let [a, b] = sides(&w, rep, s);
    assert_eq!(a, BlockPos::new(1, 64, 0), "east");
    assert_eq!(b, BlockPos::new(-1, 64, 0), "west");
  }
}
