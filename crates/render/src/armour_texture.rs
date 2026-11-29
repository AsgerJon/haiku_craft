//! ArmourTexture: the procedural texture of worn armour, laid out as the
//! skin is (R172). The resource packs in use carry no armour textures, so
//! the armour is painted here: each material has a base colour, every face
//! of a box has a seam along its bottom and right edge so that the boxes
//! read apart, and each piece has its own trim and plates (R179). A piece
//! covers only the part of the body it is worn on, so the rest of the skin
//! shows (R181).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, ArmorPiece};
use haiku_core::{mix64, Rgb};

use crate::entity_model::{
  PART_BODY, PART_HEAD, PART_LEFT_ARM, PART_LEFT_LEG, PART_RIGHT_ARM,
  PART_RIGHT_LEG,
};
use crate::skin::{Skin, SKIN_SIDE};
use crate::skin_region::PLAYER_SKIN_REGIONS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The brightness of the top and left edge texels of a face, as a share of
/// its base colour (own art, R172).
const BEVEL_LIT: f64 = 1.12;

/// The brightness of the seam along the bottom and right edge of a face,
/// as a share of its base colour. The seam separates one box from the next
/// (own art, R179).
const SEAM: f64 = 0.70;

/// The brightness of a trim band, the lower lip of a plate, as a share of
/// the base colour (own art, R179).
const TRIM: f64 = 0.82;

/// The brightness of a raised plate, the centre ridge of a chestplate or
/// a knee plate, as a share of the base colour (own art, R179).
const RIDGE: f64 = 1.06;

/// The brightness of a rivet, as a share of the base colour (own art,
/// R179).
const RIVET: f64 = 1.25;

/// The brightness of a boot's sole, as a share of the base colour (own art,
/// R179).
const SOLE: f64 = 0.60;

/// The rows of the helmet's texture it covers, from the top of the head:
/// the crown and the brow, so the eyes show (own art, R181).
const HELMET_ROWS: u32 = 3;

/// The rows of the chest plate it covers, from the top of the torso. The
/// bottom two rows of the torso show below the plate (own art, R181).
const CHEST_ROWS: u32 = 10;

/// The rows of a shoulder pad it covers, from the top of the arm. The rest
/// of the arm shows (own art, R181).
const PAD_ROWS: u32 = 4;

/// The rows of the leggings it covers, from the hip down to the knee, which
/// is halfway down the leg. The shin shows above the boots (own art, R182).
const LEGGING_ROWS: u32 = 6;

/// The span of the grain, as a share of the colour, over one texel (own
/// art, R172).
const GRAIN_SPAN: f64 = 0.04;

/// The seed mixed into the grain (own value, R172).
const GRAIN_SEED: u64 = 0x5A17_C0DE_0BAD_F00D;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The face of a box that a texel of its net lies on (R179). `Left` is the
/// side at the lower x of the box, and `Right` the side at the higher x.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Side {
  Top,
  Bottom,
  Left,
  Front,
  Right,
  Back,
}

/// A texel of a box's net and its place on the face it lies on (R179).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct FaceTexel {
  /// The face the texel lies on.
  side: Side,
  /// The column of the texel on its face, from the left as seen from
  /// outside.
  col: u32,
  /// The row of the texel on its face, from the top.
  row: u32,
  /// The width of the face in texels.
  width: u32,
  /// The height of the face in texels.
  height: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The colour of worn armour of `material` (own art, R164).
pub(crate) fn armour_rgb(material: ArmorMaterial) -> Rgb {
  match material {
    ArmorMaterial::Leather => Rgb::from_hex(0x8B_5A_2B),
    ArmorMaterial::Copper => Rgb::from_hex(0xB8_73_33),
    ArmorMaterial::Chainmail => Rgb::from_hex(0x9A_9A_9A),
    ArmorMaterial::Iron => Rgb::from_hex(0xD8_D8_D8),
    ArmorMaterial::Golden => Rgb::from_hex(0xE8_C5_47),
    ArmorMaterial::Diamond => Rgb::from_hex(0x4F_D8_D0),
    ArmorMaterial::TurtleShell => Rgb::from_hex(0x7A_8B_4A),
    ArmorMaterial::Netherite => Rgb::from_hex(0x3E_3A_3C),
  }
}

