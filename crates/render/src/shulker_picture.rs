//! The pictures of a shulker box (R681): how they are cut from its sheet in
//! a pack, and how they lie on the box, on its base, which is in the mesh,
//! and on its lid, which is drawn apart. The top of each side points where
//! the lid opens, so the box shows which way that is.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::pack_image::PackImage;
use crate::stand_in::{scaled, Part};
use crate::texture_atlas::TILE_SIDE;
use crate::texture_id::ROLE_SIDE;
use crate::texture_pack_image::tile_of;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of the sheet of a shulker box that the parts below are measured
/// for, in texels. All of them are read off the sheets of the owner's pack,
/// which are twice as large (R681).
const SHEET: u32 = 64;

/// The top of the lid, in the sheet.
const LID_TOP: Part = (16, 0, 16, 16);

/// The bottom of the base, in the sheet.
const BASE_BOTTOM: Part = (32, 28, 16, 16);

/// Where the first side of the lid begins, from the top of the sheet, and
/// how many rows it has. Its last four rows are the legs, with a gap
/// between them.
const LID_SIDE: (u32, u32) = (16, 12);

/// Where the first side of the base begins, from the top of the sheet, and
/// the row of the cell that its first row lies in. Its first four rows are
/// the part that fills the gap.
const BASE_SIDE: (u32, u32) = (44, 8);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The tiles of a shulker box, cut from its `sheet`: a side of the shut box,
/// the top of its lid and the bottom of its base. `None` when the sheet has
/// another layout, in which one of them would have a hole; the box then
/// keeps the picture of its block file (as the boards do, R564).
pub(crate) fn box_tiles(sheet: &PackImage) -> Option<[Vec<u32>; 3]> {
  let wide = sheet.width();
  if sheet.height() != wide || !wide.is_multiple_of(SHEET) {
    return None;
  }
  let tiles = [
    side_tile(sheet),
    tile_of(sheet, scaled(LID_TOP, wide, SHEET)),
    tile_of(sheet, scaled(BASE_BOTTOM, wide, SHEET)),
  ];
  let whole = tiles.iter().flatten().all(|texel| texel >> 24 == 0xFF);
  whole.then_some(tiles)
}

/// A side of the shut box: the side of the lid, and where that ends or has
/// its gap, the side of the base.
fn side_tile(sheet: &PackImage) -> Vec<u32> {
  let scale = sheet.width() / SHEET;
  let (lid_top, lid_rows) = LID_SIDE;
  let (base_top, base_row) = BASE_SIDE;
  let at = |v: u32| v * 16 * scale / TILE_SIDE;
  let mut out = Vec::with_capacity((TILE_SIDE * TILE_SIDE) as usize);
  for ty in 0..TILE_SIDE {
    for tx in 0..TILE_SIDE {
      let (x, y) = (at(tx), at(ty));
      let lid = (y < lid_rows * scale)
        .then(|| sheet.texel(x, lid_top * scale + y))
        .filter(|texel| texel >> 24 != 0);
      out.push(lid.unwrap_or_else(|| {
        sheet.texel(x, (base_top - base_row) * scale + y)
      }));
    }
  }
  out
}

/// The tile role of the face `face` of a part of a shulker box that opens
/// toward `facing`: the side on the four faces round it, and `end` on the
/// two across it, which is the top for the lid and the bottom for the base.
/// The faces inside show the same as those outside (APPROX, R681): the
/// sheet of the pack has little more than an edge for them.
pub(crate) fn part_role(
  face: Direction,
  facing: Direction,
  end: usize,
) -> usize {
  if face.axis() == facing.axis() {
    end
  } else {
    ROLE_SIDE
  }
}

/// The texture coordinates of the point `p`, in cell units, on the face
/// `face` of a shulker box that opens toward `facing`. The picture of a side
/// covers the cell, with its top where the box opens and its left edge at
/// the left of one who looks at it that way up. An end lies as on any cube.
pub(crate) fn box_uv(
  face: Direction,
  facing: Direction,
  p: [f32; 3],
) -> [f32; 2] {
  // How far `p` lies toward `way` in its cell, from 0 to 1.
  let toward = |way: Direction| {
    let at = p[usize::from(way.axis().index())];
    let (dx, dy, dz) = way.offset();
    if dx + dy + dz > 0 {
      at
    } else {
      1.0 - at
    }
  };
  if face.axis() != facing.axis() {
    return [toward(right_of(facing, face)), 1.0 - toward(facing)];
  }
  match face {
    Direction::Up | Direction::Down => [p[0], p[2]],
    _ => [toward(right_of(Direction::Up, face)), 1.0 - p[1]],
  }
}

