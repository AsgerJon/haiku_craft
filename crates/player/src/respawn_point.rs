//! RespawnPoint: a bed or anchor spawn in its dimension (Spec 9.9.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};

use crate::respawn_kind::RespawnKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A bed or a respawn anchor that sets the player's spawn (Spec 9.8.4,
/// 9.9.3; R539). It lies in a dimension: a bed in the Overworld, an
/// anchor in the Nether, and the player wakes there whatever dimension
/// he died in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RespawnPoint {
  /// The bed or anchor block the spawn belongs to (L4150).
  pub pos: BlockPos,
  /// The yaw in degrees the player faces on respawning here.
  pub angle: f32,
  /// The dimension the block stands in (R539).
  pub dimension: DimensionId,
  /// Whether the block is a bed or a respawn anchor (R539).
  pub kind: RespawnKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RespawnPoint {
  /// The point of the bed whose head is at `pos` in the Overworld (Spec
  /// 9.8.4; L281: beds set it in the Overworld only).
  pub fn bed(pos: BlockPos, angle: f32) -> RespawnPoint {
    RespawnPoint {
      pos,
      angle,
      dimension: DimensionId::Overworld,
      kind: RespawnKind::Bed,
    }
  }

  /// The point of the respawn anchor at `pos` in the Nether (Spec 9.9.3
  /// (L4152); L99: anchors work in the Nether only).
  pub fn anchor(pos: BlockPos, angle: f32) -> RespawnPoint {
    RespawnPoint {
      pos,
      angle,
      dimension: DimensionId::Nether,
      kind: RespawnKind::Anchor,
    }
  }

  /// Whether the dimension fits the kind: a bed in the Overworld, an
  /// anchor in the Nether (L99, L281, L4152).
  pub fn is_consistent(&self) -> bool {
    match self.kind {
      RespawnKind::Bed => self.dimension == DimensionId::Overworld,
      RespawnKind::Anchor => self.dimension == DimensionId::Nether,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r539_a_bed_is_an_overworld_point_and_an_anchor_a_nether_point() {
    let at = BlockPos::new(1, 2, 3);
    let bed = RespawnPoint::bed(at, 1.0);
    assert_eq!(bed.dimension, DimensionId::Overworld);
    assert_eq!(bed.kind, RespawnKind::Bed);
    let anchor = RespawnPoint::anchor(at, 1.0);
    assert_eq!(anchor.dimension, DimensionId::Nether);
    assert_eq!(anchor.kind, RespawnKind::Anchor);
    assert!(bed.is_consistent() && anchor.is_consistent());
    let odd = RespawnPoint {
      dimension: DimensionId::End,
      ..bed
    };
    assert!(!odd.is_consistent());
  }
}
