//! Which files of a resource pack the odd blocks take: the states that
//! have a picture each, and the pictures cut from a sheet (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, DyeColor, HeadKind, ItemKind, WoodType};

use crate::pack_image::PackImage;
use crate::texture_atlas::TILE_SIDE;
use crate::texture_id::{
  ROLE_BED_FIRST, ROLE_BOTTOM, ROLE_SIDE, ROLE_STAGE_FIRST, ROLE_TOP,
};
use crate::texture_pack_image::tile_of;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The eight bed pictures in the order of `ROLE_BED_FIRST`, as the end of
/// the file name after the colour. The head's north side shows no blanket,
/// so one file serves every colour (`BED_HEAD_END`).
const BED_STATES: [&str; 7] = [
  "bed_foot_up",
  "bed_head_up",
  "bed_foot_east",
  "bed_foot_west",
  "bed_foot_south",
  "bed_head_east",
  "bed_head_west",
];

/// The file stem of the head end of every bed.
const BED_HEAD_END: &str = "bed_head_north";

/// The growth stages of a Sweet Berry Bush (L1689).
const BERRY_STAGES: usize = 4;

/// The growth stages of a Cocoa pod (L1687).
const COCOA_STAGES: usize = 3;

/// The width that the parts below are measured for: a sign file is 64
/// texels wide at this size, and a larger file scales them.
const SIGN_SHEET: u32 = 64;

/// The front of the board of a sign, in its block file, as (x, y, width,
/// height) (read off the picture).
const SIGN_BOARD: Part = (0, 4, 48, 24);

/// The front of the post of a standing sign, in its block file.
const SIGN_POST: Part = (56, 0, 8, 28);

/// The front of the board of a hanging sign, in its block file.
const HANGING_BOARD: Part = (4, 32, 28, 20);

/// The side of a banner sheet that the parts below are measured for.
const BANNER_SHEET: u32 = 64;

/// The front of the cloth of a banner, in its sheet. The cloth of this
/// game is lower than it is wide, so its upper half is shown.
const BANNER_CLOTH: Part = (1, 1, 20, 14);

/// The front of the pole of a banner, in its sheet.
const BANNER_POLE: Part = (46, 2, 2, 42);

/// The width of a creature's sheet that the face of a head is measured
/// for.
const SKIN_SHEET: u32 = 64;

/// The face of a head, in a creature's sheet.
const SKIN_FACE: Part = (8, 8, 8, 8);

/// The width of the shield's sheet that its front is measured for.
const SHIELD_SHEET: u32 = 64;

/// The front of the shield, in its sheet.
const SHIELD_FRONT: Part = (1, 1, 12, 22);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A part of a picture: x, y, width and height, in texels.
pub(crate) type Part = (u32, u32, u32, u32);

/// How the tile of a board on a post is put together from a picture: the
/// side the parts are measured for, the board and the post, and the rows of
/// the tile that show the board. Without a post the board fills the tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BoardCut {
  /// The width of the picture the parts are measured for.
  pub(crate) sheet: u32,
  /// The part that shows the board.
  pub(crate) board: Part,
  /// The part that shows the post, when the block has one.
  pub(crate) post: Option<Part>,
  /// The rows of the cell, in sixteenths from its top, that the board
  /// covers.
  pub(crate) rows: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BoardCut {
  /// The tile of the sides of the block: the board in its rows, and the
  /// post in the other rows.
  pub(crate) fn sides(self, picture: &PackImage) -> Vec<u32> {
    let board = self.cut(picture, self.board);
    let Some(post) = self.post else {
      return self.rows_of(&board, &board);
    };
    self.rows_of(&board, &self.cut(picture, post))
  }

  /// The tile of the thin top and bottom faces: the board all over.
  pub(crate) fn ends(self, picture: &PackImage) -> Vec<u32> {
    self.cut(picture, self.board)
  }

  /// Whether `picture` holds the board of this cut, and its post when it
  /// has one (R564). `sides` and `ends` must be asked only of a picture
  /// that does: a sheet of another layout has no such parts.
  pub(crate) fn fits(self, picture: &PackImage) -> bool {
    std::iter::once(self.board)
      .chain(self.post)
      .all(|part| part_in(part, picture, self.sheet).is_some())
  }

  /// `part` of `picture` over a whole tile.
  fn cut(self, picture: &PackImage, part: Part) -> Vec<u32> {
    tile_of(picture, scaled(part, picture.width(), self.sheet))
  }

  /// `board` squeezed into its rows, and the rows of `rest` elsewhere.
  fn rows_of(self, board: &[u32], rest: &[u32]) -> Vec<u32> {
    let unit = TILE_SIDE / 16;
    let (top, bottom) = (self.rows.0 * unit, self.rows.1 * unit);
    (0..TILE_SIDE * TILE_SIDE)
      .map(|i| {
        let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
        if (top..bottom).contains(&y) {
          let row = (y - top) * TILE_SIDE / (bottom - top);
          board[(row * TILE_SIDE + x) as usize]
        } else {
          rest[i as usize]
        }
      })
      .collect()
  }
}

