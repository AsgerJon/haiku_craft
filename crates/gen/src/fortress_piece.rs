//! FortressPiece: one placed piece of a fortress, with its kind, facing,
//! corner, parent and chain.
//!
//! The corner is in growth coordinates. Its x and z are layout-local, and
//! its y is the absolute height before the vertical shift (Nether Fortress
//! spec 3 and 4.2). The piece's own frame is set out in `fortress_frame`.

#![cfg_attr(
  not(test),
  expect(dead_code, reason = "no caller outside the tests yet")
)]

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::fortress_box::Box3;
use crate::fortress_exit::FortressExit;
use crate::fortress_frame::{Facing, Side};
use crate::fortress_kind::FortressKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The shortest row of a stub, in cells.
///
/// APPROX: spec 5.3 gives only the longest row, 8. The shortest row of 1
/// is our reading.
pub(crate) const STUB_ROW_MIN: i32 = 1;

/// The longest row of a stub, in cells (Nether Fortress spec 5.3).
pub(crate) const STUB_ROW_MAX: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One placed piece of a fortress.
///
/// `lo` is the world-minimum corner of the piece's box. `parent` is the
/// index of the piece that this one attaches to, and None for the start
/// piece. `chain` counts the attachments between this piece and the start
/// piece (spec 2). `rows` holds the row lengths of a stub and is zero for
/// every other kind. `chest` is set only for an accepted turn that holds
/// a chest (spec 8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FortressPiece {
  /// The kind of this piece.
  pub(crate) kind: FortressKind,
  /// The world direction that the piece faces.
  pub(crate) facing: Facing,
  /// The world-minimum corner, as `[x, y, z]` in growth coordinates.
  pub(crate) lo: [i32; 3],
  /// The index of the piece that this one attaches to, or None for the
  /// start piece.
  pub(crate) parent: Option<usize>,
  /// The number of attachments between this piece and the start piece.
  pub(crate) chain: u32,
  /// Whether this turn holds a chest in its inner corner.
  pub(crate) chest: bool,
  /// The row lengths of a stub, and zeros for every other kind.
  pub(crate) rows: [i32; 5],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FortressPiece {
  /// The inclusive box of this piece, in growth coordinates.
  pub(crate) fn bounds(&self) -> Box3 {
    let size = self.world_size();
    Box3 {
      lo: self.lo,
      hi: [
        self.lo[0] + size[0] - 1,
        self.lo[1] + size[1] - 1,
        self.lo[2] + size[2] - 1,
      ],
    }
  }

  /// The absolute height of the floor of this piece, before the shift.
  pub(crate) fn floor_abs(&self) -> i32 {
    self.lo[1] + self.kind.floor_level()
  }

  /// The world cell at the centre of this piece's entrance, on its floor.
  ///
  /// A child attached at an exit has its own entrance on the anchor of
  /// that exit (spec 4.2), so this is the cell that growth tests.
  pub(crate) fn entrance(&self) -> [i32; 3] {
    let size = local_size(self.kind, self.rows);
    self.world_cell((size[0] - 1) / 2, self.kind.floor_level(), 0)
  }

  /// The first cell beyond `exit`, on the centre line of its face, at the
  /// exit's level.
  ///
  /// The face cell lies on the centre line of the face (spec 5), at
  /// the floor level plus the exit's `dy`. The anchor is one cell outside
  /// it, in the world direction of the exit's side.
  pub(crate) fn exit_anchor(&self, exit: FortressExit) -> [i32; 3] {
    let size = local_size(self.kind, self.rows);
    let level = self.kind.floor_level() + exit.dy;
    let (x, z) = match exit.side {
      Side::Ahead => ((size[0] - 1) / 2, size[2] - 1),
      Side::Left => (0, (size[2] - 1) / 2),
      Side::Right => (size[0] - 1, (size[2] - 1) / 2),
    };
    let face = self.world_cell(x, level, z);
    let step = self.facing.side_dir(exit.side).step();
    [face[0] + step[0], face[1] + step[1], face[2] + step[2]]
  }

  /// The piece of `kind` placed so that its entrance centre is `anchor`.
  ///
  /// Its floor lies at `floor_y`, which must be the height of `anchor`.
  /// The corner is chosen so that the entrance centre maps onto `anchor`
  /// under `facing` (spec 4.2).
  ///
  /// # Panics
  ///
  /// When `anchor` is not at `floor_y`, when a stub's rows lie outside
  /// the stub range or a non-stub kind has rows, or when a chest is set on
  /// a kind other than a turn.
  #[expect(
    clippy::too_many_arguments,
    reason = "the signature is fixed by R356"
  )]
  pub(crate) fn placed_at(
    kind: FortressKind,
    facing: Facing,
    anchor: [i32; 3],
    floor_y: i32,
    parent: Option<usize>,
    chain: u32,
    rows: [i32; 5],
    chest: bool,
  ) -> FortressPiece {
    assert!(
      anchor[1] == floor_y,
      "the entrance of {kind:?} lies at height {} and not at {floor_y}",
      anchor[1]
    );
    check_rows(kind, rows);
    assert!(
      !chest
        || matches!(kind, FortressKind::RightTurn | FortressKind::LeftTurn),
      "only a turn holds a chest, not {kind:?}"
    );
    let size = local_size(kind, rows);
    let face = facing.map_cell(
      size,
      (size[0] - 1) / 2,
      kind.floor_level(),
      0,
    );
    FortressPiece {
      kind,
      facing,
      lo: [anchor[0] - face[0], floor_y - face[1], anchor[2] - face[2]],
      parent,
      chain,
      chest,
      rows,
    }
  }

  /// The size of this piece in world directions, `[dx, dy, dz]`.
  fn world_size(&self) -> [i32; 3] {
    self.facing.world_size(local_size(self.kind, self.rows))
  }

  /// The world cell of local cell `x`, `y`, `z` of this piece.
  fn world_cell(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
    let size = local_size(self.kind, self.rows);
    let offset = self.facing.map_cell(size, x, y, z);
    [
      self.lo[0] + offset[0],
      self.lo[1] + offset[1],
      self.lo[2] + offset[2],
    ]
  }
}

