//! NoSpawnZones: the cells where no hostile creature may appear (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A set of cell boxes where natural spawning and a zombie's
/// reinforcement are refused for hostile creatures (design stronghold
/// 10.1 and 11.4, R532).
///
/// The session fills it from the plan of the stronghold or sanctuary
/// near the player. The natural spawner already takes a closure for the
/// fortress rule (R526); a reinforcement is called from inside the
/// entity tick, where no closure can be lent, so the zones live in the
/// `EntityStore` that both paths summon through. A box is a pair of
/// inclusive corners `[x, y, z]`, low then high.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoSpawnZones {
  /// The boxes, each as `(low corner, high corner)`, both inclusive.
  boxes: Vec<([i32; 3], [i32; 3])>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NoSpawnZones {
  /// No zone at all: every cell is open.
  pub fn none() -> NoSpawnZones {
    NoSpawnZones::default()
  }

  /// The zones made of `boxes`, each `(low, high)` with both corners
  /// inclusive.
  ///
  /// # Panics
  ///
  /// When a box has a low corner above its high corner.
  pub fn from_boxes(boxes: Vec<([i32; 3], [i32; 3])>) -> NoSpawnZones {
    for (lo, hi) in &boxes {
      assert!(
        (0..3).all(|a| lo[a] <= hi[a]),
        "a no-spawn box needs lo <= hi, got {lo:?} to {hi:?}"
      );
    }
    NoSpawnZones { boxes }
  }

  /// Whether a hostile creature may not appear in the cell `at`.
  pub fn refuses(&self, at: BlockPos) -> bool {
    let c = [at.x, at.y, at.z];
    self
      .boxes
      .iter()
      .any(|(lo, hi)| (0..3).all(|a| lo[a] <= c[a] && c[a] <= hi[a]))
  }

  /// The boxes, each as its low and its high corner, both inclusive (R679:
  /// no sculk grows in them either).
  pub fn boxes(&self) -> &[([i32; 3], [i32; 3])] {
    &self.boxes
  }

  /// The number of boxes.
  pub fn len(&self) -> usize {
    self.boxes.len()
  }

  /// Whether there is no box.
  pub fn is_empty(&self) -> bool {
    self.boxes.is_empty()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::NoSpawnZones;
  use haiku_core::BlockPos;

  #[test]
  fn r532_a_zone_refuses_its_corners_and_nothing_beyond() {
    let zones = NoSpawnZones::from_boxes(vec![([0, 0, 0], [2, 3, 4])]);
    assert!(zones.refuses(BlockPos::new(0, 0, 0)));
    assert!(zones.refuses(BlockPos::new(2, 3, 4)));
    assert!(!zones.refuses(BlockPos::new(3, 3, 4)));
    assert!(!zones.refuses(BlockPos::new(2, 4, 4)));
    assert!(!NoSpawnZones::none().refuses(BlockPos::new(0, 0, 0)));
    assert_eq!(zones.boxes(), [([0, 0, 0], [2, 3, 4])]);
  }

  #[test]
  #[should_panic(expected = "needs lo <= hi")]
  fn r532_an_inverted_zone_is_refused() {
    NoSpawnZones::from_boxes(vec![([1, 0, 0], [0, 0, 0])]);
  }
}
