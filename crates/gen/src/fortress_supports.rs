//! Support columns under the spans of a fortress (Nether Fortress spec
//! 7.4).
//!
//! A bridge span has columns under its two end strips, 3 cells deep at
//! each end across the full width. A corridor span has columns under every
//! cell of its floor. Each column starts one cell under the bottom of its
//! span's box, and the chunk writer walks it down to solid ground.
//!
//! APPROX: the spec names supports for spans only, so no other kind has
//! them (spec 7.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::fortress_frame::Facing;
use crate::fortress_kind::FortressKind;
use crate::layout_fill::LayoutFill;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top of a support column, relative to the bottom of its span's box.
///
/// The top is one cell under the lowest cell of the span, so it is -1
/// (spec 7.4).
const TOP: i32 = -1;

/// The depth along the span of each end strip of a bridge span.
///
/// APPROX: the spec gives 3 cells deep at each end across the full width
/// (spec 7.4), which is read as 3 cells along the span.
const END_DEPTH: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The support fills of a piece of `kind` that faces `facing`, as
/// normalised world offsets from the low corner of its box.
///
/// A bridge span has columns under the 5 by 3 cells at each of its two
/// ends. A corridor span has columns under all 5 by 5 cells of its floor.
/// Every other kind gives an empty list (APPROX: spec 7.4 names spans
/// only). Each support has a `top` of -1, one cell under the box bottom.
pub(crate) fn support_fills(
  kind: FortressKind,
  facing: Facing,
) -> Vec<LayoutFill> {
  let size = kind.size();
  let mut fills = Vec::new();
  match kind {
    FortressKind::BridgeSpan => {
      for x in 0..size[0] {
        let ends = (0..END_DEPTH).chain(size[2] - END_DEPTH..size[2]);
        for z in ends {
          fills.push(support_at(facing, size, x, z));
        }
      }
    }
    FortressKind::CorridorSpan => {
      for x in 0..size[0] {
        for z in 0..size[2] {
          fills.push(support_at(facing, size, x, z));
        }
      }
    }
    _ => {}
  }
  fills
}

/// The support fill under the box cell (`x`, bottom, `z`) of a span of
/// `size` that faces `facing`.
fn support_at(facing: Facing, size: [i32; 3], x: i32, z: i32) -> LayoutFill {
  let [wx, _, wz] = facing.map_cell(size, x, 0, z);
  LayoutFill::Support {
    x: wx,
    z: wz,
    top: TOP,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::support_fills;
  use crate::fortress_frame::Facing;
  use crate::fortress_kind::{FortressKind, BRIDGE_ORDER, CORRIDOR_ORDER};
  use crate::layout_fill::LayoutFill;

  /// Every facing of a piece.
  const FACINGS: [Facing; 4] =
    [Facing::North, Facing::South, Facing::East, Facing::West];

  /// The span kinds, which are the only kinds with supports.
  const SPANS: [FortressKind; 2] =
    [FortressKind::BridgeSpan, FortressKind::CorridorSpan];

  /// The support fills of `kind` facing `facing`, as (x, z, top) triples.
  ///
  /// # Panics
  ///
  /// When a fill is not a support.
  fn columns(kind: FortressKind, facing: Facing) -> Vec<(i32, i32, i32)> {
    support_fills(kind, facing)
      .into_iter()
      .map(|fill| match fill {
        LayoutFill::Support { x, z, top } => (x, z, top),
        LayoutFill::Block { .. } => panic!("a support is not a block"),
      })
      .collect()
  }

  #[test]
  fn u7_a_bridge_span_has_thirty_columns_under_its_ends() {
    let found = columns(FortressKind::BridgeSpan, Facing::South);
    assert_eq!(found.len(), 30, "5 wide by 2 ends by 3 deep");
  }

  #[test]
  fn u7_a_bridge_span_has_its_columns_at_the_two_ends_only() {
    let mut zs: Vec<i32> = columns(FortressKind::BridgeSpan, Facing::South)
      .iter()
      .map(|c| c.1)
      .collect();
    zs.sort_unstable();
    zs.dedup();
    assert_eq!(zs, vec![0, 1, 2, 16, 17, 18]);
  }

  #[test]
  fn u7_a_corridor_span_has_twenty_five_columns_under_its_floor() {
    let found = columns(FortressKind::CorridorSpan, Facing::East);
    assert_eq!(found.len(), 25, "5 by 5 floor cells");
  }

  #[test]
  fn u7_no_other_kind_has_supports() {
    for &kind in BRIDGE_ORDER.iter().chain(CORRIDOR_ORDER.iter()) {
      if SPANS.contains(&kind) {
        continue;
      }
      assert!(support_fills(kind, Facing::North).is_empty(), "{kind:?}");
    }
    assert!(support_fills(FortressKind::Stub, Facing::North).is_empty());
  }

  #[test]
  fn u7_every_support_top_is_one_cell_under_the_box() {
    for kind in SPANS {
      for facing in FACINGS {
        for (_, _, top) in columns(kind, facing) {
          assert_eq!(top, -1, "{kind:?} facing {facing:?}");
        }
      }
    }
  }

  #[test]
  fn u7_support_columns_lie_inside_the_turned_span() {
    for kind in SPANS {
      for facing in FACINGS {
        let world = facing.world_size(kind.size());
        for (x, z, _) in columns(kind, facing) {
          assert!((0..world[0]).contains(&x), "{kind:?} {facing:?} x {x}");
          assert!((0..world[2]).contains(&z), "{kind:?} {facing:?} z {z}");
        }
      }
    }
  }

  #[test]
  fn u7_support_columns_are_distinct() {
    for kind in SPANS {
      let mut cols: Vec<(i32, i32)> = columns(kind, Facing::North)
        .iter()
        .map(|c| (c.0, c.1))
        .collect();
      let count = cols.len();
      cols.sort_unstable();
      cols.dedup();
      assert_eq!(cols.len(), count, "{kind:?} repeats a column");
    }
  }
}
