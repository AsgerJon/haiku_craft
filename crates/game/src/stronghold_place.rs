//! StrongholdPlace: the part of a plan the player stands in (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_gen::{CellBox, PlanPart};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The named box of a stronghold or sanctuary plan that holds a cell:
/// the staging hall of level 3, the champion arena of level 5, the deep
/// hall, the Well stair, the sanctuary and so on (R529, R532).
///
/// Boxes overlap (the Well lies inside the Well stair, a doorway in the
/// wall of a room). The place is the smallest box that holds the cell;
/// the whole underground structure counts only for a cell that no
/// smaller box holds, such as the masonry between two rooms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrongholdPlace {
  /// What the box is.
  pub part: PlanPart,
  /// The level, 1 to 5, or 0 for a box of no level.
  pub level: u8,
  /// The number that tells boxes of one part and level apart.
  pub slot: u8,
  /// The cells of the box, in world coordinates.
  pub area: CellBox,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