/// The way to the right of one who looks at the face `face` from outside,
/// with `up` over his head.
///
/// # Panics
///
/// When `up` and `face` lie on one axis, so that nothing is to the right.
fn right_of(up: Direction, face: Direction) -> Direction {
  let (ux, uy, uz) = up.offset();
  let (fx, fy, fz) = face.offset();
  // The cross product of the two.
  let right = (uy * fz - uz * fy, uz * fx - ux * fz, ux * fy - uy * fx);
  Direction::ALL
    .into_iter()
    .find(|way| way.offset() == right)
    .unwrap_or_else(|| panic!("{face:?} has no right with {up:?} above"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_id::{ROLE_BOTTOM, ROLE_TOP};

  /// The colours of the parts in the sheets of these tests.
  const LID: u32 = 0xFF_20_40_60;
  const TOP: u32 = 0xFF_30_50_70;
  const BASE: u32 = 0xFF_80_90_A0;
  const BOTTOM: u32 = 0xFF_50_10_90;

  /// A sheet of `scale` times the least size: the parts of a shulker box,
  /// each in its colour, with the gap between the legs of the lid and the
  /// corners of the base clear, as in the pack.
  fn sheet(scale: u32) -> PackImage {
    let wide = SHEET * scale;
    let within = |v: u32, from: u32, size: u32| {
      (from * scale..(from + size) * scale).contains(&v)
    };
    let texels = (0..wide * wide)
      .map(|i| {
        let (x, y) = (i % wide, i / wide);
        let gap = within(x, 4, 8);
        if within(x, 16, 16) && within(y, 0, 16) {
          TOP
        } else if within(x, 32, 16) && within(y, 28, 16) {
          BOTTOM
        } else if within(x, 0, 16) && within(y, 16, 12) {
          let legs = within(y, 24, 4);
          if legs && gap { 0 } else { LID }
        } else if within(x, 0, 16) && within(y, 44, 8) {
          let tab = within(y, 44, 4);
          if tab && !gap { 0 } else { BASE }
        } else {
          0
        }
      })
      .collect();
    PackImage::new(wide, wide, texels)
  }

  #[test]
  fn r681_the_side_of_a_shut_box_is_the_lid_over_the_base() {
    for scale in [1, 2, 4] {
      let tiles = box_tiles(&sheet(scale)).expect("the layout of the pack");
      let [side, top, bottom] = tiles;
      assert!(top.iter().all(|&texel| texel == TOP), "{scale}");
      assert!(bottom.iter().all(|&texel| texel == BOTTOM), "{scale}");
      // In sixteenths of the cell, from its top.
      let at = |x: u32, y: u32| {
        let unit = TILE_SIDE / 16;
        side[(y * unit * TILE_SIDE + x * unit) as usize]
      };
      for x in 0..16 {
        let leg = !(4..12).contains(&x);
        assert_eq!(at(x, 0), LID);
        assert_eq!(at(x, 7), LID);
        assert_eq!(at(x, 8), if leg { LID } else { BASE }, "{x}");
        assert_eq!(at(x, 11), if leg { LID } else { BASE }, "{x}");
        assert_eq!(at(x, 12), BASE);
        assert_eq!(at(x, 15), BASE);
      }
    }
  }

  #[test]
  fn r681_a_sheet_of_another_layout_gives_no_tiles() {
    assert!(box_tiles(&PackImage::new(64, 32, vec![LID; 2048])).is_none());
    assert!(box_tiles(&PackImage::new(16, 16, vec![LID; 256])).is_none());
    let clear = PackImage::new(64, 64, vec![0; 4096]);
    assert!(box_tiles(&clear).is_none(), "it would be full of holes");
  }

  #[test]
  fn r681_a_box_that_opens_upward_lies_as_any_cube_does() {
    // The rule of the mesher (`face_uv`), read at a corner off the middle.
    let p = [0.25, 0.75, 0.125];
    let want = [
      (Direction::Down, [0.25, 0.125]),
      (Direction::Up, [0.25, 0.125]),
      (Direction::North, [0.75, 0.25]),
      (Direction::South, [0.25, 0.25]),
      (Direction::West, [0.125, 0.25]),
      (Direction::East, [0.875, 0.25]),
    ];
    for (face, uv) in want {
      assert_eq!(box_uv(face, Direction::Up, p), uv, "{face:?}");
    }
  }

  #[test]
  fn r681_the_top_of_every_side_points_where_the_box_opens() {
    for facing in Direction::ALL {
      let (dx, dy, dz) = facing.offset();
      let edge = |step: i32, sign: f32| 0.5 + 0.5 * sign * step as f32;
      let end = |sign: f32| [edge(dx, sign), edge(dy, sign), edge(dz, sign)];
      for face in Direction::ALL {
        if face.axis() == facing.axis() {
          assert_eq!(part_role(face, facing, ROLE_TOP), ROLE_TOP);
          assert_eq!(part_role(face, facing, ROLE_BOTTOM), ROLE_BOTTOM);
          continue;
        }
        assert_eq!(part_role(face, facing, ROLE_TOP), ROLE_SIDE);
        // The middle of the edge toward the lid is the top of the picture,
        // and that of the edge behind is its bottom.
        let top = box_uv(face, facing, end(1.0));
        let bottom = box_uv(face, facing, end(-1.0));
        assert_eq!(top, [0.5, 0.0], "{facing:?}, {face:?}");
        assert_eq!(bottom, [0.5, 1.0], "{facing:?}, {face:?}");
      }
    }
  }

  #[test]
  fn r681_no_side_shows_its_picture_mirrored() {
    for facing in Direction::ALL {
      for face in Direction::ALL {
        if face.axis() == facing.axis() {
          continue;
        }
        let right = right_of(facing, face);
        // Where the box opens, the way out of the face and the way to the
        // right make a right-handed corner, whichever comes first.
        assert_eq!(right_of(right, facing), face, "{facing:?}, {face:?}");
        let (dx, dy, dz) = right.offset();
        let p = [dx, dy, dz].map(|step| 0.5 + 0.5 * step as f32);
        assert_eq!(box_uv(face, facing, p)[0], 1.0, "the right edge");
      }
    }
  }
}