/// The armour texture of `piece` in `material`, in the skin's layout. The
/// texels the piece does not cover are transparent (R172, R181).
pub(crate) fn armour_skin(
  piece: ArmorPiece,
  material: ArmorMaterial,
) -> Skin {
  let base = armour_rgb(material);
  let side = SKIN_SIDE;
  let mut texels = Vec::with_capacity((side * side) as usize);
  for y in 0..side {
    for x in 0..side {
      texels.push(texel(piece, base, x, y));
    }
  }
  Skin::from_texels(texels)
}

/// The texel at (`x`, `y`) of the skin for `piece`: `base` with the plate's
/// share of its face (`plate_share`), and a fine grain. Texels outside the
/// piece's coverage, and outside every box, are transparent (R181).
fn texel(piece: ArmorPiece, base: Rgb, x: u32, y: u32) -> u32 {
  let Some((index, place)) = locate(x, y) else {
    return 0;
  };
  if !covered(piece, index, place) {
    return 0;
  }
  let key = mix64(GRAIN_SEED ^ ((u64::from(x) << 32) | u64::from(y)));
  let grain = 1.0 + GRAIN_SPAN * (unit(key) - 0.5);
  let share = plate_share(index, place) * grain;
  let packed = base.to_u32();
  let scale = |shift: u32| -> u32 {
    let channel = f64::from((packed >> shift) & 0xFF);
    (channel * share).round().clamp(0.0, 255.0) as u32
  };
  0xFF_00_00_00 | scale(16) << 16 | scale(8) << 8 | scale(0)
}

/// Whether the worn `piece` covers the texel `place` of part `index` (R181).
/// The helmet covers the top of the head, the chest plate the torso down to
/// its lip, and each shoulder pad the top of an arm. The leggings cover the
/// thighs down to the knee (R182), and the boots the legs' feet, with their
/// rows cut in `boot_texels` (R177).
fn covered(piece: ArmorPiece, index: usize, place: FaceTexel) -> bool {
  let top = place.side == Side::Top;
  let upright = upright(place.side);
  match (piece, index) {
    (ArmorPiece::Helmet, PART_HEAD) => {
      top || (upright && place.row < HELMET_ROWS)
    }
    (ArmorPiece::Chestplate, PART_BODY) => {
      top || (upright && place.row < CHEST_ROWS)
    }
    (ArmorPiece::Chestplate, PART_RIGHT_ARM | PART_LEFT_ARM) => {
      top || (upright && place.row < PAD_ROWS)
    }
    (ArmorPiece::Leggings, PART_RIGHT_LEG | PART_LEFT_LEG) => {
      place.side != Side::Bottom && place.row < LEGGING_ROWS
    }
    (ArmorPiece::Boots, PART_RIGHT_LEG | PART_LEFT_LEG) => true,
    _ => false,
  }
}

/// The region of the skin, by its index in `PLAYER_SKIN_REGIONS`, and the
/// place of the texel (`x`, `y`) on its box, if the texel is in a box
/// (R179).
fn locate(x: u32, y: u32) -> Option<(usize, FaceTexel)> {
  PLAYER_SKIN_REGIONS
    .iter()
    .enumerate()
    .find_map(|(index, region)| {
      let u = x.checked_sub(region.base.0)?;
      let v = y.checked_sub(region.base.1)?;
      face_texel(region.size, u, v).map(|place| (index, place))
    })
}

