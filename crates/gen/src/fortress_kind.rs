//! FortressKind: the 14 kinds of fortress piece and their tables.
//!
//! The sizes, caps, weights, repeat flags and exits follow Nether
//! Fortress spec 5 and 6.2. The floor levels are APPROX: the spec does not
//! fix them, so they follow the recipes of the bridge and corridor modules.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::fortress_exit::FortressExit;
use crate::fortress_family::Family;
use crate::fortress_frame::Side;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bridge kinds in the order of table 6.2 (Nether Fortress spec 6.2).
///
/// A failed fit walks the kinds of a family in this order (spec 6.1,
/// step 3).
pub(crate) const BRIDGE_ORDER: [FortressKind; 6] = [
  FortressKind::BridgeSpan,
  FortressKind::PlainCrossing,
  FortressKind::FencedCrossing,
  FortressKind::StairTower,
  FortressKind::BlazePlatform,
  FortressKind::WellRoom,
];

/// The corridor kinds in the order of table 6.2 (Nether Fortress spec
/// 6.2).
pub(crate) const CORRIDOR_ORDER: [FortressKind; 7] = [
  FortressKind::CorridorSpan,
  FortressKind::CorridorCrossing,
  FortressKind::RightTurn,
  FortressKind::LeftTurn,
  FortressKind::CorridorStairs,
  FortressKind::BalconyJunction,
  FortressKind::WartGarden,
];

// APPROX: the exit lists below are in the order Ahead, Left, Right, which
// spec 5 gives, and growth draws them in that order. Only the vertical
// offsets that spec 5 names are fixed. Every other exit lies level.

/// No exits: the blaze platform and the stub.
const NO_EXITS: &[FortressExit] = &[];

/// The plain crossing and the fenced crossing: Ahead, Left and Right.
const BRIDGE_CROSSING_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Bridge },
  FortressExit { side: Side::Left, dy: 0, family: Family::Bridge },
  FortressExit { side: Side::Right, dy: 0, family: Family::Bridge },
];

/// The bridge span: one exit Ahead.
const BRIDGE_SPAN_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Bridge },
];

/// The stair tower: one exit to the side at the upper level. APPROX: the
/// spec does not say which side, so this is Left.
const STAIR_TOWER_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Left, dy: 6, family: Family::Bridge },
];

/// The well room: one exit Ahead, into the corridor family.
const WELL_ROOM_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Corridor },
];

/// The corridor span: one exit Ahead.
const CORRIDOR_SPAN_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Corridor },
];

/// The corridor crossing: Ahead, Left and Right.
const CORRIDOR_CROSSING_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Corridor },
  FortressExit { side: Side::Left, dy: 0, family: Family::Corridor },
  FortressExit { side: Side::Right, dy: 0, family: Family::Corridor },
];

/// The right turn: one exit Right.
const RIGHT_TURN_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Right, dy: 0, family: Family::Corridor },
];

/// The left turn: one exit Left.
const LEFT_TURN_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Left, dy: 0, family: Family::Corridor },
];

/// The corridor stairs: one exit Ahead, 7 cells below the entrance level.
const CORRIDOR_STAIRS_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: -7, family: Family::Corridor },
];

/// The balcony junction: Left and Right. Each exit's family is decided by
/// growth (spec 4.4), and the corridor family is the default here.
const BALCONY_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Left, dy: 0, family: Family::Corridor },
  FortressExit { side: Side::Right, dy: 0, family: Family::Corridor },
];

