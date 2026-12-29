//! Doors (Spec 4.4.5 (L1655), 5.7.2 (L2162); R372, R420): a door is two
//! blocks tall, and its halves move together. A use toggles a wooden or
//! copper door (`switch.rs`), and a power edge opens or closes either kind,
//! with the Iron Door opened only by power (L1655, L2162). A copper door
//! takes no wind burst, as the spec names only the wood door for that
//! (L1655; R420).
//!
//! - Power: the panel opens at a rising signal and closes at a falling one,
//!   as the copper bulb follows its input (L2162, R305). `Powered` keeps the
//!   input seen at the last settle, so a held signal changes nothing more.
//!   APPROX: either half counts as powered, as the spec gives no half rule.
//! - Halves: both halves hold the same `Open` and `Powered`, so a write is
//!   made to each of them (R372). A copper door's halves also share one
//!   stage, written together by `put_stage` (R420).
//! - Sound: a door that opens or shuts says so once, for both halves, by
//!   `WorldEvent::PartMoved` (L1655; R612). A signal that finds the panel
//!   where it would put it changes `Powered` alone and is not heard.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::random_ticks::convert;
use crate::redstone;
use crate::World;
use haiku_content::{BlockStateId, DoubleBlockHalf, PropertyKey, StateFlags};
use haiku_core::{BlockPos, Direction, Vec3};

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

/// The middle of the door with a half in the state `s` at `pos`: the point
/// where its two halves meet (R612).
fn middle(w: &World, pos: BlockPos, s: BlockStateId) -> Vec3 {
  let lower = w.value(s, PropertyKey::DoubleBlockHalf)
    == DoubleBlockHalf::Lower.index();
  let up = if lower { 0.5 } else { -0.5 };
  pos.center() + Vec3::new(0.0, up, 0.0)
}