/// `part`, measured for a picture `measured` texels wide, in a picture
/// `width` texels wide.
pub(crate) fn scaled(part: Part, width: u32, measured: u32) -> Part {
  let (x, y, w, h) = part;
  let at = |v: u32| v * width / measured;
  (at(x), at(y), at(w), at(h))
}

/// `part`, measured for a picture `measured` texels wide, in the texels of
/// `picture`, or None when the picture has no such part: at its size the
/// part is empty, or it reaches outside the picture (R564). The picture is
/// then a sheet of another layout, and the cut would read outside it.
pub(crate) fn part_in(
  part: Part,
  picture: &PackImage,
  measured: u32,
) -> Option<Part> {
  let (x, y, w, h) = scaled(part, picture.width(), measured);
  let inside = w > 0
    && h > 0
    && x + w <= picture.width()
    && y + h <= picture.height();
  inside.then_some((x, y, w, h))
}

/// The files of the states of `kind` that have a picture each, as (role,
/// file stem) pairs: the halves and sides of a bed, and the growth stages
/// of a Sweet Berry Bush and a Cocoa pod. Empty for any other block.
pub(crate) fn state_files(kind: BlockKind) -> Vec<(usize, String)> {
  match kind {
    BlockKind::Bed(colour) => {
      let mut files: Vec<(usize, String)> = BED_STATES
        .iter()
        .enumerate()
        .map(|(i, state)| {
          (ROLE_BED_FIRST + i, format!("{}_{state}", colour.name()))
        })
        .collect();
      let end = ROLE_BED_FIRST + BED_STATES.len();
      files.push((end, BED_HEAD_END.to_string()));
      // What an icon shows: a bed from its head.
      files.push((ROLE_TOP, format!("{}_bed_head_up", colour.name())));
      files.push((ROLE_SIDE, format!("{}_bed_head_west", colour.name())));
      files.push((ROLE_BOTTOM, "bed_down".to_string()));
      files
    }
    BlockKind::SweetBerryBush => stages("sweet_berry_bush", BERRY_STAGES),
    BlockKind::Cocoa => stages("cocoa", COCOA_STAGES),
    _ => Vec::new(),
  }
}

/// The files `<stem>_stage<n>` of the first `count` stages.
fn stages(stem: &str, count: usize) -> Vec<(usize, String)> {
  (0..count)
    .map(|n| (ROLE_STAGE_FIRST + n, format!("{stem}_stage{n}")))
    .collect()
}

/// The sign that `kind` is, as its wood, the stem of the block file it is
/// cut from after the wood's name, and the cut; None for any other block.
/// The rows are those of the boards of `block_shapes.rs` (R374).
pub(crate) fn sign_cut(
  kind: BlockKind,
) -> Option<(WoodType, &'static str, BoardCut)> {
  let standing = BoardCut {
    sheet: SIGN_SHEET,
    board: SIGN_BOARD,
    post: Some(SIGN_POST),
    rows: (0, 8),
  };
  let wall = BoardCut {
    post: None,
    rows: (4, 12),
    ..standing
  };
  let hanging = BoardCut {
    board: HANGING_BOARD,
    rows: (6, 14),
    ..wall
  };
  match kind {
    BlockKind::WoodSign(w) => Some((w, "sign", standing)),
    BlockKind::WoodWallSign(w) => Some((w, "sign", wall)),
    BlockKind::WoodHangingSign(w) | BlockKind::WoodWallHangingSign(w) => {
      Some((w, "hanging_sign", hanging))
    }
    _ => None,
  }
}

