//! FortressExit: one exit of a fortress piece, its side, offset and
//! family.
//!
//! An exit sits on the centre line of its face. Its vertical offset is
//! measured from the piece's floor level F (Nether Fortress spec 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::fortress_family::Family;
use crate::fortress_frame::Side;
use crate::fortress_kind::FortressKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One exit of a fortress piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FortressExit {
  /// The face that the exit leaves from.
  pub(crate) side: Side,
  /// The walkable level of the exit, above the piece's floor level F.
  pub(crate) dy: i32,
  /// The family that the piece at this exit is drawn from. A balcony
  /// junction holds Corridor here as its default. Growth makes the
  /// 1 in 8 bridge draw of spec 4.4 itself.
  pub(crate) family: Family,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The family that the next piece at exit `index` of `kind` is drawn
/// from.
///
/// A balcony junction gives its default, Corridor. Growth makes the
/// 1 in 8 bridge draw of spec 4.4 itself.
///
/// # Panics
///
/// When `kind` has no exit at `index`.
pub(crate) fn exit_family(kind: FortressKind, index: usize) -> Family {
  let exits = kind.exits();
  assert!(index < exits.len(), "{kind:?} has no exit {index}");
  exits[index].family
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::exit_family;
  use crate::fortress_family::Family;
  use crate::fortress_kind::{FortressKind, CORRIDOR_ORDER};

  #[test]
  fn s4_4_the_well_room_exit_draws_from_the_corridor_family() {
    assert_eq!(exit_family(FortressKind::WellRoom, 0), Family::Corridor);
  }

  #[test]
  fn s4_4_the_plain_crossing_exits_draw_from_the_bridge_family() {
    for index in 0..3 {
      assert_eq!(
        exit_family(FortressKind::PlainCrossing, index),
        Family::Bridge
      );
    }
  }

  #[test]
  fn s4_4_every_exit_of_a_corridor_kind_draws_from_the_corridor() {
    for kind in CORRIDOR_ORDER {
      for index in 0..kind.exits().len() {
        assert_eq!(exit_family(kind, index), Family::Corridor, "{kind:?}");
      }
    }
  }

  #[test]
  fn s4_4_a_balcony_exit_defaults_to_the_corridor_family() {
    let balcony = FortressKind::BalconyJunction;
    assert_eq!(exit_family(balcony, 0), Family::Corridor);
    assert_eq!(exit_family(balcony, 1), Family::Corridor);
  }

  #[test]
  #[should_panic(expected = "has no exit 0")]
  fn s4_4_the_stub_has_no_exit_to_draw_from() {
    exit_family(FortressKind::Stub, 0);
  }

  #[test]
  #[should_panic(expected = "has no exit 1")]
  fn s4_4_an_exit_index_past_the_last_exit_panics() {
    exit_family(FortressKind::BridgeSpan, 1);
  }
}