/// The local size `[W, H, L]` of a piece of `kind` with `rows`.
///
/// A stub's length is the longest of its rows, so its box ends where its
/// longest row ends (APPROX, spec 5.3). Every other kind keeps its size.
fn local_size(kind: FortressKind, rows: [i32; 5]) -> [i32; 3] {
  let size = kind.size();
  if kind == FortressKind::Stub {
    [size[0], size[1], rows.iter().copied().fold(0, i32::max)]
  } else {
    size
  }
}

/// Panics unless `rows` suits `kind`: a stub has rows in the stub range,
/// and every other kind has no rows.
fn check_rows(kind: FortressKind, rows: [i32; 5]) {
  if kind == FortressKind::Stub {
    for row in rows {
      assert!(
        (STUB_ROW_MIN..=STUB_ROW_MAX).contains(&row),
        "a stub row of {row} lies outside {STUB_ROW_MIN}..={STUB_ROW_MAX}"
      );
    }
  } else {
    assert!(rows == [0; 5], "{kind:?} has no rows, but {rows:?} is set");
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::FortressPiece;
  use crate::fortress_box::Box3;
  use crate::fortress_frame::Facing;
  use crate::fortress_kind::FortressKind;

  /// Every facing, in the order north, south, east, west.
  fn every_facing() -> [Facing; 4] {
    [Facing::North, Facing::South, Facing::East, Facing::West]
  }

  /// A piece of `kind` at `lo`, facing `facing`, with no parent.
  fn placed(
    kind: FortressKind,
    facing: Facing,
    lo: [i32; 3],
  ) -> FortressPiece {
    FortressPiece {
      kind,
      facing,
      lo,
      parent: None,
      chain: 0,
      chest: false,
      rows: [0; 5],
    }
  }

  /// Whether the inclusive box holds the cell `p`.
  fn holds(b: &Box3, p: [i32; 3]) -> bool {
    (0..3).all(|a| b.lo[a] <= p[a] && p[a] <= b.hi[a])
  }

  #[test]
  fn s5_the_start_crossing_anchors_sit_on_the_centre_lines() {
    let exits = FortressKind::PlainCrossing.exits();
    let corner = [146, 64, 146];
    let cases = [
      (Facing::North, [155, 71, 145]),
      (Facing::South, [155, 71, 165]),
      (Facing::East, [165, 71, 155]),
      (Facing::West, [145, 71, 155]),
    ];
    for (facing, anchor) in cases {
      let start = placed(FortressKind::PlainCrossing, facing, corner);
      assert_eq!(start.exit_anchor(exits[0]), anchor, "{facing:?} Ahead");
    }
    let north = placed(FortressKind::PlainCrossing, Facing::North, corner);
    assert_eq!(north.exit_anchor(exits[1]), [145, 71, 155]);
    assert_eq!(north.exit_anchor(exits[2]), [165, 71, 155]);
  }

  #[test]
  fn s4_1_every_anchor_lies_one_cell_past_its_face() {
    for facing in every_facing() {
      let piece = placed(FortressKind::CorridorStairs, facing, [10, 20, 10]);
      let bounds = piece.bounds();
      for exit in FortressKind::CorridorStairs.exits() {
        let anchor = piece.exit_anchor(*exit);
        assert!(!holds(&bounds, anchor), "{facing:?} {:?}", exit.side);
        let step = facing.side_dir(exit.side).step();
        let face = [
          anchor[0] - step[0],
          anchor[1] - step[1],
          anchor[2] - step[2],
        ];
        assert!(holds(&bounds, face), "{facing:?} {:?}", exit.side);
      }
    }
  }

  #[test]
  fn s4_1_a_placed_piece_has_its_entrance_on_the_anchor() {
    let kinds = [
      FortressKind::BridgeSpan,
      FortressKind::CorridorStairs,
      FortressKind::WellRoom,
      FortressKind::Stub,
    ];
    let anchor = [30, 20, 40];
    for kind in kinds {
      for facing in every_facing() {
        let rows = if kind == FortressKind::Stub {
          [3, 5, 1, 8, 2]
        } else {
          [0; 5]
        };
        let piece = FortressPiece::placed_at(
          kind,
          facing,
          anchor,
          20,
          Some(0),
          1,
          rows,
          false,
        );
        assert_eq!(piece.entrance(), anchor, "{kind:?} {facing:?}");
        assert_eq!(piece.parent, Some(0));
        assert_eq!(piece.chain, 1);
      }
    }
  }

  #[test]
  fn s5_a_turned_span_has_its_length_along_x() {
    let piece =
      placed(FortressKind::BridgeSpan, Facing::East, [100, 10, 100]);
    let bounds = piece.bounds();
    assert_eq!(bounds.lo, [100, 10, 100]);
    assert_eq!(bounds.hi, [118, 19, 104]);
  }

  #[test]
  fn s5_a_stub_box_ends_at_its_longest_row() {
    let rows = [2, 7, 3, 1, 4];
    let mut north = placed(FortressKind::Stub, Facing::North, [0, 0, 0]);
    north.rows = rows;
    let north_box = north.bounds();
    assert_eq!(north_box.hi[0] - north_box.lo[0] + 1, 5);
    assert_eq!(north_box.hi[2] - north_box.lo[2] + 1, 7);
    let mut east = placed(FortressKind::Stub, Facing::East, [0, 0, 0]);
    east.rows = rows;
    let east_box = east.bounds();
    assert_eq!(east_box.hi[0] - east_box.lo[0] + 1, 7);
    assert_eq!(east_box.hi[2] - east_box.lo[2] + 1, 5);
  }

  #[test]
  fn s4_1_the_floor_is_the_corner_height_plus_the_floor_level() {
    let corner = [146, 64, 146];
    let start = placed(FortressKind::PlainCrossing, Facing::North, corner);
    assert_eq!(start.floor_abs(), 71);
  }

  #[test]
  #[should_panic(expected = "only a turn holds a chest")]
  fn s8_2_a_chest_on_a_span_is_refused() {
    let _ = FortressPiece::placed_at(
      FortressKind::BridgeSpan,
      Facing::North,
      [30, 20, 40],
      20,
      None,
      0,
      [0; 5],
      true,
    );
  }

  #[test]
  #[should_panic(expected = "not at 20")]
  fn s4_1_an_anchor_off_the_floor_is_refused() {
    let _ = FortressPiece::placed_at(
      FortressKind::BridgeSpan,
      Facing::North,
      [30, 21, 40],
      20,
      None,
      0,
      [0; 5],
      false,
    );
  }
}