/// The face and place of the net texel (`u`, `v`) of a box of `size`
/// (width, height, depth in texels). The net is laid out as the skin lays
/// it out (R162): the top and the bottom in the top band, then the two
/// sides, the front, and the back in the band below. None outside the net.
fn face_texel(size: [u32; 3], u: u32, v: u32) -> Option<FaceTexel> {
  let [w, h, d] = size;
  if v < d {
    let (side, col) = if (d..d + w).contains(&u) {
      (Side::Top, u - d)
    } else if (d + w..d + 2 * w).contains(&u) {
      (Side::Bottom, u - d - w)
    } else {
      return None;
    };
    return Some(FaceTexel {
      side,
      col,
      row: v,
      width: w,
      height: d,
    });
  }
  if v >= d + h {
    return None;
  }
  let (side, col, width) = if u < d {
    (Side::Left, u, d)
  } else if u < d + w {
    (Side::Front, u - d, w)
  } else if u < 2 * d + w {
    (Side::Right, u - d - w, d)
  } else if u < 2 * d + 2 * w {
    (Side::Back, u - 2 * d - w, w)
  } else {
    return None;
  };
  Some(FaceTexel {
    side,
    col,
    row: v - d,
    width,
    height: h,
  })
}

/// Whether `side` is one of the four vertical faces: the front, the back,
/// and the two sides (R179).
fn upright(side: Side) -> bool {
  side != Side::Top && side != Side::Bottom
}

/// The brightness of the texel of part `index` at `place`, as a share of
/// the base colour. A feature of the piece comes first; otherwise the
/// seam, the lit edge, or the plain plate (R179).
fn plate_share(index: usize, place: FaceTexel) -> f64 {
  if let Some(share) = feature(index, place) {
    return share;
  }
  if place.col + 1 == place.width || place.row + 1 == place.height {
    SEAM
  } else if place.col == 0 || place.row == 0 {
    BEVEL_LIT
  } else {
    1.0
  }
}

/// The share of a feature of the armour on part `index`, at `place`: the
/// lower lip of the helmet, the chest plate, and the shoulder pads, the
/// boots' sole, the knee plates, and the rivets and ridges that sit on the
/// front. None for a plain texel (R179, R181).
fn feature(index: usize, place: FaceTexel) -> Option<f64> {
  let FaceTexel {
    side,
    col,
    row,
    width,
    height,
  } = place;
  let front = side == Side::Front;
  let upright = upright(side);
  let centre = col + 1 == width / 2 || col == width / 2;
  let inner = col >= 1 && col + 2 <= width;
  match index {
    PART_HEAD => (upright && row + 1 == HELMET_ROWS).then_some(TRIM),
    PART_BODY => {
      if upright && row + 1 == CHEST_ROWS {
        Some(TRIM)
      } else if front && centre {
        Some(RIDGE)
      } else if front && row == 2 && (col == 1 || col + 2 == width) {
        Some(RIVET)
      } else {
        None
      }
    }
    PART_RIGHT_ARM | PART_LEFT_ARM => {
      if upright && row + 1 == PAD_ROWS {
        Some(TRIM)
      } else if front && row == 2 && col == 1 {
        Some(RIVET)
      } else {
        None
      }
    }
    PART_RIGHT_LEG | PART_LEFT_LEG => {
      if upright && (row < 2 || row + 1 == LEGGING_ROWS) {
        Some(TRIM)
      } else if front && (2..LEGGING_ROWS - 1).contains(&row) && inner {
        Some(RIDGE)
      } else if upright && row + 1 == height {
        Some(SOLE)
      } else {
        None
      }
    }
    _ => None,
  }
}

