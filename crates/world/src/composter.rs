//! The composter: plant items fill it, and a full one gives bone meal
//! (L1741; villager document, 8.2; R575).
//!
//! Only a farmer uses it so far. A player cannot fill or empty one (a gap
//! since R231).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::BlockPos;

use crate::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The level of a composter that gives bone meal (L1741).
const READY: u8 = 8;

/// The level at which it is full. L1741 turns it to `READY` after a delay.
/// APPROX: here that happens at once.
const FULL: u8 = 7;

/// One item in so many raises the level by one. APPROX, own figure: L1741
/// says "with a chance", and L2396 that the amounts are "defined elsewhere",
/// which no document does.
const RISE_ODDS: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl World {
  /// Puts one plant item into the composter at `pos` (R575). Returns whether
  /// it took the item, which may leave its level as it is. False when it
  /// holds bone meal already, and when no composter stands there.
  pub fn compost(&mut self, pos: BlockPos) -> bool {
    let Some((s, level)) = self.composter(pos) else {
      return false;
    };
    if level >= READY {
      return false;
    }
    if self.rng().below(RISE_ODDS) == 0 {
      let next = if level + 1 >= FULL { READY } else { level + 1 };
      self.put(pos, self.with(s, PropertyKey::Level, next));
    }
    true
  }

  /// Empties the composter at `pos` when it is ready (R575). Returns whether
  /// a bone meal comes out. False when it is not ready, and when no
  /// composter stands there.
  pub fn take_compost(&mut self, pos: BlockPos) -> bool {
    match self.composter(pos) {
      Some((s, READY)) => {
        self.put(pos, self.with(s, PropertyKey::Level, 0));
        true
      }
      _ => false,
    }
  }

  /// The state and the level of the composter at `pos`, `None` when none
  /// stands there or its chunk is not loaded.
  fn composter(&self, pos: BlockPos) -> Option<(BlockStateId, u8)> {
    let s = self.block(pos)?;
    let found = self.kind_of(s) == BlockKind::Composter;
    found.then(|| (s, self.value(s, PropertyKey::Level)))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};

  /// The cell of the composter, on the grass.
  const AT: BlockPos = BlockPos::new(1, SURFACE + 1, 1);

  /// The level of the composter at `AT`.
  fn level(w: &World) -> u8 {
    w.composter(AT).expect("a composter stands there").1
  }

  /// Fills the composter at `AT` and returns the items that went in.
  fn fill(w: &mut World) -> u32 {
    let mut items = 0;
    while level(w) < READY {
      let before = level(w);
      assert!(w.compost(AT), "it takes an item at level {before}");
      items += 1;
      assert!(items < 1_000, "it never fills");
      let after = level(w);
      let full = before == 6 && after == READY;
      assert!(after == before || after == before + 1 || full);
    }
    items
  }

  #[test]
  fn r575_a_full_composter_gives_one_bone_meal_and_begins_anew() {
    // L1741: "at 7 turns to 8 ... and drops Bone Meal".
    let mut w = flat_world();
    put_kind(&mut w, AT, BlockKind::Composter);
    assert_eq!(level(&w), 0);
    assert!(!w.take_compost(AT), "it is empty");
    fill(&mut w);
    assert_eq!(level(&w), READY);
    assert!(!w.compost(AT), "it is full");
    assert!(w.take_compost(AT));
    assert_eq!(level(&w), 0);
    assert!(!w.take_compost(AT), "once");
  }

  #[test]
  fn r575_about_21_items_fill_a_composter() {
    let mut w = flat_world();
    put_kind(&mut w, AT, BlockKind::Composter);
    let mut items = 0;
    for _ in 0..300 {
      items += fill(&mut w);
      assert!(w.take_compost(AT));
    }
    let mean = f64::from(items) / 300.0;
    assert!((18.0..24.0).contains(&mean), "{mean} items");
  }

  #[test]
  fn r575_no_other_block_takes_compost() {
    let mut w = flat_world();
    assert!(!w.compost(AT), "air");
    assert!(!w.compost(BlockPos::new(1, SURFACE, 1)), "grass");
    assert!(!w.compost(BlockPos::new(900, 64, 900)), "not loaded");
    assert!(!w.take_compost(AT));
  }
}
