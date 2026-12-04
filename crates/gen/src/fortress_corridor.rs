//! Cell recipes of the corridor family of a fortress.
//!
//! Each recipe is written in the local frame of its piece (Nether Fortress
//! spec 5). The entrance is the face at z = 0, the exit Ahead is the face
//! at z = L - 1, the exit Left is the face at x = 0 and the exit Right is
//! the face at x = W - 1. The fills are then turned into normalised world
//! offsets by `Facing::map_box`. Only the stairs name a world direction,
//! for the side their steps rise toward.
//!
//! The seven kinds use the eight materials of spec 7.1. The nether brick
//! fence is drawn as the game's nether brick wall (APPROX: the game has no
//! nether brick fence). The shapes inside the sizes of spec 5.2 are
//! APPROX, and each recipe says where.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, CropKind, Half, PropertyKey, RockKind};
use haiku_world::ChestLoot;

use crate::fortress_frame::Facing;
use crate::fortress_kind::FortressKind;
use crate::layout_fill::LayoutFill;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The fills of a corridor kind that faces `facing`, in write order.
///
/// The fills are normalised world offsets from the low corner of the
/// piece. The first fill is an air fill over the whole box (spec 7.3). A
/// chest is set only in a right or left turn, at its inner corner (spec
/// 8.2).
///
/// # Panics
///
/// When `kind` is not a corridor kind, or when `chest` is set for a kind
/// that is not a right or left turn.
pub(crate) fn corridor_fills(
  kind: FortressKind,
  facing: Facing,
  chest: bool,
) -> Vec<LayoutFill> {
  assert!(
    !chest || is_turn(kind),
    "{kind:?} holds no chest, only a right or left turn does"
  );
  match kind {
    FortressKind::CorridorSpan => span(facing),
    FortressKind::CorridorCrossing => crossing(facing),
    FortressKind::RightTurn => turn(facing, true, chest),
    FortressKind::LeftTurn => turn(facing, false, chest),
    FortressKind::CorridorStairs => corridor_stairs(facing),
    FortressKind::BalconyJunction => balcony(facing),
    FortressKind::WartGarden => wart_garden(facing),
    other => panic!("{other:?} is not a corridor kind"),
  }
}

/// Whether `kind` is a right or left turn, the only kinds that hold a
/// chest (spec 8.2).
fn is_turn(kind: FortressKind) -> bool {
  matches!(kind, FortressKind::RightTurn | FortressKind::LeftTurn)
}

/// The `HorizontalFacing` value of a world direction, in the order north,
/// east, south and west of the property names.
fn horizontal_value(facing: Facing) -> u8 {
  match facing {
    Facing::North => 0,
    Facing::East => 1,
    Facing::South => 2,
    Facing::West => 3,
  }
}

/// The world direction opposite to `facing`.
fn opposite(facing: Facing) -> Facing {
  match facing {
    Facing::North => Facing::South,
    Facing::South => Facing::North,
    Facing::East => Facing::West,
    Facing::West => Facing::East,
  }
}

/// Appends a block fill of `cell` over the local inclusive box from `lo`
/// to `hi`, stored as the normalised world box of a piece of `size` that
/// faces `facing`.
fn push_block(
  out: &mut Vec<LayoutFill>,
  facing: Facing,
  size: [i32; 3],
  lo: [i32; 3],
  hi: [i32; 3],
  cell: PlannedCell,
) {
  let (low, high) = facing.map_box(size, lo, hi);
  out.push(LayoutFill::Block {
    lo: low,
    hi: high,
    cell,
  });
}

/// The air cell, which stamps an empty cell of a box (spec 7.3).
fn air_cell() -> PlannedCell {
  PlannedCell::block(BlockKind::Air)
}

/// The nether brick cell, for floors, walls, roofs and steps (spec 7.1).
fn brick_cell() -> PlannedCell {
  PlannedCell::block(BlockKind::Rock(RockKind::NetherBricks))
}

