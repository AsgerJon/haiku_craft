//! TrapMemory: which drops lead into a trap (villager document, 16.1, 16.2
//! and 16.11; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::BlockPos;
use haiku_world::World;

use crate::goal::Goal;
use crate::trap_answer::TrapAnswer;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which an answer holds (villager document, 16.11).
const ANSWER_TICKS: u64 = 1_200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a villager knows about the landing cells of drops: whether it could
/// still reach all of its anchors from there. An answer holds for 1,200
/// ticks, or until a block changes in the section of the landing cell. Not
/// saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TrapMemory {
  /// The anchors for which the answers hold.
  anchors: Vec<Goal>,
  /// The answers by landing cell.
  answers: HashMap<BlockPos, TrapAnswer>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TrapMemory {
  /// Has the answers hold for `anchors`. Those for others are forgotten: a
  /// trap is a trap only for whoever cannot get to its own places from it.
  pub(crate) fn hold(&mut self, anchors: &[Goal]) {
    if self.anchors != anchors {
      self.anchors = anchors.to_vec();
      self.answers.clear();
    }
  }

  /// Whether the landing cell `cell` is safe, `None` when nobody has looked
  /// or the answer is out of date.
  pub(crate) fn verdict(&self, w: &World, cell: BlockPos) -> Option<bool> {
    let answer = self.answers.get(&cell)?;
    let holds = w.game_time < answer.until
      && answer.revision == w.section_revision(cell.section());
    holds.then_some(answer.safe)
  }

  /// Notes that all of `cells` are `safe` or not. What is out of time is
  /// forgotten.
  pub(crate) fn learn(
    &mut self,
    w: &World,
    cells: impl IntoIterator<Item = BlockPos>,
    safe: bool,
  ) {
    let now = w.game_time;
    self.answers.retain(|_, answer| now < answer.until);
    self.answers.extend(cells.into_iter().map(|cell| {
      let answer = TrapAnswer {
        safe,
        revision: w.section_revision(cell.section()),
        until: now + ANSWER_TICKS,
      };
      (cell, answer)
    }));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stand::tests::{put, room};
  use haiku_content::BlockKind;

  #[test]
  fn r577_an_answer_holds_for_1200_ticks_until_a_block_changes() {
    // Villager document 16.11.
    let mut w = room();
    let (pit, ledge) = (BlockPos::new(4, 62, 4), BlockPos::new(9, 62, 9));
    let mut memory = TrapMemory::default();
    memory.hold(&[Goal::Cell(ledge)]);
    assert_eq!(memory.verdict(&w, pit), None);
    memory.learn(&w, [pit], false);
    memory.learn(&w, [ledge], true);
    assert_eq!(memory.verdict(&w, pit), Some(false));
    assert_eq!(memory.verdict(&w, ledge), Some(true));
    let mut later = memory.clone();
    w.game_time += ANSWER_TICKS - 1;
    assert_eq!(later.verdict(&w, pit), Some(false));
    w.game_time += 1;
    assert_eq!(later.verdict(&w, pit), None);
    later.learn(&w, [ledge], true);
    assert_eq!(later.answers.len(), 1, "the old ones are forgotten");
    // A block in the same section.
    put(&mut w, (1, 62, 1), BlockKind::Dirt);
    assert_eq!(later.verdict(&w, ledge), None);
  }

  #[test]
  fn r577_the_answers_end_with_the_anchors_they_were_for() {
    let w = room();
    let pit = BlockPos::new(4, 62, 4);
    let bed = Goal::Cell(BlockPos::new(1, 64, 1));
    let mut memory = TrapMemory::default();
    memory.hold(&[bed]);
    memory.learn(&w, [pit], true);
    memory.hold(&[bed]);
    assert_eq!(memory.verdict(&w, pit), Some(true));
    memory.hold(&[bed, Goal::AtSite(BlockPos::new(8, 64, 8))]);
    assert_eq!(memory.verdict(&w, pit), None);
  }
}
