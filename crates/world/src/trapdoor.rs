//! Trapdoors (Spec 4.4.5 (L1657), 5.7.2 (L2162); R373, R420): a trapdoor is
//! one cell. A use toggles a wooden or copper trapdoor (`switch.rs`), a wind
//! burst does the same for a wooden trapdoor (L2085, L2162), and a power
//! edge opens or closes either kind. The Iron Trapdoor is opened only by
//! power (L1657, L2162). A copper trapdoor takes no wind burst, as the spec
//! names only the wood types for it (L2162; R420).
//!
//! - Power: the panel opens at a rising signal and closes at a falling one,
//!   as the door does (`door.rs`, L2162). `Powered` keeps the input seen at
//!   the last settle, so a held signal changes nothing more. APPROX: the
//!   spec gives no rule for a held signal and a use.
//! - Halves: a trapdoor has one cell, so its half is only a shape input
//!   (`block_shapes.rs`, L1657).
//! - Sound: a panel that moves says so by `WorldEvent::PartMoved`, as a
//!   door does (L6276; R612).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone;
use crate::World;
use haiku_content::{BlockStateId, PropertyKey};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the trapdoor at `pos` receives power from its neighbours (L2124;
/// R373).
pub(crate) fn is_powered(w: &World, pos: BlockPos) -> bool {
  redstone::power_at(w, pos) > 0
}

/// Settles the trapdoor at `pos` in state `s` after a neighbour change
/// (L2162; R373). A rising signal opens the panel, and a falling one closes
/// it. A held signal changes nothing, so a use may still toggle a powered
/// trapdoor (APPROX: the spec gives no rule for that).
pub(crate) fn power_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = u8::from(is_powered(w, pos));
  if powered == w.value(s, PropertyKey::Powered) {
    return;
  }
  if powered != w.value(s, PropertyKey::Open) {
    w.part_moved(pos.center(), s, powered == 1);
  }
  let next = w.with(s, PropertyKey::Powered, powered);
  let next = w.with(next, PropertyKey::Open, powered);
  w.put(pos, next);
}

/// Toggles the open state of the wooden trapdoor at `pos` in state `s`, as
/// a use or a wind burst does (L1657, L2085; R373). Its powered state is
/// kept.
pub(crate) fn toggle(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let open = 1 - w.value(s, PropertyKey::Open);
  w.part_moved(pos.center(), s, open == 1);
  let next = w.with(s, PropertyKey::Open, open);
  w.put(pos, next);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::random_ticks::random_tick;
  use crate::switch::use_at;
  use crate::world::tests::{flat_world, moved, put_kind};
  use haiku_content::{BlockKind, CopperStage, WoodType};

  /// The value of `key` in the cell at `pos`.
  fn value(w: &World, pos: BlockPos, key: PropertyKey) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, key)
  }

  #[test]
  fn r373_a_lever_opens_a_wooden_trapdoor_and_its_release_closes_it() {
    let mut w = flat_world();
    let trap = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::WoodTrapdoor(WoodType::Oak));
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "unpowered");
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 1, "power opens it");
    assert_eq!(value(&w, trap, PropertyKey::Powered), 1, "powered");
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "power lost closes");
  }

  #[test]
  fn r373_a_lever_opens_the_iron_trapdoor_and_its_release_closes_it() {
    let mut w = flat_world();
    let trap = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::IronTrapdoor);
    put_kind(&mut w, lever, BlockKind::Lever);
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 1, "power opens it");
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "power lost closes");
  }

  #[test]
  fn r373_a_powered_trapdoor_keeps_its_open_state_until_power_changes() {
    let mut w = flat_world();
    let trap = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_kind(&mut w, trap, BlockKind::WoodTrapdoor(WoodType::Acacia));
    put_kind(&mut w, lever, BlockKind::Lever);
    use_at(&mut w, lever);
    use_at(&mut w, trap);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "a use closes it");
    assert_eq!(value(&w, trap, PropertyKey::Powered), 1, "still powered");
  }

  #[test]
  fn r420_a_lever_opens_a_copper_trapdoor_and_its_release_closes_it() {
    let mut w = flat_world();
    let trap = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    let kind = BlockKind::CopperTrapdoor(CopperStage::Unaffected);
    put_kind(&mut w, trap, kind);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "unpowered");
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 1, "power opens it");
    assert_eq!(value(&w, trap, PropertyKey::Powered), 1, "powered");
    use_at(&mut w, lever);
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "power lost closes");
  }

  #[test]
  fn r420_a_copper_trapdoor_weathers_one_stage_and_keeps_its_state() {
    let mut w = flat_world();
    let trap = BlockPos::new(0, 64, 0);
    let first = BlockKind::CopperTrapdoor(CopperStage::Unaffected);
    put_kind(&mut w, trap, first);
    let mut ticks = 0;
    while w.kind_at(trap) == Some(first) {
      ticks += 1;
      assert!(ticks < 20_000, "no weathering in 20,000 ticks");
      let s = w.block(trap).expect("loaded");
      random_tick(&mut w, trap, s, &[]);
    }
    let exposed = BlockKind::CopperTrapdoor(CopperStage::Exposed);
    assert_eq!(w.kind_at(trap), Some(exposed), "one stage on");
    assert_eq!(value(&w, trap, PropertyKey::Open), 0, "shut is kept");
  }

  #[test]
  fn r612_a_trapdoor_is_heard_when_it_moves() {
    let mut w = flat_world();
    let trap = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    let wood = BlockKind::WoodTrapdoor(WoodType::Oak);
    put_kind(&mut w, trap, wood);
    put_kind(&mut w, lever, BlockKind::Lever);
    w.drain_events();
    use_at(&mut w, trap);
    assert_eq!(moved(&mut w), [(wood, true)], "by a hand");
    // The signal finds it open, and shuts it when it goes.
    use_at(&mut w, lever);
    assert_eq!(moved(&mut w), [(BlockKind::Lever, true)]);
    use_at(&mut w, lever);
    let told = [(BlockKind::Lever, false), (wood, false)];
    assert_eq!(moved(&mut w), told, "by power");
  }
}
