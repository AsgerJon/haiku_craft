//! Copper waxing and scraping (Spec 4.4.10 (L1718, L1719), 6.2.5,
//! L4454, L2849; R421, R423). Oxidation itself is in random_ticks.rs; this
//! module holds the wax, honeycomb waxing, and the axe's scrape.
//!
//! The wax is the `Waxed` flag of each copper kind (R421), except for the
//! copper doors and trapdoors, whose waxed forms are kinds of their own
//! (R423). A waxed block keeps its stage and never weathers. Honeycomb sets
//! the flag, or turns an unwaxed door or trapdoor into its waxed kind of the
//! same stage. An axe clears the wax when there is some, and otherwise steps
//! the block back one stage. APPROX: the spec gives the wax removal (L1719)
//! and the scrape (L1719, L2440) but no order between them, so one use does
//! one of them. Both halves of a door change together (R420, R423).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::random_ticks::{copper_stage, stage_rank};
use crate::World;
use haiku_content::{
  BlockKind, BlockStateId, Content, CopperStage, PropertyKey,
};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The `Waxed` flag of waxed copper.
const WAXED_ON: u8 = 1;

/// The `Waxed` flag of unwaxed copper.
const WAXED_OFF: u8 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `s` is waxed copper: a Waxed Copper Door or Trapdoor kind (R423),
/// or a kind whose `Waxed` flag is set (R421). False for other kinds.
pub fn is_waxed(c: &Content, s: BlockStateId) -> bool {
  let kind = c.blocks.kind_of(s);
  kind.is_waxed_copper_door()
    || kind.is_waxed_copper_trapdoor()
    || c.blocks.value(s, PropertyKey::Waxed) == Some(WAXED_ON)
}

/// The state `s` has once honeycomb waxes it, or `None` when `s` cannot be
/// waxed or is already waxed. An unwaxed copper door or trapdoor becomes its
/// waxed kind of the same stage, keeping the state the two kinds share
/// (L2849; R423). A kind with a `Waxed` flag gets the flag (R421).
pub fn wax(c: &Content, s: BlockStateId) -> Option<BlockStateId> {
  if let Some(waxed) = waxed_family(c.blocks.kind_of(s)) {
    return Some(carry(c, s, waxed));
  }
  match c.blocks.value(s, PropertyKey::Waxed) {
    Some(WAXED_OFF) => {
      Some(c.blocks.with_value(s, PropertyKey::Waxed, WAXED_ON))
    }
    _ => None,
  }
}

/// The state an axe leaves on `s` (R421). A waxed door or trapdoor becomes
/// its unwaxed kind of the same stage (R423). Other waxed copper loses its
/// wax and keeps its stage. Unwaxed copper, with or without a wax flag,
/// steps back one stage (R420). `None` for a kind that does not weather, and
/// for unwaxed unaffected copper.
pub fn scrape(c: &Content, s: BlockStateId) -> Option<BlockStateId> {
  let kind = c.blocks.kind_of(s);
  if let Some(unwaxed) = unwaxed_family(kind) {
    return Some(carry(c, s, unwaxed));
  }
  if c.blocks.value(s, PropertyKey::Waxed) == Some(WAXED_ON) {
    return Some(c.blocks.with_value(s, PropertyKey::Waxed, WAXED_OFF));
  }
  let previous = previous_stage(kind)?;
  Some(carry(c, s, previous))
}

/// The waxed kind of the unwaxed copper door or trapdoor `k`, at the same
/// stage (L2849; R423). `None` for every other kind.
pub(crate) fn waxed_family(k: BlockKind) -> Option<BlockKind> {
  Some(match k {
    BlockKind::CopperDoor(s) => BlockKind::WaxedCopperDoor(s),
    BlockKind::CopperTrapdoor(s) => BlockKind::WaxedCopperTrapdoor(s),
    _ => return None,
  })
}

/// The unwaxed copper door or trapdoor of the waxed kind `k`, at the same
/// stage (L2849; R423). `None` for every other kind.
pub(crate) fn unwaxed_family(k: BlockKind) -> Option<BlockKind> {
  Some(match k {
    BlockKind::WaxedCopperDoor(s) => BlockKind::CopperDoor(s),
    BlockKind::WaxedCopperTrapdoor(s) => BlockKind::CopperTrapdoor(s),
    _ => return None,
  })
}

/// The kind one stage less weathered than `k` (R421). `None` for
/// unaffected copper and for kinds that do not weather.
pub(crate) fn previous_stage(k: BlockKind) -> Option<BlockKind> {
  let rank = stage_rank(copper_stage(k)?);
  if rank == 0 {
    return None;
  }
  with_stage(k, CopperStage::ALL[rank - 1])
}