/// The banner that `kind` is, as its colour and its cut from the banner
/// sheet; None for any other block. The rows are those of the boards of
/// `block_shapes.rs` (R375).
pub(crate) fn banner_cut(kind: BlockKind) -> Option<(DyeColor, BoardCut)> {
  let standing = BoardCut {
    sheet: BANNER_SHEET,
    board: BANNER_CLOTH,
    post: Some(BANNER_POLE),
    rows: (0, 10),
  };
  match kind {
    BlockKind::Banner(c) => Some((c, standing)),
    BlockKind::WallBanner(c) => Some((
      c,
      BoardCut {
        post: None,
        rows: (2, 12),
        ..standing
      },
    )),
    _ => None,
  }
}

/// The sheet under the entity folder that the icon of `kind` is cut from,
/// for an item that a pack has no icon of: the four heads and the shield.
pub(crate) fn icon_sheet(kind: ItemKind) -> Option<&'static str> {
  match kind {
    ItemKind::Head(HeadKind::Zombie) => Some("zombie/zombie.png"),
    ItemKind::Head(HeadKind::Skeleton) => Some("skeleton/skeleton.png"),
    ItemKind::Head(HeadKind::Creeper) => Some("creeper/creeper.png"),
    ItemKind::Head(HeadKind::WitherSkeleton) => {
      Some("skeleton/wither_skeleton.png")
    }
    ItemKind::Shield => Some("shield/shield_base_nopattern.png"),
    _ => None,
  }
}

/// The icon of `kind` cut from its sheet `picture`, with clear texels
/// around it: the face of a head, or the front of the shield. None when the
/// sheet is narrower than the parts are measured for, or does not hold the
/// part (`part_in`, R564), so that it is no sheet of that layout.
pub(crate) fn icon_of(
  kind: ItemKind,
  picture: &PackImage,
) -> Option<Vec<u32>> {
  let unit = TILE_SIDE / 16;
  // The place of the cut in the icon, in sixteenths.
  let (part, measured, (x0, y0, w, h)) = if kind == ItemKind::Shield {
    (SHIELD_FRONT, SHIELD_SHEET, (4, 1, 8, 14))
  } else {
    (SKIN_FACE, SKIN_SHEET, (2, 2, 12, 12))
  };
  if picture.width() < measured || picture.height() < measured / 2 {
    return None;
  }
  let cut = tile_of(picture, part_in(part, picture, measured)?);
  let (x0, y0, w, h) = (x0 * unit, y0 * unit, w * unit, h * unit);
  let icon = (0..TILE_SIDE * TILE_SIDE)
    .map(|i| {
      let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
      if !(x0..x0 + w).contains(&x) || !(y0..y0 + h).contains(&y) {
        return 0;
      }
      let (u, v) = ((x - x0) * TILE_SIDE / w, (y - y0) * TILE_SIDE / h);
      cut[(v * TILE_SIDE + u) as usize]
    })
    .collect();
  Some(icon)
}

