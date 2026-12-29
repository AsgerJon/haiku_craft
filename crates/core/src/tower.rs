//! Tower: a tower of the stage in the record of the dragon
//! (docs/dragon_design.md, 7, 11.1 and 24.2; R640, R702, R703).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{TowerLook, TowerStage};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the four towers. The default is one that is whole.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tower {
  /// How much of it stands.
  pub stage: TowerStage,
  /// Ticks since the glass broke while it is `Broken`; since the last blow
  /// at any ruin while it is `Torn`; else 0.
  pub clock: u32,
  /// Which sixths of the ruin she has struck, one bit each.
  pub struck: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Tower {
  /// The tick from the glass on in which the crystal strikes the floor
  /// (APPROX).
  pub const LANDS: u32 = 76;

  /// The tick from the glass on in which its wave comes out of the well and
  /// pushes off whoever is still on the crown: 10 seconds after the glass
  /// broke, as the owner has it (R702).
  pub const SURGES: u32 = 200;

  /// The tick from the glass on in which it blows up. Whoever the wave has
  /// pushed off has landed 9 to 28 ticks before that (APPROX, R703). It was
  /// 476 until then.
  pub const BLAST: u32 = 300;

  /// The ticks without a blow after which a ruin falls by itself, so that
  /// the story never stands still (APPROX).
  pub const FALLS: u32 = 900;

  /// One of which nothing is left.
  pub const DOWN: Tower = Tower {
    stage: TowerStage::Down,
    clock: 0,
    struck: TowerLook::RUIN.struck,
  };

  /// Which of its stones stand.
  pub fn look(&self) -> TowerLook {
    match self.stage {
      TowerStage::Whole | TowerStage::Broken => TowerLook::default(),
      TowerStage::Torn => TowerLook {
        blown: true,
        struck: self.struck,
      },
      TowerStage::Down => TowerLook::RUIN,
    }
  }

  /// The ticks to the blast while the crystal lies on the floor, `None` at
  /// any other time.
  pub fn left(&self) -> Option<u32> {
    let ticks = self.stage == TowerStage::Broken
      && (Tower::LANDS..=Tower::BLAST).contains(&self.clock);
    ticks.then(|| Tower::BLAST - self.clock)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_a_tower_looks_as_its_stage_and_the_blows_say() {
    let mut tower = Tower::default();
    assert_eq!(tower.look(), TowerLook::default());
    tower.stage = TowerStage::Broken;
    tower.clock = 299;
    assert_eq!(tower.look(), TowerLook::default(), "it still stands");
    tower.stage = TowerStage::Torn;
    tower.struck = 0b00_0101;
    let torn = TowerLook {
      blown: true,
      struck: 5,
    };
    assert_eq!(tower.look(), torn);
    assert_eq!(Tower::DOWN.look(), TowerLook::RUIN);
  }

  #[test]
  fn r640_a_crystal_on_the_floor_has_224_ticks() {
    let mut tower = Tower::default();
    assert_eq!(tower.left(), None, "it floats");
    tower.stage = TowerStage::Broken;
    for (clock, left) in [
      (0, None),
      (75, None),
      (76, Some(224)),
      (77, Some(223)),
      (200, Some(100)),
      (299, Some(1)),
    ] {
      tower.clock = clock;
      assert_eq!(tower.left(), left, "{clock}");
    }
    tower.stage = TowerStage::Torn;
    assert_eq!(tower.left(), None, "it has blown up");
  }
}
