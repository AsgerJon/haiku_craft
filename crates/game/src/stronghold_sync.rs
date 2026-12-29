//! StrongholdSync: when the blocks of the stronghold near the player are
//! made to agree with the record (stronghold design 8.4, 11.1; R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_content::Content;
use haiku_gen::{HallMend, StrongholdPlan};

use crate::stronghold_cells::StrongholdCells;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two passes that nothing asked for. Every change of
/// the record, of the fight and of the loaded chunks asks for one; this
/// period is the safety net that makes the blocks agree again whatever
/// else may have happened. APPROX: one second.
pub const PERIOD: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the block pass for the stronghold near the player remembers:
/// whose cells it holds, which of their chunks were loaded at the last
/// pass, and when that was (R534).
///
/// A pass is due when the near stronghold changes, when a chunk of its
/// box comes or goes (R549: of the whole box, not only one that holds a
/// cell), when the record changed, when a fight asked for one, and every
/// `PERIOD` ticks. The pass itself is
/// `StrongholdCells::reconcile`, which writes only the cells that differ,
/// so a pass that finds everything right costs one block read per cell.
#[derive(Clone, Debug, Default)]
pub struct StrongholdSync {
  /// The site index and whether the plan is the sanctuary's, of the
  /// cells held.
  key: Option<(u32, bool)>,
  /// The cells of the plan near the player.
  cells: Option<Arc<StrongholdCells>>,
  /// The loaded-chunk mask of the last pass.
  mask: u64,
  /// The game time of the last pass.
  last: u64,
  /// Whether a pass was asked for.
  asked: bool,
  /// The passes made, for the cost figures.
  passes: u64,
  /// The parts of the plan near the player that may have been written
  /// before R629 and are not looked at yet, or have to wait
  /// (`session/halls.rs`).
  halls: Vec<HallMend>,
  /// The game time from which on they are looked at.
  halls_from: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdSync {
  /// A sync that holds nothing.
  pub fn new() -> StrongholdSync {
    StrongholdSync::default()
  }

  /// Follows the plan near the player: builds the cells when the site or
  /// the kind of plan changed, and returns them. The first pass of a new
  /// plan is due at once.
  pub fn follow(
    &mut self,
    site: u32,
    plan: &StrongholdPlan,
    content: &Content,
  ) -> Arc<StrongholdCells> {
    let key = (site, plan.is_sanctuary());
    if self.key != Some(key) || self.cells.is_none() {
      self.key = Some(key);
      self.cells = Some(Arc::new(StrongholdCells::of(plan, content)));
      self.mask = 0;
      self.asked = true;
      self.halls = HallMend::of(plan);
      self.halls_from = 0;
    }
    Arc::clone(self.cells.as_ref().expect("cells were just made"))
  }

  /// Forgets the plan: nothing stronghold-like is near.
  pub fn clear(&mut self) {
    self.key = None;
    self.cells = None;
    self.mask = 0;
    self.asked = false;
    self.halls.clear();
  }

  /// Takes the parts of the plan that may still have to be mended, when
  /// they are due at game time `now`; else, and when none is left, none
  /// (R629). Whoever gets some gives those back that are not done, with
  /// `keep_halls`.
  pub(crate) fn take_halls(&mut self, now: u64) -> Vec<HallMend> {
    if now < self.halls_from {
      return Vec::new();
    }
    std::mem::take(&mut self.halls)
  }

  /// Keeps the parts `halls` that are not done, to be looked at again from
  /// the game time `from` on (R629).
  pub(crate) fn keep_halls(&mut self, halls: Vec<HallMend>, from: u64) {
    self.halls = halls;
    self.halls_from = from;
  }

  /// Asks for a pass at the next chance.
  pub fn ask(&mut self) {
    self.asked = true;
  }

  /// Whether a pass is due at game time `now`, given the loaded-chunk
  /// `mask` and whether the record changed at this stronghold.
  pub fn is_due(&self, mask: u64, record_changed: bool, now: u64) -> bool {
    self.asked
      || record_changed
      || mask != self.mask
      || now.saturating_sub(self.last) >= PERIOD
  }

  /// Notes that a pass was made at game time `now` with the loaded-chunk
  /// `mask`.
  pub fn made(&mut self, mask: u64, now: u64) {
    self.mask = mask;
    self.last = now;
    self.asked = false;
    self.passes += 1;
  }

  /// The passes made so far.
  pub fn passes(&self) -> u64 {
    self.passes
  }

  /// The loaded-chunk mask of the last pass, 0 before the first pass of
  /// a plan (R549). A chunk whose bit is set now and was not then has
  /// loaded since.
  pub fn mask(&self) -> u64 {
    self.mask
  }

  /// The cells held, if a plan is near.
  pub fn cells(&self) -> Option<&Arc<StrongholdCells>> {
    self.cells.as_ref()
  }

  /// The cells held when they are those of the stronghold (not the
  /// sanctuary) of `site`.
  pub fn cells_of(&self, site: u32) -> Option<Arc<StrongholdCells>> {
    if self.key == Some((site, false)) {
      self.cells.clone()
    } else {
      None
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_gen::StrongholdSite;

  use super::*;

  #[test]
  fn r534_a_pass_is_due_for_a_change_a_request_and_the_period() {
    let mut sync = StrongholdSync::new();
    sync.made(0b101, 100);
    assert!(!sync.is_due(0b101, false, 101));
    assert!(sync.is_due(0b111, false, 101), "a chunk came");
    assert!(sync.is_due(0b101, true, 101), "the record changed");
    assert!(!sync.is_due(0b101, false, 119));
    assert!(sync.is_due(0b101, false, 120), "the period ran out");
    sync.ask();
    assert!(sync.is_due(0b101, false, 101), "asked for");
    sync.made(0b101, 101);
    assert!(!sync.is_due(0b101, false, 102), "the request is spent");
    assert_eq!(sync.passes(), 2);
  }

  #[test]
  fn r629_the_parts_that_may_be_old_are_looked_at_when_they_are_due() {
    // Three levels: four rooms each, the Well stair and the deep hall.
    let site = StrongholdSite::new(1, 0, (0, 0), 20);
    let plan = StrongholdPlan::stronghold(&site);
    let mut sync = StrongholdSync::new();
    sync.follow(0, &plan, Content::get());
    let halls = sync.take_halls(0);
    assert_eq!(halls.len(), 3 * 4 + 2);
    assert!(sync.take_halls(0).is_empty(), "they are taken");
    sync.keep_halls(halls, 20);
    assert!(sync.take_halls(19).is_empty(), "they rest");
    let halls = sync.take_halls(20);
    assert_eq!(halls.len(), 3 * 4 + 2);
    sync.keep_halls(halls, 20);
    sync.clear();
    assert!(sync.take_halls(20).is_empty(), "no plan is near");
  }

  #[test]
  fn r549_the_mask_of_the_last_pass_tells_the_chunks_that_came() {
    let mut sync = StrongholdSync::new();
    assert_eq!(sync.mask(), 0, "before the first pass");
    sync.made(0b0101, 10);
    assert_eq!(sync.mask(), 0b0101);
    assert_eq!(0b0111 & !sync.mask(), 0b0010, "one chunk came");
    sync.clear();
    assert_eq!(sync.mask(), 0, "a new plan reads every chunk");
  }
}
