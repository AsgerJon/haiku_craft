//! Copper waxing and scraping (Spec 4.4.10 (L1718, L1719), 6.2.5,
//! L4454; R421). Oxidation itself is in random_ticks.rs; this module
//! holds the wax flag, honeycomb waxing, and the axe's scrape.
//!
//! The wax is the `Waxed` flag of each copper kind (R421). A waxed block
//! keeps its stage and never weathers. Honeycomb sets the flag. An axe
//! clears the flag when it is set, and otherwise steps the block back one
//! stage. APPROX: the spec gives the wax removal (L1719) and the scrape
//! (L1719, L2440) but no order between them, so one use does one of them.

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

/// Whether `s` is waxed copper. False for a kind with no wax flag (R421).
pub fn is_waxed(c: &Content, s: BlockStateId) -> bool {
  c.blocks.value(s, PropertyKey::Waxed) == Some(WAXED_ON)
}

/// The state `s` has once honeycomb waxes it, or `None` when `s` has no
/// wax flag or is already waxed (R421).
pub fn wax(c: &Content, s: BlockStateId) -> Option<BlockStateId> {
  match c.blocks.value(s, PropertyKey::Waxed) {
    Some(WAXED_OFF) => {
      Some(c.blocks.with_value(s, PropertyKey::Waxed, WAXED_ON))
    }
    _ => None,
  }
}

/// The state an axe leaves on `s` (R421). Waxed copper loses its wax and
/// keeps its stage. Unwaxed copper steps back one stage. `None` for a
/// kind with no wax flag, and for unwaxed unaffected copper.
pub fn scrape(c: &Content, s: BlockStateId) -> Option<BlockStateId> {
  match c.blocks.value(s, PropertyKey::Waxed)? {
    WAXED_ON => Some(c.blocks.with_value(s, PropertyKey::Waxed, WAXED_OFF)),
    _ => {
      let previous = previous_stage(c.blocks.kind_of(s))?;
      Some(carry(c, s, previous))
    }
  }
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
  /// Waxes the copper block at `pos` with honeycomb (R421). Returns false
  /// when the block is not copper or is already waxed.
  pub fn apply_wax(&mut self, pos: BlockPos) -> bool {
    let Some(s) = self.block(pos) else {
      return false;
    };
    let Some(next) = wax(self.content(), s) else {
      return false;
    };
    self.put(pos, next);
    true
  }

  /// Scrapes the copper block at `pos` with an axe (R421). Returns false
  /// when the block is not copper or the scrape changes nothing.
  pub fn scrape_copper(&mut self, pos: BlockPos) -> bool {
    let Some(s) = self.block(pos) else {
      return false;
    };
    let Some(next) = scrape(self.content(), s) else {
      return false;
    };
    self.put(pos, next);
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
}
