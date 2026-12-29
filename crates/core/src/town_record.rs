//! TownRecord: what was built of the town round the harbour
//! (docs/dragon_design.md, 9.1 and 11.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ChunkPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The town in the record of the dragon. The default is one of which
/// nothing was looked at yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TownRecord {
  /// The chunks whose part of the town was written, or was there from the
  /// generator.
  pub laid: Vec<ChunkPos>,
  /// The lots that may stand, one bit each. A lot in neither of the two was
  /// not looked through yet.
  pub open: u32,
  /// The lots that never will stand, one bit each.
  pub shut: u32,
  /// The places of the gate home and of the old gate: 0 not chosen yet, 1
  /// to 3, 4 none was free.
  pub gates: [u8; 2],
  /// Whether he had his gift.
  pub gift: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