/// A value from 0 to 1 for a 64-bit hash.
fn unit(hash: u64) -> f64 {
  (hash >> 11) as f64 / (1u64 << 53) as f64
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;

  /// The luminance of a 0xAARRGGBB texel, summed over its channels.
  fn luma(c: u32) -> u32 {
    (c >> 16 & 0xFF) + (c >> 8 & 0xFF) + (c & 0xFF)
  }

  #[test]
  fn the_bottom_edge_is_darker_than_the_top_edge() {
    let skin = armour_skin(ArmorPiece::Helmet, ArmorMaterial::Iron);
    // The head's region starts at (0, 0): its top row is lit, and the
    // helmet's lower lip is the last covered row of its front (row 2).
    let top = skin.texel(12, 0);
    let lip = skin.texel(12, 10);
    assert!(luma(lip) < luma(top), "the lip is not darker");
  }

  #[test]
  fn texels_outside_the_boxes_are_transparent() {
    let skin = armour_skin(ArmorPiece::Helmet, ArmorMaterial::Leather);
    assert!(!Skin::is_solid(skin.texel(63, 0)));
    assert!(Skin::is_solid(skin.texel(12, 8)));
  }

  #[test]
  fn the_helmet_leaves_the_eyes_bare() {
    let skin = armour_skin(ArmorPiece::Helmet, ArmorMaterial::Iron);
    // The head's front starts at (8, 8). Row 2 is the brow, covered; row
    // 4 is the eyes' row, bare.
    assert!(Skin::is_solid(skin.texel(11, 10)), "the brow is bare");
    assert!(!Skin::is_solid(skin.texel(11, 12)), "the eyes are covered");
  }

  #[test]
  fn the_chestplate_leaves_the_waist_bare() {
    let skin = armour_skin(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    // The torso's front starts at (20, 20). Row 5 is plate; row 11 is the
    // bottom of the torso, which shows.
    assert!(Skin::is_solid(skin.texel(21, 25)), "the chest is bare");
    assert!(!Skin::is_solid(skin.texel(21, 31)), "the waist is covered");
  }

  #[test]
  fn a_shoulder_pad_leaves_the_arm_bare_below_it() {
    let skin = armour_skin(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    // The right arm's front starts at (44, 20). Row 2 is the pad; row 6
    // is the arm below it.
    assert!(Skin::is_solid(skin.texel(45, 22)), "the pad is bare");
    assert!(!Skin::is_solid(skin.texel(45, 26)), "the arm is covered");
  }

  #[test]
  fn the_leggings_end_at_the_knee() {
    let skin = armour_skin(ArmorPiece::Leggings, ArmorMaterial::Leather);
    // The right leg's front starts at (4, 20). Row 5 is the last row of the
    // thigh; row 6 is the shin below the knee, which shows.
    assert!(Skin::is_solid(skin.texel(5, 25)), "the thigh is bare");
    assert!(!Skin::is_solid(skin.texel(5, 26)), "the shin is covered");
  }

  #[test]
  fn every_texel_of_a_net_lies_on_exactly_one_face() {
    for region in PLAYER_SKIN_REGIONS {
      let [w, h, d] = region.size;
      let places: HashSet<FaceTexel> = (0..2 * d + 2 * w)
        .flat_map(|u| (0..d + h).map(move |v| (u, v)))
        .filter_map(|(u, v)| face_texel(region.size, u, v))
        .collect();
      assert_eq!(places.len() as u32, 2 * (w * h + d * h + w * d));
    }
  }

  #[test]
  fn the_chestplate_has_a_darker_lower_lip() {
    let skin = armour_skin(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    // Row 5 is plain; row 9 is the lip, the last covered row.
    let plain = skin.texel(21, 25);
    let lip = skin.texel(21, 29);
    assert!(luma(lip) < luma(plain), "the lip is not darker");
  }

  #[test]
  fn the_chestplate_has_a_lighter_centre_ridge() {
    let skin = armour_skin(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    // Column 3 of the chest's front is on the centre ridge.
    let plain = skin.texel(21, 25);
    let ridge = skin.texel(23, 25);
    assert!(luma(ridge) > luma(plain), "the ridge is not lighter");
  }
}
