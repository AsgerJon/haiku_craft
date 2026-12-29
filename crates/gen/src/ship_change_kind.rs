//! ShipChangeKind: what kind of cell changes when the great End ship wakes
//! (docs/end_ship_design.md, 7.3 and 15; R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The four things that happen to a cell of the ship as she wakes (APPROX,
/// R600).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipChangeKind {
  /// A Ship Lamp lights.
  Lamp,
  /// One half of an iron door opens. The plan names none any more: the door
  /// of the master's cabin opens at the quay, and the gates of the castle
  /// move by themselves (R632). A ship of an older plan has iron doors there
  /// still, and the session opens them.
  Door,
  /// Air becomes a cell of a sail that falls from its yard.
  Sail,
  /// The gap in the rail closes, one block high.
  Gate,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShipChangeKind {
  /// The place of this kind among the changes of one tick: doors, the
  /// gate, lamps, sails.
  pub(crate) fn rank(self) -> u8 {
    match self {
      ShipChangeKind::Door => 0,
      ShipChangeKind::Gate => 1,
      ShipChangeKind::Lamp => 2,
      ShipChangeKind::Sail => 3,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
