//! HarvestTier: the minimum tool tier a block needs (Spec 4.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A harvest tier, lowest first (Spec 4.1.2 (L1451-L1461)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HarvestTier {
  /// Any correct tool (wooden and gold tools reach only this).
  None,
  /// Stone tier: stone and copper tools and above (L1457).
  Stone,
  /// Iron tier: iron tools and above (L1458).
  Iron,
  /// Diamond tier: diamond and netherite tools (L1459).
  Diamond,
  /// No tool drops the block (CSV min_tier never). No tool reaches it.
  Never,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HarvestTier {
  /// The tier's position, 0 for `None` up to 3 for `Diamond`, and 4 for
  /// `Never`, which no tool reaches.
  pub fn rank(self) -> u8 {
    match self {
      HarvestTier::None => 0,
      HarvestTier::Stone => 1,
      HarvestTier::Iron => 2,
      HarvestTier::Diamond => 3,
      HarvestTier::Never => 4,
    }
  }

  /// Whether a tool reaching `self` may harvest a `needed` block.
  pub fn reaches(self, needed: HarvestTier) -> bool {
    self.rank() >= needed.rank()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_1_2_iron_reaches_stone_but_not_diamond() {
    assert!(HarvestTier::Iron.reaches(HarvestTier::Stone));
    assert!(!HarvestTier::Iron.reaches(HarvestTier::Diamond));
    assert!(HarvestTier::None.reaches(HarvestTier::None));
  }
}
