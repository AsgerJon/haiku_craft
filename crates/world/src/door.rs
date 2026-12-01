//! Doors (Spec 4.4.5 (L1655), 5.7.2 (L2162); R372): a door is two blocks
//! tall, and its halves move together. A use toggles a wooden door
//! (`switch.rs`), and a power edge opens or closes either kind, with the
//! Iron Door opened only by power (L1655, L2162).
//!
//! - Power: the panel opens at a rising signal and closes at a falling one,
//!   as the copper bulb follows its input (L2162, R305). `Powered` keeps the
//!   input seen at the last settle, so a held signal changes nothing more.
//!   APPROX: either half counts as powered, as the spec gives no half rule.
//! - Halves: both halves hold the same `Open` and `Powered`, so a write is
//!   made to each of them (R372).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone;
use crate::World;
use haiku_content::{BlockStateId, DoubleBlockHalf, PropertyKey};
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

/// The other half of the door at `pos` in state `s`, or `None` when that
/// cell lies outside the loaded world or holds no door of the same kind
/// (L1525; R372).
pub(crate) fn partner(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
) -> Option<BlockPos> {
  let lower = w.value(s, PropertyKey::DoubleBlockHalf)
    == DoubleBlockHalf::Lower.index();
  let other = if lower {
    pos.offset(Direction::Up)
  } else {
    pos.offset(Direction::Down)
  };
  let o = w.block(other)?;
  let blocks = &w.content().blocks;
  (blocks.block_of(o) == blocks.block_of(s)).then_some(other)
}

/// Whether the door at `pos` in state `s` receives power, from either of
/// its halves (L2124; R372). APPROX: the spec gives no rule for halves.
pub(crate) fn is_powered(w: &World, pos: BlockPos, s: BlockStateId) -> bool {
  let here = redstone::power_at(w, pos) > 0;
  let there =
    partner(w, pos, s).is_some_and(|p| redstone::power_at(w, p) > 0);
  here || there
}

/// The state `s` with its `Powered` and `Open` values set (R372).
fn with_flags(
  w: &World,
  s: BlockStateId,
  powered: u8,
  open: u8,
) -> BlockStateId {
  let s = w.with(s, PropertyKey::Powered, powered);
  w.with(s, PropertyKey::Open, open)
}

/// Writes `powered` and `open` to both halves of the door at `pos`, whose
/// state is `s` (R372). The second half is written after the first, so
/// each write settles its own cell in turn.
fn settle(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  powered: u8,
  open: u8,
) {
  let next = with_flags(w, s, powered, open);
  w.put(pos, next);
  if let Some(p) = partner(w, pos, s) {
    let other = w.block(p).expect("a partner lies in a loaded cell");
    let mine = with_flags(w, other, powered, open);
    w.put(p, mine);
  }
}

/// Settles the door at `pos` in state `s` after a neighbour change (L2162;
/// R372). A rising signal opens the panel, and a falling one closes it. A
/// held signal changes nothing, so a use may still toggle the door while
/// it is powered (APPROX: the spec gives no rule for that).
pub(crate) fn power_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = u8::from(is_powered(w, pos, s));
  if powered == w.value(s, PropertyKey::Powered) {
    return;
  }
  settle(w, pos, s, powered, powered);
}

