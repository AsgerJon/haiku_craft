//! The worn armour of a resource pack: its sheets laid out as the armour
//! texture of the models is (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, ArmorPiece};

use crate::entity_model::{
  PART_BODY, PART_HEAD, PART_LEFT_ARM, PART_LEFT_LEG, PART_RIGHT_ARM,
  PART_RIGHT_LEG,
};
use crate::pack_image::PackImage;
use crate::skin::SKIN_SIDE;
use crate::skin_region::PLAYER_SKIN_REGIONS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of an armour sheet that the places below are measured for.
const SHEET_WIDTH: u32 = 64;

/// The height of an armour sheet at that width.
const SHEET_HEIGHT: u32 = 32;

/// Where the nets of the parts start in an armour sheet, read off the
/// pictures: the head, the body, an arm and a leg. A sheet has one arm and
/// one leg, which the left ones show mirrored.
const HEAD: (u32, u32) = (0, 0);
const BODY: (u32, u32) = (16, 16);
const ARM: (u32, u32) = (40, 16);
const LEG: (u32, u32) = (0, 16);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The sheet file of `piece` in `material`, under the equipment folder of a
/// pack. The leggings have a folder of their own.
pub(crate) fn armour_file(
  piece: ArmorPiece,
  material: ArmorMaterial,
) -> String {
  let folder = match piece {
    ArmorPiece::Leggings => "humanoid_leggings",
    _ => "humanoid",
  };
  let name = match material {
    ArmorMaterial::Leather => "leather",
    ArmorMaterial::Copper => "copper",
    ArmorMaterial::Chainmail => "chainmail",
    ArmorMaterial::Iron => "iron",
    ArmorMaterial::Golden => "gold",
    ArmorMaterial::Diamond => "diamond",
    ArmorMaterial::TurtleShell => "turtle_scute",
    ArmorMaterial::Netherite => "netherite",
  };
  format!("{folder}/{name}.png")
}

/// The armour texture of `piece` cut from `sheet`: a square in the layout
/// of a player skin, as large as the sheet is wide, with the parts the
/// piece covers and nothing else. None when the sheet is not twice as wide
/// as high, or not a whole number of times `SHEET_WIDTH` wide.
pub(crate) fn armour_of(
  piece: ArmorPiece,
  sheet: &PackImage,
) -> Option<PackImage> {
  let (width, height) = (sheet.width(), sheet.height());
  let whole = width > 0 && width.is_multiple_of(SHEET_WIDTH);
  if !whole || height * SHEET_WIDTH != width * SHEET_HEIGHT {
    return None;
  }
  let scale = width / SHEET_WIDTH;
  let side = SKIN_SIDE * scale;
  let mut texels = vec![0_u32; (side * side) as usize];
  let parts: &[(usize, (u32, u32), bool)] = match piece {
    ArmorPiece::Helmet => &[(PART_HEAD, HEAD, false)],
    ArmorPiece::Chestplate => &[
      (PART_BODY, BODY, false),
      (PART_RIGHT_ARM, ARM, false),
      (PART_LEFT_ARM, ARM, true),
    ],
    ArmorPiece::Leggings | ArmorPiece::Boots => {
      &[(PART_RIGHT_LEG, LEG, false), (PART_LEFT_LEG, LEG, true)]
    }
  };
  for &(part, from, mirrored) in parts {
    let region = PLAYER_SKIN_REGIONS[part];
    let [w, h, d] = region.size.map(|v| v * scale);
    for y in 0..h + d {
      for x in 0..2 * (w + d) {
        let column = if mirrored {
          mirrored_column([w, d], x, y < d)
        } else {
          x
        };
        let texel = sheet.texel(from.0 * scale + column, from.1 * scale + y);
        let (ox, oy) = (region.base.0 * scale, region.base.1 * scale);
        texels[((oy + y) * side + ox + x) as usize] = texel;
      }
    }
  }
  Some(PackImage::new(side, side, texels))
}

/// The column of a net that the column `x` of its mirror image shows. The
/// net of a box `w` wide and `d` deep has the top and the bottom in its
/// upper band, and the left side, the front, the right side and the back in
/// its lower one. Mirroring flips each face and swaps the two sides.
fn mirrored_column([w, d]: [u32; 2], x: u32, upper: bool) -> u32 {
  let around = 2 * (w + d);
  if !upper {
    return (4 * d + 3 * w - 1 - x) % around;
  }
  if (d..d + w).contains(&x) {
    2 * d + w - 1 - x
  } else if (d + w..d + 2 * w).contains(&x) {
    2 * d + 3 * w - 1 - x
  } else {
    x
  }
}

/// `under` with `over` laid on it: each texel of `over` that is not clear
/// replaces the one below. The stitches of leather armour lie over its
/// dyed sheet so.
///
/// # Panics
///
/// When the pictures differ in size.
pub(crate) fn laid_over(under: &PackImage, over: &PackImage) -> PackImage {
  let size = (under.width(), under.height());
  assert_eq!(size, (over.width(), over.height()), "two sizes of armour");
  let texels = (0..size.0 * size.1)
    .map(|i| {
      let (x, y) = (i % size.0, i / size.0);
      let top = over.texel(x, y);
      if top >> 24 == 0 {
        under.texel(x, y)
      } else {
        top
      }
    })
    .collect();
  PackImage::new(size.0, size.1, texels)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r556_the_mirror_of_a_net_flips_its_faces_and_swaps_the_sides() {
    let (w, d) = (4, 2);
    let at = |x: u32| mirrored_column([w, d], x, false);
    // The front, columns 2 to 5, is flipped in place.
    assert_eq!((at(2), at(5)), (5, 2));
    // The left side, 0 to 1, shows the right one, 6 to 7, flipped.
    assert_eq!((at(0), at(1)), (7, 6));
    // The back, 8 to 11, is flipped in place.
    assert_eq!((at(8), at(11)), (11, 8));
    let mut seen: Vec<u32> = (0..2 * (w + d)).map(at).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..12).collect::<Vec<_>>());
  }

  #[test]
  fn r556_a_boot_sheet_fills_both_legs_and_nothing_else() {
    let sheet = PackImage::new(128, 64, vec![0xFF11_2233; 128 * 64]);
    let boots = armour_of(ArmorPiece::Boots, &sheet).expect("a whole sheet");
    assert_eq!((boots.width(), boots.height()), (128, 128));
    for part in [PART_RIGHT_LEG, PART_LEFT_LEG] {
      let (x, y) = PLAYER_SKIN_REGIONS[part].base;
      assert_eq!(boots.texel(2 * x + 8, 2 * y + 8), 0xFF11_2233);
    }
    let (x, y) = PLAYER_SKIN_REGIONS[PART_BODY].base;
    assert_eq!(boots.texel(2 * x + 8, 2 * y + 8), 0);
  }

  #[test]
  fn r556_a_sheet_of_another_shape_gives_no_armour() {
    let sheet = PackImage::new(8, 8, vec![0; 64]);
    assert!(armour_of(ArmorPiece::Helmet, &sheet).is_none());
  }
}