/// The nether brick fence cell, for railings and window panes (spec 7.1).
///
/// APPROX: the game has no nether brick fence, so the game's nether brick
/// wall stands in for it.
fn fence_cell() -> PlannedCell {
  PlannedCell::block(BlockKind::RockWall(RockKind::NetherBricks))
}

/// A nether brick stair whose high step faces `facing`, with its bottom
/// half set (spec 7.1). The game's stair rises on its facing side.
fn stair_cell(facing: Facing) -> PlannedCell {
  PlannedCell::block(BlockKind::RockStairs(RockKind::NetherBricks))
    .with_prop(PropertyKey::HorizontalFacing, horizontal_value(facing))
    .with_prop(PropertyKey::Half, Half::Bottom.index())
}

/// The soul sand cell, the bed of a wart garden (spec 8.3).
fn soul_cell() -> PlannedCell {
  PlannedCell::block(BlockKind::SoulSand)
}

/// Nether wart at its youngest stage, age 0 (spec 8.3).
fn wart_cell() -> PlannedCell {
  PlannedCell::block(BlockKind::Crop(CropKind::NetherWart))
    .with_prop(PropertyKey::Age, 0)
}

/// A chest with the loot of the nether bridge table (spec 8.2).
fn chest_cell() -> PlannedCell {
  PlannedCell::chest(ChestLoot::NetherBridge)
}

/// The corridor span: a straight roofed corridor with fenced windows, open
/// at both ends (spec 5.2, 7.2).
///
/// APPROX: the placement of the windows in the side walls.
///
/// APPROX: the gate frame at the entrance, z 0 (spec 7.1). Fence posts stand
/// on the two side walls at y 2 to 5, and a fence bar lies across the roof
/// row at y 6. All of these cells are walls the recipe already builds, and
/// the opening at x 1 to 3, y 2 to 5 stays air.
fn span(facing: Facing) -> Vec<LayoutFill> {
  let size = FortressKind::CorridorSpan.size();
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [4, 6, 4], air_cell());
  put([0, 0, 0], [4, 1, 4], brick_cell());
  put([0, 6, 0], [4, 6, 4], brick_cell());
  put([0, 2, 0], [0, 5, 4], brick_cell());
  put([4, 2, 0], [4, 5, 4], brick_cell());
  put([0, 3, 2], [0, 4, 2], fence_cell());
  put([4, 3, 2], [4, 4, 2], fence_cell());
  put([0, 2, 0], [0, 6, 0], fence_cell());
  put([4, 2, 0], [4, 6, 0], fence_cell());
  put([1, 6, 0], [3, 6, 0], fence_cell());
  out
}

/// The corridor crossing: a roofed four-way crossing, open on every face
/// (spec 5.2).
///
/// APPROX: the openings on the side walls, which take the centre cells of
/// each wall at y 2 to 4.
fn crossing(facing: Facing) -> Vec<LayoutFill> {
  let size = FortressKind::CorridorCrossing.size();
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [4, 6, 4], air_cell());
  put([0, 0, 0], [4, 1, 4], brick_cell());
  put([0, 6, 0], [4, 6, 4], brick_cell());
  put([0, 2, 0], [0, 5, 4], brick_cell());
  put([4, 2, 0], [4, 5, 4], brick_cell());
  put([0, 2, 1], [0, 4, 3], air_cell());
  put([4, 2, 1], [4, 4, 3], air_cell());
  out
}

