//! TowerStage: how much of a tower of the stage stands
//! (docs/dragon_design.md, 7 and 11.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stages of a tower, in their order. The numbers are written to disk
/// and only ever added to (APPROX, our own).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum TowerStage {
  /// It stands, and its crystal floats over the glass.
  #[default]
  Whole = 0,
  /// Its glass is broken. The crystal falls, and then it ticks.
  Broken = 1,
  /// The crystal has blown up, and the dragon tears at the ruin.
  Torn = 2,
  /// Nothing is left but rubble.
  Down = 3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TowerStage {
  /// Every stage in its order.
  pub const ALL: [TowerStage; 4] = [
    TowerStage::Whole,
    TowerStage::Broken,
    TowerStage::Torn,
    TowerStage::Down,
  ];

  /// The stage whose number on disk is `code`, or `None` when none has it.
  pub fn from_code(code: u8) -> Option<TowerStage> {
    TowerStage::ALL.into_iter().find(|stage| *stage as u8 == code)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::TowerStage;

  #[test]
  fn r640_the_numbers_of_the_stages_on_disk_stay() {
    assert_eq!(TowerStage::ALL.map(|stage| stage as u8), [0, 1, 2, 3]);
    for stage in TowerStage::ALL {
      assert_eq!(TowerStage::from_code(stage as u8), Some(stage));
    }
    assert_eq!(TowerStage::from_code(4), None);
  }
}