/// Toggles the open state of the door at `pos` in state `s` for both
/// halves, as a use does (L1655; R372). Its powered state is kept.
pub(crate) fn toggle(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = w.value(s, PropertyKey::Powered);
  let open = 1 - w.value(s, PropertyKey::Open);
  settle(w, pos, s, powered, open);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind};
  use haiku_content::{BlockKind, RockKind, WoodType};

  /// Places a door of `kind` with its lower cell at `lower` and its upper
  /// cell above it, both written before any update runs (R372).
  fn put_door(w: &mut World, lower: BlockPos, kind: BlockKind) {
    let s = w.state_of(kind);
    let up = w.with(
      s,
      PropertyKey::DoubleBlockHalf,
      DoubleBlockHalf::Upper.index(),
    );
    let upper = lower.offset(Direction::Up);
    w.put_quiet(lower, s);
    w.put_quiet(upper, up);
    w.notify(&[lower, upper]);
    w.process_light(usize::MAX);
  }

  /// The value of `key` in the cell at `pos`.
  fn value(w: &World, pos: BlockPos, key: PropertyKey) -> u8 {
    let s = w.block(pos).expect("loaded");
    w.value(s, key)
  }

  #[test]
  fn r372_a_door_has_two_halves_of_one_kind() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    put_door(&mut w, lower, BlockKind::WoodDoor(WoodType::Oak));
    let upper = lower.offset(Direction::Up);
    assert_eq!(w.kind_at(lower), Some(BlockKind::WoodDoor(WoodType::Oak)));
    assert_eq!(w.kind_at(upper), Some(BlockKind::WoodDoor(WoodType::Oak)));
    assert_eq!(value(&w, lower, PropertyKey::DoubleBlockHalf), 0, "lower");
    assert_eq!(value(&w, upper, PropertyKey::DoubleBlockHalf), 1, "upper");
    let s = w.block(lower).expect("loaded");
    assert_eq!(partner(&w, lower, s), Some(upper), "the upper half pairs");
  }

  #[test]
  fn r372_a_wooden_door_opens_and_closes_on_use() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    put_door(&mut w, lower, BlockKind::WoodDoor(WoodType::Oak));
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "closed at first");
    assert!(crate::switch::use_at(&mut w, lower), "the use takes it");
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "lower open");
    assert_eq!(value(&w, upper, PropertyKey::Open), 1, "upper open too");
    assert!(crate::switch::use_at(&mut w, upper), "a use on the top too");
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "closed again");
    assert_eq!(value(&w, upper, PropertyKey::Open), 0, "upper closed too");
  }

  #[test]
  fn r372_a_use_on_either_half_toggles_the_whole_door_once() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    put_door(&mut w, lower, BlockKind::WoodDoor(WoodType::Spruce));
    assert!(crate::switch::use_at(&mut w, upper), "the top takes it");
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "one toggle opens");
    assert_eq!(value(&w, upper, PropertyKey::Open), 1, "both halves");
  }

  #[test]
  fn r372_the_iron_door_takes_no_use() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    put_door(&mut w, lower, BlockKind::IronDoor);
    assert!(!crate::switch::use_at(&mut w, lower), "no hand opens it");
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "still shut");
  }

  #[test]
  fn r372_a_lever_opens_the_iron_door_and_its_release_closes_it() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_door(&mut w, lower, BlockKind::IronDoor);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "unpowered");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "power opens it");
    assert_eq!(value(&w, lower, PropertyKey::Powered), 1, "powered");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "power lost closes");
  }

  #[test]
  fn r372_a_lever_powers_the_upper_half_of_a_wooden_door() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let upper = lower.offset(Direction::Up);
    let lever = BlockPos::new(0, 65, 0);
    // A floor lever needs a solid mount below it (L1529).
    let mount = BlockPos::new(0, 64, 0);
    put_kind(&mut w, mount, BlockKind::Rock(RockKind::Stone));
    put_door(&mut w, lower, BlockKind::WoodDoor(WoodType::Birch));
    put_kind(&mut w, lever, BlockKind::Lever);
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, upper, PropertyKey::Open), 1, "the top opens");
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "the bottom too");
  }

  #[test]
  fn r372_a_powered_door_keeps_its_open_state_until_power_changes() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_door(&mut w, lower, BlockKind::WoodDoor(WoodType::Acacia));
    put_kind(&mut w, lever, BlockKind::Lever);
    crate::switch::use_at(&mut w, lever);
    crate::switch::use_at(&mut w, lower);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "a use closes it");
    assert_eq!(value(&w, lower, PropertyKey::Powered), 1, "still powered");
  }
}
