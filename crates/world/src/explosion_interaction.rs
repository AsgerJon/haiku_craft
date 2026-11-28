//! ExplosionInteraction: what an explosion does to blocks (Spec 5.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block interaction modes of Spec 5.6.2 (L2103) that v1 sources
/// use; the creator picks one from the game rules (TNT rule, mob rule
/// with mob griefing).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExplosionInteraction {
  /// No block changes.
  Keep,
  /// Destroyed blocks keep all their drops.
  Destroy,
  /// Each drop of a destroyed block is kept with chance 1 / radius.
  DestroyWithDecay,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ExplosionInteraction {
  /// Whether blocks are removed.
  pub(crate) fn destroys(self) -> bool {
    !matches!(self, ExplosionInteraction::Keep)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_5_6_2_keep_changes_no_blocks() {
    assert!(!ExplosionInteraction::Keep.destroys());
    assert!(ExplosionInteraction::Destroy.destroys());
    assert!(ExplosionInteraction::DestroyWithDecay.destroys());
  }
}
