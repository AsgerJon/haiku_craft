//! DragonSheet: what all of one net on the dragon has in common
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::dragon_kind::DragonKind;
use crate::dragon_part::DragonPart;
use crate::dragon_slot::DragonSlot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What all points and triangles of a net have in common.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DragonSheet {
  /// The draw that its triangles belong to.
  pub(crate) part: DragonPart,
  /// What its points belong to.
  pub(crate) kind: DragonKind,
  /// What moves them beside their joints.
  pub(crate) slot: DragonSlot,
  /// Whether the last column lies on the first one, as round a rod.
  pub(crate) wraps: bool,
  /// Whether its normals go the other way than from the columns to the rows
  /// by the right hand.
  pub(crate) turned: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonSheet {
  /// A net of the draw `part` whose points are of `kind`, with two edges at
  /// its sides, that nothing moves.
  pub(crate) const fn new(
    part: DragonPart,
    kind: DragonKind,
  ) -> DragonSheet {
    DragonSheet {
      part,
      kind,
      slot: DragonSlot::Still,
      wraps: false,
      turned: false,
    }
  }

  /// The same net, moved by `slot`.
  pub(crate) const fn moved_by(self, slot: DragonSlot) -> DragonSheet {
    DragonSheet { slot, ..self }
  }

  /// The same net, whose last column lies on the first one.
  pub(crate) const fn round(self) -> DragonSheet {
    DragonSheet {
      wraps: true,
      ..self
    }
  }

  /// The same net with its normals the other way.
  pub(crate) const fn turned(self) -> DragonSheet {
    DragonSheet {
      turned: true,
      ..self
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
