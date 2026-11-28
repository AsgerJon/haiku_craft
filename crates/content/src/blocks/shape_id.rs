//! ShapeId: an index into the registry's shape table.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A shared list of boxes, read with `BlockRegistry::shape`.
///
/// Equal shapes share one id, so states compare shapes by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShapeId(pub u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShapeId {
  /// No boxes at all (air, plants, open fence gates).
  pub const EMPTY: ShapeId = ShapeId(0);

  /// One box filling the whole cell (Spec 4.3 (L1551)).
  pub const FULL: ShapeId = ShapeId(1);

  /// The id as an index into the shape table.
  pub fn index(self) -> usize {
    usize::from(self.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn empty_and_full_are_the_first_two_shapes() {
    assert_eq!(ShapeId::EMPTY.index(), 0);
    assert_eq!(ShapeId::FULL.index(), 1);
  }
}