/// Writes `powered` and `open` to both halves of the door at `pos`, whose
/// state is `s` (R372). The second half is written after the first, so
/// each write settles its own cell in turn. A panel that moves is heard
/// once (R612).
fn settle(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  powered: u8,
  open: u8,
) {
  if open != w.value(s, PropertyKey::Open) {
    let at = middle(w, pos, s);
    w.part_moved(at, s, open == 1);
  }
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

/// The cell of the other half of the copper door at `pos` in state `s`, or
/// `None` when `s` is not a copper door (R420). Unlike `partner`, it does
/// not need the other half to hold the same stage, since a door that is
/// weathering is changed one half at a time.
pub(crate) fn copper_other_half(
  w: &World,
  pos: BlockPos,
  s: BlockStateId,
) -> Option<BlockPos> {
  if !w.kind_of(s).is_copper_door() {
    return None;
  }
  let lower = w.value(s, PropertyKey::DoubleBlockHalf)
    == DoubleBlockHalf::Lower.index();
  Some(if lower {
    pos.offset(Direction::Up)
  } else {
    pos.offset(Direction::Down)
  })
}

/// Writes `new`, the state of the copper door at `pos` after a change from
/// `s` such as weathering, scraping, or waxing (R423), with its other half
/// at the same stage (R420). Both halves are written quietly and then
/// notified, so no half is seen alone, which `partner_ok` would break. A
/// cell that is not a copper door, or whose other half is not a loaded
/// copper door, is written alone. A copper chest keeps its contents: its
/// stages are blocks of their own, and yet the chest is the same (L1718,
/// R572).
pub(crate) fn put_stage(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  new: BlockStateId,
) {
  let half = copper_other_half(w, pos, s)
    .and_then(|p| w.block(p).map(|o| (p, o)))
    .filter(|&(_, o)| w.kind_of(o).is_copper_door());
  let Some((other, o)) = half else {
    let blocks = &w.content().blocks;
    let entity = StateFlags::HAS_BLOCK_ENTITY;
    if blocks.info(s).flags.contains(entity)
      && blocks.info(new).flags.contains(entity)
    {
      w.put_keeping_entity(pos, new);
    } else {
      w.put(pos, new);
    }
    return;
  };
  let theirs = convert(w, o, w.kind_of(new));
  w.put_quiet(pos, new);
  w.put_quiet(other, theirs);
  w.notify(&[pos, other]);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::random_ticks::random_tick;
  use crate::world::tests::{flat_world, moved, put_kind};
  use crate::{SetBlockFlags, WorldEvent};
  use haiku_content::{BlockKind, CopperStage, RockKind, WoodType};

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

  #[test]
  fn r420_a_use_opens_and_closes_a_copper_door_on_both_halves() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    let kind = BlockKind::CopperDoor(CopperStage::Unaffected);
    put_door(&mut w, lower, kind);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "shut at first");
    assert!(
      crate::switch::use_at(&mut w, upper),
      "the top takes the use"
    );
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "lower open");
    assert_eq!(value(&w, upper, PropertyKey::Open), 1, "upper open too");
    assert!(crate::switch::use_at(&mut w, lower), "the bottom takes it");
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "lower shut");
    assert_eq!(value(&w, upper, PropertyKey::Open), 0, "upper shut too");
  }

  #[test]
  fn r420_a_lever_opens_a_copper_door_and_its_release_closes_it() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    let kind = BlockKind::CopperDoor(CopperStage::Exposed);
    put_door(&mut w, lower, kind);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "unpowered");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "power opens it");
    assert_eq!(value(&w, lower, PropertyKey::Powered), 1, "powered");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "power lost closes");
  }

  #[test]
  fn r420_a_copper_door_weathers_with_both_halves_in_step() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    let first = BlockKind::CopperDoor(CopperStage::Unaffected);
    let exposed = BlockKind::CopperDoor(CopperStage::Exposed);
    put_door(&mut w, lower, first);
    let mut ticks = 0;
    while w.kind_at(lower) == Some(first) {
      ticks += 1;
      assert!(ticks < 20_000, "no weathering in 20,000 ticks");
      let s = w.block(lower).expect("loaded");
      random_tick(&mut w, lower, s, &[]);
    }
    assert_eq!(w.kind_at(lower), Some(exposed), "the lower half steps");
    assert_eq!(w.kind_at(upper), Some(exposed), "the upper half steps too");
    assert_eq!(value(&w, lower, PropertyKey::DoubleBlockHalf), 0, "lower");
    assert_eq!(value(&w, upper, PropertyKey::DoubleBlockHalf), 1, "upper");
    let s = w.block(lower).expect("loaded");
    assert_eq!(partner(&w, lower, s), Some(upper), "still one door");
  }

  #[test]
  fn r420_the_copper_door_halves_are_one_block_for_the_weathering() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    let kind = BlockKind::CopperDoor(CopperStage::Weathered);
    put_door(&mut w, lower, kind);
    let s = w.block(upper).expect("loaded");
    assert!(
      !crate::random_ticks::ticks_randomly(w.content(), s),
      "the upper half takes no tick of its own"
    );
    let s = w.block(lower).expect("loaded");
    assert!(crate::random_ticks::ticks_randomly(w.content(), s));
  }

  #[test]
  fn r423_a_waxed_copper_door_opens_by_use_and_by_power() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let upper = lower.offset(Direction::Up);
    let lever = BlockPos::new(0, 64, 0);
    let kind = BlockKind::WaxedCopperDoor(CopperStage::Weathered);
    put_door(&mut w, lower, kind);
    put_kind(&mut w, lever, BlockKind::Lever);
    assert!(crate::switch::use_at(&mut w, upper), "the top takes a use");
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "lower open");
    assert_eq!(value(&w, upper, PropertyKey::Open), 1, "upper open too");
    assert!(crate::switch::use_at(&mut w, lower), "the bottom takes one");
    assert_eq!(value(&w, upper, PropertyKey::Open), 0, "upper shut");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "power opens it");
    crate::switch::use_at(&mut w, lever);
    assert_eq!(value(&w, lower, PropertyKey::Open), 0, "power lost: shut");
    assert_eq!(w.kind_at(upper), Some(kind), "the waxed stage is kept");
  }

  #[test]
  fn r572_a_copper_chest_keeps_its_contents_through_a_stage_change() {
    let mut w = flat_world();
    let p = BlockPos::new(0, 64, 0);
    let first = BlockKind::CopperChest(CopperStage::Unaffected);
    let exposed = BlockKind::CopperChest(CopperStage::Exposed);
    put_kind(&mut w, p, first);
    w.drain_events();
    let s = w.block(p).expect("loaded");
    let next = convert(&w, s, exposed);
    put_stage(&mut w, p, s, next);
    assert_eq!(w.kind_at(p), Some(exposed), "weathered");
    assert!(w.drain_events().is_empty(), "no block entity is lost");
    assert!(w.scrape_copper(p), "an axe takes the stage off");
    assert_eq!(w.kind_at(p), Some(first), "scraped");
    assert!(w.drain_events().is_empty(), "none is lost here either");
  }

  #[test]
  fn r612_a_door_is_heard_once_in_its_middle_whichever_half_is_used() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let upper = lower.offset(Direction::Up);
    let kind = BlockKind::WoodDoor(WoodType::Oak);
    put_door(&mut w, lower, kind);
    w.drain_events();
    let at = Vec3::new(0.5, 65.0, 0.5);
    for (half, on) in [(lower, true), (upper, false), (upper, true)] {
      assert!(crate::switch::use_at(&mut w, half), "the use takes it");
      let told = [WorldEvent::PartMoved { at, kind, on }];
      assert_eq!(w.drain_events(), told, "one sound for both halves");
    }
  }

  #[test]
  fn r612_power_is_heard_when_it_moves_the_door_and_not_else() {
    let mut w = flat_world();
    let lower = BlockPos::new(1, 64, 0);
    let lever = BlockPos::new(0, 64, 0);
    put_door(&mut w, lower, BlockKind::IronDoor);
    put_kind(&mut w, lever, BlockKind::Lever);
    w.drain_events();
    crate::switch::use_at(&mut w, lower);
    assert!(moved(&mut w).is_empty(), "no hand opens the iron door");
    let (switch, door) = (BlockKind::Lever, BlockKind::IronDoor);
    crate::switch::use_at(&mut w, lever);
    assert_eq!(moved(&mut w), [(switch, true), (door, true)]);
    crate::switch::use_at(&mut w, lever);
    assert_eq!(moved(&mut w), [(switch, false), (door, false)]);
    // A wooden door that a hand shut under power does not move when the
    // power goes.
    let wood = BlockKind::WoodDoor(WoodType::Oak);
    put_door(&mut w, lower, wood);
    w.drain_events();
    crate::switch::use_at(&mut w, lever);
    crate::switch::use_at(&mut w, lower);
    let told = [(switch, true), (wood, true), (wood, false)];
    assert_eq!(moved(&mut w), told);
    crate::switch::use_at(&mut w, lever);
    assert_eq!(moved(&mut w), [(switch, false)], "it was shut already");
  }

  #[test]
  fn r612_a_door_whose_state_is_only_written_is_silent() {
    let mut w = flat_world();
    let lower = BlockPos::new(0, 64, 0);
    let first = BlockKind::CopperDoor(CopperStage::Unaffected);
    put_door(&mut w, lower, first);
    crate::switch::use_at(&mut w, lower);
    w.drain_events();
    // It weathers, is scraped, and is waxed, while it stands open.
    let s = w.block(lower).expect("loaded");
    let exposed = BlockKind::CopperDoor(CopperStage::Exposed);
    let next = convert(&w, s, exposed);
    put_stage(&mut w, lower, s, next);
    assert_eq!(w.kind_at(lower), Some(exposed));
    assert!(w.scrape_copper(lower), "an axe takes the stage off");
    assert!(w.apply_wax(lower), "honeycomb waxes it");
    assert_eq!(value(&w, lower, PropertyKey::Open), 1, "still open");
    // The plan of an End ship writes the state of her doors so.
    let s = w.block(lower).expect("loaded");
    let shut = w.with(s, PropertyKey::Open, 0);
    w.set_block(lower, shut, SetBlockFlags::LIGHT).expect("loaded");
    // And it is broken.
    put_kind(&mut w, lower, BlockKind::Air);
    assert_eq!(w.kind_at(lower.offset(Direction::Up)), Some(BlockKind::Air));
    assert!(moved(&mut w).is_empty(), "none of it is a door that moves");
  }
}