/// The kind of the same family as `k` at stage `s` (R421). `None` for a
/// kind that does not weather.
pub(crate) fn with_stage(k: BlockKind, s: CopperStage) -> Option<BlockKind> {
  Some(match k {
    BlockKind::CopperBlock(_) => BlockKind::CopperBlock(s),
    BlockKind::CutCopper(_) => BlockKind::CutCopper(s),
    BlockKind::CutCopperStairs(_) => BlockKind::CutCopperStairs(s),
    BlockKind::CutCopperSlab(_) => BlockKind::CutCopperSlab(s),
    BlockKind::ChiseledCopper(_) => BlockKind::ChiseledCopper(s),
    BlockKind::CopperGrate(_) => BlockKind::CopperGrate(s),
    BlockKind::CopperBars(_) => BlockKind::CopperBars(s),
    BlockKind::CopperChain(_) => BlockKind::CopperChain(s),
    BlockKind::LightningRod(_) => BlockKind::LightningRod(s),
    BlockKind::CopperLantern(_) => BlockKind::CopperLantern(s),
    BlockKind::CopperBulb(_) => BlockKind::CopperBulb(s),
    BlockKind::CopperChest(_) => BlockKind::CopperChest(s),
    BlockKind::CopperDoor(_) => BlockKind::CopperDoor(s),
    BlockKind::CopperTrapdoor(_) => BlockKind::CopperTrapdoor(s),
    BlockKind::WaxedCopperDoor(_) => BlockKind::WaxedCopperDoor(s),
    BlockKind::WaxedCopperTrapdoor(_) => BlockKind::WaxedCopperTrapdoor(s),
    _ => return None,
  })
}

/// The state of `to` that keeps every property `old` shares with it, so
/// a bulb or chest keeps its lit, powered, or chest state (R242, R421).
fn carry(c: &Content, old: BlockStateId, to: BlockKind) -> BlockStateId {
  let blocks = &c.blocks;
  let from_def = blocks.def(blocks.block_of(old));
  let to_def = blocks.def(blocks.id(to));
  let mut next = blocks.default_state(to);
  for spec in from_def.properties {
    let shared = to_def.property_index(spec.key).is_some();
    if let Some(v) = blocks.value(old, spec.key).filter(|_| shared) {
      next = blocks.with_value(next, spec.key, v);
    }
  }
  next
}

impl World {
  /// Waxes the copper block at `pos` with honeycomb (R421). A copper door
  /// turns both halves into its waxed kind together (R423). Returns false
  /// when the block is not copper or is already waxed.
  pub fn apply_wax(&mut self, pos: BlockPos) -> bool {
    let Some(s) = self.block(pos) else {
      return false;
    };
    let Some(next) = wax(self.content(), s) else {
      return false;
    };
    crate::door::put_stage(self, pos, s, next);
    true
  }