/// The wart garden: the lower exit Ahead, and the upper exit Ahead 8
/// cells higher.
const WART_GARDEN_EXITS: &[FortressExit] = &[
  FortressExit { side: Side::Ahead, dy: 0, family: Family::Corridor },
  FortressExit { side: Side::Ahead, dy: 8, family: Family::Corridor },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the 14 kinds of fortress piece (Nether Fortress spec 5).
///
/// The six bridge kinds and the seven corridor kinds are drawn from the
/// tables of their families (spec 6.2). The stub is never drawn from a
/// table. It is the fallback at an exit that draws nothing (spec 6.1,
/// step 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FortressKind {
  /// Two bridges crossing at right angles, open to the sky.
  PlainCrossing,
  /// A straight open bridge with low side walls.
  BridgeSpan,
  /// A small four-way crossing under brick arches, with fences.
  FencedCrossing,
  /// A small room with one exit and steps of bricks up to its roof.
  StairTower,
  /// Three steps up to a fenced platform with a blaze spawner.
  BlazePlatform,
  /// A roofed hall with fenced windows and a lava well at its centre.
  WellRoom,
  /// A straight roofed corridor with fenced windows.
  CorridorSpan,
  /// A roofed four-way crossing.
  CorridorCrossing,
  /// A roofed corner, which may hold a chest.
  RightTurn,
  /// The mirror image of the right turn.
  LeftTurn,
  /// A roofed flight of stairs leading downward.
  CorridorStairs,
  /// A three-way junction with a small fenced balcony.
  BalconyJunction,
  /// A hall with a stairway, and beds of nether wart at its foot.
  WartGarden,
  /// A bridge that breaks off, with a ragged row length on each row.
  Stub,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FortressKind {
  /// The family of this kind, or None for the stub, which belongs to
  /// neither family.
  pub(crate) fn family(self) -> Option<Family> {
    match self {
      FortressKind::PlainCrossing
      | FortressKind::BridgeSpan
      | FortressKind::FencedCrossing
      | FortressKind::StairTower
      | FortressKind::BlazePlatform
      | FortressKind::WellRoom => Some(Family::Bridge),
      FortressKind::CorridorSpan
      | FortressKind::CorridorCrossing
      | FortressKind::RightTurn
      | FortressKind::LeftTurn
      | FortressKind::CorridorStairs
      | FortressKind::BalconyJunction
      | FortressKind::WartGarden => Some(Family::Corridor),
      FortressKind::Stub => None,
    }
  }

  /// The size `[W, H, L]` of this kind in cells, with L along the
  /// direction of travel (Nether Fortress spec 5). The stub gives its
  /// largest size, 5 by 10 by 8.
  pub(crate) fn size(self) -> [i32; 3] {
    match self {
      FortressKind::PlainCrossing => [19, 10, 19],
      FortressKind::BridgeSpan => [5, 10, 19],
      FortressKind::FencedCrossing => [7, 9, 7],
      FortressKind::StairTower => [7, 11, 7],
      FortressKind::BlazePlatform => [7, 8, 9],
      FortressKind::WellRoom => [13, 14, 13],
      FortressKind::CorridorSpan => [5, 7, 5],
      FortressKind::CorridorCrossing => [5, 7, 5],
      FortressKind::RightTurn => [5, 7, 5],
      FortressKind::LeftTurn => [5, 7, 5],
      FortressKind::CorridorStairs => [5, 14, 10],
      FortressKind::BalconyJunction => [9, 7, 9],
      FortressKind::WartGarden => [13, 14, 13],
      FortressKind::Stub => [5, 10, 8],
    }
  }

  /// The floor level F of this kind: the local y of the walkable floor at
  /// the entrance.
  ///
  /// APPROX: spec 5 does not fix F. These levels follow the recipes of the
  /// bridge and corridor modules. The blaze platform sits at 1, so its
  /// floor bricks lie at local y 0.
  pub(crate) fn floor_level(self) -> i32 {
    match self {
      FortressKind::PlainCrossing => 7,
      FortressKind::BridgeSpan => 7,
      FortressKind::FencedCrossing => 5,
      FortressKind::StairTower => 1,
      FortressKind::BlazePlatform => 1,
      FortressKind::WellRoom => 1,
      FortressKind::CorridorSpan => 2,
      FortressKind::CorridorCrossing => 2,
      FortressKind::RightTurn => 2,
      FortressKind::LeftTurn => 2,
      FortressKind::CorridorStairs => 8,
      FortressKind::BalconyJunction => 2,
      FortressKind::WartGarden => 1,
      FortressKind::Stub => 7,
    }
  }

  /// The exits of this kind, in the order Ahead, Left, Right (APPROX).
  pub(crate) fn exits(self) -> &'static [FortressExit] {
    match self {
      FortressKind::PlainCrossing => BRIDGE_CROSSING_EXITS,
      FortressKind::BridgeSpan => BRIDGE_SPAN_EXITS,
      FortressKind::FencedCrossing => BRIDGE_CROSSING_EXITS,
      FortressKind::StairTower => STAIR_TOWER_EXITS,
      FortressKind::BlazePlatform => NO_EXITS,
      FortressKind::WellRoom => WELL_ROOM_EXITS,
      FortressKind::CorridorSpan => CORRIDOR_SPAN_EXITS,
      FortressKind::CorridorCrossing => CORRIDOR_CROSSING_EXITS,
      FortressKind::RightTurn => RIGHT_TURN_EXITS,
      FortressKind::LeftTurn => LEFT_TURN_EXITS,
      FortressKind::CorridorStairs => CORRIDOR_STAIRS_EXITS,
      FortressKind::BalconyJunction => BALCONY_EXITS,
      FortressKind::WartGarden => WART_GARDEN_EXITS,
      FortressKind::Stub => NO_EXITS,
    }
  }

  /// The cap on this kind in one fortress, or None when it is uncapped.
  ///
  /// The start piece is not counted against the cap (spec 5.1).
  pub(crate) fn cap(self) -> Option<u32> {
    match self {
      FortressKind::PlainCrossing => Some(4),
      FortressKind::BridgeSpan => None,
      FortressKind::FencedCrossing => Some(4),
      FortressKind::StairTower => Some(3),
      FortressKind::BlazePlatform => Some(2),
      FortressKind::WellRoom => Some(1),
      FortressKind::CorridorSpan => None,
      FortressKind::CorridorCrossing => Some(5),
      FortressKind::RightTurn => Some(10),
      FortressKind::LeftTurn => Some(10),
      FortressKind::CorridorStairs => Some(3),
      FortressKind::BalconyJunction => Some(2),
      FortressKind::WartGarden => Some(2),
      FortressKind::Stub => None,
    }
  }

  /// The weight of this kind in its family's table (spec 6.2). The stub
  /// gives 0, since it is never drawn from a table.
  pub(crate) fn weight(self) -> u32 {
    match self {
      FortressKind::PlainCrossing => 10,
      FortressKind::BridgeSpan => 30,
      FortressKind::FencedCrossing => 10,
      FortressKind::StairTower => 10,
      FortressKind::BlazePlatform => 5,
      FortressKind::WellRoom => 5,
      FortressKind::CorridorSpan => 25,
      FortressKind::CorridorCrossing => 15,
      FortressKind::RightTurn => 5,
      FortressKind::LeftTurn => 5,
      FortressKind::CorridorStairs => 10,
      FortressKind::BalconyJunction => 7,
      FortressKind::WartGarden => 5,
      FortressKind::Stub => 0,
    }
  }

  /// Whether this kind may follow itself at an exit (spec 6.2).
  ///
  /// The stub gives false. It is never drawn from a table, so the flag is
  /// never read for it (APPROX).
  pub(crate) fn may_repeat(self) -> bool {
    matches!(
      self,
      FortressKind::BridgeSpan
        | FortressKind::CorridorSpan
        | FortressKind::CorridorStairs
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{FortressKind, BRIDGE_ORDER, CORRIDOR_ORDER};
  use crate::fortress_family::Family;
  use crate::fortress_frame::Side;

  /// Every kind, in the order of the type.
  fn every_kind() -> [FortressKind; 14] {
    [
      FortressKind::PlainCrossing,
      FortressKind::BridgeSpan,
      FortressKind::FencedCrossing,
      FortressKind::StairTower,
      FortressKind::BlazePlatform,
      FortressKind::WellRoom,
      FortressKind::CorridorSpan,
      FortressKind::CorridorCrossing,
      FortressKind::RightTurn,
      FortressKind::LeftTurn,
      FortressKind::CorridorStairs,
      FortressKind::BalconyJunction,
      FortressKind::WartGarden,
      FortressKind::Stub,
    ]
  }

  /// The `(side, dy)` pairs of the exits of `kind`, in order.
  fn exit_pairs(kind: FortressKind) -> Vec<(Side, i32)> {
    kind.exits().iter().map(|e| (e.side, e.dy)).collect()
  }

  /// Asserts that the exits of `kind` are the `expected` pairs.
  fn check_exits(kind: FortressKind, expected: &[(Side, i32)]) {
    assert_eq!(exit_pairs(kind).as_slice(), expected, "{kind:?}");
  }

  #[test]
  fn s5_the_families_split_six_bridge_and_seven_corridor() {
    assert_eq!(BRIDGE_ORDER.len(), 6);
    assert_eq!(CORRIDOR_ORDER.len(), 7);
    for kind in every_kind() {
      let in_bridge = BRIDGE_ORDER.contains(&kind);
      let in_corridor = CORRIDOR_ORDER.contains(&kind);
      match kind.family() {
        Some(Family::Bridge) => {
          assert!(in_bridge && !in_corridor, "{kind:?}");
        }
        Some(Family::Corridor) => {
          assert!(in_corridor && !in_bridge, "{kind:?}");
        }
        None => {
          assert!(kind == FortressKind::Stub, "{kind:?}");
          assert!(!in_bridge && !in_corridor, "{kind:?}");
        }
      }
    }
  }

  #[test]
  fn s6_2_the_order_tables_follow_table_6_2() {
    assert_eq!(
      BRIDGE_ORDER,
      [
        FortressKind::BridgeSpan,
        FortressKind::PlainCrossing,
        FortressKind::FencedCrossing,
        FortressKind::StairTower,
        FortressKind::BlazePlatform,
        FortressKind::WellRoom,
      ]
    );
    assert_eq!(
      CORRIDOR_ORDER,
      [
        FortressKind::CorridorSpan,
        FortressKind::CorridorCrossing,
        FortressKind::RightTurn,
        FortressKind::LeftTurn,
        FortressKind::CorridorStairs,
        FortressKind::BalconyJunction,
        FortressKind::WartGarden,
      ]
    );
  }

  #[test]
  fn s5_the_sizes_match_spec_five() {
    let expected = [
      (FortressKind::PlainCrossing, [19, 10, 19]),
      (FortressKind::BridgeSpan, [5, 10, 19]),
      (FortressKind::FencedCrossing, [7, 9, 7]),
      (FortressKind::StairTower, [7, 11, 7]),
      (FortressKind::BlazePlatform, [7, 8, 9]),
      (FortressKind::WellRoom, [13, 14, 13]),
      (FortressKind::CorridorSpan, [5, 7, 5]),
      (FortressKind::CorridorCrossing, [5, 7, 5]),
      (FortressKind::RightTurn, [5, 7, 5]),
      (FortressKind::LeftTurn, [5, 7, 5]),
      (FortressKind::CorridorStairs, [5, 14, 10]),
      (FortressKind::BalconyJunction, [9, 7, 9]),
      (FortressKind::WartGarden, [13, 14, 13]),
      (FortressKind::Stub, [5, 10, 8]),
    ];
    for (kind, size) in expected {
      assert_eq!(kind.size(), size, "{kind:?}");
    }
  }

  #[test]
  fn s5_the_caps_match_spec_five() {
    let expected = [
      (FortressKind::PlainCrossing, Some(4)),
      (FortressKind::BridgeSpan, None),
      (FortressKind::FencedCrossing, Some(4)),
      (FortressKind::StairTower, Some(3)),
      (FortressKind::BlazePlatform, Some(2)),
      (FortressKind::WellRoom, Some(1)),
      (FortressKind::CorridorSpan, None),
      (FortressKind::CorridorCrossing, Some(5)),
      (FortressKind::RightTurn, Some(10)),
      (FortressKind::LeftTurn, Some(10)),
      (FortressKind::CorridorStairs, Some(3)),
      (FortressKind::BalconyJunction, Some(2)),
      (FortressKind::WartGarden, Some(2)),
      (FortressKind::Stub, None),
    ];
    for (kind, cap) in expected {
      assert_eq!(kind.cap(), cap, "{kind:?}");
    }
  }

  #[test]
  fn s6_2_the_weights_match_table_6_2() {
    let expected = [
      (FortressKind::BridgeSpan, 30),
      (FortressKind::PlainCrossing, 10),
      (FortressKind::FencedCrossing, 10),
      (FortressKind::StairTower, 10),
      (FortressKind::BlazePlatform, 5),
      (FortressKind::WellRoom, 5),
      (FortressKind::CorridorSpan, 25),
      (FortressKind::CorridorCrossing, 15),
      (FortressKind::RightTurn, 5),
      (FortressKind::LeftTurn, 5),
      (FortressKind::CorridorStairs, 10),
      (FortressKind::BalconyJunction, 7),
      (FortressKind::WartGarden, 5),
      (FortressKind::Stub, 0),
    ];
    for (kind, weight) in expected {
      assert_eq!(kind.weight(), weight, "{kind:?}");
    }
  }

  #[test]
  fn s6_2_the_bridge_weights_give_three_in_seven_for_a_span() {
    let total: u32 = BRIDGE_ORDER.iter().map(|k| k.weight()).sum();
    assert_eq!(total, 70);
    let span = FortressKind::BridgeSpan.weight();
    let well = FortressKind::WellRoom.weight();
    assert_eq!(span * 7, 3 * total, "a span is 3 draws in 7");
    assert_eq!(well * 14, total, "the well room is 1 draw in 14");
  }

  #[test]
  fn s6_2_only_the_three_listed_kinds_may_repeat() {
    for kind in every_kind() {
      let repeats = matches!(
        kind,
        FortressKind::BridgeSpan
          | FortressKind::CorridorSpan
          | FortressKind::CorridorStairs
      );
      assert_eq!(kind.may_repeat(), repeats, "{kind:?}");
    }
  }

  #[test]
  fn s5_the_exits_match_spec_five() {
    let ahead = (Side::Ahead, 0);
    let left = (Side::Left, 0);
    let right = (Side::Right, 0);
    let three = [ahead, left, right];
    check_exits(FortressKind::PlainCrossing, &three);
    check_exits(FortressKind::FencedCrossing, &three);
    check_exits(FortressKind::CorridorCrossing, &three);
    check_exits(FortressKind::BridgeSpan, &[ahead]);
    check_exits(FortressKind::StairTower, &[(Side::Left, 6)]);
    check_exits(FortressKind::WellRoom, &[ahead]);
    check_exits(FortressKind::CorridorSpan, &[ahead]);
    check_exits(FortressKind::RightTurn, &[right]);
    check_exits(FortressKind::LeftTurn, &[left]);
    check_exits(FortressKind::CorridorStairs, &[(Side::Ahead, -7)]);
    check_exits(FortressKind::BalconyJunction, &[left, right]);
    check_exits(FortressKind::WartGarden, &[ahead, (Side::Ahead, 8)]);
    check_exits(FortressKind::BlazePlatform, &[]);
    check_exits(FortressKind::Stub, &[]);
  }

  #[test]
  fn s5_exits_lie_on_the_centre_lines_of_their_faces() {
    for kind in every_kind() {
      let [width, _, length] = kind.size();
      for exit in kind.exits() {
        match exit.side {
          Side::Ahead => {
            assert!(width % 2 == 1, "{kind:?} has width {width}");
          }
          Side::Left | Side::Right => {
            assert!(length % 2 == 1, "{kind:?} has length {length}");
          }
        }
      }
    }
  }

  #[test]
  fn s5_floor_and_exit_levels_lie_inside_the_box() {
    for kind in every_kind() {
      let height = kind.size()[1];
      let floor = kind.floor_level();
      assert!((0..height).contains(&floor), "{kind:?} floor {floor}");
      for exit in kind.exits() {
        let level = floor + exit.dy;
        assert!((0..height).contains(&level), "{kind:?} exit {level}");
      }
    }
  }

  #[test]
  fn s5_the_stub_has_no_family_cap_exit_or_weight() {
    assert_eq!(FortressKind::Stub.family(), None);
    assert_eq!(FortressKind::Stub.cap(), None);
    assert_eq!(FortressKind::Stub.weight(), 0);
    assert!(FortressKind::Stub.exits().is_empty());
    assert!(!FortressKind::Stub.may_repeat());
  }
}