/// A right or left turn: a roofed corner with its entrance on the back
/// wall and its exit on the side. A flagged turn holds one chest in its
/// inner corner (spec 5.2, 8.2).
///
/// APPROX: the exit is the wall at x 4 for a right turn and at x 0 for a
/// left turn, and the chest lies one cell in from the entrance wall and
/// the exit wall, at (3, 2, 1) for a right turn and (1, 2, 1) for a left
/// turn.
fn turn(facing: Facing, right: bool, chest: bool) -> Vec<LayoutFill> {
  let kind = if right {
    FortressKind::RightTurn
  } else {
    FortressKind::LeftTurn
  };
  let size = kind.size();
  let (open_x, chest_x) = if right { (4, 3) } else { (0, 1) };
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [4, 6, 4], air_cell());
  put([0, 0, 0], [4, 1, 4], brick_cell());
  put([0, 6, 0], [4, 6, 4], brick_cell());
  put([0, 2, 0], [0, 5, 4], brick_cell());
  put([4, 2, 0], [4, 5, 4], brick_cell());
  put([1, 2, 0], [3, 5, 0], brick_cell());
  put([1, 2, 4], [3, 5, 4], brick_cell());
  put([1, 2, 1], [3, 5, 3], air_cell());
  put([1, 2, 0], [3, 4, 0], air_cell());
  put([open_x, 2, 1], [open_x, 4, 3], air_cell());
  if chest {
    put([chest_x, 2, 1], [chest_x, 2, 1], chest_cell());
  }
  out
}

/// The corridor stairs: a roofed flight of stairs down from the entrance
/// to the exit, which lies 7 cells lower (spec 5.2).
///
/// The stair row at z lies at y 7 - z, so the walkable level falls one
/// cell per row from 8 at the entrance to 1 at the exit (spec 5.2). The
/// stairs face the entrance, since their steps rise toward it.
///
/// APPROX: the solid bricks under the stairs, the side walls, which run up
/// to the roof, the two openings, and the facing of the stairs.
fn corridor_stairs(facing: Facing) -> Vec<LayoutFill> {
  let size = FortressKind::CorridorStairs.size();
  let high = opposite(facing);
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [4, 13, 9], air_cell());
  put([0, 0, 0], [4, 0, 9], brick_cell());
  put([0, 13, 0], [4, 13, 9], brick_cell());
  put([0, 1, 0], [0, 12, 9], brick_cell());
  put([4, 1, 0], [4, 12, 9], brick_cell());
  put([1, 1, 0], [3, 12, 0], brick_cell());
  put([1, 1, 9], [3, 12, 9], brick_cell());
  put([1, 1, 1], [3, 12, 8], air_cell());
  for z in 0..=6 {
    let top = 7 - z;
    put([0, 0, z], [4, top - 1, z], brick_cell());
    put([0, top, z], [4, top, z], stair_cell(high));
  }
  put([1, 8, 0], [3, 11, 0], air_cell());
  put([1, 1, 9], [3, 3, 9], air_cell());
  out
}

/// The balcony junction: a three-way junction with a small fenced balcony
/// on its front wall (spec 5.2).
///
/// The exits are on the left and right walls, and the entrance is on the
/// back wall. The balcony floor is the floor of the hall, which is bricks
/// already at floor level.
///
/// APPROX: the balcony shape. The window is 3 wide, and the two fence
/// panes beside it stand on the front wall as the rail.
fn balcony(facing: Facing) -> Vec<LayoutFill> {
  let size = FortressKind::BalconyJunction.size();
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [8, 6, 8], air_cell());
  put([0, 0, 0], [8, 1, 8], brick_cell());
  put([0, 6, 0], [8, 6, 8], brick_cell());
  put([0, 2, 0], [0, 5, 8], brick_cell());
  put([8, 2, 0], [8, 5, 8], brick_cell());
  put([1, 2, 0], [7, 5, 0], brick_cell());
  put([1, 2, 8], [7, 5, 8], brick_cell());
  put([1, 2, 1], [7, 5, 7], air_cell());
  put([0, 2, 3], [0, 4, 5], air_cell());
  put([8, 2, 3], [8, 4, 5], air_cell());
  put([3, 2, 0], [5, 4, 0], air_cell());
  put([3, 3, 8], [5, 4, 8], air_cell());
  put([2, 3, 8], [2, 4, 8], fence_cell());
  put([6, 3, 8], [6, 4, 8], fence_cell());
  out
}

