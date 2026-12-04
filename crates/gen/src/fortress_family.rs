//! Family: the bridge and corridor families of fortress pieces.
//!
//! A bridge family piece draws its next piece from the bridge family, and
//! a corridor family piece draws from the corridor family (Nether Fortress
//! spec 4.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the two families of fortress piece (Nether Fortress spec 5).
///
/// The well room is a bridge family piece whose exit draws from the
/// corridor family. The balcony junction is a corridor family piece
/// whose two exits may draw from either family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
  /// The bridge family: spans, crossings, towers, platforms and the well
  /// room.
  Bridge,
  /// The corridor family: spans, crossings, turns, stairs, balconies and
  /// gardens.
  Corridor,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