/// The top of a flower pot: the earth in the middle of the pot's rim
/// (R556). The pack has no picture of it; `side` is its picture of the
/// pot's side and `earth` the tile of dirt.
pub(crate) fn pot_top(side: &[u32], earth: &[u32]) -> Vec<u32> {
  let unit = TILE_SIDE / 16;
  let (lo, hi) = (6 * unit, 10 * unit);
  // A row of the pot's side below its opening.
  let rim = 12 * unit;
  (0..TILE_SIDE * TILE_SIDE)
    .map(|i| {
      let (x, y) = (i % TILE_SIDE, i / TILE_SIDE);
      if (lo..hi).contains(&x) && (lo..hi).contains(&y) {
        earth[i as usize]
      } else {
        side[(rim * TILE_SIDE + x) as usize]
      }
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A picture of 64 by 64 texels whose texel (x, y) is `at(x, y)`.
  fn picture(at: impl Fn(u32, u32) -> u32) -> PackImage {
    let texels = (0..64 * 64).map(|i| at(i % 64, i / 64)).collect();
    PackImage::new(64, 64, texels)
  }

  #[test]
  fn r556_a_standing_sign_shows_its_board_above_its_post() {
    let sheet = picture(|x, y| {
      let board = x < 48 && (4..28).contains(&y);
      let post = x >= 56 && y < 28;
      match (board, post) {
        (true, _) => 0xFF00_0001,
        (_, true) => 0xFF00_0002,
        _ => 0,
      }
    });
    let (_, stem, cut) =
      sign_cut(BlockKind::WoodSign(WoodType::Oak)).expect("a sign");
    assert_eq!(stem, "sign");
    let tile = cut.sides(&sheet);
    let at = |x: u32, y: u32| tile[(y * TILE_SIDE + x) as usize];
    assert_eq!(at(0, 0), 0xFF00_0001);
    assert_eq!(at(31, 15), 0xFF00_0001);
    assert_eq!(at(16, 16), 0xFF00_0002);
    assert_eq!(at(16, 31), 0xFF00_0002);
    assert!(cut.ends(&sheet).iter().all(|&t| t == 0xFF00_0001));
  }

  #[test]
  fn r556_a_bed_has_a_picture_for_each_of_its_states() {
    let files = state_files(BlockKind::Bed(DyeColor::Red));
    let name = |role: usize| {
      let found = files.iter().find(|(r, _)| *r == role);
      found.map(|(_, stem)| stem.as_str())
    };
    assert_eq!(name(ROLE_BED_FIRST), Some("red_bed_foot_up"));
    assert_eq!(name(ROLE_BED_FIRST + 6), Some("red_bed_head_west"));
    assert_eq!(name(ROLE_BED_FIRST + 7), Some("bed_head_north"));
    assert!(state_files(BlockKind::Dirt).is_empty());
  }

  #[test]
  fn r556_a_head_icon_is_the_face_with_a_clear_border() {
    let face = 0xFF12_3456;
    let sheet = picture(|x, y| {
      let inside = (8..16).contains(&x) && (8..16).contains(&y);
      if inside {
        face
      } else {
        0xFF00_0000
      }
    });
    let icon = icon_of(ItemKind::Head(HeadKind::Zombie), &sheet)
      .expect("a whole sheet");
    let at = |x: u32, y: u32| icon[(y * TILE_SIDE + x) as usize];
    assert_eq!(at(0, 0), 0);
    assert_eq!(at(4, 4), face);
    assert_eq!(at(27, 27), face);
    assert_eq!(at(28, 28), 0);
  }

  /// A picture of `width` by `height` texels, all of one opaque colour.
  fn plain(width: u32, height: u32) -> PackImage {
    let texels = vec![0xFF12_3456; (width * height) as usize];
    PackImage::new(width, height, texels)
  }

  #[test]
  fn r564_a_part_must_lie_inside_the_picture() {
    // The pole of a banner in sheets of 64, 128, 64 by 32 and 16 texels.
    assert_eq!(part_in(BANNER_POLE, &plain(64, 64), 64), Some(BANNER_POLE));
    let double = part_in(BANNER_POLE, &plain(128, 128), 64);
    assert_eq!(double, Some((92, 4, 4, 84)));
    assert_eq!(part_in(BANNER_POLE, &plain(64, 32), 64), None);
    assert_eq!(part_in(BANNER_POLE, &plain(16, 16), 64), None);
    assert_eq!(part_in(BANNER_CLOTH, &plain(1, 1), 64), None);
  }

  #[test]
  fn r564_a_sheet_of_another_layout_fits_no_cut() {
    let (_, standing) =
      banner_cut(BlockKind::Banner(DyeColor::Red)).expect("a banner");
    let (_, wall) =
      banner_cut(BlockKind::WallBanner(DyeColor::Red)).expect("a banner");
    assert!(standing.fits(&plain(64, 64)));
    assert!(standing.fits(&plain(128, 128)));
    // A low sheet holds the cloth of a wall banner, but not the pole.
    assert!(!standing.fits(&plain(64, 32)));
    assert!(wall.fits(&plain(64, 32)));
    assert!(!standing.fits(&plain(16, 16)));
    assert!(!wall.fits(&plain(1, 1)));
    // The cuts of a sheet that fits read inside it.
    let sides = standing.sides(&plain(64, 64));
    assert!(sides.iter().all(|&t| t == 0xFF12_3456));
  }

  #[test]
  fn r564_a_shield_sheet_too_low_for_its_front_gives_no_icon() {
    // 128 wide scales the front to rows 2 to 45, past a height of 32.
    assert!(icon_of(ItemKind::Shield, &plain(128, 32)).is_none());
    assert!(icon_of(ItemKind::Shield, &plain(128, 128)).is_some());
    assert!(icon_of(ItemKind::Shield, &plain(64, 32)).is_some());
  }
}