/// The wart garden: a hall with a stairway up to a landing, and a bed of
/// soul sand planted with nether wart at the foot of the stairs (spec 5.2,
/// 7.6, 8.3).
///
/// The stairway holds 32 stair cells, 4 wide and 8 rows deep, and the bed
/// holds 20 soul sand cells, 5 wide and 4 deep, with one wart each. The
/// lower exit is on the floor, under the landing, and the upper exit is
/// above the landing (dy 8).
///
/// APPROX: the cell positions and the facing of the stairs, which rise
/// toward the far wall. The stairway lies at x 8 to 11, not at x 4 to 7 as
/// the first draft had it: at x 4 to 7 the stair row at z 11 would close
/// the passage to the lower exit. The back row of the bed stands at y 1 in
/// the back wall, leaving a one-high gap there.
fn wart_garden(facing: Facing) -> Vec<LayoutFill> {
  let size = FortressKind::WartGarden.size();
  let mut out = Vec::new();
  let mut put = |lo: [i32; 3], hi: [i32; 3], cell: PlannedCell| {
    push_block(&mut out, facing, size, lo, hi, cell);
  };
  put([0, 0, 0], [12, 13, 12], air_cell());
  put([0, 0, 0], [12, 0, 12], brick_cell());
  put([0, 13, 0], [12, 13, 12], brick_cell());
  put([0, 1, 0], [0, 12, 12], brick_cell());
  put([12, 1, 0], [12, 12, 12], brick_cell());
  put([1, 1, 0], [11, 12, 0], brick_cell());
  put([1, 1, 12], [11, 12, 12], brick_cell());
  put([1, 1, 1], [11, 12, 11], air_cell());
  put([5, 1, 0], [7, 3, 0], air_cell());
  put([5, 1, 12], [7, 3, 12], air_cell());
  put([5, 9, 12], [7, 11, 12], air_cell());
  put([7, 0, 0], [11, 0, 3], soul_cell());
  put([7, 1, 0], [11, 1, 3], wart_cell());
  for z in 4..=11 {
    let top = z - 3;
    put([8, 0, z], [11, top - 1, z], brick_cell());
    put([8, top, z], [11, top, z], stair_cell(facing));
  }
  put([5, 8, 11], [7, 8, 11], brick_cell());
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{corridor_fills, is_turn};
  use crate::fortress_frame::{Facing, Side};
  use crate::fortress_kind::{FortressKind, CORRIDOR_ORDER};
  use crate::layout_fill::LayoutFill;
  use crate::planned_cell::PlannedCell;
  use haiku_content::{BlockKind, CropKind, PropertyKey, RockKind};
  use haiku_world::ChestLoot;

  /// The four facings, in the order north, south, east and west.
  const FACINGS: [Facing; 4] = [
    Facing::North,
    Facing::South,
    Facing::East,
    Facing::West,
  ];

  /// The cell at the world offset `pos` of `fills`: the last fill that
  /// holds `pos`, or None when no fill holds it.
  fn cell_at(fills: &[LayoutFill], pos: [i32; 3]) -> Option<PlannedCell> {
    let mut found = None;
    for fill in fills {
      if let LayoutFill::Block { lo, hi, cell } = *fill {
        if (0..3).all(|a| lo[a] <= pos[a] && pos[a] <= hi[a]) {
          found = Some(cell);
        }
      }
    }
    found
  }

  /// The cell at the local cell `local` of `kind` facing `facing`.
  fn at_local(
    fills: &[LayoutFill],
    kind: FortressKind,
    facing: Facing,
    local: [i32; 3],
  ) -> Option<PlannedCell> {
    let [x, y, z] = local;
    cell_at(fills, facing.map_cell(kind.size(), x, y, z))
  }

  /// The block kind of the cell at `local`, or None when unstamped.
  fn kind_at(
    fills: &[LayoutFill],
    kind: FortressKind,
    facing: Facing,
    local: [i32; 3],
  ) -> Option<BlockKind> {
    at_local(fills, kind, facing, local).map(|c| c.kind)
  }

  /// Every cell of the world box of `kind` facing `facing`.
  ///
  /// # Panics
  ///
  /// When a cell of the box is not stamped by any fill.
  fn world_cells(
    fills: &[LayoutFill],
    kind: FortressKind,
    facing: Facing,
  ) -> Vec<PlannedCell> {
    let [w, h, d] = facing.world_size(kind.size());
    let mut cells = Vec::new();
    for x in 0..w {
      for y in 0..h {
        for z in 0..d {
          let cell = cell_at(fills, [x, y, z]);
          cells.push(cell.expect("every box cell is stamped"));
        }
      }
    }
    cells
  }

  /// Whether the cell at `local` is air.
  fn is_air(
    fills: &[LayoutFill],
    kind: FortressKind,
    facing: Facing,
    local: [i32; 3],
  ) -> bool {
    kind_at(fills, kind, facing, local) == Some(BlockKind::Air)
  }

  #[test]
  fn every_fill_lies_inside_its_box() {
    for kind in CORRIDOR_ORDER {
      for facing in FACINGS {
        for chest in [false, true] {
          if chest && !is_turn(kind) {
            continue;
          }
          let size = facing.world_size(kind.size());
          for fill in corridor_fills(kind, facing, chest) {
            if let LayoutFill::Block { lo, hi, .. } = fill {
              for a in 0..3 {
                let inside = 0 <= lo[a] && lo[a] <= hi[a];
                assert!(inside && hi[a] < size[a], "{kind:?} {facing:?}");
              }
            }
          }
        }
      }
    }
  }

  #[test]
  fn every_recipe_opens_with_an_air_fill_over_its_box() {
    for kind in CORRIDOR_ORDER {
      for facing in FACINGS {
        let fills = corridor_fills(kind, facing, false);
        let [w, h, d] = facing.world_size(kind.size());
        match fills[0] {
          LayoutFill::Block { lo, hi, cell } => {
            assert_eq!(lo, [0, 0, 0], "{kind:?}");
            assert_eq!(hi, [w - 1, h - 1, d - 1], "{kind:?}");
            assert_eq!(cell.kind, BlockKind::Air, "{kind:?}");
          }
          LayoutFill::Support { .. } => {
            panic!("{kind:?} opens with a support")
          }
        }
      }
    }
  }

  #[test]
  fn recipes_use_only_the_materials_of_spec_seven_one() {
    for kind in CORRIDOR_ORDER {
      for facing in FACINGS {
        let fills = corridor_fills(kind, facing, is_turn(kind));
        for cell in world_cells(&fills, kind, facing) {
          let allowed = matches!(
            cell.kind,
            BlockKind::Air
              | BlockKind::Rock(RockKind::NetherBricks)
              | BlockKind::RockWall(RockKind::NetherBricks)
              | BlockKind::RockStairs(RockKind::NetherBricks)
              | BlockKind::SoulSand
              | BlockKind::Crop(CropKind::NetherWart)
              | BlockKind::Chest
          );
          assert!(allowed, "{kind:?} holds {:?}", cell.kind);
        }
      }
    }
  }

  #[test]
  fn every_entrance_and_exit_is_open_on_its_centre_line() {
    for kind in CORRIDOR_ORDER {
      let [w, _, l] = kind.size();
      let floor = kind.floor_level();
      for facing in FACINGS {
        let fills = corridor_fills(kind, facing, false);
        let entrance = [(w - 1) / 2, floor, 0];
        assert!(is_air(&fills, kind, facing, entrance), "{kind:?}");
        for exit in kind.exits() {
          let y = floor + exit.dy;
          let cell = match exit.side {
            Side::Ahead => [(w - 1) / 2, y, l - 1],
            Side::Left => [0, y, (l - 1) / 2],
            Side::Right => [w - 1, y, (l - 1) / 2],
          };
          let open = is_air(&fills, kind, facing, cell);
          assert!(open, "{kind:?} {:?} {facing:?}", exit.side);
        }
      }
    }
  }

  #[test]
  fn the_span_has_fenced_windows_and_open_ends() {
    let kind = FortressKind::CorridorSpan;
    let fills = corridor_fills(kind, Facing::North, false);
    for x in [0, 4] {
      let window = kind_at(&fills, kind, Facing::North, [x, 3, 2]);
      assert_eq!(window, Some(BlockKind::RockWall(RockKind::NetherBricks)));
    }
    assert!(is_air(&fills, kind, Facing::North, [2, 3, 0]));
    assert!(is_air(&fills, kind, Facing::North, [2, 3, 4]));
  }

  #[test]
  fn s7_1_the_span_gate_frames_its_entrance() {
    let kind = FortressKind::CorridorSpan;
    let size = kind.size();
    let frame = [
      ([0, 2, 0], [0, 6, 0]),
      ([4, 2, 0], [4, 6, 0]),
      ([1, 6, 0], [3, 6, 0]),
    ];
    let fence = BlockKind::RockWall(RockKind::NetherBricks);
    for facing in FACINGS {
      let fills = corridor_fills(kind, facing, false);
      for (lo, hi) in frame {
        for a in 0..3 {
          assert!(0 <= lo[a] && hi[a] < size[a], "{facing:?} axis {a}");
        }
        for x in lo[0]..=hi[0] {
          for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
              let at = kind_at(&fills, kind, facing, [x, y, z]);
              assert_eq!(at, Some(fence), "{facing:?} at ({x}, {y}, {z})");
            }
          }
        }
      }
      for x in 1..=3 {
        for y in 2..=5 {
          assert!(is_air(&fills, kind, facing, [x, y, 0]), "{facing:?}");
        }
      }
    }
  }

  #[test]
  fn the_crossing_is_open_on_all_four_faces() {
    let kind = FortressKind::CorridorCrossing;
    for facing in FACINGS {
      let fills = corridor_fills(kind, facing, false);
      for local in [[0, 3, 2], [4, 3, 2], [2, 3, 0], [2, 3, 4]] {
        assert!(is_air(&fills, kind, facing, local), "{facing:?} {local:?}");
      }
    }
  }

  #[test]
  fn each_turn_is_closed_on_the_side_it_does_not_face() {
    for facing in FACINGS {
      let right = corridor_fills(FortressKind::RightTurn, facing, false);
      let kind = FortressKind::RightTurn;
      assert!(!is_air(&right, kind, facing, [0, 3, 2]), "{facing:?}");
      assert!(is_air(&right, kind, facing, [4, 3, 2]), "{facing:?}");
      assert!(!is_air(&right, kind, facing, [2, 3, 4]), "{facing:?}");

      let left = corridor_fills(FortressKind::LeftTurn, facing, false);
      let kind = FortressKind::LeftTurn;
      assert!(is_air(&left, kind, facing, [0, 3, 2]), "{facing:?}");
      assert!(!is_air(&left, kind, facing, [4, 3, 2]), "{facing:?}");
      assert!(!is_air(&left, kind, facing, [2, 3, 4]), "{facing:?}");
    }
  }

  #[test]
  fn a_flagged_turn_holds_its_chest_at_the_inner_corner() {
    let chest = PlannedCell::chest(ChestLoot::NetherBridge);
    for facing in FACINGS {
      let right = corridor_fills(FortressKind::RightTurn, facing, true);
      let at = at_local(&right, FortressKind::RightTurn, facing, [3, 2, 1]);
      assert_eq!(at, Some(chest), "right turn facing {facing:?}");

      let left = corridor_fills(FortressKind::LeftTurn, facing, true);
      let at = at_local(&left, FortressKind::LeftTurn, facing, [1, 2, 1]);
      assert_eq!(at, Some(chest), "left turn facing {facing:?}");
    }
  }

  #[test]
  fn chests_appear_only_in_flagged_turns() {
    for kind in CORRIDOR_ORDER {
      for facing in FACINGS {
        let plain = corridor_fills(kind, facing, false);
        let found = world_cells(&plain, kind, facing);
        assert!(!found.iter().any(|c| c.kind == BlockKind::Chest));
        if is_turn(kind) {
          let flagged = corridor_fills(kind, facing, true);
          let cells = world_cells(&flagged, kind, facing);
          let chests = cells.iter().filter(|c| c.kind == BlockKind::Chest);
          assert_eq!(chests.count(), 1, "{kind:?} {facing:?}");
        }
      }
    }
  }

  #[test]
  #[should_panic(expected = "holds no chest")]
  fn a_chest_flag_on_a_span_is_refused() {
    corridor_fills(FortressKind::CorridorSpan, Facing::North, true);
  }

  #[test]
  #[should_panic(expected = "is not a corridor kind")]
  fn a_bridge_kind_is_refused() {
    corridor_fills(FortressKind::PlainCrossing, Facing::North, false);
  }

  #[test]
  fn the_wart_garden_holds_20_soul_sand_20_warts_and_32_stairs() {
    let kind = FortressKind::WartGarden;
    for facing in FACINGS {
      let fills = corridor_fills(kind, facing, false);
      let mut soul = 0;
      let mut wart = 0;
      let mut stairs = 0;
      for cell in world_cells(&fills, kind, facing) {
        match cell.kind {
          BlockKind::SoulSand => soul += 1,
          BlockKind::Crop(CropKind::NetherWart) => {
            assert!(cell.props.contains(&Some((PropertyKey::Age, 0))));
            wart += 1;
          }
          BlockKind::RockStairs(RockKind::NetherBricks) => stairs += 1,
          _ => {}
        }
      }
      assert_eq!(soul, 20, "{facing:?}");
      assert_eq!(wart, 20, "{facing:?}");
      assert_eq!(stairs, 32, "{facing:?}");
    }
  }

  #[test]
  fn the_wart_garden_stairs_rise_toward_the_far_wall() {
    let kind = FortressKind::WartGarden;
    let fills = corridor_fills(kind, Facing::North, false);
    let step = at_local(&fills, kind, Facing::North, [8, 1, 4]);
    let want = Some((PropertyKey::HorizontalFacing, 0));
    assert!(step.is_some_and(|c| c.props.contains(&want)));
  }

  #[test]
  fn the_corridor_stairs_drop_seven_from_entrance_to_exit() {
    let kind = FortressKind::CorridorStairs;
    let exit = kind.exits()[0];
    assert_eq!(kind.floor_level() + exit.dy, 1);
    let stairs = Some(BlockKind::RockStairs(RockKind::NetherBricks));
    for facing in FACINGS {
      let fills = corridor_fills(kind, facing, false);
      for z in 0..=6 {
        let step = kind_at(&fills, kind, facing, [2, 7 - z, z]);
        assert_eq!(step, stairs, "{facing:?} row {z}");
      }
      assert!(is_air(&fills, kind, facing, [2, 8, 0]), "{facing:?}");
      assert!(is_air(&fills, kind, facing, [2, 1, 9]), "{facing:?}");
    }
  }

  #[test]
  fn the_corridor_stairs_face_the_entrance() {
    let kind = FortressKind::CorridorStairs;
    let fills = corridor_fills(kind, Facing::North, false);
    let step = at_local(&fills, kind, Facing::North, [2, 7, 0]);
    let want = Some((PropertyKey::HorizontalFacing, 2));
    assert!(step.is_some_and(|c| c.props.contains(&want)));
  }

  #[test]
  fn the_balcony_window_is_open_and_its_rails_are_fenced() {
    let kind = FortressKind::BalconyJunction;
    let fills = corridor_fills(kind, Facing::South, false);
    assert!(is_air(&fills, kind, Facing::South, [4, 3, 8]));
    let rail = Some(BlockKind::RockWall(RockKind::NetherBricks));
    assert_eq!(kind_at(&fills, kind, Facing::South, [2, 3, 8]), rail);
    assert_eq!(kind_at(&fills, kind, Facing::South, [6, 3, 8]), rail);
  }

  #[test]
  fn corridor_fills_is_a_pure_function_of_its_inputs() {
    for kind in CORRIDOR_ORDER {
      for facing in FACINGS {
        let first = corridor_fills(kind, facing, is_turn(kind));
        let second = corridor_fills(kind, facing, is_turn(kind));
        assert_eq!(first, second, "{kind:?} {facing:?}");
      }
    }
  }
}
