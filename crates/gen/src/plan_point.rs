//! PlanPoint: one named cell of a plan (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::point_kind::PointKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A named cell of a plan: a bed, a chest, a brazier, a fire, an eye.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanPoint {
  /// What the cell is.
  pub kind: PointKind,
  /// The level number or the staging place, see `PointKind`.
  pub level: u8,
  /// A number that tells points of one kind and level apart.
  pub slot: u8,
  /// The cell, in world coordinates.
  pub pos: BlockPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