  /// Scrapes the copper block at `pos` with an axe (R421). A copper door
  /// steps both halves back together (R420), and a waxed one loses its
  /// wax on both (R423). Returns false when the block is not copper or the
  /// scrape changes nothing.
  pub fn scrape_copper(&mut self, pos: BlockPos) -> bool {
    let Some(s) = self.block(pos) else {
      return false;
    };
    let Some(next) = scrape(self.content(), s) else {
      return false;
    };
    crate::door::put_stage(self, pos, s, next);
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::random_ticks::{random_tick, ticks_randomly, weathered};
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use haiku_content::DoubleBlockHalf;
  use haiku_core::Direction;

  fn ground() -> BlockPos {
    BlockPos::new(1, SURFACE, 1)
  }

  /// One kind of each of the 12 copper families at stage `s` (R421).
  fn families(s: CopperStage) -> Vec<BlockKind> {
    vec![
      BlockKind::CopperBlock(s),
      BlockKind::CutCopper(s),
      BlockKind::CutCopperStairs(s),
      BlockKind::CutCopperSlab(s),
      BlockKind::ChiseledCopper(s),
      BlockKind::CopperGrate(s),
      BlockKind::CopperBars(s),
      BlockKind::CopperChain(s),
      BlockKind::LightningRod(s),
      BlockKind::CopperBulb(s),
      BlockKind::CopperLantern(s),
      BlockKind::CopperChest(s),
    ]
  }

  #[test]
  fn r421_wax_starts_clear_and_honeycomb_sets_it_once() {
    let c = Content::get();
    for kind in families(CopperStage::Exposed) {
      let s = c.blocks.default_state(kind);
      assert!(!is_waxed(c, s), "{kind:?} starts unwaxed");
      let waxed = wax(c, s).expect("unwaxed copper takes wax");
      assert!(is_waxed(c, waxed), "{kind:?} is waxed");
      assert_eq!(c.blocks.kind_of(waxed), kind, "wax keeps the stage");
      assert_eq!(wax(c, waxed), None, "{kind:?} takes wax once");
    }
  }

  #[test]
  fn r421_wax_is_refused_for_kinds_without_the_flag() {
    let c = Content::get();
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    assert_eq!(wax(c, dirt), None);
    assert!(!is_waxed(c, dirt));
    assert_eq!(scrape(c, dirt), None);
  }

  #[test]
  fn r421_scrape_takes_the_wax_first_then_steps_back_one_stage() {
    let c = Content::get();
    let oxidized = BlockKind::CutCopperStairs(CopperStage::Oxidized);
    let fresh = c.blocks.default_state(oxidized);
    let waxed = wax(c, fresh).expect("waxable");
    let unwaxed = scrape(c, waxed).expect("the wax goes");
    assert_eq!(unwaxed, fresh, "the stage is kept while waxed");
    let stepped = scrape(c, unwaxed).expect("one stage back");
    let weathered_kind = BlockKind::CutCopperStairs(CopperStage::Weathered);
    assert_eq!(c.blocks.kind_of(stepped), weathered_kind);
    let low = BlockKind::CutCopperStairs(CopperStage::Unaffected);
    assert_eq!(scrape(c, c.blocks.default_state(low)), None, "L1719");
  }

  #[test]
  fn r421_stage_order_is_kept_across_all_families() {
    for pair in CopperStage::ALL.windows(2) {
      let steps = families(pair[0]).into_iter().zip(families(pair[1]));
      for (lo, hi) in steps {
        assert_eq!(weathered(lo), Some(hi), "{lo:?} steps to {hi:?}");
        assert_eq!(previous_stage(hi), Some(lo), "{hi:?} steps back");
      }
    }
    for kind in families(CopperStage::Oxidized) {
      assert_eq!(weathered(kind), None, "{kind:?} is the last stage");
    }
    for kind in families(CopperStage::Unaffected) {
      assert_eq!(previous_stage(kind), None, "{kind:?} is the first");
    }
  }

  #[test]
  fn r421_waxed_copper_is_not_a_random_ticker() {
    let c = Content::get();
    let fresh = c
      .blocks
      .default_state(BlockKind::CopperBulb(CopperStage::Exposed));
    assert!(ticks_randomly(c, fresh));
    let waxed = wax(c, fresh).expect("waxable");
    assert!(!ticks_randomly(c, waxed));
  }

  #[test]
  fn r421_honeycomb_waxes_copper_in_the_world_once() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let kind = BlockKind::CopperBlock(CopperStage::Exposed);
    put_kind(&mut w, p, kind);
    assert!(w.apply_wax(p), "copper takes wax");
    assert_eq!(w.kind_at(p), Some(kind), "the stage is kept");
    let s = w.block(p).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Waxed), 1);
    assert!(!w.apply_wax(p), "waxed copper takes no more wax");
    put_kind(&mut w, p, BlockKind::Dirt);
    assert!(!w.apply_wax(p), "dirt cannot be waxed");
  }

  #[test]
  fn r421_waxed_copper_never_oxidises_on_a_random_tick() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let kind = BlockKind::CopperBlock(CopperStage::Unaffected);
    put_kind(&mut w, p, kind);
    assert!(w.apply_wax(p));
    for _ in 0..10_000 {
      let s = w.block(p).expect("loaded");
      random_tick(&mut w, p, s, &[]);
      assert_eq!(w.kind_at(p), Some(kind), "waxed copper holds its stage");
    }
  }

  #[test]
  fn r421_an_unwaxed_oxidation_step_changes_the_stage() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let first = BlockKind::CopperBlock(CopperStage::Unaffected);
    put_kind(&mut w, p, first);
    let mut ticks = 0;
    while w.kind_at(p) == Some(first) {
      ticks += 1;
      assert!(ticks < 20_000, "no oxidation step in 20,000 ticks");
      let s = w.block(p).expect("loaded");
      random_tick(&mut w, p, s, &[]);
    }
    let exposed = BlockKind::CopperBlock(CopperStage::Exposed);
    assert_eq!(w.kind_at(p), Some(exposed), "one step to the next stage");
  }

  #[test]
  fn r421_axe_scrapes_the_world_block_and_refuses_plain_copper() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::CopperBlock(CopperStage::Weathered));
    assert!(w.scrape_copper(p), "a weathered block scrapes");
    let exposed = BlockKind::CopperBlock(CopperStage::Exposed);
    assert_eq!(w.kind_at(p), Some(exposed));
    put_kind(&mut w, p, BlockKind::CopperBlock(CopperStage::Unaffected));
    assert!(!w.scrape_copper(p), "unaffected copper has no stage to lose");
  }

  /// Places a copper door of `kind` with its lower cell at `lower` and its
  /// upper cell above it, both written before any update runs (R420).
  fn put_copper_door(w: &mut World, lower: BlockPos, kind: BlockKind) {
    let s = w.state_of(kind);
    let upper = lower.offset(Direction::Up);
    let up = w.with(
      s,
      PropertyKey::DoubleBlockHalf,
      DoubleBlockHalf::Upper.index(),
    );
    w.put_quiet(lower, s);
    w.put_quiet(upper, up);
    w.notify(&[lower, upper]);
    w.process_light(usize::MAX);
  }

  #[test]
  fn r423_honeycomb_waxes_an_unwaxed_door_and_trapdoor() {
    let c = Content::get();
    for stage in CopperStage::ALL {
      let door = c.blocks.default_state(BlockKind::CopperDoor(stage));
      let waxed = wax(c, door).expect("an unwaxed door takes wax (L2849)");
      let kind = BlockKind::WaxedCopperDoor(stage);
      assert_eq!(c.blocks.kind_of(waxed), kind, "{stage:?}: same stage");
      assert!(is_waxed(c, waxed), "{stage:?} door is waxed");
      assert_eq!(wax(c, waxed), None, "{stage:?} door takes wax once");
      let trap = c.blocks.default_state(BlockKind::CopperTrapdoor(stage));
      let waxed = wax(c, trap).expect("an unwaxed trapdoor takes wax");
      let kind = BlockKind::WaxedCopperTrapdoor(stage);
      assert_eq!(c.blocks.kind_of(waxed), kind, "{stage:?}: same stage");
      assert!(is_waxed(c, waxed), "{stage:?} trapdoor is waxed");
      assert_eq!(wax(c, waxed), None, "{stage:?} trapdoor takes wax once");
    }
  }

  #[test]
  fn r423_a_waxed_door_keeps_the_state_it_shares_with_the_unwaxed_one() {
    let c = Content::get();
    let open = c.blocks.with_value(
      c.blocks.default_state(BlockKind::CopperDoor(CopperStage::Exposed)),
      PropertyKey::Open,
      1,
    );
    let waxed = wax(c, open).expect("waxable");
    assert_eq!(c.blocks.value(waxed, PropertyKey::Open), Some(1), "open");
    assert_eq!(c.blocks.value(waxed, PropertyKey::DoubleBlockHalf), Some(0));
    let back = scrape(c, waxed).expect("the wax comes off");
    let plain = BlockKind::CopperDoor(CopperStage::Exposed);
    assert_eq!(c.blocks.kind_of(back), plain, "the wax comes off");
    assert_eq!(c.blocks.value(back, PropertyKey::Open), Some(1), "open");
  }

  #[test]
  fn r423_a_waxed_door_or_trapdoor_is_not_a_random_ticker() {
    let c = Content::get();
    for kind in [
      BlockKind::WaxedCopperDoor(CopperStage::Exposed),
      BlockKind::WaxedCopperTrapdoor(CopperStage::Exposed),
    ] {
      let s = c.blocks.default_state(kind);
      assert!(!ticks_randomly(c, s), "{kind:?} never ticks to weather");
    }
    let plain = c
      .blocks
      .default_state(BlockKind::CopperTrapdoor(CopperStage::Exposed));
    assert!(ticks_randomly(c, plain), "the unwaxed trapdoor still weathers");
  }

  #[test]
  fn r423_honeycomb_waxes_both_halves_of_a_copper_door() {
    let mut w = flat_world();
    let lower = ground().offset(Direction::Up);
    let upper = lower.offset(Direction::Up);
    let exposed = BlockKind::CopperDoor(CopperStage::Exposed);
    put_copper_door(&mut w, lower, exposed);
    assert!(w.apply_wax(upper), "the top takes the honeycomb");
    let waxed = BlockKind::WaxedCopperDoor(CopperStage::Exposed);
    assert_eq!(w.kind_at(lower), Some(waxed), "the lower half waxed");
    assert_eq!(w.kind_at(upper), Some(waxed), "the upper half waxed");
    let s = w.block(upper).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::DoubleBlockHalf), 1, "still upper");
    assert!(!w.apply_wax(lower), "a waxed door takes no more wax");
  }

  #[test]
  fn r423_honeycomb_waxes_a_copper_trapdoor_and_the_axe_takes_the_wax() {
    let mut w = flat_world();
    let trap = ground().offset(Direction::Up);
    let kind = BlockKind::CopperTrapdoor(CopperStage::Weathered);
    put_kind(&mut w, trap, kind);
    assert!(w.apply_wax(trap), "the trapdoor takes the honeycomb");
    let waxed = BlockKind::WaxedCopperTrapdoor(CopperStage::Weathered);
    assert_eq!(w.kind_at(trap), Some(waxed), "waxed at its stage");
    assert!(w.scrape_copper(trap), "the axe takes the wax");
    let plain = BlockKind::CopperTrapdoor(CopperStage::Weathered);
    assert_eq!(w.kind_at(trap), Some(plain), "the stage is kept");
    assert!(w.scrape_copper(trap), "the next axe use scrapes a stage");
    let exposed = BlockKind::CopperTrapdoor(CopperStage::Exposed);
    assert_eq!(w.kind_at(trap), Some(exposed), "one stage back");
  }

  #[test]
  fn r423_an_axe_takes_the_wax_off_both_halves_of_a_waxed_door() {
    let mut w = flat_world();
    let lower = ground().offset(Direction::Up);
    let upper = lower.offset(Direction::Up);
    let waxed = BlockKind::WaxedCopperDoor(CopperStage::Oxidized);
    put_copper_door(&mut w, lower, waxed);
    assert!(w.scrape_copper(lower), "the bottom takes the scrape");
    let plain = BlockKind::CopperDoor(CopperStage::Oxidized);
    assert_eq!(w.kind_at(lower), Some(plain), "lower: wax off, stage kept");
    assert_eq!(w.kind_at(upper), Some(plain), "upper: wax off too");
  }

  #[test]
  fn r423_waxed_copper_doors_and_trapdoors_never_oxidise() {
    let mut w = flat_world();
    let lower = ground().offset(Direction::Up);
    let upper = lower.offset(Direction::Up);
    let door = BlockKind::WaxedCopperDoor(CopperStage::Unaffected);
    put_copper_door(&mut w, lower, door);
    let trap_at = BlockPos::new(3, SURFACE + 1, 1);
    let trap = BlockKind::WaxedCopperTrapdoor(CopperStage::Unaffected);
    put_kind(&mut w, trap_at, trap);
    for _ in 0..10_000 {
      for pos in [lower, trap_at] {
        let s = w.block(pos).expect("loaded");
        random_tick(&mut w, pos, s, &[]);
      }
    }
    assert_eq!(w.kind_at(lower), Some(door), "the lower half: its stage");
    assert_eq!(w.kind_at(upper), Some(door), "the upper half: its stage");
    assert_eq!(w.kind_at(trap_at), Some(trap), "the trapdoor: its stage");
  }

  #[test]
  fn r420_an_axe_steps_both_halves_of_a_copper_door_back_one_stage() {
    let mut w = flat_world();
    let lower = ground().offset(Direction::Up);
    let upper = lower.offset(Direction::Up);
    let weathered = BlockKind::CopperDoor(CopperStage::Weathered);
    put_copper_door(&mut w, lower, weathered);
    assert!(w.scrape_copper(upper), "the top takes the scrape");
    let exposed = BlockKind::CopperDoor(CopperStage::Exposed);
    assert_eq!(w.kind_at(lower), Some(exposed), "the lower half steps");
    assert_eq!(w.kind_at(upper), Some(exposed), "the upper half steps");
    let s = w.block(upper).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::DoubleBlockHalf), 1, "still upper");
    let unaffected = BlockKind::CopperDoor(CopperStage::Unaffected);
    assert!(w.scrape_copper(lower), "the bottom takes the next scrape");
    assert_eq!(w.kind_at(upper), Some(unaffected), "upper unaffected");
    assert!(!w.scrape_copper(lower), "unaffected copper has no stage");
  }

  #[test]
  fn r420_an_axe_steps_a_copper_trapdoor_back_one_stage() {
    let mut w = flat_world();
    let trap = ground().offset(Direction::Up);
    let kind = BlockKind::CopperTrapdoor(CopperStage::Oxidized);
    put_kind(&mut w, trap, kind);
    assert!(w.scrape_copper(trap), "an oxidized trapdoor scrapes");
    let weathered = BlockKind::CopperTrapdoor(CopperStage::Weathered);
    assert_eq!(w.kind_at(trap), Some(weathered), "one stage back");
  }
}
